mod diff;
mod fills;
mod merge;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::geom::box2::Box2I;
use crate::kiid::Kiid;
use crate::libeval::drc_rule::DrcConstraintType;
use crate::libeval::units::EdaUnits;
use crate::progress_reporter::ProgressReporter;
use crate::project::project_file::ProjectFile;

use super::super::board::Board;
use super::super::export::{BoardFile, DateTime, Reporter};
use super::super::expr::ExprBoard;
use super::super::item::Drawing;
use super::super::item_bbox::{drawing_bbox, track_bbox};
use super::super::text_vars;
use super::super::connectivity::ConnectivityData;
use super::super::zone_fill::{FillReport, fill_board_zones_with_progress, set_conditional_flashing_for_fills};
use super::cache::max_clearances;
use super::code::DrcCode;
use super::engine::DrcEngine;
use super::phase::phase;
use super::job::{DrcBoard, board_drawing_sheet};
use super::provider::RunOptions;
use super::report::{ReportContext, Violation, effective_exclusions, resolve_exclusions};
use super::run::run_tests;

pub use diff::same_frame;
use diff::{Changes, changes};
use merge::Plan;

const EXACT_REACH: i32 = 1_000_000;

pub struct Source<'a> {
    pub path: &'a Path,
    pub project: Option<&'a ProjectFile>,
    pub rules: Option<&'a str>,
    pub rules_file: &'a str,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wanted {
    pub units: EdaUnits,
    pub report_all_track_errors: bool,
    pub refill: bool,
}

#[derive(Clone, PartialEq)]
struct Key {
    path: PathBuf,
    project: Option<ProjectFile>,
    rules: Option<String>,
    rules_file: String,
    wanted: Wanted,
}

impl Key {
    fn of(source: &Source, wanted: Wanted) -> Key {
        Key { path: source.path.to_path_buf(), project: source.project.cloned(), rules: source.rules.map(str::to_owned), rules_file: source.rules_file.to_owned(), wanted }
    }
}

#[derive(Clone)]
struct Noted {
    violation: Violation,
    nets: Vec<i32>,
}

#[derive(Debug, Clone, Copy)]
struct Renet {
    uuid: Kiid,
    bbox: Box2I,
    was: i32,
    now: i32,
}

pub struct Checked {
    key: Key,
    live: Arc<Board>,
    checked: Arc<Board>,
    noted: Vec<Noted>,
    capped: Vec<DrcCode>,
    renetted: Vec<Renet>,
    reach: i32,
    board_uuid: Kiid,
}

impl Checked {
    pub fn rebase(&mut self, live: Arc<Board>) {
        self.live = live;
    }

    #[cfg(test)]
    pub(super) fn held_bytes(&self) -> usize {
        let fill_bytes = |zone: &super::super::zone::Zone| zone.fills.values().flat_map(|fill| &fill.outlines).map(|chain| chain.points.len() * std::mem::size_of::<crate::geom::V2>()).sum::<usize>();
        let fills: usize = self.checked.zones.iter().zip(self.live.zones.iter()).filter(|(a, b)| a.fills != b.fills).map(|(zone, _)| fill_bytes(zone)).sum();
        let violations: usize = self.noted.iter().map(|noted| std::mem::size_of::<Noted>() + noted.violation.message.len() + noted.violation.items.len() * std::mem::size_of::<Kiid>() + noted.nets.len() * 4).sum();
        fills + violations + self.renetted.len() * std::mem::size_of::<Renet>()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Taken {
    Full,
    Updated { refilled: usize, examined: usize },
}

pub struct Outcome<T> {
    pub result: T,
    pub checked: Option<Checked>,
    pub taken: Taken,
    pub filled: Option<(Board, FillReport)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refused {
    Rules(String),
    Cancelled,
}

struct Ran<T> {
    result: Option<T>,
    noted: Vec<Noted>,
    capped: Vec<DrcCode>,
    renetted: Vec<Renet>,
    reach: i32,
    examined: usize,
}

type UseRun<'a, T> = Box<dyn FnOnce(&ReportContext, &DrcEngine, &[Violation]) -> T + 'a>;

pub fn check<'a, T>(source: &Source, live: Arc<Board>, wanted: Wanted, base: Option<&Checked>, progress: Option<&ProgressReporter>, use_run: impl FnOnce(&ReportContext, &DrcEngine, &[Violation]) -> T + 'a) -> Result<Outcome<T>, Refused> {
    let key = Key::of(source, wanted);
    let mut use_run: Option<UseRun<'a, T>> = Some(Box::new(use_run));
    if let Some(base) = base.filter(|base| base.key == key)
        && let Some(outcome) = update(source, &live, wanted, base, progress, &mut use_run)?
    {
        return Ok(outcome);
    }
    full(source, live, wanted, key, base.map_or_else(Kiid::random, |base| base.board_uuid), progress, &mut use_run)
}

fn prepare(board: &mut Board, path: &Path) {
    text_vars::set_project(board, path);
    board.synchronize_properties();
}

fn full<T>(source: &Source, live: Arc<Board>, wanted: Wanted, key: Key, board_uuid: Kiid, progress: Option<&ProgressReporter>, use_run: &mut Option<UseRun<T>>) -> Result<Outcome<T>, Refused> {
    let mut board = Board::clone(&live);
    let mut filled = None;
    if wanted.refill {
        let quiet = ProgressReporter::new(0);
        let reporter = progress.unwrap_or(&quiet);
        reporter.advance_phase("Refilling all zones…");
        let report = fill_board_zones_with_progress(&mut board, source.path, source.project, reporter, source.rules, source.rules_file);
        if reporter.is_cancelled() {
            board = Board::clone(&live);
        } else if report.rules_error.is_none() {
            filled = Some((board.clone(), report));
        }
    }
    prepare(&mut board, source.path);
    let checked = Arc::new(board.clone());
    let ran = run_checks(source, board, wanted, board_uuid, None, progress, use_run)?;
    let result = ran.result.expect("a full run is never merged");
    let cancelled = progress.is_some_and(ProgressReporter::is_cancelled);
    let checked = (!cancelled).then(|| Checked { key, live, checked, noted: ran.noted, capped: ran.capped, renetted: ran.renetted, reach: ran.reach, board_uuid });
    Ok(Outcome { result, checked, taken: Taken::Full, filled })
}

fn update<'a, T>(source: &Source, live: &Arc<Board>, wanted: Wanted, base: &Checked, progress: Option<&ProgressReporter>, use_run: &mut Option<UseRun<'a, T>>) -> Result<Option<Outcome<T>>, Refused> {
    if !merge::rules_are_local(source) || text_vars::has_cross_references(live) {
        return Ok(None);
    }
    let mut board = Board::clone(live);
    prepare(&mut board, source.path);
    let mut refilled = 0;
    if wanted.refill {
        if fills::teardrops_possible(live, source.project) || fills::teardrops_possible(&base.checked, source.project) {
            return Ok(None);
        }
        let _refilling = phase("incremental: refill");
        if !fills::carry_copper(&mut board, &base.checked, &base.live, live) {
            ConnectivityData::build(&mut board);
            fills::carry(&mut board, &base.checked, &base.live, live);
            set_conditional_flashing_for_fills(&mut board, source.project);
            let Some(edit) = changes(&base.checked, &board) else { return Ok(None) };
            let refilled_zones = fills::refill(&mut board, &base.checked, source, &edit, base.reach, progress);
            if progress.is_some_and(ProgressReporter::is_cancelled) {
                return Err(Refused::Cancelled);
            }
            let Some(count) = refilled_zones else { return Ok(None) };
            refilled = count;
        }
    }
    let diffing = phase("incremental: checked diff");
    let Some(checked_edit) = changes(&base.checked, &board) else { return Ok(None) };
    drop(diffing);
    let checked = Arc::new(board.clone());
    let ran = run_checks(source, board, wanted, base.board_uuid, Some((&checked_edit, base)), progress, use_run)?;
    let Some(result) = ran.result else { return Ok(None) };
    if ran.reach > base.reach {
        return Ok(None);
    }
    let checked = Checked { key: base.key.clone(), live: live.clone(), checked, noted: ran.noted, capped: ran.capped, renetted: ran.renetted, reach: ran.reach, board_uuid: base.board_uuid };
    Ok(Some(Outcome { result, checked: Some(checked), taken: Taken::Updated { refilled, examined: ran.examined }, filled: None }))
}

fn renetted(source: &Board, propagated: &Board) -> Vec<Renet> {
    let shape_net = |drawing: &Drawing| match drawing {
        Drawing::Shape(shape) => Some(shape.net),
        _ => None,
    };
    let tracks = source
        .tracks
        .iter()
        .zip(propagated.tracks.iter())
        .filter(|(was, now)| diff::track_net(was) != diff::track_net(now))
        .map(|(was, now)| Renet { uuid: now.uuid(), bbox: track_bbox(propagated, now), was: diff::track_net(was), now: diff::track_net(now) });
    let drawings = source.drawings.iter().zip(propagated.drawings.iter()).filter_map(|(was, now)| {
        let (before, after) = (shape_net(was)?, shape_net(now)?);
        (before != after).then_some(Renet { uuid: now.uuid(), bbox: drawing_bbox(propagated, None, now)?, was: before, now: after })
    });
    tracks.chain(drawings).collect()
}

fn reach(checker: &DrcEngine, expr: &ExprBoard) -> i32 {
    let worst = |ty| checker.query_worst_constraint(ty, false).map_or(0, |constraint| constraint.value.min());
    let whole = max_clearances(checker, expr);
    let design = expr.design;
    let mask = design.solder_mask_expansion.max(design.solder_mask_to_copper_clearance).max(0);
    let zones = expr.board.zones.iter().map(|zone| zone.thermal_gap.max(zone.min_thickness).max(zone.thermal_spoke_width)).max().unwrap_or(0);
    whole
        .clearance
        .max(whole.physical)
        .max(worst(DrcConstraintType::SilkClearance))
        .max(worst(DrcConstraintType::CourtyardClearance))
        .max(worst(DrcConstraintType::EdgeClearance))
        .max(worst(DrcConstraintType::HoleToHole))
        .max(design.silk_clearance)
        .max(mask)
        .max(zones)
        .saturating_add(EXACT_REACH)
}

fn violation_nets(expr: &ExprBoard, violation: &Violation) -> Vec<i32> {
    violation.items.iter().filter_map(|uuid| expr.item_by_uuid(uuid)?.net(expr.board)).collect()
}

fn run_checks<T>(source: &Source, board: Board, wanted: Wanted, board_uuid: Kiid, narrowing: Option<(&Changes, &Checked)>, progress: Option<&ProgressReporter>, use_run: &mut Option<UseRun<T>>) -> Result<Ran<T>, Refused> {
    let loading = phase("incremental: load");
    let drawing_sheet = board_drawing_sheet(source.path, &board, source.project, &mut Reporter::default());
    let unpropagated = board.clone();
    let mut drc = DrcBoard::new(source.path, board, source.project.cloned());
    drc.state.drawing_sheet = Some(drawing_sheet);
    drc.state.board_uuid = board_uuid;
    drc.finish_connectivity();
    let renetted = renetted(&unpropagated, &drc.board);
    drop(unpropagated);
    let expr = drc.expr_board();
    let (mut checker, error) = DrcEngine::with_rules_text(&expr, source.rules, source.rules_file);
    if let Some(error) = error {
        return Err(Refused::Rules(error.to_string()));
    }
    drop(loading);
    let reach = reach(&checker, &expr);
    let exclusions = effective_exclusions(&expr);
    let options = RunOptions { units: wanted.units, report_all_track_errors: wanted.report_all_track_errors, test_footprints: false };
    let plan = narrowing.map(|(edit, base)| Plan::of(edit, base, &renetted, reach));
    if let Some(plan) = &plan {
        plan.apply(&mut checker);
    }
    let testing = phase("incremental: tests");
    let fresh = run_tests(&checker, &expr, &drc.state, options, progress);
    drop(testing);
    if narrowing.is_some() && progress.is_some_and(ProgressReporter::is_cancelled) {
        return Err(Refused::Cancelled);
    }
    let capped: Vec<DrcCode> = DrcCode::ALL.into_iter().filter(|&code| !drc.design.ignore(code) && checker.is_error_limit_exceeded(code)).collect();
    let fresh: Vec<Noted> = fresh.into_iter().map(|violation| Noted { nets: violation_nets(&expr, &violation), violation }).collect();
    let examined = plan.as_ref().map_or(0, Plan::examined);
    let noted = match (narrowing, &plan) {
        (Some((_, base)), Some(plan)) => {
            match plan.merge(&base.noted, fresh) {
                Some(merged) if merge::within_limits(&merged, &capped, &drc.design, base) => merged,
                _ => return Ok(Ran { result: None, noted: Vec::new(), capped, renetted, reach, examined }),
            }
        }
        _ => fresh,
    };
    let use_run = use_run.take().expect("a check reports once");
    let mut violations: Vec<Violation> = noted.iter().map(|noted| noted.violation.clone()).collect();
    resolve_exclusions(&mut violations, &exclusions);
    let context = ReportContext::new(&expr, wanted.units, board_uuid, BoardFile::new(source.path).full_name(), DateTime::now().iso8601());
    let result = use_run(&context, &checker, &violations);
    Ok(Ran { result: Some(result), noted, capped, renetted, reach, examined })
}
