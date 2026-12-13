use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;

use serde_json::{Value, json};

use super::args::{ArgDef, ArgKind, Args};
use super::commands::CommandDef;
use super::commit::Commit;
use super::design::DocId;
use super::job::Job;
use super::pcb_route::RouterInputs;
use super::pcb_route_auto::{AUTOROUTE, Entry, Plan, Routed, RoutedNet, route};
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

#[derive(Debug)]
pub struct Autorouted {
    pub(super) routed: Routed,
    pub(super) of: Stamp,
    pub(super) dry_run: bool,
}

impl Engine {
    pub fn routable_items(&self, ids: &[Kiid]) -> Vec<Kiid> {
        let Some((_, board)) = &self.design().board else { return Vec::new() };
        let pads = board.footprints.iter().flat_map(|footprint| std::iter::once(footprint.uuid).chain(footprint.pads.iter().map(|pad| pad.uuid)));
        let known: HashSet<Kiid> = pads.chain(board.tracks.iter().map(BoardTrack::uuid)).collect();
        ids.iter().copied().filter(|id| known.contains(id)).collect()
    }

    pub fn autoroute_input(&self, args: &Value) -> Result<AutorouteInput, CommandError> {
        let args = super::pcb_route_contract::parse(args)?;
        let Some((_, board)) = &self.design().board else {
            return Err(CommandError::Refused("the design has no board".to_string()));
        };
        let inputs = RouterInputs::of(self.design(), self.project.as_ref(), None, None);
        let intent = super::pcb_route_intent::DesignIntent::read(self.design(), &inputs, &args)?;
        Ok(AutorouteInput { args, intent, file: self.design().file(DocId::Board).to_path_buf(), board: board.clone(), inputs, of: self.stamp() })
    }

    pub fn take_back_autorouted(&mut self) -> Option<Autorouted> {
        let pending = self.pending_autoroute.as_ref()?;
        if pending.dry_run || pending.of != self.stamp() || Arc::strong_count(pending) != 1 {
            return None;
        }
        Arc::into_inner(self.pending_autoroute.take()?)
    }

    pub fn hand_over_autorouted(&mut self, done: Autorouted) -> bool {
        let current = done.of == self.stamp();
        if current {
            self.remember_route(done.output());
            self.pending_autoroute = Some(Arc::new(done));
        }
        current
    }
}

pub(super) fn changes_by_net(plan: &Plan, base_board: &Board, log: Vec<Entry>) -> (Vec<BoardChange>, Vec<RoutedNet>) {
    let mut counts: BTreeMap<i32, usize> = BTreeMap::new();
    let mut order: Vec<i32> = Vec::new();
    for entry in &log {
        if entry.of.is_empty() {
            for item in entry.changes.iter().filter_map(super::pcb_route_limits::written) {
                counts.entry(item.net()).or_insert_with(|| {
                    order.push(item.net());
                    0
                });
            }
        }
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
        super::pcb_route_repair::prepare(&self.board,&self.file,&self.args,&self.inputs,self.intent.clone(),job)
    }

    pub fn describe(&self) -> Result<Value, CommandError> {
        let job = Job::default();
        let (base, plan) = self.prepare(&job)?;
        let mut spec = read_spec(&plan, &base, &self.inputs, Some(&job));
        let mut output = describe(&base, &plan, &mut spec);
        output["preset"] = super::pcb_route_contract::preset(&self.args);
        Ok(output)
    }

    pub fn run(self, job: &Job) -> Result<Autorouted, CommandError> {
        self.run_experiment(job, 0, 0, false, false)
    }

    pub fn run_experiment(mut self, job: &Job, direction: u8, turns: u8, shove_first: bool, force_rebuild: bool) -> Result<Autorouted, CommandError> {
        if let Some(intent) = &self.intent {
            self.inputs.add_clearance_rules(&intent.clearance_rules(&self.args)?);
        }
        let (base, mut plan) = self.prepare(job)?;
        plan.experiment = super::pcb_route_field::Experiment { direction: direction.into(), turns: turns.into(), shove_first, force_rebuild };
        let (mut routed, _) = route(&plan, &base, &self.inputs, None, job)?;
        routed.output["preset"] = super::pcb_route_contract::preset(&self.args);
        Ok(Autorouted::new(routed, self.of, &self.board, &self.args, self.intent.as_deref()))
    }
}

pub(super) const MERGE_AUTOROUTED: CommandDef = CommandDef {
    name: "board.merge_autorouted",
    effects: &[],
    title: "Autoroute",
    description: "Internal: puts the tracks that a background autoroute made (`Engine::hand_over_autorouted`) into the board as one undo step. It fails without them. With `nets`, only the routes of those nets are put on the board; a run that allowed existing tracks to move cannot be kept in part.",
    args: &[ArgDef::new("nets", ArgKind::Texts, "Net names to keep: only the routes of these nets are put on the board. Without it, or with every net of the run, the whole run is kept.")],
    kicad_actions: &[],
    run: merge_autorouted,
};

pub(super) const AUTOROUTE_ACCEPT: CommandDef = CommandDef {
    name: "board.autoroute_accept",
    effects: &[],
    title: "Accept autoroute",
    description: "Apply a held autoroute as one undo step, discard it or keep a subset. keep_and_reroute returns the next call without starting it. Run this command on its own.",
    args: &[
        ArgDef::new("run_id", ArgKind::Text, "The run_id of the held autoroute.").required(),
        ArgDef::new("mode", ArgKind::Text, "Keep all, discard, or keep selected nets and whole routes inside a box.").values(&["all", "discard", "keep_and_reroute"]).default(r#""all""#),
        ArgDef::new("keep_nets", ArgKind::Texts, "Keep the routes of these nets."),
        ArgDef::new("keep_regions_mm", ArgKind::Json, "List of [x1,y1,x2,y2] boxes in mm. Keep a route if one box contains all its copper."),
    ],
    kicad_actions: &[],
    run: merge_autorouted,
};

impl Autorouted {
    fn new(mut routed: Routed, of: Stamp, board: &Board, args: &Args, intent: Option<&super::pcb_route_intent::DesignIntent>) -> Self {
        routed.output["run_id"] = run_id(board, args, intent, of.revision);
        routed.output["held"] = json!(true);
        Self { routed, of, dry_run: args.bool("dry_run") }
    }
}

pub(super) fn hold(commit: &mut Commit, routed: Routed, args: &Args, intent: Option<&super::pcb_route_intent::DesignIntent>) -> Result<(), CommandError> {
    let of = commit.route_stamp.clone().ok_or_else(|| CommandError::Refused("Run a dry autoroute on its own.".into()))?;
    let done = Autorouted::new(routed, of, commit.design().pcb(), args, intent);
    commit.output(done.output().clone());
    commit.pending_autoroute = Some(Arc::new(done));
    Ok(())
}

fn merge_autorouted(commit: &mut Commit, args: &Args) -> Result<(), CommandError> {
    let done = commit.pending_autoroute.take().ok_or_else(|| CommandError::Refused("no autoroute result waits".into()))?;
    if Some(&done.of) != commit.route_stamp.as_ref() {
        return Err(CommandError::Refused("the board changed since the run; run again".into()));
    }
    let accept = args.declares("run_id");
    if done.dry_run && !accept {
        return Err(CommandError::Refused("Use board.autoroute_accept with the run_id of this dry run.".into()));
    }
    let board = commit.design().pcb();
    let mask = super::pcb_route_protect::Protect::read(board, args)?;
    let names = if accept {
        if done.output()["run_id"] != args.text("run_id") {
            return Err(CommandError::Refused("run_id does not match the held autoroute".into()));
        }
        if args.text("mode") != "keep_and_reroute" && (args.opt_texts("keep_nets").is_some() || args.opt_json("keep_regions_mm").is_some()) {
            return Err(CommandError::Refused("Use keep_and_reroute to select nets or regions.".into()));
        }
        if args.text("mode") == "discard" {
            commit.output(json!({"discarded":true,"held":false}));
            return Ok(());
        }
        None
    } else {
        args.opt_texts("nets")
    };
    let selective = if accept { args.text("mode") == "keep_and_reroute" } else { names.is_some() };
    let selected: BTreeSet<_> = done.entries().iter()
        .filter(|entry| !selective || names.map_or_else(|| mask.selects(board, entry), |names| names.contains(&entry.net_name)))
        .map(|entry| entry.net).collect();
    let partial = selected.len() < done.entries().len();
    if selective && done.routed.repair.is_some() {
        return Err(CommandError::Refused("Keep or discard the whole repair.".into()));
    }
    if partial && done.shoved() {
        return Err(CommandError::Refused("You allowed existing tracks to move. Keep or discard the whole run.".into()));
    }
    let changes = if partial {
        done.entries().iter().filter(|entry| selected.contains(&entry.net)).flat_map(|entry| entry.changes.iter().cloned()).collect()
    } else {
        done.routed.changes.clone()
    };
    let mut routed = Routed { repair: done.routed.repair, changes, entries: Vec::new(), shoved: done.shoved(), output: done.output().clone() };
    if accept || partial {
        let mut kept = BTreeSet::new();
        let mut reroute = BTreeSet::new();
        for entry in done.entries() {
            if selected.contains(&entry.net) {
                kept.insert(&entry.net_name);
            } else {
                reroute.insert(entry.net_name.as_str());
            }
        }
        for field in ["failed", "not_tried"] {
            for row in done.output()[field].as_array().into_iter().flatten() {
                if let Some(net) = row["net"].as_str() {
                    reroute.insert(net);
                }
            }
        }
        routed.output = json!({"kept":kept,"reroute_nets":reroute,"held":false});
        if routed.repair.is_some() {
            routed.output["repair"] = done.output()["repair"].clone();
        }
        if !accept {
            for field in ["failed", "not_tried", "skipped"] {
                routed.output[field] = done.output()[field].clone();
            }
        }
        if !reroute.is_empty() {
            routed.output["next"] = json!(format!("board.autoroute {}",json!({"nets":reroute,"keep_nets":kept})));
        }
    } else if let Some(output) = routed.output.as_object_mut() {
        output.remove("held");
    }
    if routed.repair.is_some() {
        return super::pcb_route_repair::apply_repair(commit,routed);
    }
    let before = (partial && !routed.changes.is_empty()).then(|| board.clone());
    let stale = !routed.changes.is_empty() && board.zones.iter().any(|zone| !zone.is_rule_area);
    keep(commit, routed, accept || partial)?;
    if stale {
        super::commands::fill_zones(commit, ProgressReporter::new(1))?;
    }
    if let Some(before) = before {
        let inputs = RouterInputs::of(commit.design(), commit.project(), None, None);
        super::pcb_route_verify::check_retained(commit.design().file(DocId::Board), &inputs, before, commit.design().pcb())?;
    }
    Ok(())
}

fn drop_stale(board: &Board, changes: &mut Vec<BoardChange>) -> Vec<String> {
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

pub(super) fn keep(commit: &mut Commit, mut routed: Routed, strict: bool) -> Result<(), CommandError> {
    let stale = drop_stale(commit.design().pcb(), &mut routed.changes);
    if strict && !stale.is_empty() {
        return Err(CommandError::Refused("the board changed since the run; run again".into()));
    }
    if !stale.is_empty() {
        routed.output["not_applied"] = json!(stale);
    }
    super::pcb_route::apply(commit, routed.changes)?;
    commit.output(routed.output);
    Ok(())
}

pub(super) fn run_id(board: &Board, args: &Args, intent: Option<&super::pcb_route_intent::DesignIntent>, revision_number: u64) -> Value {
    use crate::project::backup::sha256_hex;
    let revision = intent.map_or("", |i| i.revision.as_str());
    let board_id = sha256_hex(crate::pcb::write_board(board).as_bytes());
    let mut canonical = BTreeMap::new();
    for def in AUTOROUTE.args {
        let key = def.name;
        let value = match def.kind {
            ArgKind::Bool => json!(args.bool(key)),
            ArgKind::Integer => json!(args.opt_int(key)),
            ArgKind::Ids => json!(args.opt_ids(key).map(|ids| ids.iter().map(Kiid::to_string).collect::<Vec<_>>())),
            ArgKind::Text => json!(args.opt_text(key)),
            ArgKind::Texts => json!(args.opt_texts(key)),
            ArgKind::Json => json!(args.opt_json(key)),
            _ => unreachable!("unsupported autoroute argument {key}"),
        };
        canonical.insert(key, value);
    }
    let key = json!([board_id, revision_number, canonical, revision]).to_string();
    json!(&sha256_hex(key.as_bytes())[..12])
}
