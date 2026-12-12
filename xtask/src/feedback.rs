use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::{Command, ExitCode};

const NEEDLES: [&str; 3] = [".toast(", ".toast_with_action(", "push_toast("];
const ALLOW: &str = "docs/feedback-allow.txt";
const HOME: &str = "crates/app/src/shell/feedback.rs";

pub fn run(args: &[&str]) -> ExitCode {
    let record = match args {
        [] => false,
        ["--record"] => true,
        _ => {
            eprintln!("usage: cargo xtask feedback [--record]");
            return ExitCode::FAILURE;
        }
    };
    let top = Command::new("git").args(["rev-parse", "--show-toplevel"]).output().expect("git names the worktree of the current directory");
    let root = PathBuf::from(String::from_utf8(top.stdout).expect("git prints a UTF-8 path").trim_end());
    let listed = Command::new("git")
        .current_dir(&root)
        .args(["ls-files", "--cached", "--others", "--exclude-standard", "--", "crates/app/src/*.rs"])
        .output()
        .expect("git lists the Rust files");
    let listing = String::from_utf8(listed.stdout).expect("git prints UTF-8 paths");
    let mut actual: BTreeMap<String, usize> = BTreeMap::new();
    for name in listing.lines() {
        if name == HOME || name.ends_with("_tests.rs") {
            continue;
        }
        let path = root.join(name);
        if !path.exists() {
            continue;
        }
        let source = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{name}: {error}"));
        let count = counted(&source);
        if count > 0 {
            actual.insert(name.to_owned(), count);
        }
    }
    if record {
        let mut text = String::new();
        for (name, count) in &actual {
            text.push_str(&format!("{count} {name}\n"));
        }
        std::fs::write(root.join(ALLOW), text).unwrap_or_else(|error| panic!("{ALLOW}: {error}"));
        let total: usize = actual.values().sum();
        println!("feedback: recorded {total} direct toast calls in {} files", actual.len());
        return ExitCode::SUCCESS;
    }
    let allowed = read_allow(&root);
    let mut failed = 0;
    let mut names: Vec<&String> = actual.keys().chain(allowed.keys()).collect();
    names.sort();
    names.dedup();
    for name in names {
        let now = actual.get(name).copied().unwrap_or(0);
        let max = allowed.get(name).copied().unwrap_or(0);
        if now > max {
            println!("{name}: {now} direct toast calls, allowed {max}: route them through shell/feedback.rs say()");
            failed += 1;
        } else if now < max {
            println!("{name}: {now} direct toast calls, allowed {max}: lower docs/feedback-allow.txt (cargo xtask feedback --record)");
            failed += 1;
        }
    }
    let total: usize = actual.values().sum();
    println!("feedback: {total} direct toast calls in {} files, {} out of line", actual.len(), failed);
    if failed == 0 { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

fn read_allow(root: &PathBuf) -> BTreeMap<String, usize> {
    let text = std::fs::read_to_string(root.join(ALLOW)).unwrap_or_else(|error| panic!("{ALLOW}: {error}"));
    let mut allowed = BTreeMap::new();
    for line in text.lines() {
        let Some((count, name)) = line.split_once(' ') else { continue };
        if let Ok(count) = count.parse() {
            allowed.insert(name.trim().to_owned(), count);
        }
    }
    allowed
}

fn counted(source: &str) -> usize {
    let mut total = 0;
    let mut lines = source.lines().peekable();
    while let Some(line) = lines.next() {
        if line.trim() == "#[cfg(test)]" {
            let mut ahead = lines.clone();
            let mut is_test_mod = false;
            for _ in 0..3 {
                let Some(next) = ahead.next() else { break };
                let name = next.trim();
                if name.starts_with("mod ") && (name.contains("tests") || name.contains("test")) {
                    is_test_mod = true;
                    break;
                }
                if !name.is_empty() && !name.starts_with("#[") {
                    break;
                }
            }
            if is_test_mod {
                break;
            }
        }
        if line.trim_start().starts_with("//") {
            continue;
        }
        for needle in NEEDLES {
            total += line.matches(needle).count();
        }
    }
    total
}
