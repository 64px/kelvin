use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;

use serde_json::Value;

use super::args::{ArgDef, ArgKind, Args};
use super::commands::CommandDef;
use super::commit::Commit;
use super::design::DocId;
use super::job::Job;
use super::pcb_route::RouterInputs;
use super::pcb_route_auto::{AUTOROUTE, Entry, Plan, Routed, RoutedNet, keep, route};
use super::pcb_route_close::read_spec;
use super::pcb_route_plan::describe;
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

pub(super) fn changes_by_net(plan: &Plan, base_board: &Board, log: Vec<Entry>) -> (Vec<BoardChange>, Vec<RoutedNet>) {
    let mut counts: BTreeMap<i32, usize> = BTreeMap::new();
    let mut order: Vec<i32> = Vec::new();
    for entry in &log {
        for &index in &entry.of {
            let net = plan.connections[index].net;
            let count = counts.entry(net).or_insert_with(|| {
                order.push(net);
                0
            });
            *count += 1;
        }
    }
    let changes: Vec<BoardChange> = log.into_iter().flat_map(|entry| entry.changes).collect();
    let mut net_of_item: HashMap<Kiid, i32> = base_board.tracks.iter().map(|item| (item.uuid(), item.net())).collect();
    let mut grouped: BTreeMap<i32, Vec<BoardChange>> = BTreeMap::new();
    for change in &changes {
        let net = match change {
            BoardChange::Add { item, .. } => {
                net_of_item.insert(item.uuid(), item.net());
                Some(item.net())
            }
            BoardChange::Modify(item) => Some(item.net()),
            BoardChange::Remove(uuid) => net_of_item.get(uuid).copied(),
            BoardChange::MoveFootprint { .. } => None,
        };
        if let Some(net) = net {
            grouped.entry(net).or_default().push(change.clone());
        }
    }
    let entries: Vec<RoutedNet> = order
        .iter()
        .map(|&net| RoutedNet { net, net_name: plan.net_names[net as usize].clone(), connections: counts[&net], changes: grouped.remove(&net).unwrap_or_default() })
        .collect();
    (changes, entries)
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
    fn prepare(&self, job: &Job) -> Result<(Board, Plan), CommandError> {
        let (base, prepared) = super::pcb_route_auto::planes::prepare(&self.board, &self.inputs, job);
        let mut plan = Plan::read(&base, &self.file, &self.args)?;
        plan.prepared = prepared;
        plan.set_intent(&base, self.intent.clone());
        Ok((base, plan))
    }

    pub fn describe(&self) -> Result<Value, CommandError> {
        let job = Job::default();
        let (base, plan) = self.prepare(&job)?;
        let mut spec = read_spec(&plan, &base, &self.inputs, Some(&job));
        Ok(describe(&base, &plan, &mut spec))
    }

    pub fn run(self, job: &Job) -> Result<Autorouted, CommandError> {
        self.run_experiment(job, 0, 0, false)
    }

    pub fn run_experiment(self, job: &Job, direction: u8, turns: u8, shove_first: bool) -> Result<Autorouted, CommandError> {
        let (base, mut plan) = self.prepare(job)?;
        plan.experiment = super::pcb_route_field::Experiment { direction: direction.into(), turns: turns.into(), shove_first };
        let (routed, _) = route(&plan, &base, &self.inputs, None, job)?;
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
    let mut routed = commit.take_pending_autoroute().ok_or_else(|| CommandError::Refused("no autoroute result waits".to_string()))?;
    let chosen: Option<BTreeSet<&str>> = args.opt_texts("nets").map(|names| names.iter().map(String::as_str).collect());
    let keep_all = chosen.as_ref().is_none_or(|chosen| routed.entries.iter().all(|entry| chosen.contains(entry.net_name.as_str())));
    if !keep_all && routed.shoved {
        return Err(CommandError::Refused("A run that moved existing tracks is kept or discarded as a whole.".to_string()));
    }
    if let Some(chosen) = &chosen
        && !keep_all
    {
        routed.changes = routed.entries.iter().filter(|entry| chosen.contains(entry.net_name.as_str())).flat_map(|entry| entry.changes.iter().cloned()).collect();
    }
    let stale = !routed.changes.is_empty() && commit.design().pcb().zones.iter().any(|zone| !zone.is_rule_area);
    keep(commit, routed)?;
    if stale {
        return super::commands::fill_zones(commit, ProgressReporter::new(1));
    }
    Ok(())
}
