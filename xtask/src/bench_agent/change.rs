use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::design::PartRule;
use super::spec::{Draft, Expect, Job, Seeding};

#[derive(Serialize, Deserialize)]
pub struct Wanted {
    pub connector: PartRule,
    pub beside: PartRule,
}

pub fn generate(source: &Path) -> Result<Draft, String> {
    let record = source.join("job.json");
    let text = fs::read_to_string(&record).map_err(|e| format!("read {}: {e}", record.display()))?;
    let job: Job = serde_json::from_str(&text).map_err(|e| format!("{}: {e}", record.display()))?;
    let Expect::Design(wanted) = job.expect else { return Err(format!("{} is not the run folder of a design job", source.display())) };
    let connector = wanted.rule("input").ok_or("the design job has no power input")?.clone();
    let beside = wanted.rule("led").or_else(|| wanted.rule("header")).ok_or("the design job has no LED and no header")?.clone();
    let what = match connector.any_of.first().map(String::as_str) {
        Some(pattern) if pattern.contains("USB") => "USB-C connector",
        Some(pattern) if pattern.contains("Barrel") => "barrel jack",
        _ => "power input header",
    };
    let companion = if beside.class == "led" { "status LED" } else { "pin header" };
    let prompt = format!(
        "In this project, {}, the {what} must be on the left edge of the board, with the {companion} right beside it. Move whatever you need to, keep the design clean (DRC with no errors and no unconnected items, schematic and board in agreement), and save.",
        job.name
    );
    let seeding = Seeding { copy: Some(source.join("work")), write: Vec::new() };
    Ok(Draft { name: job.name, prompt, expect: Expect::Change(Wanted { connector, beside }), seeding })
}
