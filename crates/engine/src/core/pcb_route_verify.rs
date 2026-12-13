pub(super) mod window;

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::Path;
use std::time::Instant;

use serde::Serialize;

use crate::kiid::Kiid;
use crate::libeval::drc_rule::{ConstraintOption, DrcConstraintType, Severity};
use crate::libeval::units::EdaUnits;
use crate::pcb::board::Board;
use crate::pcb::board_bbox::zone_bbox;
use crate::pcb::connectivity::ConnectivityData;
use crate::pcb::drc::code::DrcCode;
use crate::pcb::drc::dp_suffix::match_dp_suffix;
use crate::pcb::drc::job::DrcBoard;
use crate::pcb::drc::matched_length::matched_rules;
use crate::pcb::drc::provider::{for_each_geometry_item, RunOptions};
use crate::pcb::drc::report::{MarkerLayer, Violation};
use crate::pcb::drc::run::run_tests;
use crate::pcb::item::{PCB_ARC_T, PCB_PAD_T, PCB_TRACE_T, PCB_VIA_T};
use crate::pcb::item_bbox::track_bbox;
use crate::pcb::layer::Lset;
use crate::pcb::text_vars;
use crate::pcb::track::BoardTrack;
use crate::pcb::zone::{TeardropType, Zone};
use crate::pcb::zone_fill::{fill_board_zones_subset, fill_board_zones_subset_with_progress};
use crate::project::project_file::ProjectFile;

use super::design::RulesText;
use super::job::{Job, Stop};
use super::pcb_route::RouterInputs;
use super::pcb_route_auto::{Entry, Plan};
use super::pcb_route_limits::{apply_to_board, written};

const PAIRED: [DrcCode; 2] = [DrcCode::DiffPairGapOutOfRange, DrcCode::DiffPairUncoupledLengthTooLong];
pub(super) const PLACEMENT: [DrcCode; 9] = [
    DrcCode::AllowedItems,
    DrcCode::Clearance,
    DrcCode::DrilledHolesColocated,
    DrcCode::DrilledHolesTooClose,
    DrcCode::EdgeClearance,
    DrcCode::HoleClearance,
    DrcCode::ShortingItems,
    DrcCode::SoldermaskBridge,
    DrcCode::TracksCrossing,
];
pub(super) const SIZES: [DrcCode; 5] = [DrcCode::TrackWidth, DrcCode::ViaDiameter, DrcCode::DrillOutOfRange, DrcCode::AnnularWidth, DrcCode::TrackSegmentLength];
const VIA_SIZES: [DrcCode; 3] = [DrcCode::ViaDiameter, DrcCode::DrillOutOfRange, DrcCode::AnnularWidth];
const MEASURED: [DrcCode; 3] = [DrcCode::LengthOutOfRange, DrcCode::SkewOutOfRange, DrcCode::ViaCountOutOfRange];
const FILL_REACH: i32 = 5_000_000;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Remedy {
    Elsewhere,
    NoVias,
    Refuse,
    Discarded,
}

pub(super) struct Breach {
    pub(super) reason: String,
    pub(super) items: Vec<Kiid>,
    pub(super) remedy: Remedy,
}

impl Breach {
    fn of(violation: Violation, remedy: Remedy) -> Breach {
        let what = if violation.message.is_empty() { violation.code.title() } else { violation.message.as_str() };
        Breach { reason: format!("the route would break a design rule: {what}"), remedy, items: violation.items }
    }
}

pub(super) fn violations(file: &Path, project: Option<&ProjectFile>, rules: Option<&RulesText>, mut board: Board, codes: Option<&[DrcCode]>, filled: &[u32], job: &Job) -> Vec<Violation> {
    text_vars::set_project(&mut board, file);
    board.synchronize_properties();
    if codes.is_none_or(|codes| codes.contains(&DrcCode::LengthOutOfRange) || codes.contains(&DrcCode::SkewOutOfRange)) {
        crate::pcb::sort::stable_sort_by_less(&mut board.tracks, &|a, b| crate::pcb::track::cmp_tracks(&a, &b));
    }
    let mut drc = DrcBoard::new(file, board, project.cloned());
    if codes.is_none_or(|codes| codes.contains(&DrcCode::StarvedThermal)) {
        drc.finish_connectivity();
    }
    for code in DrcCode::ALL {
        if codes.is_some_and(|codes| !codes.contains(&code)) {
            drc.design.set_severity(code, Severity::Ignore);
        }
    }
    let fills_are_stale = drc.board.zones.iter().enumerate().map(|(index, zone)| !zone.is_rule_area && !filled.contains(&(index as u32))).collect();
    let mut expr = drc.expr_board();
    expr.hide_zones(fills_are_stale);
    let mut checker = match rules {
        Some(rules) => drc.engine_with_rules(&expr, rules.text.as_deref(), &rules.name),
        None => drc.engine(&expr),
    };
    checker.report_every_error();
    checker.skip_ignored_providers();
    let options = RunOptions { units: EdaUnits::Mm, report_all_track_errors: true, test_footprints: false };
    let reporter = job.reporter_until(Stop::Finish);
    let mut found = run_tests(&checker, &expr, &drc.state, options, Some(&reporter));
    if job.stop() != Stop::Run {
        return Vec::new();
    }
    let board_marker = drc.state.board_uuid;
    for violation in &mut found {
        violation.items.retain(|&item| item != board_marker);
    }
    found.into_iter().filter(|violation| codes.is_none_or(|codes| codes.contains(&violation.code))).collect()
}

pub(super) fn new_items(log: &[Entry]) -> HashSet<Kiid> {
    log.iter().flat_map(|entry| &entry.changes).filter_map(written).map(BoardTrack::uuid).collect()
}

pub(super) fn board_with(base_board: &Board, log: &[Entry]) -> Board {
    let mut board = base_board.clone();
    for entry in log {
        apply_to_board(&mut board, &entry.changes);
    }
    board
}

fn names(entry: &Entry, items: &[Kiid]) -> bool {
    entry.changes.iter().filter_map(written).any(|item| items.contains(&item.uuid()))
}

fn first_prefix(len: usize, mut broken: impl FnMut(usize) -> bool) -> usize {
    let (mut whole, mut first) = (0, len);
    while first - whole > 1 {
        let middle = (whole + first) / 2;
        if broken(middle) {
            first = middle;
        } else {
            whole = middle;
        }
    }
    first
}

fn missing_connections(file: &Path, mut board: Board, zones: &[u32], rules: Option<&RulesText>, job: &Job) -> (BTreeMap<i32, usize>, Board) {
    match rules {
        Some(rules) => {
            fill_board_zones_subset_with_progress(&mut board, file, zones, &job.reporter_until(Stop::Finish), rules.text.as_deref(), &rules.name);
        }
        None => {
            fill_board_zones_subset(&mut board, file, zones);
        }
    }
    let mut missing = BTreeMap::new();
    if job.stop() != Stop::Run {
        return (missing, board);
    }
    for edge in ConnectivityData::build(&mut board).unconnected_edges() {
        *missing.entry(edge.net).or_insert(0) += 1;
    }
    (missing, board)
}

type Identity = (DrcCode, Vec<Kiid>);

fn identity(violation: &Violation) -> Identity {
    let mut items = violation.items.clone();
    items.sort_unstable();
    (violation.code, items)
}

fn rule_name(violation: &Violation) -> Option<&str> {
    violation.rule.as_ref().map(|rule| rule.name.as_str())
}

struct After<'a> {
    log: &'a [Entry],
    board: Board,
    net_of: BTreeMap<Kiid, i32>,
    open: BTreeSet<i32>,
    routed: BTreeMap<i32, usize>,
    moved: BTreeMap<i32, usize>,
}

impl<'a> After<'a> {
    fn of(plan: &Plan, base_board: &Board, log: &'a [Entry]) -> After<'a> {
        let mut board = board_with(base_board, log);
        let mut routed: BTreeMap<i32, usize> = BTreeMap::new();
        let mut moved: BTreeMap<i32, usize> = BTreeMap::new();
        for (slot, entry) in log.iter().enumerate() {
            let own: BTreeSet<i32> = entry.of.iter().map(|&index| plan.connections[index].net).collect();
            for &net in &own {
                routed.entry(net).or_insert(slot);
            }
            for net in entry.changes.iter().filter_map(written).map(BoardTrack::net).filter(|net| !own.contains(net)) {
                moved.entry(net).or_insert(slot);
            }
        }
        let pads = board.footprints.iter().flat_map(|footprint| footprint.pads.iter()).map(|pad| (pad.uuid, pad.net));
        let net_of: BTreeMap<Kiid, i32> = board.tracks.iter().map(|track| (track.uuid(), track.net())).chain(pads).collect();
        let open = ConnectivityData::build(&mut board).unconnected_edges().iter().map(|edge| edge.net).collect();
        After { log, board, net_of, open, routed, moved }
    }

    fn nets(&self, violation: &Violation) -> BTreeSet<i32> {
        violation.items.iter().filter_map(|id| self.net_of.get(id)).copied().collect()
    }

    fn slot_of(&self, net: i32) -> Option<usize> {
        self.routed.get(&net).or_else(|| self.moved.get(&net)).copied()
    }

    fn outside_lengths(&self, before: &[Violation], found: &[Violation]) -> Vec<(usize, Breach)> {
        let had: BTreeSet<Identity> = before.iter().map(identity).collect();
        let mut refused = Vec::new();
        for violation in found.iter().filter(|violation| violation.code == DrcCode::LengthOutOfRange) {
            for net in self.nets(violation) {
                let Some(at) = self.slot_of(net) else { continue };
                if !self.routed.contains_key(&net) && had.contains(&identity(violation)) {
                    continue;
                }
                if !self.open.contains(&net) || violation.message.contains(" max length ") {
                    let reason = format!("the length rule cannot be met: {}", violation.message);
                    refused.push((at, Breach { reason, items: violation.items.clone(), remedy: Remedy::Refuse }));
                }
            }
        }
        refused
    }

    fn added(&self, file: &Path, project: Option<&ProjectFile>, rules: Option<&RulesText>, before: &[Violation], found: &[Violation]) -> Vec<(usize, Breach)> {
        let had: BTreeSet<Identity> = before.iter().map(identity).collect();
        let flagged: BTreeSet<(DrcCode, Option<&str>, i32)> = before.iter().flat_map(|violation| self.nets(violation).into_iter().map(move |net| (violation.code, rule_name(violation), net))).collect();
        let mut refused = Vec::new();
        for violation in found.iter().filter(|violation| violation.code != DrcCode::LengthOutOfRange && (MEASURED.contains(&violation.code) || PAIRED.contains(&violation.code))) {
            if had.contains(&identity(violation)) {
                continue;
            }
            let named = self.nets(violation);
            let few = violation.message.contains(" min count ");
            let still_unfinished = named.iter().all(|&net| self.open.contains(&net) && flagged.contains(&(violation.code, rule_name(violation), net)));
            if still_unfinished && !violation.message.contains(" max count ") {
                continue;
            }
            let targets = match violation.code {
                DrcCode::SkewOutOfRange => self.in_skew_rule(file, project, rules, rule_name(violation), &named),
                _ => named,
            };
            for net in targets {
                let Some(first) = self.slot_of(net) else { continue };
                if violation.code == DrcCode::ViaCountOutOfRange && few && self.open.contains(&net) {
                    continue;
                }
                let (at, remedy) = if violation.code == DrcCode::ViaCountOutOfRange && !few { (self.last_via(net).unwrap_or(first), Remedy::NoVias) } else { (first, Remedy::Refuse) };
                let reason = format!("the route would break a design rule: {}", violation.message);
                refused.push((at, Breach { reason, items: violation.items.clone(), remedy }));
            }
        }
        refused
    }

    fn last_via(&self, net: i32) -> Option<usize> {
        self.log.iter().rposition(|entry| entry.changes.iter().filter_map(written).any(|item| matches!(item, BoardTrack::Via(via) if via.net == net)))
    }

    fn in_skew_rule(&self, file: &Path, project: Option<&ProjectFile>, rules: Option<&RulesText>, rule: Option<&str>, named: &BTreeSet<i32>) -> BTreeSet<i32> {
        let mut board = self.board.clone();
        text_vars::set_project(&mut board, file);
        board.synchronize_properties();
        let drc = DrcBoard::new(file, board, project.cloned());
        let expr = drc.expr_board();
        let engine = match rules {
            Some(rules) => drc.engine_with_rules(&expr, rules.text.as_deref(), &rules.name),
            None => drc.engine(&expr),
        };
        expr.rebuild_from_to_cache();
        let within_pairs = engine.rules.iter().filter(|found| Some(found.name.as_str()) == rule).filter_map(|found| found.find_constraint(DrcConstraintType::Skew)).any(|skew| skew.options() >> ConstraintOption::SkewWithinDiffPairs as u8 & 1 == 1);
        if within_pairs {
            let partners = named.iter().filter_map(|&net| {
                let (polarity, partner, _) = match_dp_suffix(&drc.board.nets[net as usize]);
                (polarity != 0).then(|| drc.board.find_net_by_name(&partner)).flatten()
            });
            return named.iter().copied().chain(partners).collect();
        }
        let mut members = named.clone();
        let copper = Lset::all_cu_mask(drc.board.copper_layer_count);
        for_each_geometry_item(&expr, &[PCB_TRACE_T, PCB_ARC_T, PCB_VIA_T, PCB_PAD_T], copper, &mut |item| {
            if let Some(net) = item.net(&drc.board).filter(|&net| self.slot_of(net).is_some() && !members.contains(&net)) {
                if matched_rules(&engine, &expr, item).iter().any(|&index| Some(engine.rules[index].name.as_str()) == rule) {
                    members.insert(net);
                }
            }
            true
        });
        members
    }
}

#[derive(Default, Serialize)]
pub(super) struct VerifyTiming {
    calls: usize,
    refills: usize,
    bisections: usize,
    island_cuts: usize,
    refill_s: f64,
    violations_s: f64,
    pours_s: f64,
    bisection_s: f64,
    pub(super) checkpoint_s: f64,
}

impl VerifyTiming {
    fn refill(&mut self, file: &Path, board: Board, zones: &[u32], rules: Option<&RulesText>, job:&Job) -> (BTreeMap<i32,usize>,Board) {
        let start = Instant::now();
        let result = missing_connections(file,board,zones,rules,job);
        if !zones.is_empty() {
            self.refills += 1;
            self.refill_s += start.elapsed().as_secs_f64();
        }
        result
    }
}

struct FilledNet {
    copper: Vec<BoardTrack>,
    missing: BTreeMap<i32, usize>,
}

#[derive(Default)]
pub(super) struct BaseFills {
    fills: BTreeMap<(Vec<u32>, Vec<Kiid>), FilledNet>,
    pub(super) timing: VerifyTiming,
    violations: Option<Vec<Violation>>,
    connectivity: BTreeMap<Vec<u32>, BTreeSet<FillIssue>>,
    refilled: bool,
}

impl BaseFills {
    pub(super) fn refilled(&self) -> bool {
        self.refilled
    }

    fn missing(&mut self, file: &Path, base_board: &Board, zones: &[u32], own: Vec<BoardTrack>, rules: Option<&RulesText>, job: &Job) -> &BTreeMap<i32, usize> {
        let mut ids: Vec<_> = own.iter().map(BoardTrack::uuid).collect();
        ids.sort_unstable();
        let cached = self.fills.entry((zones.to_vec(), ids));
        let mut compute = |copper: Vec<BoardTrack>| {
            let mut board = base_board.clone();
            board.tracks.extend_from_slice(&copper);
            FilledNet { copper, missing: self.timing.refill(file, board, zones, rules, job).0 }
        };
        let filled = match cached {
            std::collections::btree_map::Entry::Vacant(slot) => slot.insert(compute(own)),
            std::collections::btree_map::Entry::Occupied(slot) => {
                let filled = slot.into_mut();
                if filled.copper != own {
                    *filled = compute(own);
                }
                filled
            }
        };
        &filled.missing
    }
}

fn pours(zone: &Zone) -> bool {
    !zone.is_rule_area && zone.teardrop_type == TeardropType::None
}

struct Pours {
    cut: Vec<(i32, Vec<Kiid>)>,
    filled: Board,
    zones: Vec<u32>,
}

fn pours_of(file: &Path, base_board: &Board, log: &[Entry], fills: &mut BaseFills, rules: Option<&RulesText>, job: &Job) -> Option<Pours> {
    let new = new_items(log);
    let after = board_with(base_board, log);
    let laid: Vec<_> = after.tracks.iter().filter(|track| new.contains(&track.uuid())).map(|track| (track.clone(), track_bbox(&after, track))).collect();
    let near = |zone: &Zone| -> Vec<Kiid> {
        let mut area = zone_bbox(zone);
        area.inflate_by(FILL_REACH);
        laid.iter()
            .filter(|(track, bbox)| (track.net() != zone.net || matches!(track,BoardTrack::Via(_))) && area.intersects(bbox))
            .filter(|(track, _)| match track {
                BoardTrack::Track(track) => zone.layers.contains(track.layer),
                BoardTrack::Via(_) => true,
            })
            .map(|(track, _)| track.uuid())
            .collect()
    };
    let touched: Vec<(u32, Vec<Kiid>)> = base_board.zones.iter().enumerate().filter(|(_, zone)| pours(zone)).map(|(index, zone)| (index as u32, near(zone))).filter(|(_, items)| !items.is_empty()).collect();
    if touched.is_empty() {
        return None;
    }
    let mut zones: Vec<u32> = touched.iter().map(|&(zone, _)| zone).collect();
    loop {
        let above: Vec<u32> = base_board
            .zones
            .iter()
            .enumerate()
            .filter(|(index, zone)| pours(zone) && !zones.contains(&(*index as u32)))
            .filter(|(_, zone)| zones.iter().any(|&below| zone.priority > base_board.zones[below as usize].priority && zone_bbox(zone).intersects(&zone_bbox(&base_board.zones[below as usize]))))
            .map(|(index, _)| index as u32)
            .collect();
        if above.is_empty() {
            break;
        }
        zones.extend(above);
    }
    zones.sort_unstable();
    fills.refilled = true;
    let (is, filled) = fills.timing.refill(file, after, &zones, rules, job);
    let nets: BTreeSet<i32> = touched.iter().map(|&(zone, _)| base_board.zones[zone as usize].net).filter(|&net| net > 0).collect();
    let of = |counts: &BTreeMap<i32, usize>, net: i32| counts.get(&net).copied().unwrap_or(0);
    let cut = nets
        .into_iter()
        .filter(|&net| of(&is, net) > 0)
        .filter(|&net| {
            let own: Vec<BoardTrack> = laid.iter().filter(|(track, _)| track.net() == net).map(|(track, _)| (*track).clone()).collect();
            of(&is, net) > of(fills.missing(file, base_board, &zones, own, rules, job), net)
        })
        .map(|net| (net, touched.iter().filter(|&&(zone, _)| base_board.zones[zone as usize].net == net).flat_map(|(_, items)| items.iter().copied()).collect()))
        .collect();
    Some(Pours { cut, filled, zones })
}

type FillIssue = (Identity, Option<crate::pcb::layer::PcbLayerId>);

fn fill_issue(violation: &Violation) -> FillIssue {
    let layer = match violation.layer {
        MarkerLayer::Board(layer) => Some(layer),
        MarkerLayer::DrawingSheet => None,
    };
    (identity(violation), layer)
}

pub(super) fn check_retained(file: &Path, inputs: &RouterInputs, before: Board, after: &Board) -> Result<(), super::CommandError> {
    let job = Job::default();
    let zones: Vec<_> = before.zones.iter().enumerate().filter(|(_, zone)| !zone.is_rule_area).map(|(i, _)| i as u32).collect();
    let (missing, before) = missing_connections(file, before, &zones, inputs.rules(), &job);
    let mut remaining = missing;
    for edge in ConnectivityData::build(&mut after.clone()).unconnected_edges() {
        let count = remaining.entry(edge.net).or_default();
        if *count == 0 {
            return Err(super::CommandError::Refused(format!("Keeping this selection would disconnect {}", after.net_name(edge.net))));
        }
        *count -= 1;
    }
    let check = |board| violations(file, inputs.project_file(), inputs.rules(), board, None, &zones, &job);
    let mut allowed = BTreeMap::<FillIssue, usize>::new();
    for issue in check(before) {
        *allowed.entry(fill_issue(&issue)).or_default() += 1;
    }
    for issue in check(after.clone()) {
        if issue.code == DrcCode::UnconnectedItems {
            continue;
        }
        let count = allowed.entry(fill_issue(&issue)).or_default();
        if *count == 0 {
            return Err(super::CommandError::Refused(format!("Keeping this selection would add a design rule violation: {}", issue.code.title())));
        }
        *count -= 1;
    }
    Ok(())
}

fn length_breaches(plan: &Plan, inputs: &RouterInputs, log: &[Entry], board: &Board, job: &Job) -> Vec<(usize, Breach)> {
    let (file, project, rules) = (plan.file.as_path(), inputs.project_file(), inputs.rules());
    if !plan.windows.is_empty() && let Some(rules) = rules {
        let mut checked = BTreeSet::new();
        for (slot, entry) in log.iter().enumerate() {
            for track in entry.changes.iter().filter_map(written) {
                let net = track.net();
                let Some(windows) = plan.windows.get(&net) else { continue };
                if !checked.insert(net) || board.footprints.iter().flat_map(|f| f.pads.iter()).filter(|pad| pad.net == net).take(3).count() != 2 {
                    continue;
                }
                for window in windows {
                    if job.cancelled() {
                        return Vec::new();
                    }
                    let Some(length) = super::pcb_route_tune::measure(board, file, project, &rules.source(), net, window) else { continue };
                    let outside = window.max.filter(|&max| length > max).map(|max| ("at most", max)).or_else(|| {
                        window.min.filter(|&min| length < min && super::pcb_route_tune::open_edges(board, net) == 0).map(|min| ("at least", min))
                    });
                    if let Some((bound, limit)) = outside {
                        let reason = format!("the length rule cannot be met: '{}' requires {bound} {limit} nm, measured {length} nm", window.rule);
                        return vec![(slot, Breach { reason, items: vec![track.uuid()], remedy: Remedy::Refuse })];
                    }
                }
            }
        }
    }
    Vec::new()
}

fn fill_breaches(plan: &Plan, base: &Board, inputs: &RouterInputs, log: &[Entry], fills: &mut BaseFills, job: &Job, filled: Board, zones: &[u32]) -> Vec<(usize, Breach)> {
    let lengths = length_breaches(plan,inputs,log,&filled,job);
    if !lengths.is_empty() || job.cancelled() {
        return lengths;
    }
    let codes = [DrcCode::DanglingVia, DrcCode::StarvedThermal, DrcCode::SoldermaskBridge];
    let check = |board| violations(&plan.file, inputs.project_file(), inputs.rules(), board, Some(&codes), zones, job);
    let refill = |timing:&mut VerifyTiming, board| timing.refill(&plan.file, board, zones, inputs.rules(), job).1;
    let start = Instant::now();
    let mut found = check(filled);
    found.retain(|v| v.code != DrcCode::SoldermaskBridge || log.iter().any(|entry| names(entry, &v.items)));
    if found.iter().any(|v| v.code != DrcCode::SoldermaskBridge) {
        let before = fills.connectivity.entry(zones.to_vec()).or_insert_with(|| check(refill(&mut fills.timing, base.clone())).iter().map(fill_issue).collect());
        found.retain(|v| !before.contains(&fill_issue(v)));
    }
    fills.timing.violations_s += start.elapsed().as_secs_f64();
    let start = Instant::now();
    let mut prefixes = BTreeMap::<usize, BTreeSet<FillIssue>>::new();
    let mut refused = Vec::new();
    for violation in found {
        if job.stop() != Stop::Run {
            break;
        }
        if let Some(at) = log.iter().rposition(|entry| names(entry, &violation.items)) {
            let remedy = if violation.code == DrcCode::SoldermaskBridge { Remedy::Elsewhere } else { Remedy::Refuse };
            refused.push((at, Breach::of(violation, remedy)));
        } else {
            let issue = fill_issue(&violation);
            fills.timing.bisections += 1;
            let first = first_prefix(log.len(), |len| {
                job.stop() != Stop::Run || prefixes.entry(len).or_insert_with(|| check(refill(&mut fills.timing, board_with(base, &log[..len]))).iter().map(fill_issue).collect()).contains(&issue)
            });
            refused.push((first - 1, Breach::of(violation, Remedy::Refuse)));
        }
    }
    fills.timing.bisection_s += start.elapsed().as_secs_f64();
    refused
}

pub(super) fn breaches(plan: &Plan, base_board: &Board, inputs: &RouterInputs, log: &[Entry], fills: &mut BaseFills, job: &Job) -> Vec<(usize, Breach)> {
    fills.timing.calls += 1;
    let mut found = breaches_of(plan, base_board, inputs, log, fills, job);
    if found.is_empty() && job.stop() == Stop::Run && inputs.original_rules.is_some() {
        let original = inputs.with_board_rules();
        let mut baseline = BaseFills::default();
        found = breaches_of(plan, base_board, &original, log, &mut baseline, job);
    }
    if job.stop() != Stop::Run {
        return vec![(0, Breach { reason: String::new(), items: Vec::new(), remedy: Remedy::Discarded })];
    }
    found
}

fn breaches_of(plan: &Plan, base_board: &Board, inputs: &RouterInputs, log: &[Entry], fills: &mut BaseFills, job: &Job) -> Vec<(usize, Breach)> {
    let new = new_items(log);
    if new.is_empty() {
        return Vec::new();
    }
    let (file, project, rules) = (plan.file.as_path(), inputs.project_file(), inputs.rules());
    let of_new = |violation: &Violation| violation.items.iter().any(|id| new.contains(id));
    let attributed = |found: Vec<Violation>| -> Vec<(usize, Breach)> {
        found
            .into_iter()
            .filter_map(|violation| {
                let remedy = match violation.code {
                    DrcCode::DiffPairUncoupledLengthTooLong => Remedy::Refuse,
                    code if VIA_SIZES.contains(&code) => Remedy::NoVias,
                    _ => Remedy::Elsewhere,
                };
                Some((log.iter().rposition(|entry| names(entry, &violation.items))?, Breach::of(violation, remedy)))
            })
            .collect()
    };
    let codes: Vec<DrcCode> = PLACEMENT.iter().chain(&PAIRED).chain(&SIZES).chain(&MEASURED).copied().collect();
    let start = Instant::now();
    let board = board_with(base_board, log);
    let found = violations(file, project, rules, board, Some(&codes), &[], job);
    fills.timing.violations_s += start.elapsed().as_secs_f64();
    if job.stop() != Stop::Run {
        return Vec::new();
    }
    let placed: Vec<Violation> = found.iter().filter(|violation| (PLACEMENT.contains(&violation.code) || PAIRED.contains(&violation.code) || SIZES.contains(&violation.code)) && of_new(violation)).cloned().collect();
    if !placed.is_empty() {
        return attributed(placed);
    }
    if found.iter().any(|violation| MEASURED.contains(&violation.code) || PAIRED.contains(&violation.code)) {
        let between: Vec<DrcCode> = MEASURED.iter().chain(&PAIRED).copied().collect();
        let start = Instant::now();
        let before = fills.violations.get_or_insert_with(|| violations(file, project, rules, base_board.clone(), Some(&between), &[], job));
        fills.timing.violations_s += start.elapsed().as_secs_f64();
        let after = After::of(plan, base_board, log);
        let mut refused = after.outside_lengths(before, &found);
        refused.extend(after.added(file, project, rules, before, &found));
        if !refused.is_empty() {
            return refused;
        }
    }
    let start = Instant::now();
    let poured = pours_of(file, base_board, log, fills, rules, job);
    fills.timing.pours_s += start.elapsed().as_secs_f64();
    let Some(poured) = poured else {
        return fill_breaches(plan, base_board, inputs, log, fills, job, board_with(base_board, log), &[]);
    };
    if job.stop() != Stop::Run {
        return Vec::new();
    }
    if poured.cut.is_empty() {
        return fill_breaches(plan, base_board, inputs, log, fills, job, poured.filled, &poured.zones);
    }
    fills.timing.island_cuts += poured.cut.len();
    let mut cut_at: BTreeMap<usize, Vec<i32>> = BTreeMap::new();
    let start = Instant::now();
    let cuts = poured
        .cut
        .into_iter()
        .filter_map(|(net, items)| {
            fills.timing.bisections += 1;
            let first = first_prefix(log.len(), |len| job.stop() != Stop::Run || cut_at.entry(len).or_insert_with(|| pours_of(file, base_board, &log[..len], fills, rules, job).map_or_else(Vec::new, |poured| poured.cut.iter().map(|&(other, _)| other).collect())).contains(&net));
            let at = log[..first].iter().rposition(|entry| names(entry, &items))?;
            let reason = format!("PlaneSplit: the route would cut a zone of {} off from its net", base_board.nets[net as usize]);
            Some((at, Breach { reason, items, remedy: Remedy::Elsewhere }))
        })
        .collect();
    fills.timing.bisection_s += start.elapsed().as_secs_f64();
    cuts
}

pub(super) fn guaranteed_codes() -> BTreeSet<DrcCode> {
    PLACEMENT.iter().chain(&PAIRED).chain(&SIZES).chain(&MEASURED).copied().collect()
}

#[derive(Serialize)]
pub(super) struct Warning {
    code: &'static str,
    count: usize,
    at: [i32; 2],
    items: Vec<String>,
}

pub(super) fn warnings(plan: &Plan, base_board: &Board, inputs: &RouterInputs, log: &[Entry], fills: &mut BaseFills, job: &Job) -> Vec<Warning> {
    if new_items(log).is_empty() {
        return Vec::new();
    }
    let (file, project, rules) = (plan.file.as_path(), inputs.project_file(), inputs.rules());
    let (after, zones) = pours_of(file, base_board, log, fills, rules, job).map_or_else(|| (board_with(base_board, log), Vec::new()), |poured| (poured.filled, poured.zones));
    let before = fills.timing.refill(file, base_board.clone(), &zones, rules, job).1;
    let mut excess: BTreeMap<Identity, usize> = BTreeMap::new();
    for violation in violations(file, project, rules, before, None, &zones, job) {
        *excess.entry(identity(&violation)).or_insert(0) += 1;
    }
    let guaranteed = guaranteed_codes();
    let mut found: BTreeMap<DrcCode, Warning> = BTreeMap::new();
    for violation in violations(file, project, rules, after, None, &zones, job) {
        if violation.code == DrcCode::UnconnectedItems || guaranteed.contains(&violation.code) {
            continue;
        }
        if let Some(left) = excess.get_mut(&identity(&violation)).filter(|left| **left > 0) {
            *left -= 1;
            continue;
        }
        let warning = found.entry(violation.code).or_insert_with(|| Warning { code: violation.code.settings_key(), count: 0, at: [violation.position.x, violation.position.y], items: Vec::new() });
        warning.count += 1;
        for id in violation.items {
            let id = id.to_string();
            if !warning.items.contains(&id) {
                warning.items.push(id);
            }
        }
    }
    found.into_values().collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::core::design::DocId;
    use crate::core::job::Job;
    use crate::core::pcb_tests::{board, call};
    use crate::pcb::drc::code::DrcCode;

    use super::{missing_connections, violations};

    const ZONE: &str = "(zone (net \"GND\") (layer \"F.Cu\") (uuid \"eeeeeeee-0000-4000-8000-000000000402\") (hatch edge 0.5) (connect_pads yes (clearance 0.2)) (min_thickness 0.2) (filled_areas_thickness no) (fill yes (thermal_gap 0.3) (thermal_bridge_width 0.3)) (polygon (pts (xy 100 100) (xy 120 100) (xy 120 110) (xy 100 110)))) ";

    fn pad(index: u32, at: (f64, f64), net: &str) -> String {
        format!(
            "(footprint \"P\" (layer \"F.Cu\") (uuid \"eeeeeeee-0000-4000-8000-0000000001{index:02}\") (at {} {}) \
             (pad \"1\" smd rect (at 0 0) (size 1 1) (layers \"F.Cu\") (net \"{net}\") (uuid \"eeeeeeee-0000-4000-8000-0000000002{index:02}\"))) ",
            at.0, at.1
        )
    }

    fn segment(index: u32, a: (f64, f64), b: (f64, f64)) -> String {
        format!(
            "(segment (start {} {}) (end {} {}) (width 0.2) (layer \"F.Cu\") (net \"A\") (uuid \"eeeeeeee-0000-4000-8000-0000000003{index:02}\")) ",
            a.0, a.1, b.0, b.1
        )
    }

    #[test]
    fn zone_fill_uses_an_unsaved_clearance_rule() {
        let items = format!("{ZONE}{}", pad(1, (110.0, 105.0), "A"));
        let mut engine = board("verify-zone-fill", &items);
        engine.apply_batch(&[call("drc_rules.set", json!({"text": "(version 1)\n(rule \"wide\" (constraint clearance (min 2mm)))\n"}))]).unwrap();
        engine.apply_batch(&[call("zone.fill", json!({}))]).unwrap();
        let zone = &engine.design().pcb().zones[0];
        let fill = zone.fills.values().next().expect("the zone filled on its layer");
        assert!(!fill.outlines.is_empty());
        let near = fill
            .outlines
            .iter()
            .flat_map(|chain| &chain.points)
            .map(|point| {
                let dx = (point.x - 110_000_000).abs().saturating_sub(500_000) as f64;
                let dy = (point.y - 105_000_000).abs().saturating_sub(500_000) as f64;
                dx.hypot(dy) as i32
            })
            .min()
            .unwrap();
        assert!(near >= 1_900_000, "the fill came within {near} nm of the foreign pad");
    }

    #[test]
    fn verification_fill_uses_an_unsaved_clearance_rule() {
        let items = format!("{ZONE}{}{}{}", pad(1, (103.0, 105.0), "GND"), pad(2, (117.0, 105.0), "GND"), segment(3, (110.0, 100.0), (110.0, 108.0)));
        let mut engine = board("verify-missing-connections", &items);
        engine.apply_batch(&[call("drc_rules.set", json!({"text": "(version 1)\n(rule \"wide\" (constraint clearance (min 5mm)))\n"}))]).unwrap();
        let file = engine.design().file(DocId::Board).to_path_buf();
        let rules = engine.design().rules_source().to_owned();
        let (missing, _) = missing_connections(&file, engine.design().pcb().clone(), &[0], Some(&rules), &Job::default());
        let gnd = engine.design().pcb().nets.iter().position(|net| net == "GND").unwrap() as i32;
        assert!(missing.get(&gnd).copied().unwrap_or(0) >= 1, "GND still connects around the track: {missing:?}");
    }

    #[test]
    fn verification_drc_uses_an_unsaved_length_rule() {
        let items = format!("{}{}{}", pad(1, (100.0, 105.0), "A"), pad(2, (125.0, 105.0), "A"), segment(3, (100.0, 105.0), (125.0, 105.0)));
        let mut engine = board("verify-length", &items);
        engine.apply_batch(&[call("drc_rules.set", json!({"text": "(version 1)\n(rule \"short\" (constraint length (max 10mm)))\n"}))]).unwrap();
        let file = engine.design().file(DocId::Board).to_path_buf();
        let rules = engine.design().rules_source().to_owned();
        let found = violations(&file, None, Some(&rules), engine.design().pcb().clone(), Some(&[DrcCode::LengthOutOfRange]), &[], &Job::default());
        assert!(found.iter().any(|violation| violation.code == DrcCode::LengthOutOfRange), "{:?}", found.iter().map(|violation| violation.code).collect::<Vec<_>>());
    }
}
