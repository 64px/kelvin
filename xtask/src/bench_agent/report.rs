use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::stats::{USD_PER_INPUT_TOKEN, median};

struct Row {
    label: String,
    family: String,
    seed: u64,
    record: Value,
}

impl Row {
    fn headline(&self) -> bool {
        matches!(self.record["variant"].as_str(), Some("generated" | "sealed"))
    }
}

fn records(root: &Path, label: &str, rows: &mut Vec<Row>) -> Result<(), String> {
    for arm in fs::read_dir(root).map_err(|e| format!("read {}: {e}", root.display()))?.flatten() {
        for run in fs::read_dir(arm.path()).into_iter().flatten().flatten() {
            let Ok(text) = fs::read_to_string(run.path().join("run.json")) else { continue };
            let mut record: Value = serde_json::from_str(&text).map_err(|e| format!("{}: {e}", run.path().display()))?;
            if record["family"].is_null() {
                record["family"] = json!("bench-ax");
                record["variant"] = json!("tuning");
                let checked = fs::read_to_string(run.path().join("check.json")).ok().and_then(|text| serde_json::from_str::<Value>(&text).ok());
                record["grade"] = json!({"pass": checked.map(|check| check["pass"].clone())});
            }
            let family = record["family"].as_str().unwrap_or("?").to_string();
            let seed = record["seed"].as_u64().or_else(|| record["task"].as_u64()).unwrap_or(0);
            rows.push(Row { label: label.to_string(), family, seed, record });
        }
    }
    Ok(())
}

fn median_and_worst(mut values: Vec<f64>) -> (f64, f64) {
    let middle = median(&values);
    values.sort_by(f64::total_cmp);
    (middle, values.last().copied().unwrap_or(0.0))
}

fn number(record: &Value, path: &str) -> f64 {
    record.pointer(path).and_then(Value::as_f64).unwrap_or(0.0)
}

fn cold(record: &Value) -> f64 {
    let first = &record["turns_usage"][0];
    ["input", "cache_write", "cache_read", "output"].iter().map(|key| number(first, &format!("/{key}"))).sum()
}

type Column = (&'static str, fn(&Value) -> f64);

const COLUMNS: [Column; 14] = [
    ("calls", |r| number(r, "/tool_calls/total")),
    ("responses with usage", |r| r["turns_usage"].as_array().map_or(0, Vec::len) as f64),
    ("all tokens", |r| number(r, "/tokens/total")),
    ("excluding cache reads", |r| number(r, "/tokens/total") - number(r, "/tokens/cache_read")),
    ("shell", |r| number(r, "/shell_calls")),
    ("shell into install", |r| number(r, "/shell_into_install")),
    ("tool errors", |r| number(r, "/errors")),
    ("fresh input", |r| number(r, "/tokens/input")),
    ("cache write", |r| number(r, "/tokens/cache_write")),
    ("cache read", |r| number(r, "/tokens/cache_read")),
    ("output", |r| number(r, "/tokens/output")),
    ("weighted tokens", |r| number(r, "/cost_usd") / USD_PER_INPUT_TOKEN),
    ("USD", |r| number(r, "/cost_usd")),
    ("wall s", |r| number(r, "/wall_s")),
];

fn all_three(rows: &[&Row]) -> String {
    let mut by_seed: BTreeMap<u64, Vec<bool>> = BTreeMap::new();
    for row in rows {
        by_seed.entry(row.seed).or_default().push(row.record["grade"]["pass"] == true);
    }
    let repeated: Vec<&Vec<bool>> = by_seed.values().filter(|passes| passes.len() >= 3).collect();
    if repeated.is_empty() {
        return "-".to_string();
    }
    format!("{} of {}", repeated.iter().filter(|passes| passes.iter().all(|pass| *pass)).count(), repeated.len())
}

fn middle(rows: &[&Row], read: impl Fn(&Value) -> Option<f64>) -> Option<f64> {
    let values: Vec<f64> = rows.iter().filter_map(|row| read(&row.record["grade"]["measures"])).collect();
    (!values.is_empty()).then(|| median_and_worst(values).0)
}

fn measures(family: &str, label: &str, rows: &[&Row]) -> Option<String> {
    let share = |measured: &str, original: &str| middle(rows, |m| Some(m[measured].as_f64()? / m[original].as_f64().filter(|v| *v > 0.0)?));
    match family {
        "review" => Some(format!("- review, {label}: median recall {:.2}, median precision {:.2}", middle(rows, |m| m["recall"].as_f64())?, middle(rows, |m| m["precision"].as_f64())?)),
        "route" => Some(format!("- route, {label}: median track length {:.2} times the original, median vias {}", share("track_mm", "original_track_mm")?, share("vias", "original_vias").map_or("-".to_string(), |v| format!("{v:.2} times the original")))),
        _ => None,
    }
}

fn table(rows: &[Row], wanted: impl Fn(&Row) -> bool) -> String {
    let mut groups: BTreeMap<(&str, &str), Vec<&Row>> = BTreeMap::new();
    for row in rows.iter().filter(|row| wanted(row) && !(row.family == "sim" && row.record["grade_error"].is_string())) {
        groups.entry((&row.family, &row.label)).or_default().push(row);
    }
    if groups.is_empty() {
        return "no runs\n".to_string();
    }
    let mut out = format!("| family | arm | n | pass | clean strict | pass^3 | {} | cold turn |\n| --- | --- | --- | --- | --- | --- | {} | --- |\n", COLUMNS.map(|c| c.0).join(" | "), COLUMNS.map(|_| "---").join(" | "));
    let mut notes = Vec::new();
    for ((family, label), rows) in groups {
        notes.extend(measures(family, label, &rows));
        let count = |key: &str| rows.iter().filter(|row| row.record["grade"][key] == true).count();
        let numbers: Vec<String> = COLUMNS
            .iter()
            .map(|(_, read)| {
                let (median, worst) = median_and_worst(rows.iter().map(|row| read(&row.record)).collect());
                format!("{median:.1} / {worst:.1}")
            })
            .collect();
        let cold = median_and_worst(rows.iter().map(|row| cold(&row.record)).collect()).0;
        out.push_str(&format!("| {family} | {label} | {} | {} | {} | {} | {} | {cold:.0} |\n", rows.len(), count("pass"), count("clean_strict"), all_three(&rows), numbers.join(" | ")));
    }
    if !notes.is_empty() {
        out.push_str(&format!("\n{}\n", notes.join("\n")));
    }
    out
}

pub fn write(args: &[&str]) -> Result<(), String> {
    let mut out: Option<PathBuf> = None;
    let mut rows = Vec::new();
    let mut words = args.iter();
    while let Some(word) = words.next() {
        if *word == "--out" {
            out = Some(PathBuf::from(words.next().ok_or("--out needs a file")?));
            continue;
        }
        let (label, root) = word.split_once('=').ok_or_else(|| format!("expected <label>=<root>, got {word:?}"))?;
        records(Path::new(root), label, &mut rows)?;
    }
    let out = out.ok_or("--out is required")?;
    let sealed = rows.iter().any(|row| row.record["variant"] == "sealed");
    let mut text = String::from("# Agent benchmark\n\nEach cell of the columns from calls to wall s is median / worst.\n\n## Unseen jobs\n\n");
    text.push_str(&table(&rows, Row::headline));
    for row in rows.iter().filter(|row| row.family == "sim") {
        if let Some(reason) = row.record["grade_error"].as_str() {
            text.push_str(&format!("\nUnverified sim run for {}, seed {}. {reason}\n", row.label, row.seed));
        }
    }
    text.push_str("\n## Tuning numbers\n\nFrozen jobs and the bench-ax tasks. Their text has been in the repository, so they rank nothing.\n\n");
    text.push_str(&table(&rows, |row| !row.headline()));
    if !sealed {
        text.push_str("\nNo sealed pool: every number above is a tuning number.\n");
    }
    fs::write(&out, text).map_err(|e| format!("write {}: {e}", out.display()))
}
