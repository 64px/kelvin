use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::{Command, ExitCode};

const ROOTS: [&str; 3] = ["crates/plugins/src/", "crates/ax/src/", "crates/cli/src/"];

pub fn run(args: &[&str]) -> ExitCode {
    if !args.is_empty() {
        eprintln!("usage: cargo xtask empty-hint");
        return ExitCode::FAILURE;
    }
    let root = top_level();
    let (allowed, broken) = listed_allowances(&root);
    let found = empty_sites(&root);
    let mut problems = broken;
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for (file, line) in &found {
        *counts.entry(file.as_str()).or_default() += 1;
        let kept = allowed.get(file.as_str()).copied().unwrap_or(0);
        if counts[file.as_str()] > kept {
            problems.push(format!("{file}:{line}: a Failure::new with an empty hint is not in xtask/checks/empty-hint.txt"));
        }
    }
    for (file, kept) in &allowed {
        let actual = counts.get(file.as_str()).copied().unwrap_or(0);
        if actual < *kept {
            problems.push(format!("{file}: the empty-hint allow list keeps {kept} but only {actual} empty hint(s) remain"));
        }
    }
    for problem in &problems {
        println!("{problem}");
    }
    println!("empty-hint: {} problems", problems.len());
    if problems.is_empty() { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

fn top_level() -> PathBuf {
    let shown = Command::new("git").args(["rev-parse", "--show-toplevel"]).output().expect("git names the worktree of the current directory");
    PathBuf::from(String::from_utf8(shown.stdout).expect("git prints a UTF-8 path").trim_end())
}

fn listed_allowances(root: &PathBuf) -> (BTreeMap<String, usize>, Vec<String>) {
    let path = root.join("xtask/checks/empty-hint.txt");
    let Ok(text) = std::fs::read_to_string(&path) else { return (BTreeMap::new(), Vec::new()) };
    let mut entries = BTreeMap::new();
    let mut problems = Vec::new();
    for line in text.lines().filter(|line| !line.is_empty()) {
        let mut fields = line.split('\t');
        let key = fields.next().unwrap_or_default().to_string();
        match fields.next().and_then(|field| field.parse::<usize>().ok()) {
            Some(count) => {
                entries.insert(key, count);
            }
            None => problems.push(format!("{key}: the entry holds no count")),
        }
    }
    (entries, problems)
}

fn is_test_file(name: &str) -> bool {
    let stem = name.rsplit('/').next().unwrap_or(name);
    name.contains("/tests/") || stem == "tests.rs" || stem.ends_with("_tests.rs")
}

fn empty_sites(root: &PathBuf) -> Vec<(String, usize)> {
    let shown = Command::new("git").current_dir(root).args(["ls-files", "--cached", "--others", "--exclude-standard", "--", "*.rs"]).output().expect("git lists the Rust files");
    let names = String::from_utf8(shown.stdout).expect("git prints UTF-8 paths");
    let mut found = Vec::new();
    for name in names.lines().filter(|name| ROOTS.iter().any(|root| name.starts_with(root)) && !is_test_file(name)) {
        if let Ok(text) = std::fs::read_to_string(root.join(name)) {
            for line in lines_of(&text) {
                found.push((name.to_string(), line));
            }
        }
    }
    found.sort();
    found
}

fn lines_of(text: &str) -> Vec<usize> {
    let bytes = text.as_bytes();
    let skipped = test_spans(text);
    let mut lines = Vec::new();
    let mut at = 0;
    while let Some(found) = text[at..].find("Failure::new(") {
        let start = at + found;
        at = start + "Failure::new(".len();
        if skipped.iter().any(|(from, to)| start >= *from && start < *to) {
            continue;
        }
        if fourth_is_empty(bytes, start + "Failure::new".len()) {
            lines.push(1 + text[..start].bytes().filter(|byte| *byte == b'\n').count());
        }
    }
    lines
}

fn test_spans(text: &str) -> Vec<(usize, usize)> {
    let mut spans = Vec::new();
    let mut at = 0;
    while let Some(found) = text[at..].find("#[cfg(test)]") {
        let mark = at + found;
        at = mark + "#[cfg(test)]".len();
        let Some(open) = text[mark..].find('{') else { continue };
        let from = mark + open;
        let mut depth = 0i32;
        let mut in_string = false;
        let mut escaped = false;
        for (index, ch) in text[from..].char_indices() {
            if in_string {
                if escaped {
                    escaped = false;
                } else if ch == '\\' {
                    escaped = true;
                } else if ch == '"' {
                    in_string = false;
                }
                continue;
            }
            match ch {
                '"' => in_string = true,
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        spans.push((mark, from + index + ch.len_utf8()));
                        break;
                    }
                }
                _ => {}
            }
        }
    }
    spans
}

fn fourth_is_empty(bytes: &[u8], open: usize) -> bool {
    let mut parens = 0i32;
    let mut brackets = 0i32;
    let mut in_string = false;
    let mut escaped = false;
    let mut commas = 0;
    let mut arg_from = open + 1;
    let mut index = open;
    while index < bytes.len() {
        let ch = bytes[index] as char;
        if in_string {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
            }
            index += 1;
            continue;
        }
        match ch {
            '"' => in_string = true,
            '(' => parens += 1,
            ')' => {
                parens -= 1;
                if parens == 0 {
                    break;
                }
            }
            '{' | '[' => brackets += 1,
            '}' | ']' => brackets -= 1,
            ',' if parens == 1 && brackets == 0 => {
                commas += 1;
                arg_from = index + 1;
            }
            _ => {}
        }
        index += 1;
    }
    parens == 0 && commas >= 3 && std::str::from_utf8(&bytes[arg_from..index]).unwrap_or_default().trim() == "\"\""
}
