use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::grade::Kicad;
use super::prng::Rng;
use super::spec::{Draft, Expect, Job};
use super::{change, review};
use crate::bench_ax::Verdict;

#[derive(Serialize, Deserialize)]
pub enum Kind {
    Change(change::Wanted),
    Review(review::Wanted),
}

#[derive(Serialize, Deserialize)]
pub struct Wanted {
    pub kind: Kind,
}

pub fn is_review(rng: &mut Rng) -> bool {
    rng.flip()
}

pub fn generate(rng: &mut Rng, source: Option<&Path>) -> Result<Draft, String> {
    if is_review(rng) {
        let draft = review::generate(rng, true)?;
        let Expect::Review(wanted) = draft.expect else { return Err("the review job gave no review expectation".to_string()) };
        Ok(Draft { name: draft.name, prompt: draft.prompt, expect: Expect::App(Wanted { kind: Kind::Review(wanted) }), seeding: draft.seeding })
    } else {
        let from = source.ok_or("an app change job needs --from <the run folder of a finished design job>")?;
        let draft = change::generate(from)?;
        let Expect::Change(wanted) = draft.expect else { return Err("the change job gave no change expectation".to_string()) };
        Ok(Draft { name: draft.name, prompt: draft.prompt, expect: Expect::App(Wanted { kind: Kind::Change(wanted) }), seeding: draft.seeding })
    }
}

pub fn save_review(work: &Path, answer: &Value) -> Result<(), String> {
    let Ok(reply) = serde_json::from_str::<Value>(answer.as_str().unwrap_or_default()) else { return Ok(()) };
    let (Some(report), Some(findings)) = (reply["review"].as_str(), reply["findings"].as_array()) else { return Ok(()) };
    fs::write(work.join("review.md"), report).map_err(|e| format!("save app review: {e}"))?;
    crate::bench_ax::write_json(&work.join("findings.json"), &json!(findings))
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

pub fn grade(kicad: &Kicad, work: &Path, seed: &Path, job: &Job, wanted: &Wanted) -> Result<(Vec<Verdict>, Value), String> {
    match &wanted.kind {
        Kind::Change(wanted) => Ok((super::grade::change_checks(kicad, work, &job.name, wanted)?, Value::Null)),
        Kind::Review(wanted) => super::grade::review_checks(kicad, job, seed, work, wanted),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
