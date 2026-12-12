use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::grade::Kicad;
use super::prng::Rng;
use super::spec::{Draft, Expect, Job, glob};
use super::{change, review};
use crate::bench_ax::Verdict;
use crate::bench_ax::board::{distance, netlist_components, parse_pcb};
use crate::bench_ax::corpus;

const NETLIST: [&str; 5] = ["sch", "export", "netlist", "--format", "kicadsexpr"];
const DRC: [&str; 8] = ["pcb", "drc", "--format", "json", "--severity-all", "--all-track-errors", "--schematic-parity", "--refill-zones"];
const EDGE_REACH_MM: f64 = 8.0;
const BESIDE_MM: f64 = 12.0;

#[derive(Serialize, Deserialize)]
pub enum Kind {
    Change(change::Wanted),
    Review(review::Wanted),
}

#[derive(Serialize, Deserialize)]
pub struct Wanted {
    pub kind: Kind,
}

pub fn generate(rng: &mut Rng, source: Option<&Path>) -> Result<Draft, String> {
    if rng.flip() {
        let draft = review::generate(rng)?;
        let Expect::Review(wanted) = draft.expect else { return Err("the review job gave no review expectation".to_string()) };
        Ok(Draft { name: draft.name, prompt: draft.prompt, expect: Expect::App(Wanted { kind: Kind::Review(wanted) }), seeding: draft.seeding })
    } else {
        let from = source.ok_or("an app change job needs --from <the run folder of a finished design job>")?;
        let draft = change::generate(from)?;
        let Expect::Change(wanted) = draft.expect else { return Err("the change job gave no change expectation".to_string()) };
        Ok(Draft { name: draft.name, prompt: draft.prompt, expect: Expect::App(Wanted { kind: Kind::Change(wanted) }), seeding: draft.seeding })
    }
}

fn budget_text(budget_usd: f64) -> String {
    if budget_usd.fract() == 0.0 { format!("{}", budget_usd as i64) } else { format!("{budget_usd}") }
}

pub fn launch_command(run_dir: &Path, kelvin: &Path, model: &str, budget_usd: f64) -> Result<Command, String> {
    let work = run_dir.join("work");
    let config = run_dir.join("mcp.json");
    let servers = json!({"mcpServers": {"kelvin": {"type": "stdio", "command": kelvin.display().to_string(), "args": ["mcp", work.display().to_string()]}}});
    crate::bench_ax::write_json(&config, &servers)?;
    let program = std::env::var_os("BENCH_AX_CLAUDE").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("claude"));
    let mut command = Command::new(program);
    command
        .current_dir(&work)
        .args(["-p", "--model", model, "--output-format", "stream-json", "--verbose", "--setting-sources", "user", "--mcp-config"])
        .arg(&config)
        .args(["--strict-mcp-config", "--permission-mode", "bypassPermissions", "--no-session-persistence", "--max-budget-usd", &budget_text(budget_usd), "--tools", "", "--allowedTools", "mcp__kelvin", "--append-system-prompt", kelvin_ax::attach::BRIEF])
        .env("CLAUDE_CODE_DISABLE_AUTO_MEMORY", "1");
    Ok(command)
}

fn refs_of<'a>(components: &'a [(String, String, String)], rule: &crate::bench_agent::design::PartRule) -> BTreeSet<&'a str> {
    components
        .iter()
        .filter(|(_, source, value)| rule.any_of.iter().any(|pattern| glob(pattern, source) || glob(pattern, value)) && (rule.values.is_empty() || rule.values.iter().any(|pattern| glob(pattern, value))))
        .map(|(reference, _, _)| reference.as_str())
        .collect()
}

fn changed_files(seed: &Path, work: &Path, extensions: &[&str]) -> Vec<String> {
    let mut changed: Vec<String> = fs::read_dir(seed)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.path().extension().and_then(|ext| ext.to_str()).is_some_and(|ext| extensions.contains(&ext)))
        .filter(|entry| !matches!((fs::read(entry.path()), fs::read(work.join(entry.file_name()))), (Ok(a), Ok(b)) if a == b))
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    changed.sort();
    changed
}

fn change_verdicts(kicad: &Kicad, work: &Path, name: &str, wanted: &change::Wanted) -> Result<Vec<Verdict>, String> {
    let text = kicad.report(&NETLIST, work, &format!("{name}.kicad_sch"), "app-netlist")?;
    let components = netlist_components(&text)?;
    let pcb = parse_pcb(&work.join(format!("{name}.kicad_pcb")))?;
    let connectors = refs_of(&components, &wanted.connector);
    let besides = refs_of(&components, &wanted.beside);
    let span = |pick: fn((f64, f64)) -> f64| pcb.edges.iter().flat_map(|(a, b)| [*a, *b]).map(pick).fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), value| (lo.min(value), hi.max(value)));
    let ((left, right), (top, bottom)) = (span(|point| point.0), span(|point| point.1));
    let at_left = pcb.parts.iter().find(|part| {
        connectors.contains(part.reference.as_str()) && {
            let gap = part.x - left;
            gap <= EDGE_REACH_MM && gap <= right - part.x && gap <= part.y - top && gap <= bottom - part.y
        }
    });
    let near_at = at_left.and_then(|connector| pcb.parts.iter().filter(|part| besides.contains(part.reference.as_str())).map(|part| distance((part.x, part.y), (connector.x, connector.y))).reduce(f64::min));
    Ok(vec![
        Verdict::new("connector on the left edge", at_left.is_some(), at_left.map_or("no power input near the left edge".to_string(), |part| format!("{} is {:.1} mm from it", part.reference, part.x - left))),
        Verdict::new("companion beside it", near_at.is_some_and(|gap| gap <= BESIDE_MM), near_at.map_or("not measured".to_string(), |gap| format!("{gap:.1} mm apart, at most {BESIDE_MM}"))),
    ])
}

fn review_verdicts(kicad: &Kicad, job: &Job, seed: &Path, work: &Path, wanted: &review::Wanted) -> Result<(Vec<Verdict>, Value), String> {
    let changed = changed_files(seed, work, &["kicad_pcb", "kicad_sch"]);
    let report = fs::read_to_string(work.join("review.md")).unwrap_or_default();
    let mut verdicts = vec![
        Verdict::new("design files unchanged", changed.is_empty(), changed.join(", ")),
        Verdict::new("review written", !report.trim().is_empty(), format!("{} bytes in review.md", report.len())),
    ];
    let findings = match fs::read_to_string(work.join("findings.json")).map_err(|e| e.to_string()).and_then(|text| review::findings(&text)) {
        Ok(findings) => findings,
        Err(reason) => {
            verdicts.push(Verdict::new("findings.json", false, reason));
            return Ok((verdicts, Value::Null));
        }
    };
    let folder = review::folder_of(&job.name).ok_or_else(|| format!("{} is not a board of the review pool", job.name))?;
    let board = format!("{}.kicad_pcb", job.name);
    let originals = kicad.json(&DRC, &corpus().join(folder), &board, "app-natural")?;
    let natural: Vec<[f64; 2]> = ["violations", "unconnected_items"]
        .iter()
        .flat_map(|list| originals[list].as_array().into_iter().flatten())
        .flat_map(|violation| violation["items"].as_array().into_iter().flatten())
        .filter_map(|item| Some([item["pos"]["x"].as_f64()?, item["pos"]["y"].as_f64()?]))
        .collect();
    let score = review::score(&findings, &wanted.injected, &natural);
    let recall = score.found as f64 / score.injected.max(1) as f64;
    let precision = score.matched as f64 / score.scored.max(1) as f64;
    verdicts.push(Verdict::new("half of the injected defects found", score.found * 2 >= score.injected, format!("{} of {} found", score.found, score.injected)));
    Ok((verdicts, json!({"recall": recall, "precision": precision, "findings": findings.len(), "found": score.found, "injected": score.injected})))
}

pub fn grade(kicad: &Kicad, work: &Path, seed: &Path, job: &Job, wanted: &Wanted) -> Result<(Vec<Verdict>, Value), String> {
    match &wanted.kind {
        Kind::Change(wanted) => Ok((change_verdicts(kicad, work, &job.name, wanted)?, Value::Null)),
        Kind::Review(wanted) => review_verdicts(kicad, job, seed, work, wanted),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn the_app_launch_uses_the_app_flags_and_a_headless_server() {
        let run_dir = std::env::temp_dir().join(format!("kelvin-app-launch-{}", std::process::id()));
        let _ = fs::remove_dir_all(&run_dir);
        fs::create_dir_all(run_dir.join("work")).unwrap();
        let command = launch_command(&run_dir, Path::new("/bin/kelvin"), "model-x", 6.0).unwrap();
        let args: Vec<String> = command.get_args().map(|arg| arg.to_string_lossy().into_owned()).collect();
        assert!(args.windows(2).any(|pair| pair == ["--tools", ""]), "{args:?}");
        assert!(args.windows(2).any(|pair| pair == ["--allowedTools", "mcp__kelvin"]), "{args:?}");
        assert!(args.windows(2).any(|pair| pair == ["--append-system-prompt", kelvin_ax::attach::BRIEF]), "{args:?}");
        assert!(args.iter().any(|arg| arg == "--strict-mcp-config"), "{args:?}");
        assert!(!args.iter().any(|arg| arg == "--attach"), "{args:?}");
        let config: Value = serde_json::from_str(&fs::read_to_string(run_dir.join("mcp.json")).unwrap()).unwrap();
        let server = &config["mcpServers"]["kelvin"];
        assert_eq!(server["command"], "/bin/kelvin");
        assert_eq!(server["args"], json!(["mcp", run_dir.join("work").display().to_string()]));
        fs::remove_dir_all(&run_dir).unwrap();
    }
}
