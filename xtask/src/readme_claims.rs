use std::process::ExitCode;

use regex::Regex;
use serde_json::Value;

use crate::bench_agent::stats::median;

fn compare(text: &str, pattern: &str, values: &[f64], errors: &mut Vec<String>) {
    let re = Regex::new(pattern).expect("claim pattern");
    for found in re.captures_iter(text) {
        for (value, claim) in values.iter().zip(found.iter().skip(1).flatten()) {
            let stated = claim.as_str();
            let precision = stated.split_once('.').map_or(0, |(_, digits)| digits.len());
            if format!("{value:.precision$}") != stated {
                errors.push(format!("{:?} states {stated}, data gives {value}", &found[0]));
            }
        }
    }
}

fn speed(text: &str, rows: &[Value], errors: &mut Vec<String>) -> Result<(), String> {
    let measured: Vec<_> = rows.iter().filter_map(|row| row["ratio"].as_f64()).collect();
    let whole = |key: &str| rows.iter().filter(|row| row["kind"] == "process").filter_map(|row| row[key].as_f64()).collect::<Vec<_>>();
    let times = whole("ratio");
    let memory = whole("memory_ratio");
    if times.is_empty() || memory.is_empty() {
        return Err("scoreboard has no whole-process measurements".into());
    }
    let count = measured.len() as f64;
    let wins = measured.iter().filter(|v| **v < 1.0).count() as f64;
    let time = median(&times);
    compare(text, r"(\d+) of (\d+) measured jobs won", &[wins, count], errors);
    compare(text, r"each of (\d+) measured jobs faster", &[wins], errors);
    compare(text, r"all (\d+) rows", &[count], errors);
    compare(text, r"(\d+(?:\.\d+)?)(?:x[ _]faster| times faster than KiCad's time| times faster\.)", &[time.recip()], errors);
    compare(text, r"median of ([\d.]+) of KiCad's time", &[time], errors);
    compare(text, r"([\d.]+) of its peak memory", &[median(&memory)], errors);
    compare(text, r"slowest job still took ([\d.]+)", &[measured.iter().copied().fold(0.0, f64::max)], errors);
    for (label, job) in [
        ("Design rule check", "pcb drc"), ("Load the board", "phase board-load"),
        ("Gerber export", "pcb export gerbers"), ("Design rule check with zone refill", "pcb drc --refill-zones"),
        ("Electrical rule check", "sch erc"), ("Zone fill", "phase zone-fill"),
    ] {
        let row = rows.iter().find(|row| row["job"] == job && row["board"].as_str().is_some_and(|b| b.to_lowercase().contains("jetson")))
            .ok_or_else(|| format!("no Jetson measurement for {job}"))?;
        let seconds = |side: &str| row[side]["median_s"].as_f64().ok_or_else(|| format!("missing {side} time for {job}"));
        let (kicad, kelvin) = (seconds("kicad")?, seconds("kelvin")?);
        let pattern = format!(r"{label}: (\d+) times(?: faster than KiCad)?, ([\d.]+) s to ([\d.]+) s");
        compare(text, &pattern, &[kicad / kelvin, kicad, kelvin], errors);
        if job == "pcb drc" {
            compare(text, r"Jetson AGX Thor baseboard takes ([\d.]+) s; KiCad takes ([\d.]+) s", &[kelvin, kicad], errors);
        }
    }
    Ok(())
}

fn check() -> Result<(), String> {
    let root = crate::bench_agent::repo_top()?;
    let read = |path: &str| std::fs::read_to_string(root.join(path)).map_err(|e| format!("{path}: {e}"));
    let readme = read("README.md")?;
    let notes = read("docs/release/0.2.0-notes.md")?;
    let sizes = read("docs/release/0.2.0.md")?;
    let board: Value = serde_json::from_str(&read("docs/speed/scoreboard.json")?).map_err(|e| e.to_string())?;
    let limits = notes.split_once("## Known limits\n").map_or("", |(_, tail)| tail.split("\n## ").next().unwrap_or_default());
    let mut errors = Vec::new();
    let mut measured = String::new();
    for line in readme.lines() {
        if line.contains("<!-- claim: unmeasured -->") {
            if !limits.contains(line.replace("<!-- claim: unmeasured -->", "").trim()) {
                errors.push(format!("unmeasured claim absent from Known limits: {line}"));
            }
        } else {
            measured.push_str(line);
            measured.push('\n');
        }
    }
    println!("readme-claims: scoreboard {} at {}, no benchmark rerun", board["date"], board["head"]);
    speed(&measured, board["rows"].as_array().ok_or("missing scoreboard rows")?, &mut errors)?;
    let (default, full) = crate::agent_text::tool_counts(&root)?;
    println!("readme-claims: {default} default tools, {full} with --full-tools");
    for line in measured.lines().chain(notes.lines()) {
        for (at, _) in line.match_indices(" tools") {
            let before = &line[..at];
            let Some(number) = before.split_whitespace().next_back().and_then(|s| s.parse::<usize>().ok()) else { continue };
            let expected = if before.contains("--full-tools") { full } else { default };
            if number != expected {
                errors.push(format!("{number} tools in {line:?}, server lists {expected}"));
            }
        }
    }
    let package = Regex::new(r"(?m)^\| `(Kelvin-[^`]+)` \| ([\d,]+) \| ([^|]+)").unwrap();
    for row in package.captures_iter(&sizes) {
        let name = &row[1];
        let bytes = row[2].replace(',', "").parse::<f64>().map_err(|e| e.to_string())?;
        let windows = name.ends_with(".exe");
        let size = bytes / if windows { 1048576.0 } else { 1000000.0 };
        let pattern = format!(r"{}\x60 \| (\d+) MB", regex::escape(name));
        compare(&notes, &pattern, &[size], &mut errors);
        compare(&measured, &pattern, &[size], &mut errors);
        if windows {
            let re = Regex::new(r"(\d+) MiB").unwrap();
            let unpacked = re.captures(&row[3]).ok_or("missing Windows unpacked size")?[1].parse::<f64>().map_err(|e| e.to_string())?;
            compare(&measured, r"folder of (\d+) MB", &[unpacked], &mut errors);
            compare(&notes, r"folder there \((\d+) MB\)", &[unpacked], &mut errors);
        }
    }
    if errors.is_empty() { Ok(()) } else { Err(errors.join("\n")) }
}

pub fn run() -> ExitCode {
    match check() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("readme-claims: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
#[test]
fn a_figure_the_scoreboard_does_not_hold_fails() {
    let board: Value = serde_json::from_str(include_str!("../../docs/speed/scoreboard.json")).unwrap();
    let mut errors = Vec::new();
    speed("99999 of 99999 measured jobs won", board["rows"].as_array().unwrap(), &mut errors).unwrap();
    assert_eq!(errors.len(), 2);
    assert!(errors.iter().all(|e| e.starts_with("\"99999 of 99999 measured jobs won\" states 99999, data gives ")));
}
