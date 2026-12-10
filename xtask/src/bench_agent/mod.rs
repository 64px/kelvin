mod change;
mod design;
mod grade;
mod prng;
mod report;
mod review;
mod route;
mod run;
mod spec;

use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

use crate::bench_ax::Arm;
use spec::{Family, Variant};

const USAGE: &str = "usage: cargo xtask bench-agent list
       cargo xtask bench-agent make <family> [--seed N] [--variant generated|frozen|sealed] [--arm ARM] [--from RUN] [--sealed DIR] <dir>
       cargo xtask bench-agent run <family> --arm ARM --root DIR [--seed N] [--variant ...] [--from RUN] [--sealed DIR] [--kelvin BIN] [--timeout SECONDS] [--dry]
       cargo xtask bench-agent grade <run dir>
       cargo xtask bench-agent report --out FILE <label>=<root>...
  <family> is design, route, review or change; ARM is kelvin or kicad.";

struct Flags<'a> {
    seed: Option<u64>,
    variant: Variant,
    arm: Arm,
    source: Option<PathBuf>,
    root: Option<PathBuf>,
    kelvin: Option<PathBuf>,
    timeout: u64,
    dry: bool,
    rest: Vec<&'a str>,
}

fn absolute(path: &str) -> Result<PathBuf, String> {
    std::path::absolute(path).map_err(|e| format!("{path}: {e}"))
}

fn flags<'a>(args: &[&'a str]) -> Result<Flags<'a>, String> {
    let mut flags = Flags { seed: None, variant: Variant::Generated, arm: Arm::Kelvin, source: None, root: None, kelvin: None, timeout: 1800, dry: false, rest: Vec::new() };
    let mut words = args.iter();
    while let Some(word) = words.next() {
        let mut value = || words.next().copied().ok_or_else(|| format!("{word} needs a value"));
        match *word {
            "--seed" => flags.seed = Some(value()?.parse().map_err(|_| "--seed takes a number".to_string())?),
            "--variant" => {
                flags.variant = match value()? {
                    "generated" => Variant::Generated,
                    "frozen" => Variant::Frozen,
                    "sealed" => Variant::Sealed,
                    other => return Err(format!("variant {other:?} is not generated, frozen or sealed")),
                }
            }
            "--arm" => flags.arm = Arm::parse(value()?)?,
            "--from" => flags.source = Some(absolute(value()?)?),
            "--sealed" => {
                flags.source = Some(absolute(value()?)?);
                flags.variant = Variant::Sealed;
            }
            "--root" => flags.root = Some(absolute(value()?)?),
            "--kelvin" => flags.kelvin = Some(absolute(value()?)?),
            "--timeout" => flags.timeout = value()?.parse().map_err(|_| "--timeout takes seconds".to_string())?,
            "--dry" => flags.dry = true,
            other if other.starts_with("--") => return Err(format!("unknown flag {other}\n{USAGE}")),
            other => flags.rest.push(other),
        }
    }
    Ok(flags)
}

fn order<'a>(family: &str, flags: &'a Flags) -> Result<run::Order<'a>, String> {
    let seed = flags.seed.unwrap_or_else(prng::os_seed);
    Ok(run::Order { family: Family::parse(family)?, variant: flags.variant, seed, source: flags.source.as_deref(), arm: flags.arm })
}

fn list() {
    for family in Family::ALL {
        let variants = if family == Family::Change { "generated, from a finished design run" } else { "generated, frozen" };
        println!("{:<8} {variants}", family.name());
    }
}

fn execute(args: &[&str]) -> Result<(), String> {
    match args {
        ["list"] => {
            list();
            Ok(())
        }
        ["make", family, rest @ ..] => {
            let flags = flags(rest)?;
            let [dir] = flags.rest[..] else { return Err(USAGE.to_string()) };
            let folder = absolute(dir)?;
            std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
            let order = order(family, &flags)?;
            let job = run::make(&order, &folder)?;
            run::save_job(&job, &folder)?;
            println!("{} job {} in {}", job.family.name(), job.seed, folder.display());
            Ok(())
        }
        ["run", family, rest @ ..] => {
            let flags = flags(rest)?;
            let root = flags.root.clone().ok_or("--root is required")?;
            run::run(&order(family, &flags)?, &root, flags.kelvin.as_deref(), Duration::from_secs(flags.timeout), flags.dry)
        }
        ["grade", dir] => {
            let graded = run::regrade(&absolute(dir)?)?;
            println!("{}", serde_json::to_string_pretty(&graded).map_err(|e| e.to_string())?);
            Ok(())
        }
        ["report", rest @ ..] => report::write(rest),
        _ => Err(USAGE.to_string()),
    }
}

pub fn run(args: &[&str]) -> ExitCode {
    match execute(args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("bench-agent: {message}");
            ExitCode::FAILURE
        }
    }
}
