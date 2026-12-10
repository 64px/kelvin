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
    full_check: bool,
}

impl Verified {
    pub(super) fn of(board: &Board, project: Option<&ProjectFile>, zones_refilled: bool, full_check: bool) -> Verified {
        let guaranteed = guaranteed_codes();
        let rules = BoardDesignSettings::load(project, board);
        Verified {
            checked: guaranteed.iter().map(|code| code.settings_key()).collect(),
            not_checked_in_search: DrcCode::ALL.into_iter().filter(|&code| !guaranteed.contains(&code) && !rules.ignore(code)).map(DrcCode::settings_key).collect(),
            zones_refilled,
            connectivity_read_back: true,
            full_check,
        }
    }
}

pub(super) fn not_tried(board: &Board, net_names: &[String], connections: &[Connection], log: &[Entry], failed: &BTreeMap<usize, String>) -> Vec<NotTried> {
    let done: BTreeSet<usize> = log.iter().flat_map(|entry| entry.of.iter().copied()).chain(failed.keys().copied()).collect();
    connections
        .iter()
        .enumerate()
        .filter(|(index, _)| !done.contains(index))
        .map(|(_, connection)| NotTried { net: net_names[connection.net as usize].clone(), from_name: end_name(board, connection.source), to_name: end_name(board, connection.target) })
        .collect()
}

pub(super) fn added_length(changes: &[BoardChange]) -> i64 {
    changes
        .iter()
        .filter_map(|change| match change {
            BoardChange::Add { item: BoardTrack::Track(track), .. } => Some(f64::from(track.end.x - track.start.x).hypot(f64::from(track.end.y - track.start.y)).round() as i64),
            _ => None,
        })
        .sum()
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
