use std::collections::{BTreeSet, HashSet};
use std::path::PathBuf;
use std::sync::Arc;

use serde_json::Value;

use super::args::{ArgDef, ArgKind, Args};
use super::commands::CommandDef;
use super::commit::Commit;
use super::design::DocId;
use super::job::Job;
use super::pcb_route::RouterInputs;
use super::pcb_route_auto::{AUTOROUTE, Plan, Routed, RoutedNet, keep, route};
use super::pcb_route_close::read_spec;
use super::pcb_route_plan::describe;
use super::{CommandError, Engine, Stamp};
use crate::kiid::Kiid;
use crate::pcb::board::Board;
use crate::progress_reporter::ProgressReporter;
use crate::pcb::track::BoardTrack;

pub struct AutorouteInput {
    args: Args,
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
        Ok(AutorouteInput { args, file: self.design().file(DocId::Board).to_path_buf(), board: board.clone(), inputs: RouterInputs::of(self.design(), self.project.as_ref(), None, None), of: self.stamp() })
    }

    pub fn hand_over_autorouted(&mut self, done: Autorouted) -> bool {
        let current = done.of == self.stamp();
        if current {
            self.pending_autoroute = Some(done.routed);
        }
        current
    }
}

impl Autorouted {
    pub fn output(&self) -> &Value {
        &self.routed.output
    }

    pub fn entries(&self) -> &[RoutedNet] {
        &self.routed.entries
    }

    pub fn shoved(&self) -> bool {
        self.routed.shoved
    }
}

impl AutorouteInput {
    pub fn describe(&self) -> Result<Value, CommandError> {
        let plan = Plan::read(&self.board, &self.file, &self.args)?;
        let job = Job::default();
        let mut spec = read_spec(&plan, &self.board, &self.inputs, Some(&job));
        Ok(describe(&self.board, &plan, &mut spec))
    }

    pub fn run(self, job: &Job) -> Result<Autorouted, CommandError> {
        let plan = Plan::read(&self.board, &self.file, &self.args)?;
        let (routed, _) = route(&plan, &self.board, &self.inputs, None, job)?;
        Ok(Autorouted { routed, of: self.of })
    }
}

pub(super) const MERGE_AUTOROUTED: CommandDef = CommandDef {
    name: "board.merge_autorouted",
    effects: &[],
    title: "Autoroute",
    description: "Internal: puts the tracks that a background autoroute made (`Engine::hand_over_autorouted`) into the board as one undo step. It fails without them. With `nets`, only the routes of those nets are put on the board; a run that moved existing tracks refuses a part.",
    args: &[ArgDef::new("nets", ArgKind::Texts, "Net names to keep: only the routes of these nets are put on the board. Without it, or with every net of the run, the whole run is kept.")],
    kicad_actions: &[],
    run: merge_autorouted,
};

fn merge_autorouted(commit: &mut Commit, args: &Args) -> Result<(), CommandError> {
    let Some(pending) = commit.pending_autoroute() else {
        return Err(CommandError::Refused("no autoroute result waits".to_string()));
    };
    let stale = !pending.changes.is_empty() && commit.design().pcb().zones.iter().any(|zone| zone.is_filled && !zone.is_rule_area);
    let chosen: Option<BTreeSet<&str>> = args.opt_texts("nets").map(|names| names.iter().map(String::as_str).collect());
    let keep_all = chosen.as_ref().is_none_or(|chosen| pending.entries.iter().all(|entry| chosen.contains(entry.net_name.as_str())));
    if !keep_all && pending.shoved {
        return Err(CommandError::Refused("A run that moved existing tracks is kept or discarded as a whole.".to_string()));
    }
    let mut routed = commit.take_pending_autoroute().expect("the pending result was just seen");
    if let Some(chosen) = &chosen
        && !keep_all
    {
        routed.changes = routed.entries.iter().filter(|entry| chosen.contains(entry.net_name.as_str())).flat_map(|entry| entry.changes.iter().cloned()).collect();
    }
    keep(commit, routed)?;
    if stale {
        return super::commands::fill_zones(commit, ProgressReporter::new(1));
    }
    Ok(())
}
