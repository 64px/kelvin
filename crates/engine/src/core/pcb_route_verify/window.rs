use crate::ax::Names;
use crate::ax::region::{Region, RuleReach, board_reach, frame};
use crate::geom::box2::Box2I;
use crate::pcb::drc::cache::max_clearance_value;
use crate::pcb::drc::code::DrcCode;
use crate::pcb::drc::job::DrcBoard;
use crate::pcb::drc::report::{MarkerLayer, Violation};
use crate::pcb::layer::Lset;
use crate::pcb::track::BoardTrack;

use super::{Board, Job, RouterInputs, violations};

const WHOLE_BOARD: &[DrcCode] = &[
    DrcCode::LengthOutOfRange,
    DrcCode::SkewOutOfRange,
    DrcCode::ViaCountOutOfRange,
    DrcCode::UnconnectedItems,
    DrcCode::DanglingTrack,
    DrcCode::DanglingVia,
    DrcCode::ConnectionWidth,
    DrcCode::StarvedThermal,
    DrcCode::IsolatedCopper,
    DrcCode::Creepage,
    DrcCode::CopperSliver,
    DrcCode::DiffPairGapOutOfRange,
    DrcCode::DiffPairUncoupledLengthTooLong,
    DrcCode::SchematicParity,
    DrcCode::SchematicFieldsParity,
    DrcCode::MissingFootprint,
    DrcCode::DuplicateFootprint,
    DrcCode::ExtraFootprint,
    DrcCode::NetConflict,
    DrcCode::AssertionFailure,
];

pub(in crate::core) struct Window<'a> {
    board: &'a Board,
    inputs: &'a RouterInputs,
    names: Names,
    reach: RuleReach,
    halo: i32,
}

pub(in crate::core) struct WindowResult {
    pub(in crate::core) violations: Vec<Violation>,
    pub(in crate::core) undecided: Vec<DrcCode>,
    pub(in crate::core) stale_zones: Vec<u32>,
}

impl<'a> Window<'a> {
    pub(in crate::core) fn new(board: &'a Board, inputs: &'a RouterInputs) -> Self {
        let drc = DrcBoard::new(inputs.board_file(), board.clone(), inputs.project_file().cloned());
        let expr = drc.expr_board();
        let engine = match inputs.rules() {
            Some(rules) => drc.engine_with_rules(&expr, rules.text.as_deref(), &rules.name),
            None => drc.engine(&expr),
        };
        let reach = RuleReach::of(inputs.rules().and_then(|rules| rules.text.as_deref()));
        let clearance = max_clearance_value(&engine, &expr).max(board_reach(board));
        let width = board
            .tracks
            .iter()
            .map(|track| match track {
                BoardTrack::Track(track) => track.width,
                BoardTrack::Via(via) => via.padstack.unique_layers().into_iter().map(|layer| via.width(layer)).max().unwrap_or_default(),
            })
            .max()
            .unwrap_or_default();
        let halo = clearance.saturating_add(width).saturating_add(2 * board.design.max_error);
        Self { board, inputs, names: Names::default(), reach, halo }
    }

    pub(in crate::core) fn check_window(&self, rect: Box2I, layers: Lset, codes: &[DrcCode], job: &Job) -> WindowResult {
        let (undecided, local): (Vec<_>, Vec<_>) = codes.iter().copied().partition(|code| WHOLE_BOARD.contains(code) || !self.reach.local);
        let mut result = WindowResult { violations: Vec::new(), undecided, stale_zones: Vec::new() };
        if local.is_empty() {
            return result;
        }
        let region = Region::of_boxes(vec![rect]);
        let members = region.members(self.board, &self.reach.named(self.board), &self.names, self.halo);
        let mut board = region.build(self.board, &frame(self.board), &members);
        let mut filled = Vec::new();
        let mut index = 0;
        let mut kept = 0;
        board.zones.retain(|zone| {
            let original = index;
            index += 1;
            if members.hidden[original] {
                return false;
            }
            if zone.is_filled {
                filled.push(kept);
            } else if !zone.is_rule_area {
                result.stale_zones.push(original as u32);
            }
            kept += 1;
            true
        });
        board.zone_triangulations = Default::default();
        let found = violations(self.inputs.board_file(), self.inputs.project_file(), self.inputs.rules(), board, Some(&local), &filled, job);
        if job.cancelled() {
            result.undecided.extend(local);
            return result;
        }
        result.violations = found
            .into_iter()
            .filter(|v| {
                rect.contains(v.position)
                    && match v.layer {
                        MarkerLayer::Board(layer) => layer.0 < 0 || layers.contains(layer),
                        MarkerLayer::DrawingSheet => true,
                    }
            })
            .collect();
        result
    }
}

#[cfg(test)]
mod tests;
