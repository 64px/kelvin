use super::{corpus, identity, parse, rows, sample_load, strip};
use kelvin_engine::core::Engine;
use serde_json::Value;
use std::{env, fs, process::Command};

pub(super) fn run() -> Result<bool, String> {
    let root = env::temp_dir().join(format!("router-contract-{}", std::process::id()));
    let demos = corpus()?;
    let base = identity(&parse(&["--no-kicad-drc"])?)?;
    for slug in ["pic", "vme.byte0", "onair"] {
        let row = rows::named(slug).ok_or_else(|| format!("missing {slug}"))?;
        let file = strip::snapshot(&demos.join(row.board), &root.join(slug));
        let mut engine = Engine::open(&file).map_err(|e| e.to_string())?;
        let codes = match row.scope {
            rows::Scope::Partial(names) => Some(names.iter().filter_map(|net| engine.design().pcb().find_net_by_name(net)).collect()),
            _ => None,
        };
        strip::strip_copper(&mut engine, codes.as_ref())?;
        engine.save().map_err(|e| e.to_string())?;
        drop(engine);
        let mut id = base.clone();
        id.row = "contract".into();
        id.board = slug.into();
        let mut command = Command::new(env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
        command.args(["test", "-p", "kelvin-cli", "--bin", "kelvin"]);
        if !cfg!(debug_assertions) {
            command.args(["--profile", "perf"]);
        }
        sample_load(&mut id);
        let out = command
            .args(["--", "--ignored", "--nocapture", "the_mcp_autoroute_contract_on_scratch_boards"])
            .env("KELVIN_CONTRACT_BOARD", &file)
            .env("KELVIN_CONTRACT_ROW", slug)
            .output()
            .map_err(|e| e.to_string())?;
        sample_load(&mut id);
        let stdout = String::from_utf8_lossy(&out.stdout);
        let Some(line) = stdout.lines().find_map(|l| l.split_once("ROUTER_CONTRACT ").map(|(_, data)| data)) else {
            return Err(format!("{slug}: no contract result: {stdout}\n{}", String::from_utf8_lossy(&out.stderr)));
        };
        let mut row: Value = serde_json::from_str(line).map_err(|e| e.to_string())?;
        if row["identity"]["board"] != slug || row["identity"]["row"] != "contract" {
            return Err(format!("{slug}: wrong contract result: {row}"));
        }
        row["identity"] = serde_json::to_value(id).map_err(|e| e.to_string())?;
        println!("{row}");
        if !out.status.success() {
            return Err(format!("{slug}: {stdout}\n{}", String::from_utf8_lossy(&out.stderr)));
        }
    }
    fs::remove_dir_all(root).map_err(|e| e.to_string())?;
    Ok(true)
}
