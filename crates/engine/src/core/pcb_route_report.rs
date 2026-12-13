use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;
use serde_json::{Value, json};

use crate::pcb::board::Board;
use crate::pcb::design_settings::BoardDesignSettings;
use crate::pcb::drc::code::DrcCode;
use crate::pcb::track::BoardTrack;
use crate::project::project_file::ProjectFile;
use crate::router::pns_kicad_iface::BoardChange;

use super::job::Job;
use super::pcb_route_auto::{Connection, Entry};
use super::pcb_route_check::ReadBack;
use super::pcb_route_plan::{Skipped, end_name};
use super::pcb_route_verify::{Warning, guaranteed_codes};

#[derive(Clone, Serialize)]
pub(super) struct FailureDiagnostic {
    pub(super) at_mm: [f64; 2],
    pub(super) layer: Option<String>,
    pub(super) kind: super::pcb_route_fix::FailureKind,
    pub(super) blocker: Option<String>,
    pub(super) blocker_reason: Option<&'static str>,
    pub(super) gap_um: Option<i64>,
    pub(super) need_um: Option<i64>,
    pub(super) fix: Option<String>,
    pub(super) fix_reason: Option<&'static str>,
}

#[derive(Serialize)]
pub(super) struct AutorouteReport {
    pub(super) routed: usize,
    pub(super) connections: usize,
    pub(super) vias: usize,
    pub(super) failed: Vec<Value>,
    pub(super) passes: Vec<Value>,
    pub(super) field: Value,
    pub(super) floor: Value,
    pub(super) cancelled: bool,
    pub(super) spec: Value,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(super) pairs: Vec<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) timing: Option<Value>,
    pub(super) elapsed_ms: u64,
    pub(super) stopped: Option<&'static str>,
    pub(super) length_nm: i64,
    pub(super) skipped: Vec<Skipped>,
    pub(super) narrowed: Vec<Value>,
    pub(super) read_back: ReadBack,
    pub(super) not_tried: Vec<NotTried>,
    pub(super) not_tried_count: usize,
    pub(super) verified: Verified,
    pub(super) warnings: Vec<Warning>,
}

#[derive(Serialize)]
pub(super) struct NotTried {
    #[serde(flatten)]
    diagnostic: FailureDiagnostic,
    reason: &'static str,
    net: String,
    from_name: String,
    to_name: String,
}

#[derive(Serialize)]
pub(super) struct Verified {
    checked: Vec<&'static str>,
    not_checked_in_search: Vec<&'static str>,
    zones_refilled: bool,
    connectivity_read_back: bool,
    checked_prefix: bool,
    full_check: bool,
}

impl Verified {
    pub(super) fn of(board: &Board, project: Option<&ProjectFile>, zones_refilled: bool, full_check: bool, checked_prefix: bool) -> Verified {
        let guaranteed = guaranteed_codes();
        let rules = BoardDesignSettings::load(project, board);
        Verified {
            checked: guaranteed.iter().map(|code| code.settings_key()).collect(),
            not_checked_in_search: DrcCode::ALL.into_iter().filter(|&code| !guaranteed.contains(&code) && !rules.ignore(code)).map(DrcCode::settings_key).collect(),
            zones_refilled,
            connectivity_read_back: true,
            checked_prefix,
            full_check,
        }
    }
}

pub(super) fn not_tried(board: &Board, net_names: &[String], connections: &[Connection], log: &[Entry], failed: &BTreeMap<usize, String>, stopped: Option<&'static str>) -> Vec<NotTried> {
    let done: BTreeSet<usize> = log.iter().flat_map(|entry| entry.of.iter().copied()).chain(failed.keys().copied()).collect();
    connections
        .iter()
        .enumerate()
        .filter(|(index, _)| !done.contains(index))
        .map(|(_, connection)| {
            let net = net_names[connection.net as usize].clone();
            let reason = stopped.unwrap_or("not tried");
            let layer = super::pcb_route_auto::layers_of(board, connection.source).first().map(|&id| board.layer_name(id));
            let mut diagnostic = FailureDiagnostic::new(reason, &Value::Null, connection.from, layer);
            diagnostic.blocker_reason = Some("the run ended before this connection was searched");
            if reason == "time_limit" {
                diagnostic.suggest(format!("Not tried. Run again with more time or select only {net}."));
            }
            NotTried { diagnostic, reason, net, from_name: end_name(board, connection.source), to_name: end_name(board, connection.target) }
        })
        .collect()
}

pub(super) fn added_length(changes: &[BoardChange]) -> i64 {
    changes
        .iter()
        .filter_map(|change| match change {
            BoardChange::Add { item: BoardTrack::Track(track), .. } => Some(crate::pcb::drc::describe::track_length(track).round() as i64),
            _ => None,
        })
        .sum()
}

fn tenth(value: f64) -> f64 {
    (value * 10.0).round() / 10.0
}

fn in_mm(nm: i64) -> f64 {
    tenth(nm as f64 / 1e6)
}

fn neck_why(neck: &Value) -> Option<String> {
    let short = neck["short_nm"].as_i64()?;
    let um = (short.max(0) + 999) / 1000;
    let place = match neck["layer"].as_str() {
        Some(layer) => format!("on {layer}"),
        None => "for a via".to_string(),
    };
    let by = neck["blocker_net"].as_str().filter(|net| !net.is_empty()).map_or_else(String::new, |net| format!(" by {net}"));
    Some(format!("no room {place}{by} ({um} µm)"))
}

fn diagnostic_row(entry: &Value, mut row: Value) -> Value {
    for key in ["kind", "blocker", "blocker_reason", "fix", "fix_reason", "gap_um", "need_um", "at_mm", "layer"] {
        if let Some(value) = entry.get(key) {
            row[key] = value.clone();
        }
    }
    row
}

fn failed_row(entry: &Value) -> Value {
    let neck = entry.get("neck");
    let why = match (entry["need_um"].as_i64(), entry["gap_um"].as_i64()) {
        (Some(need), Some(gap)) => format!("{gap} µm available, {need} µm required"),
        _ => neck.and_then(neck_why).unwrap_or_else(|| entry["reason"].as_str().unwrap_or_default().to_string()),
    };
    let mut row = json!({
        "net": entry["net"].as_str().unwrap_or_default(),
        "from": entry["from_name"].as_str().unwrap_or_default(),
        "to": entry["to_name"].as_str().unwrap_or_default(),
        "why": why,
    });
    if let Some(blocker) = neck.and_then(|neck| neck["blocker_net"].as_str()).filter(|net| !net.is_empty()) {
        row["blocker"] = json!(blocker);
    }
    diagnostic_row(entry, row)
}

fn skipped_row(entry: &Value) -> Value {
    diagnostic_row(entry, json!({
        "net": entry["net"].as_str().unwrap_or_default(),
        "from": entry["from_name"].as_str().unwrap_or_default(),
        "to": entry["to_name"].as_str().unwrap_or_default(),
        "why": entry["reason"].as_str().unwrap_or_default(),
    }))
}

pub fn digest(output: &Value, max_rows: usize) -> Value {
    let mut open: Vec<Value> = Vec::new();
    let mut more = 0usize;
    let push = |row: Value, open: &mut Vec<Value>, more: &mut usize| {
        if open.len() < max_rows {
            open.push(row);
        } else {
            *more += 1;
        }
    };
    for entry in output["failed"].as_array().into_iter().flatten() {
        push(failed_row(entry), &mut open, &mut more);
    }
    let failed_count = output["failed"].as_array().map_or(0, Vec::len);
    let not_tried: Vec<&Value> = output["not_tried"].as_array().into_iter().flatten().collect();
    for entry in &not_tried {
        push(
            diagnostic_row(entry, json!({
                "net": entry["net"].as_str().unwrap_or_default(),
                "from": entry["from_name"].as_str().unwrap_or_default(),
                "to": entry["to_name"].as_str().unwrap_or_default(),
                "why": "not tried",
            })),
            &mut open,
            &mut more,
        );
    }
    let mut skipped: Vec<Value> = Vec::new();
    for entry in output["skipped"].as_array().into_iter().flatten() {
        push(skipped_row(entry), &mut skipped, &mut more);
    }
    let narrowed: Vec<Value> = output["narrowed"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|entry| {
            Some(json!({
                "net": entry["net"].as_str()?,
                "mm": in_mm(entry["width_nm"].as_i64()?),
                "because": entry["because"].as_str().unwrap_or_default(),
            }))
        })
        .collect();
    let warnings: Vec<Value> = output["warnings"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|entry| {
            let mut row = json!({ "code": entry["code"].as_str()?, "count": entry["count"].as_u64().unwrap_or(0) });
            if let Some(at) = entry["at"].as_array() {
                let point: Option<Vec<f64>> = at.iter().map(|value| value.as_i64().map(in_mm)).collect();
                if let Some(point) = point {
                    row["at"] = json!(point);
                }
            }
            Some(row)
        })
        .collect();
    let mut out = json!({
        "routed": output["routed"].as_u64().unwrap_or(0),
        "of": output["connections"].as_u64().unwrap_or(0),
        "open": open,
        "open_count": failed_count + not_tried.len(),
        "not_tried_count": output["not_tried_count"].as_u64().unwrap_or(not_tried.len() as u64),
        "vias": output["vias"].as_u64().unwrap_or(0),
        "length_mm": in_mm(output["length_nm"].as_i64().unwrap_or(0)),
        "seconds": tenth(output["elapsed_ms"].as_u64().unwrap_or(0) as f64 / 1e3),
    });
    if output["held"] == true {
        out["run_id"] = output["run_id"].clone();
        out["held"] = json!(true);
    }
    if !skipped.is_empty() {
        out["skipped"] = json!(skipped);
    }
    if !narrowed.is_empty() {
        out["narrowed"] = json!(narrowed);
    }
    if let Some(stopped) = output["stopped"].as_str() {
        out["stopped"] = json!(stopped);
    }
    if !warnings.is_empty() {
        out["warnings"] = json!(warnings);
    }
    if let Some(not_applied) = output["not_applied"].as_array().filter(|items| !items.is_empty()) {
        out["not_applied"] = json!(not_applied);
    }
    if more > 0 {
        out["more"] = json!(more);
    }
    out
}

pub(super) fn phase_times(job: &Job) -> Value {
    let history = job.history();
    let end = job.elapsed();
    history
        .iter()
        .enumerate()
        .map(|(index, &(phase, since))| {
            let until = history.get(index + 1).map_or(end, |&(_, next)| next);
            json!({ "phase": phase.name(), "ms": (until - since).as_secs_f64() * 1e3 })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_digest_counts_the_rows_it_cuts() {
        let failed: Vec<Value> = (0..30)
            .map(|n| json!({ "net": format!("N{n}"), "from_name": "U1.1", "to_name": "U2.2", "at": [0, 0], "to": [1, 1], "reason": "blocked" }))
            .collect();
        let output = json!({
            "routed": 5, "connections": 36, "vias": 2, "failed": failed,
            "not_tried": [{ "net": "X", "from_name": "A.1", "to_name": "B.2" }], "not_tried_count": 1,
            "skipped": [{ "net": "GND", "from": [0, 0], "to": [9, 9], "from_name": "J1.1", "to_name": "zone F.Cu", "reason": "ends in a zone" }],
            "narrowed": [{ "net": "A", "width_nm": 1_234_000, "class_width_nm": 2_000_000, "because": "pad" }],
            "warnings": [{ "code": "clearance", "count": 2, "at": [1_500_000, 2_500_000], "items": [] }],
            "length_nm": 1_234_567_890, "elapsed_ms": 16_949, "stopped": "time_limit",
            "not_applied": ["aaaaaaaa-0000-4000-8000-000000000001"],
        });
        let shown = digest(&output, 20);
        assert_eq!(shown["routed"], json!(5), "{shown}");
        assert_eq!(shown["of"], json!(36), "{shown}");
        assert_eq!(shown["open"].as_array().unwrap().len(), 20, "{shown}");
        assert_eq!(shown["more"], json!(11), "{shown}");
        assert_eq!(shown["open_count"], json!(31), "{shown}");
        assert_eq!(shown["not_tried_count"], json!(1), "{shown}");
        assert_eq!(shown["open"][19]["net"], json!("N19"), "{shown}");
        assert_eq!(shown["vias"], json!(2), "{shown}");
        assert_eq!(shown["length_mm"], json!(1234.6), "{shown}");
        assert_eq!(shown["seconds"], json!(16.9), "{shown}");
        assert_eq!(shown["stopped"], json!("time_limit"), "{shown}");
        assert_eq!(shown["skipped"][0]["why"], json!("ends in a zone"), "{shown}");
        assert_eq!(shown["narrowed"][0], json!({ "net": "A", "mm": 1.2, "because": "pad" }), "{shown}");
        assert_eq!(shown["warnings"][0], json!({ "code": "clearance", "count": 2, "at": [1.5, 2.5] }), "{shown}");
        assert_eq!(shown["not_applied"], json!(["aaaaaaaa-0000-4000-8000-000000000001"]), "{shown}");
        let necked = json!({
            "routed": 0, "connections": 1, "vias": 0, "length_nm": 0, "elapsed_ms": 0,
            "failed": [{ "net": "A", "from_name": "U1.1", "to_name": "U2.2", "at": [0, 0], "to": [1, 1], "reason": "no path", "neck": { "at": [0, 0], "layer": "F.Cu", "short_nm": 47_001, "blocker_net": "GND" } }],
            "not_tried": [], "not_tried_count": 0, "skipped": [], "narrowed": [], "warnings": [],
        });
        let shown = digest(&necked, 20);
        assert_eq!(shown["open"][0]["why"], json!("no room on F.Cu by GND (48 µm)"), "{shown}");
        assert_eq!(shown["open"][0]["blocker"], json!("GND"), "{shown}");
        assert!(shown.get("more").is_none() && shown.get("stopped").is_none() && shown.get("not_applied").is_none(), "{shown}");
    }
}
