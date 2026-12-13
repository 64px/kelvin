use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;

use serde_json::Value;

use super::args::Args;
use super::commands::CommandDef;
use super::commit::Commit;
use super::design::DocId;
use super::job::Job;
use super::pcb_route::RouterInputs;
use super::pcb_route_auto::{AUTOROUTE, Plan, Routed, keep, route};
use super::{CommandError, Engine, Stamp};
use crate::kiid::Kiid;
use crate::pcb::board::Board;
use crate::progress_reporter::ProgressReporter;
use crate::pcb::track::BoardTrack;
use crate::router::pns_kicad_iface::BoardChange;

pub struct AutorouteInput {
    args: Args,
    intent: Option<Arc<super::pcb_route_intent::DesignIntent>>,
    file: PathBuf,
    board: Arc<Board>,
    inputs: RouterInputs,
    of: Stamp,
}

pub struct Autorouted {
    routed: Routed,
    of: Stamp,
}

impl Engine {
    pub fn routable_items(&self, ids: &[Kiid]) -> Vec<Kiid> {
        let Some((_, board)) = &self.design().board else { return Vec::new() };
        let pads = board.footprints.iter().flat_map(|footprint| std::iter::once(footprint.uuid).chain(footprint.pads.iter().map(|pad| pad.uuid)));
        let known: HashSet<Kiid> = pads.chain(board.tracks.iter().map(BoardTrack::uuid)).collect();
        ids.iter().copied().filter(|id| known.contains(id)).collect()
    }

    pub fn autoroute_input(&self, args: &Value) -> Result<AutorouteInput, CommandError> {
        let args = Args::parse(AUTOROUTE.args, args)?;
        let Some((_, board)) = &self.design().board else {
            return Err(CommandError::Refused("the design has no board".to_string()));
        };
        let mut inputs = RouterInputs::of(self.design(), self.project.as_ref(), None, None);
        let intent = super::pcb_route_intent::DesignIntent::read(self.design(), &inputs, &args)?;
        if let Some(intent) = &intent {
            inputs.add_clearance_rules(&intent.clearance_rules(&args)?);
        }
        Ok(AutorouteInput { args, intent, file: self.design().file(DocId::Board).to_path_buf(), board: board.clone(), inputs, of: self.stamp() })
    }

    pub fn hand_over_autorouted(&mut self, done: Autorouted) -> bool {
        let current = done.of == self.stamp();
        if current {
            self.pending_autoroute = Some(done.routed);
        }
        current
    }
}

impl AutorouteInput {
    pub fn run(self, job: &Job) -> Result<Autorouted, CommandError> {
        self.run_experiment(job, 0, 0, false, false)
    }

    pub fn run_experiment(self, job: &Job, direction: u8, turns: u8, shove_first: bool, force_rebuild: bool) -> Result<Autorouted, CommandError> {
        let (base, prepared) = super::pcb_route_auto::planes::prepare(&self.board, &self.inputs, job);
        let mut plan = Plan::read(&base, &self.file, &self.args)?;
        plan.experiment = super::pcb_route_field::Experiment { direction: direction.into(), turns: turns.into(), shove_first, force_rebuild };
        plan.prepared = prepared;
        plan.set_intent(&base, self.intent);
        let (routed, _) = route(&plan, &base, &self.inputs, None, job)?;
        Ok(Autorouted { routed, of: self.of })
    }
}

pub(super) const MERGE_AUTOROUTED: CommandDef = CommandDef {
    name: "board.merge_autorouted",
    effects: &[],
    title: "Autoroute",
    description: "Internal: puts the tracks that a background autoroute made (`Engine::hand_over_autorouted`) into the board as one undo step. It fails without them.",
    args: &[],
    kicad_actions: &[],
    run: merge_autorouted,
};

fn merge_autorouted(commit: &mut Commit, _args: &Args) -> Result<(), CommandError> {
    let routed = commit.take_pending_autoroute().ok_or_else(|| CommandError::Refused("no autoroute result waits".to_string()))?;
    let stale = !routed.changes.is_empty() && commit.design().pcb().zones.iter().any(|zone| !zone.is_rule_area);
    keep(commit, routed)?;
    if stale {
        return super::commands::fill_zones(commit, ProgressReporter::new(1));
    }
    Ok(())
}

pub(super) fn drop_stale(board: &Board, changes: &mut Vec<BoardChange>) -> Vec<String> {
    let mut known: HashSet<Kiid> = board.tracks.iter().map(BoardTrack::uuid).chain(board.footprints.iter().map(|footprint| footprint.uuid)).collect();
    let mut stale = Vec::new();
    changes.retain(|change| {
        let (id, found) = match change {
            BoardChange::Add { item, .. } => {
                known.insert(item.uuid());
                (item.uuid(), true)
            }
            BoardChange::Remove(uuid) => (*uuid, known.remove(uuid)),
            BoardChange::Modify(item) => (item.uuid(), known.contains(&item.uuid())),
            BoardChange::MoveFootprint { uuid, .. } => (*uuid, known.contains(uuid)),
        };
        if !found {
            stale.push(id.to_string());
        }
        found
    });
    stale
}
