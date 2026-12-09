use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use serde_json::{Value, json};

use super::grade::grade;
use super::spec::{Family, Job, Request, Seeding, Variant, fill, full_prompt, generate};
use crate::bench_ax::{Arm, agent_command, agent_run, write_json};

pub struct Order<'a> {
    pub family: Family,
    pub variant: Variant,
    pub seed: u64,
    pub source: Option<&'a Path>,
    pub arm: Arm,
}

pub fn make(order: &Order, folder: &Path) -> Result<Job, String> {
    let made = generate(&Request { family: order.family, variant: order.variant, seed: order.seed, source: order.source })?;
    for name in ["seed", "work"] {
        let old = folder.join(name);
        if old.exists() {
            fs::remove_dir_all(&old).map_err(|e| format!("clear {}: {e}", old.display()))?;
        }
    }
    fill(&made.seeding, &folder.join("seed"))?;
    fill(&Seeding { copy: Some(folder.join("seed")), write: Vec::new() }, &folder.join("work"))?;
    fs::write(folder.join("prompt.txt"), full_prompt(&made.job, order.arm)).map_err(|e| e.to_string())?;
    Ok(made.job)
}

pub fn save_job(job: &Job, folder: &Path) -> Result<(), String> {
    write_json(&folder.join("job.json"), &serde_json::to_value(job).map_err(|e| e.to_string())?)
}

fn printed(command: &Command, folder: &Path) -> String {
    let words: Vec<String> = std::iter::once(command.get_program()).chain(command.get_args()).map(|word| format!("{:?}", word.to_string_lossy())).collect();
    let environment: Vec<String> = command.get_envs().filter(|(name, _)| *name != "PATH").map(|(name, value)| format!("{}={}", name.to_string_lossy(), value.unwrap_or_default().to_string_lossy())).collect();
    format!(
        "would run, in {}:\n  {}\n  environment: {}\n  PATH starts with {}\n  prompt on stdin: {}",
        command.get_current_dir().unwrap_or(folder).display(),
        words.join(" "),
        environment.join(" "),
        folder.join("bin").display(),
        folder.join("prompt.txt").display()
    )
}

fn commit() -> String {
    Command::new("git").args(["log", "-1", "--format=%h"]).output().map(|out| String::from_utf8_lossy(&out.stdout).trim().to_string()).unwrap_or_default()
}

pub fn run(order: &Order, root: &Path, kelvin: Option<&Path>, limit: Duration, dry: bool) -> Result<(), String> {
    if order.arm == Arm::Kelvin && kelvin.is_none() {
        return Err("the kelvin arm needs --kelvin BIN".into());
    }
    let folder: PathBuf = root.join(order.arm.name()).join(format!("{}-{}-{}", order.family.name(), order.variant.name(), order.seed));
    fs::create_dir_all(&folder).map_err(|e| format!("create {}: {e}", folder.display()))?;
    let job = make(order, &folder)?;
    if dry {
        let command = agent_command(order.arm, &folder, kelvin)?;
        println!("{}", printed(&command, &folder));
        save_job(&job, &folder)?;
        return Ok(());
    }
    let mut record = agent_run(order.arm, &folder, kelvin, limit)?;
    save_job(&job, &folder)?;
    let stop = record["stop"].as_str().unwrap_or("").to_string();
    record["family"] = json!(job.family.name());
    record["variant"] = json!(job.variant.name());
    record["seed"] = json!(job.seed);
    record["kelvin_commit"] = json!(commit());
    record["grade"] = grade(&folder, &job, &stop)?;
    write_json(&folder.join("run.json"), &record)?;
    println!("{} {} {}: pass {}, {} tool calls, {:.2} USD", job.family.name(), job.seed, order.arm.name(), record["grade"]["pass"], record["tool_calls"]["total"], record["cost_usd"].as_f64().unwrap_or(0.0));
    Ok(())
}

pub fn regrade(folder: &Path) -> Result<Value, String> {
    let text = fs::read_to_string(folder.join("job.json")).map_err(|e| format!("read {}: {e}", folder.join("job.json").display()))?;
    let job: Job = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let kept = fs::read_to_string(folder.join("run.json")).ok().and_then(|text| serde_json::from_str::<Value>(&text).ok());
    let stop = kept.as_ref().and_then(|record| record["stop"].as_str()).unwrap_or("success").to_string();
    let graded = grade(folder, &job, &stop)?;
    if let Some(mut record) = kept {
        record["grade"] = graded.clone();
        write_json(&folder.join("run.json"), &record)?;
    }
    Ok(graded)
}
