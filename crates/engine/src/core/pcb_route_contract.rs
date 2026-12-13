use super::args::{ArgDef, ArgKind, Args};
use super::pcb_route_auto::AUTOROUTE;
use super::queries::QueryDef;
use super::{CommandError, Engine, ReadScope};
use serde_json::{Value, json};

pub(super) fn parse(args: &Value) -> Result<Args, CommandError> {
    let mut input = args.clone();
    if input.is_null() {
        input = json!({});
    }
    if let Some(obj) = input.as_object_mut() {
        let mut scope = "board";
        for (key, name) in [("items", "selection"), ("nets", "nets"), ("region_mm", "region")] {
            if obj.get(key).is_some_and(|v| !v.is_null()) {
                if scope != "board" || obj.contains_key("moved") {
                    return Err(CommandError::argument(key, "choose only one of items, nets, region_mm or moved".into()));
                }
                scope = name;
            }
        }
        if let Some(chosen) = obj.get("scope").and_then(Value::as_str) {
            if scope != chosen {
                let reason = match chosen {
                    "selection" => "scope selection needs items",
                    "nets" => "scope nets needs nets",
                    "region" => "scope region needs region_mm",
                    _ => "scope must match the requested connections",
                };
                return Err(CommandError::argument("scope", reason.into()));
            }
        }
        obj.entry("scope").or_insert(json!(scope));
        if let Some(name) = obj.get("preset").and_then(Value::as_str) {
            let (check, variants, dfm, seconds) = match name {
                "fast" => ("fast", false, false, 30),
                "thorough" => ("full", true, true, 600),
                _ => ("full", true, true, 120),
            };
            for (key, value) in [
                ("check", json!(check)),
                ("variants", json!(variants)),
                ("dfm", json!(dfm)),
                ("max_seconds", json!(seconds)),
            ] {
                if obj.get(key).is_none_or(Value::is_null) {
                    obj.insert(key.into(), value);
                }
            }
        }
    }
    let args = Args::parse(AUTOROUTE.args, &input)?;
    if args.opt_texts("nets").is_some_and(|v| v.is_empty()) || args.opt_ids("items").is_some_and(|v| v.is_empty()) {
        return Err(CommandError::argument("scope", "select at least one net or item".into()));
    }
    Ok(args)
}

pub(super) fn preset(args: &Args) -> Value {
    json!({"name":args.text("preset"),"effective":{"check":args.opt_text("check").unwrap_or("full"),"variants":args.bool("variants"),"dfm":args.bool("dfm"),"max_seconds":args.int("max_seconds")}})
}

pub(super) const FAILED: QueryDef = QueryDef {
    name: "board.autoroute_failed",
    title: "Read open connections",
    description: "Read a page of open connections from a recent autoroute. A board edit expires earlier reports.",
    effects: &[],
    scope: ReadScope::Board,
    args: &[
        ArgDef::new("run_id", ArgKind::Text, "The run_id returned by board.autoroute.").required(),
        ArgDef::new("cursor", ArgKind::Text, "Continue from next_cursor or failed_cursor."),
        ArgDef::new("limit", ArgKind::Integer, "One to 200 connections per page, subject to a 16 KiB limit.").default("60"),
    ],
    run: failed,
};

fn failed(engine: &Engine, args: &Args) -> Result<Value, CommandError> {
    let id = args.text("run_id");
    let limit = args.int("limit");
    if !(1..=200).contains(&limit) {
        return Err(CommandError::argument("limit", "use a value from 1 to 200".into()));
    }
    let stamp = engine.stamp();
    let (_, _, rows) = engine
        .autoroute_reports
        .iter()
        .find(|(of, key, _)| *of == stamp && key == id)
        .ok_or_else(|| CommandError::argument("run_id", "this report expired or the board changed".into()))?;
    let start = match args.opt_text("cursor") {
        None => 0,
        Some(cursor) => cursor
            .strip_prefix("f_")
            .and_then(|s| s.parse::<usize>().ok())
            .filter(|&i| i < rows.len() && cursor == format!("f_{i}"))
            .ok_or_else(|| CommandError::argument("cursor", "use the cursor from the previous page".into()))?,
    };
    Ok(page(id, rows, start, limit as usize, 16384))
}

pub(super) fn page(id: &str, rows: &[Value], start: usize, limit: usize, cap: usize) -> Value {
    let mut size = 128;
    let mut end = start;
    for row in rows.iter().skip(start).take(limit) {
        size += row.to_string().len() + 1;
        if size > cap {
            break;
        }
        end += 1;
    }
    json!({"run_id":id,"failed":&rows[start..end],"next_cursor":(end<rows.len()).then(||format!("f_{end}"))})
}

pub(super) type Reports = std::collections::VecDeque<(super::Stamp, String, std::sync::Arc<[Value]>)>;

#[derive(Debug, Clone)]
pub(super) struct Held {
    pending: Option<std::sync::Arc<super::Autorouted>>,
    reports: Reports,
}

impl Engine {
    pub(super) fn held_routes(&self) -> Held {
        Held {
            pending: self.pending_autoroute.clone(),
            reports: self.autoroute_reports.clone(),
        }
    }

    pub(super) fn restore_routes(&mut self, state: Held) {
        self.pending_autoroute = state.pending;
        self.autoroute_reports = state.reports;
    }

    pub(super) fn remember_route(&mut self, output: &Value) {
        let Some(id) = output["run_id"].as_str() else { return };
        let of = self.stamp();
        self.autoroute_reports.retain(|(stamp, key, _)| *stamp == of && key != id);
        self.autoroute_reports
            .push_front((of, id.into(), super::pcb_route_report::open_rows(output).into()));
        self.autoroute_reports.truncate(4);
    }
}

#[cfg(test)]
mod tests;
