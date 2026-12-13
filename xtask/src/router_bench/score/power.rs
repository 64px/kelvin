use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap};

use kelvin_engine::ax::pad_label;
use kelvin_engine::core::Engine;
use kelvin_engine::geom::V2;
use kelvin_engine::pcb::board::Board;
use kelvin_engine::pcb::layer::PcbLayerId;
use kelvin_engine::pcb::net_settings::NetSettings;
use kelvin_engine::pcb::pad::Pad;
use kelvin_engine::pcb::track::{BoardTrack, Track, Via};
use serde_json::{Value, json};

use super::{track_length, via_layers};

type Node = (i32, i32, PcbLayerId);
type Copper = BTreeMap<Node, Vec<(Node, u64)>>;

fn graph(board: &Board, net: i32) -> Copper {
    let mut paths = Copper::new();
    let mut link = |a, b, length| {
        paths.entry(a).or_default().push((b, length));
        paths.entry(b).or_default().push((a, length));
    };
    for item in board.tracks.iter().filter(|item| item.net() == net) {
        match item {
            BoardTrack::Track(t) => link((t.start.x, t.start.y, t.layer), (t.end.x, t.end.y, t.layer), track_length(item).round() as u64),
            BoardTrack::Via(v) => {
                for l in via_layers(board, item).windows(2) {
                    link((v.pos.x, v.pos.y, l[0]), (v.pos.x, v.pos.y, l[1]), 0);
                }
            }
        }
    }
    paths
}

fn path(paths: &Copper, source: &Pad, target: &Pad, error: i32) -> Option<f64> {
    let on = |pad: &Pad, (x, y, layer): Node| pad.is_on_layer(layer) && pad.hit_test(V2::new(x, y), 0, error);
    let mut open: BinaryHeap<_> = paths.keys().filter(|&&node| on(source, node)).map(|&node| Reverse((0_u64, node))).collect();
    let mut seen = BTreeSet::new();
    while let Some(Reverse((length, node))) = open.pop() {
        if !seen.insert(node) {
            continue;
        }
        if on(target, node) {
            return Some(length as f64);
        }
        for &(next, cost) in &paths[&node] {
            if !seen.contains(&next) {
                open.push(Reverse((length + cost, next)));
            }
        }
    }
    None
}

fn plane_sites(board: &Board, net: i32) -> Vec<V2> {
    let fills: Vec<_> = board
        .zones
        .iter()
        .filter(|zone| zone.net == net && zone.is_filled && !zone.is_rule_area)
        .flat_map(|z| z.fills.keys().map(|&layer| (layer, z.fill_poly_set(layer))))
        .collect();
    board
        .tracks
        .iter()
        .filter_map(|item| {
            let BoardTrack::Via(v) = item else { return None };
            (v.net == net && fills.iter().any(|(layer, fill)| v.is_on_layer(*layer, board) && fill.contains(v.pos, -1, 0, false))).then_some(v.pos)
        })
        .collect()
}

fn loops(board: &Board, pairs: &[Value], nets: Option<&BTreeSet<i32>>, out: &mut BTreeMap<&'static str, f64>) {
    let mut pads = BTreeMap::new();
    for fp in &board.footprints {
        for (i, pad) in fp.pads.iter().enumerate() {
            pads.entry(pad_label(fp, i)).and_modify(|entry| *entry = None).or_insert(Some((fp, pad)));
        }
    }
    let find = |v: &Value| pads.get(v.as_str()?).copied().flatten();
    let mut paths = BTreeMap::new();
    let mut sites = BTreeMap::new();
    let mut samples = Vec::new();
    let mut eligible = 0;
    for pair in pairs {
        let Some(net) = pair["rail"].as_str().and_then(|name| board.find_net_by_name(name)) else { continue };
        if nets.is_some_and(|nets| !nets.contains(&net)) {
            continue;
        }
        eligible += 1;
        let Some((_, ic)) = find(&pair["ic_pad"]) else { continue };
        let Some((cap, rail)) = find(&pair["cap_pad"]) else { continue };
        let Some(ground) = cap.pads.iter().find(|p| p.net != rail.net && pair["ground"] == board.net_name(p.net)) else { continue };
        let Some(copper) = path(paths.entry(net).or_insert_with(|| graph(board, net)), ic, rail, board.design.max_error) else { continue };
        let mut distance = |pad: &Pad| sites.entry(pad.net).or_insert_with(|| plane_sites(board, pad.net)).iter().map(|p| (*p - pad.pos).euclidean_norm()).min();
        if let (Some(a), Some(b)) = (distance(rail), distance(ground)) {
            samples.push((copper + f64::from(a) + f64::from(b)) / 1e6);
        }
    }
    out.insert("decap_pairs", eligible as f64);
    out.insert("decap_loops_measured", samples.len() as f64);
    if !samples.is_empty() {
        samples.sort_by(f64::total_cmp);
        out.insert("decap_loop_mm_median", crate::route_bench::percentile(&samples, 0.5));
    }
}

fn pad_limited(board: &Board, track: &Track, preferred: i32, length: f64) -> bool {
    board.footprints.iter().any(|fp| {
        fp.pads.iter().any(|pad| {
            if pad.net != track.net || !pad.is_on_layer(track.layer) || (pad.pos != track.start && pad.pos != track.end) {
                return false;
            }
            let size = pad.size(track.layer);
            let pitch = fp.pads.iter().filter(|other| other.pos != pad.pos).map(|other| (other.pos - pad.pos).euclidean_norm()).min().unwrap_or(1_200_000);
            size.x.min(size.y) < preferred && track.width >= size.x.min(size.y) && length <= 2.0 * f64::from(pitch) + 1.0
        })
    })
}

fn array_ok(via: &Via, others: &[&Via], wanted: usize, gap: i32) -> bool {
    let diameter = via.width(kelvin_engine::pcb::layer::F_CU);
    let pitch = diameter.saturating_add(gap);
    let mut group = vec![via.pos];
    let mut index = 0;
    while index < group.len() && group.len() < wanted {
        for &other in others {
            if !group.contains(&other.pos) && other.padstack == via.padstack && (other.pos - group[index]).euclidean_norm() <= pitch.saturating_add(1) {
                group.push(other.pos);
            }
        }
        index += 1;
    }
    group.len() >= wanted
}

pub(super) fn measure(engine: &Engine, nets: Option<&BTreeSet<i32>>, out: &mut BTreeMap<&'static str, f64>) -> Result<(), String> {
    let board = engine.design().pcb();
    let mut args = json!({"full":true});
    let mut pairs = Vec::new();
    let settings = NetSettings::load(engine.project.as_ref().map(|p| &p.file), &board.legacy);
    let mut rails = 0;
    let mut wide = 0;
    let mut jumps = 0;
    let mut arrays = 0;
    loop {
        let page = engine.query("board.autoroute_intent", &args).map_err(|e| e.to_string())?;
        for row in page["nets"].as_array().ok_or("intent has no net list")? {
            if !matches!(row["role"].as_str(), Some("power" | "ground" | "switch_node")) {
                continue;
            }
            let name = row["net"].as_str().ok_or("intent has no net name")?;
            let net = board.find_net_by_name(name).ok_or_else(|| format!("intent refers to absent net {name}"))?;
            if nets.is_some_and(|codes| !codes.contains(&net)) {
                continue;
            }
            let class = settings.effective_net_class(name);
            let mut widths = Vec::new();
            let mut length = 0.0;
            let mut good = 0.0;
            let mut vias = Vec::new();
            for item in board.tracks.iter().filter(|item| item.net() == net) {
                match item {
                    BoardTrack::Track(t) => {
                        let nm = track_length(item);
                        let preferred =
                            row["preferred_width_mm"][board.layer_name(t.layer)].as_f64().map_or(class.track_width.get(), |mm| (mm * 1e6).round() as i32);
                        widths.push(t.width);
                        if t.width < preferred && pad_limited(board, t, preferred, nm) {
                            continue;
                        }
                        length += nm;
                        if t.width >= preferred {
                            good += nm;
                        }
                    }
                    BoardTrack::Via(v) => vias.push(v),
                }
            }
            if !widths.is_empty() {
                widths.sort_unstable();
                rails += 1;
                wide += usize::from(widths[(widths.len() - 1) / 2] >= class.track_width.get() && good >= 0.8 * length);
            }
            let wanted = row["min_vias_per_jump"].as_u64().unwrap_or(1) as usize;
            if wanted > 1 {
                jumps += vias.len();
                arrays += vias.iter().filter(|v| array_ok(v, &vias, wanted, class.clearance.get())).count();
            }
        }
        pairs.extend(page["decoupling"].as_array().ok_or("intent has no capacitor list")?.iter().cloned());
        if page["next_cursor"].is_null() {
            break;
        }
        if args["cursor"] == page["next_cursor"] {
            return Err("intent cursor stalled".into());
        }
        args["cursor"] = page["next_cursor"].clone();
    }
    out.insert("power_nets_with_tracks", rails as f64);
    out.insert("power_vias_requiring_array", jumps as f64);
    if rails > 0 {
        out.insert("power_width_ok", wide as f64 / rails as f64);
    }
    if jumps > 0 {
        out.insert("power_vias_ok", arrays as f64 / jumps as f64);
    }
    loops(board, &pairs, nets, out);
    Ok(())
}
