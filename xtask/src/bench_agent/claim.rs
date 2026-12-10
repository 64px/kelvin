use std::collections::BTreeSet;
use std::path::PathBuf;
use std::process::ExitCode;

use serde_json::Value;

use super::stats::{arm_of, load_records, pair, seed_of, sign_p_one_sided_worse};

const MIN_PAIRS_PER_FAMILY: usize = 12;
const MIN_FAMILIES: usize = 3;
const NONINFERIORITY_MARGIN: f64 = 0.10;

pub(crate) enum Outcome {
    Allowed(String),
    Refused(Vec<String>),
}

fn eligible(records: &[Value]) -> Vec<Value> {
    records.iter().filter(|record| matches!(record["variant"].as_str(), Some("generated" | "sealed"))).cloned().collect()
}

fn kicad_versions(records: &[Value], baseline: &str, candidate: &str) -> BTreeSet<String> {
    records
        .iter()
        .filter(|record| matches!(arm_of(record).as_deref(), Some(arm) if arm == baseline || arm == candidate))
        .filter_map(|record| record["kicad_version"].as_str().filter(|version| !version.is_empty()).map(str::to_string))
        .collect()
}

fn model_text(records: &[Value], candidate: &str) -> String {
    let mut models: BTreeSet<String> = BTreeSet::new();
    for record in records.iter().filter(|record| arm_of(record).as_deref() == Some(candidate)) {
        let model = record["model"].as_str().or_else(|| record["model_requested"].as_str());
        if let Some(model) = model.filter(|word| !word.is_empty()) {
            models.insert(model.to_string());
        }
    }
    if models.is_empty() { "the recorded model".to_string() } else { models.into_iter().collect::<Vec<_>>().join("/") }
}

fn seeds_text(records: &[Value], baseline: &str, candidate: &str) -> String {
    let mut seeds: BTreeSet<u64> = BTreeSet::new();
    for record in records.iter().filter(|record| matches!(arm_of(record).as_deref(), Some(arm) if arm == baseline || arm == candidate)) {
        seeds.insert(seed_of(record));
    }
    let seeds: Vec<u64> = seeds.into_iter().collect();
    if seeds.len() <= 8 {
        seeds.iter().map(|seed| seed.to_string()).collect::<Vec<_>>().join(", ")
    } else {
        format!("{}..{} ({} seeds)", seeds.first().copied().unwrap_or(0), seeds.last().copied().unwrap_or(0), seeds.len())
    }
}

pub(crate) fn evaluate(records: &[Value], baseline: &str, candidate: &str) -> Outcome {
    let eligible = eligible(records);
    let versions = kicad_versions(&eligible, baseline, candidate);
    if versions.len() > 1 {
        return Outcome::Refused(vec![format!("the paired records span KiCad versions {}; runs of different KiCad versions are not compared", versions.into_iter().collect::<Vec<_>>().join(", "))]);
    }
    let all = pair(&eligible, baseline, candidate);
    let qualifying: Vec<String> = all.per_family.iter().filter(|(_, count)| **count >= MIN_PAIRS_PER_FAMILY).map(|(family, _)| family.clone()).collect();
    let mut reasons = Vec::new();
    if qualifying.len() < MIN_FAMILIES {
        reasons.push(format!("only {} families have at least {MIN_PAIRS_PER_FAMILY} paired unseen jobs ({}); the claim needs at least {MIN_FAMILIES} families with at least {MIN_PAIRS_PER_FAMILY} paired jobs each", qualifying.len(), if qualifying.is_empty() { "none".to_string() } else { qualifying.join(", ") }));
    }
    if reasons.is_empty() {
        let kept: Vec<Value> = eligible.iter().filter(|record| qualifying.contains(&record["family"].as_str().unwrap_or_default().to_string())).cloned().collect();
        let stats = pair(&kept, baseline, candidate);
        let worse_p = sign_p_one_sided_worse(stats.cand_only, stats.base_only);
        if stats.diff < -NONINFERIORITY_MARGIN || worse_p < 0.05 {
            reasons.push(format!("{} finished clean on {} of {} and {} on {} of {} (difference {:.1} points, one-sided exact sign p {:.3}); the candidate is not shown non-inferior within {:.0} points", candidate, stats.cand_clean, stats.pairs, baseline, stats.base_clean, stats.pairs, stats.diff * 100.0, worse_p, NONINFERIORITY_MARGIN * 100.0));
        }
        if reasons.is_empty() {
            let tokens = stats.ratios.iter().find(|ratio| ratio.metric == "cost-weighted tokens").expect("tokens ratio");
            let calls = stats.ratios.iter().find(|ratio| ratio.metric == "calls").expect("calls ratio");
            let cheaper = if tokens.hi < 1.0 { " cheaper" } else { "" };
            let fewer_calls = if calls.hi < 1.0 { " fewer calls" } else { "" };
            return Outcome::Allowed(format!(
                "On {} unseen jobs (families {}, {}, seeds {}), {} finished clean on {} of {} and {} on {} of {}; cost-weighted tokens {:.2} times (90% interval {:.2} to {:.2}){}, calls {:.2} times{}; shell calls {} against {}, tool errors {} against {}.",
                stats.pairs,
                qualifying.join(", "),
                model_text(&kept, candidate),
                seeds_text(&kept, baseline, candidate),
                candidate,
                stats.cand_clean,
                stats.pairs,
                baseline,
                stats.base_clean,
                stats.pairs,
                tokens.ratio,
                tokens.lo,
                tokens.hi,
                cheaper,
                calls.ratio,
                fewer_calls,
                stats.cand_shell,
                stats.base_shell,
                stats.cand_errors,
                stats.base_errors,
            ));
        }
    }
    Outcome::Refused(reasons)
}

pub(crate) fn execute(args: &[&str]) -> Result<ExitCode, String> {
    let mut baseline: Option<String> = None;
    let mut candidate: Option<String> = None;
    let mut paths: Vec<PathBuf> = Vec::new();
    let mut words = args.iter();
    while let Some(word) = words.next() {
        match *word {
            "--baseline" => baseline = Some(words.next().ok_or("--baseline needs an arm name")?.to_string()),
            "--candidate" => candidate = Some(words.next().ok_or("--candidate needs an arm name")?.to_string()),
            other if other.starts_with("--") => return Err(format!("unknown flag {other}")),
            other => paths.push(PathBuf::from(other)),
        }
    }
    let (baseline, candidate) = (baseline.ok_or("--baseline <arm> is required")?, candidate.ok_or("--candidate <arm> is required")?);
    if paths.is_empty() {
        return Err("claim needs at least one results path".into());
    }
    let records = load_records(&paths)?;
    match evaluate(&records, &baseline, &candidate) {
        Outcome::Allowed(sentence) => {
            println!("{sentence}");
            Ok(ExitCode::SUCCESS)
        }
        Outcome::Refused(reasons) => {
            for reason in &reasons {
                println!("claim refused: {reason}");
            }
            Ok(ExitCode::FAILURE)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Outcome, evaluate};
    use serde_json::{Value, json};

    fn table(families: &[&str], per_family: u64, candidate_clean: bool) -> Vec<Value> {
        let mut records = Vec::new();
        for family in families {
            for seed in 1..=per_family {
                records.push(json!({"arm": "kicad-skill", "family": family, "variant": "generated", "seed": seed, "cost_usd": 2.0, "shell_calls": 5, "errors": 1, "tool_calls": {"total": 10}, "wall_s": 20.0, "model": "claude-sonnet-5-5", "kicad_version": "10.0.8", "grade": {"pass": true, "clean_strict": true}}));
                records.push(json!({"arm": "kelvin", "family": family, "variant": "generated", "seed": seed, "cost_usd": 1.0, "shell_calls": 3, "errors": 0, "tool_calls": {"total": 5}, "wall_s": 10.0, "model": "claude-sonnet-5-5", "kicad_version": "10.0.8", "grade": {"pass": candidate_clean, "clean_strict": candidate_clean}}));
            }
        }
        records
    }

    #[test]
    fn the_claim_is_refused_with_eleven_jobs_and_with_two_families() {
        match evaluate(&table(&["design", "route", "review"], 11, true), "kicad-skill", "kelvin") {
            Outcome::Refused(reasons) => assert!(reasons.join(" ").contains("at least 12 paired"), "{reasons:?}"),
            Outcome::Allowed(sentence) => panic!("eleven paired jobs per family must not allow a claim: {sentence}"),
        }
        match evaluate(&table(&["design", "route"], 12, true), "kicad-skill", "kelvin") {
            Outcome::Refused(reasons) => assert!(reasons.join(" ").contains("at least 3 families"), "{reasons:?}"),
            Outcome::Allowed(sentence) => panic!("two families must not allow a claim: {sentence}"),
        }
        match evaluate(&table(&["design", "route", "review"], 12, true), "kicad-skill", "kelvin") {
            Outcome::Allowed(sentence) => assert!(sentence.contains("kelvin finished clean on 36 of 36") && sentence.contains("kicad-skill on 36 of 36"), "{sentence}"),
            Outcome::Refused(reasons) => panic!("twelve paired jobs in three families must allow a claim: {reasons:?}"),
        }
    }
}
