use super::{BaseFills, Entry, Job, Plan, RouterInputs, Spec, breaches, settle};
use crate::core::pcb_route_limits::{CopperIds, replaced, written};
use crate::core::pcb_route_verify::{PLACEMENT, SIZES, board_with, window::Window};
use crate::geom::{V2, box2::Box2I, seg::Seg};
use crate::kiid::Kiid;
use crate::pcb::board::Board;
use crate::pcb::layer::PcbLayerId;
use crate::pcb::track::{BoardTrack, Track};
use crate::router::pns_kicad_iface::BoardChange;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

mod acute;
mod straighten;
mod vias;

struct Edit {
    pass: &'static str,
    remove: BTreeSet<Kiid>,
    tracks: Vec<Track>,
}

fn chains<'a>(board: &Board, tracks: &[&'a Track], net: i32) -> Vec<(Vec<&'a Track>, Vec<V2>)> {
    let key = |at: V2| (at.x, at.y);
    let mut fixed: BTreeSet<_> = board
        .footprints
        .iter()
        .flat_map(|f| &f.pads)
        .filter(|p| p.net == net)
        .map(|p| key(p.pos))
        .collect();
    let mut degree = BTreeMap::<_, usize>::new();
    for item in board.tracks.iter().filter(|item| item.net() == net) {
        match item {
            BoardTrack::Via(v) => {
                fixed.insert(key(v.pos));
            }
            BoardTrack::Track(t) => {
                for p in [t.start, t.end] {
                    *degree.entry(key(p)).or_default() += 1;
                }
            }
        }
    }
    let mut seen = BTreeSet::new();
    let mut runs = Vec::new();
    for &seed in tracks {
        if !seen.insert(seed.uuid) {
            continue;
        }
        let mut run = vec![seed];
        let mut points = vec![seed.start, seed.end];
        for _ in 0..2 {
            loop {
                let end = *points.last().unwrap();
                if fixed.contains(&key(end)) || degree.get(&key(end)) != Some(&2) {
                    break;
                }
                let Some(&next) = tracks
                    .iter()
                    .find(|t| t.layer == seed.layer && t.width == seed.width && (t.start == end || t.end == end) && !seen.contains(&t.uuid))
                else {
                    break;
                };
                seen.insert(next.uuid);
                run.push(next);
                points.push(if next.start == end { next.end } else { next.start });
            }
            points.reverse();
            run.reverse();
        }
        if points.first() != points.last() {
            runs.push((run, points));
        }
    }
    runs
}

fn edit(pass: &'static str, run: &[&Track], path: &[V2], layer: PcbLayerId) -> Edit {
    Edit {
        pass,
        remove: run.iter().map(|t| t.uuid).collect(),
        tracks: path
            .windows(2)
            .map(|p| Track {
                start: p[0],
                end: p[1],
                layer,
                ..run[0].clone()
            })
            .collect(),
    }
}

fn proposals(board: &Board, entry: &Entry, net: i32, pass: &str, held: &BTreeSet<Kiid>) -> Vec<Edit> {
    let mut tracks = Vec::new();
    let mut vias = Vec::new();
    for change in &entry.changes {
        let BoardChange::Add { item, group: None } = change else { continue };
        if held.contains(&item.uuid()) || item.net() != net {
            continue;
        }
        match item {
            BoardTrack::Track(t) if !t.locked && t.mid.is_none() => tracks.push(t),
            BoardTrack::Via(v) if !v.locked && !v.is_free => vias.push(v),
            _ => {}
        }
    }
    let mut edits = Vec::new();
    for (run, points) in chains(board, &tracks, net) {
        let layer = run[0].layer;
        match pass {
            "straighten" => {
                for p in straighten::candidates(board, net, &points) {
                    edits.push(edit("straighten", &run, &p, layer));
                }
            }
            "acute" => {
                if let Some(p) = acute::bevel(&points) {
                    edits.push(edit("acute", &run, &p, layer));
                }
            }
            "vias" => {
                if let Some(to) = vias::bridge(&run, &vias, &points, &tracks) {
                    let mut change = edit("vias", &run, &points, to);
                    change
                        .remove
                        .extend(vias.iter().filter(|v| v.pos == points[0] || Some(&v.pos) == points.last()).map(|v| v.uuid));
                    if change.remove.len() == run.len() + 2 {
                        edits.push(change);
                    }
                }
            }
            _ => {}
        }
    }
    edits
}

fn trial(board: &Board, inputs: &RouterInputs, edit: &Edit, entry: &Entry, ids: &mut CopperIds, job: &Job) -> Result<Entry, String> {
    let mut after = board.clone();
    let mut changed = entry.clone();
    after.tracks.retain(|t| !edit.remove.contains(&t.uuid()));
    changed.changes.retain(|c| written(c).is_none_or(|t| !edit.remove.contains(&t.uuid())));
    let mut area = Box2I::default();
    let mut added = BTreeSet::new();
    for track in &edit.tracks {
        let seg = Seg::new(track.start, track.end);
        if after.zones.iter().any(|z| {
            z.net != track.net
                && z.is_filled
                && z.fills.contains_key(&track.layer)
                && z.fill_poly_set(track.layer).collide_seg(&seg, track.width / 2, None, None)
        }) {
            return Err("foreign zone fill".into());
        }
        if after.tracks.iter().any(|t| {
            matches!(t, BoardTrack::Track(t) if t.net == track.net && track.layer == t.layer &&
            seg.intersect(&Seg::new(t.start,t.end),true,false).is_some())
        }) {
            return Err("same-net crossing".into());
        }
        area.merge_point(track.start);
        area.merge_point(track.end);
        let mut item = BoardTrack::Track(track.clone());
        ids.assign(&mut item);
        added.insert(item.uuid());
        after.tracks.push(item.clone());
        changed.changes.push(BoardChange::Add { item, group: None });
    }
    let codes: Vec<_> = PLACEMENT.into_iter().chain(SIZES).collect();
    let result = Window::new(&after, inputs).check_window(area.inflated_by(2_000_000), after.enabled_layers, &codes, job);
    if !result.undecided.is_empty() {
        return Err("local check cannot decide these rules".into());
    }
    if let Some(v) = result.violations.iter().find(|v| v.items.iter().any(|id| added.contains(id))) {
        return Err(v.code.title().to_string());
    }
    Ok(changed)
}

fn transitions(plan: &Plan, track: &Track) -> usize {
    let delta = track.end - track.start;
    let steps = i64::from(delta.euclidean_norm() / 100_000 + 1);
    let mut last = plan.map.reference(track.layer, track.start);
    let mut count = 0;
    for i in 1..=steps {
        let at = track.start + V2::new((i64::from(delta.x) * i / steps) as i32, (i64::from(delta.y) * i / steps) as i32);
        let next = plan.map.reference(track.layer, at);
        count += usize::from(next != last);
        last = next;
    }
    count
}

pub(super) fn run(plan: &Plan, base: &Board, inputs: &RouterInputs, log: &mut Vec<Entry>, spec: &Spec, fills: &mut BaseFills, job: &Job) -> (bool, Value) {
    let mut work = log.clone();
    let held = log.iter().flat_map(|e| &e.changes).filter_map(replaced).collect();
    let mut ids = CopperIds::new(base, log.iter().flat_map(|e| &e.changes));
    let mut board = board_with(base, log);
    let mut order = Vec::new();
    let mut skipped = BTreeSet::new();
    for (slot, entry) in log.iter().enumerate() {
        let [index] = entry.of[..] else { continue };
        let connection = &plan.connections[index];
        let net = connection.net;
        if spec.net(net).is_some_and(|n| n.skew.is_some() || !n.length.is_empty()) {
            skipped.insert(net);
            continue;
        }
        if !spec.net(net).is_some_and(|n| n.partner.is_some())
            && !super::planes::is_drop(connection)
            && !plan.net_intent(net).is_some_and(|i| i.protect || i.pair_mate.is_some() || i.vias() > 1)
        {
            order.push((net, slot));
        }
    }
    order.sort_unstable();
    let mut tried = BTreeMap::<_, usize>::new();
    let mut applied = BTreeMap::<_, usize>::new();
    let mut undone = Vec::new();
    let mut accepted = Vec::new();
    for (net, slot) in order {
        if job.cancelled() {
            return (false, Value::Null);
        }
        let name = base.net_name(net);
        for pass in ["straighten", "acute", "vias"] {
            let mut used = BTreeSet::new();
            for candidate in proposals(&board, &work[slot], net, pass, &held) {
                if job.cancelled() {
                    return (false, Value::Null);
                }
                if !candidate.remove.is_disjoint(&used) {
                    continue;
                }
                *tried.entry(candidate.pass).or_default() += 1;
                let old = board
                    .tracks
                    .iter()
                    .filter_map(|t| match t {
                        BoardTrack::Track(t) if candidate.remove.contains(&t.uuid) => Some(transitions(plan, t)),
                        _ => None,
                    })
                    .sum::<usize>();
                let result = if candidate.tracks.iter().map(|t| transitions(plan, t)).sum::<usize>() > old {
                    Err("additional plane crossing".to_string())
                } else {
                    trial(&board, inputs, &candidate, &work[slot], &mut ids, job)
                };
                match result {
                    Ok(entry) => {
                        used.extend(candidate.remove);
                        work[slot] = entry;
                        board = board_with(base, &work);
                        *applied.entry(pass).or_default() += 1;
                        accepted.push((net, pass));
                    }
                    Err(why) => undone.push(json!({"net":name,"pass":pass,"why":why})),
                }
            }
        }
    }
    let mut kept = false;
    if !accepted.is_empty() && !job.cancelled() {
        if breaches(plan, base, inputs, &work, fills, job).is_empty() {
            let check = settle(plan, base, inputs, &mut work, &mut BTreeMap::new(), job);
            if check.unjoined == 0 && check.dangling_removed == 0 && !job.cancelled() {
                *log = work;
                kept = true;
            }
        }
        if !kept {
            applied.clear();
            for (net, pass) in accepted {
                undone.push(json!({"net":base.net_name(net),"pass":pass,"why":"final board verification"}));
            }
        }
    }
    (kept, json!({"tried":tried,"applied":applied,"undone":undone,"skipped_length":skipped.len()}))
}
