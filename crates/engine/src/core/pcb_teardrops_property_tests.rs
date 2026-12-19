use std::collections::BTreeMap;

use serde_json::json;

use super::pcb_tests::{board_with_project, call};
use super::*;
use crate::kiid::Kiid;
use crate::pcb::track::BoardTrack;

const SEED: u64 = 0x5eed_2026_1219;
const RUNS: u64 = 16;
const STEPS: usize = 80;

const PARAMETERS: &str = "(teardrops (best_length_ratio 0.5) (max_length 1) (best_width_ratio 1) (max_width 2) (curved_edges no) (filter_ratio 0.9) (enabled yes) (allow_two_segments yes) (prefer_zone_connections yes))";
const BAND_RULES: &str = "(version 1)\n(rule \"band\" (constraint edge_clearance (min 0.7mm)) (condition \"B.intersectsArea('Band')\"))\n";

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }

    fn below(&mut self, count: usize) -> usize {
        (self.next() % count as u64) as usize
    }

    fn chance(&mut self, percent: u64) -> bool {
        self.next() % 100 < percent
    }

    fn mm(&mut self, low: i32, high: i32) -> f64 {
        f64::from(low) + self.below((high - low + 1) as usize) as f64
    }
}

struct Run {
    engine: Engine,
    rng: Rng,
    next_id: u64,
    steps: usize,
    changed: usize,
    fillets: usize,
    ok: usize,
    failed: usize,
    seen_keys: Vec<Kiid>,
}

fn zone_text(run: &mut Run, layers: &str, body: &str, rect: (f64, f64, f64, f64)) -> String {
    let id = run.id();
    let (x, y, w, h) = rect;
    format!("(zone (net 0) (net_name \"\") (layers \"{layers}\") (uuid \"{id}\") {body} (polygon (pts (xy {x} {y}) (xy {} {y}) (xy {} {}) (xy {x} {}))))", x + w, x + w, y + h, y + h)
}

impl Run {
    fn id(&mut self) -> String {
        self.next_id += 1;
        format!("dddddddd-0000-4000-8000-{:012x}", self.next_id)
    }

    fn net(&mut self) -> &'static str {
        "N1"
    }

    fn teardrops(&mut self) -> &'static str {
        if self.rng.chance(75) { PARAMETERS } else { "" }
    }

    fn live(&self) -> Vec<Kiid> {
        let board = self.engine.design().pcb();
        let mut ids: Vec<Kiid> = board.tracks.iter().map(BoardTrack::uuid).collect();
        ids.extend(board.footprints.iter().map(|footprint| footprint.uuid));
        ids.extend(board.zones.iter().filter(|zone| !zone.is_teardrop_area()).map(|zone| zone.uuid));
        ids.extend(board.drawings.iter().map(|drawing| drawing.uuid()));
        ids
    }

    fn pick(&mut self) -> Option<Kiid> {
        let live = self.live();
        (!live.is_empty()).then(|| live[self.rng.below(live.len())])
    }

    fn lattice(&mut self) -> (f64, f64) {
        (self.rng.mm(8, 16), self.rng.mm(8, 16))
    }

    fn near_existing(&mut self) -> (f64, f64) {
        let board = self.engine.design().pcb();
        let mut points: Vec<(f64, f64)> = Vec::new();
        for track in &board.tracks {
            match track {
                BoardTrack::Track(track) => {
                    let (a, b) = ((track.start.x as f64 / 1e6, track.start.y as f64 / 1e6), (track.end.x as f64 / 1e6, track.end.y as f64 / 1e6));
                    points.push(a);
                    points.push(b);
                    if (a.1 - b.1).abs() < 1e-9 && (b.0 - a.0).abs() >= 2.0 {
                        points.push(((a.0 + b.0) / 2.0, a.1));
                    }
                    if (a.0 - b.0).abs() < 1e-9 && (b.1 - a.1).abs() >= 2.0 {
                        points.push((a.0, (a.1 + b.1) / 2.0));
                    }
                }
                BoardTrack::Via(via) => points.push((via.pos.x as f64 / 1e6, via.pos.y as f64 / 1e6)),
            }
        }
        for footprint in &board.footprints {
            points.push((footprint.pos.x as f64 / 1e6, footprint.pos.y as f64 / 1e6));
        }
        if points.is_empty() {
            return self.lattice();
        }
        let (x, y) = points[self.rng.below(points.len())];
        (x.round().max(1.0).min(30.0), y.round().max(1.0).min(30.0))
    }

    fn beside_existing(&mut self) -> (f64, f64) {
        let (x, y) = self.near_existing();
        let jitter = |rng: &mut Rng| [-0.9, -0.6, -0.3, 0.0, 0.3, 0.6, 0.9][rng.below(7)];
        (x + jitter(&mut self.rng), y + jitter(&mut self.rng))
    }

    fn overlaps_a_track(&self, from: (f64, f64), to: (f64, f64), ignore: Option<Kiid>) -> bool {
        let board = self.engine.design().pcb();
        let near = |a: f64, b: f64| (a - b).abs() < 1e-6;
        board.tracks.iter().any(|track| {
            let BoardTrack::Track(track) = track else { return false };
            if Some(track.uuid) == ignore {
                return false;
            }
            let (a, b) = ((track.start.x as f64 / 1e6, track.start.y as f64 / 1e6), (track.end.x as f64 / 1e6, track.end.y as f64 / 1e6));
            let along = |p: (f64, f64), q: (f64, f64), horizontal: bool| if horizontal { (p.0.min(q.0), p.0.max(q.0)) } else { (p.1.min(q.1), p.1.max(q.1)) };
            let (horizontal, other_horizontal) = (near(from.1, to.1), near(a.1, b.1));
            let same_line = if horizontal { other_horizontal && near(from.1, a.1) } else { !other_horizontal && near(a.0, b.0) && near(from.0, a.0) };
            if !same_line || (horizontal != other_horizontal) {
                return false;
            }
            let ((low, high), (other_low, other_high)) = (along(from, to, horizontal), along(a, b, horizontal));
            low < other_high - 1e-6 && other_low < high - 1e-6
        })
    }

    fn add_text(&mut self) -> Option<String> {
        let id = self.id();
        Some(match self.rng.below(100) {
            0..=44 => {
                let (x, y) = if self.rng.chance(75) { self.near_existing() } else { self.lattice() };
                let net = self.net();
                let length = self.rng.mm(2, 4) * if self.rng.chance(50) { 1.0 } else { -1.0 };
                let horizontal = self.rng.chance(50);
                let to = if horizontal { (x + length, y) } else { (x, y + length) };
                if self.overlaps_a_track((x, y), to, None) {
                    return None;
                }
                if horizontal {
                    let width = if self.rng.chance(75) { 0.4 } else { 0.2 };
                    format!("(segment (start {x} {y}) (end {} {y}) (width {width}) (layer \"F.Cu\") (net \"{net}\") (uuid \"{id}\"))", x + length)
                } else {
                    let width = if self.rng.chance(75) { 0.2 } else { 0.4 };
                    format!("(segment (start {x} {y}) (end {x} {}) (width {width}) (layer \"F.Cu\") (net \"{net}\") (uuid \"{id}\"))", y + length)
                }
            }
            45..=54 => {
                let (x, y) = if self.rng.chance(75) { self.beside_existing() } else { self.lattice() };
                let (net, teardrops) = (self.net(), self.teardrops());
                format!("(via (at {x} {y}) (size 1) (drill 0.3) (layers \"F.Cu\" \"B.Cu\") (net \"{net}\") {teardrops} (uuid \"{id}\"))")
            }
            55..=64 => {
                let (x, y) = if self.rng.chance(75) { self.beside_existing() } else { self.lattice() };
                let (net, teardrops) = (self.net(), self.teardrops());
                let (shape, size) = if self.rng.chance(50) { ("circle", "0.9 0.9") } else { ("rect", "2 2") };
                let (property_a, property_b, pad) = (self.id(), self.id(), self.id());
                format!(
                    "(footprint \"R\" (layer \"F.Cu\") (uuid \"{id}\") (at {x} {y}) (property \"Reference\" \"R{}\" (at 0 -2 0) (layer \"F.Fab\") (uuid \"{property_a}\") (effects (font (size 1 1) (thickness 0.15)))) (property \"Value\" \"1k\" (at 0 2 0) (layer \"F.Fab\") (uuid \"{property_b}\") (effects (font (size 1 1) (thickness 0.15)))) (pad \"1\" smd {shape} (at 0 0) (size {size}) (layers \"F.Cu\" \"F.Mask\") (net \"{net}\") (uuid \"{pad}\") {teardrops}))",
                    self.next_id
                )
            }
            65..=69 => {
                let (x, y) = self.beside_existing();
                let (w, h) = (self.rng.mm(2, 8), self.rng.mm(2, 8));
                zone_text(self, "F.Cu", "(name \"Band\") (hatch edge 0.5) (connect_pads (clearance 0.2)) (min_thickness 0.2) (fill (thermal_gap 0.5) (thermal_bridge_width 0.5))", (x, y, w, h))
            }
            70..=73 => {
                let (x, y) = self.beside_existing();
                let (w, h) = (self.rng.mm(1, 4), self.rng.mm(1, 4));
                zone_text(self, "F.Cu", "(name \"Band\") (hatch edge 0.5) (keepout (tracks allowed) (vias allowed) (pads allowed) (copperpour allowed) (footprints allowed))", (x, y, w, h))
            }
            74..=77 => {
                let (x, y) = self.beside_existing();
                let (w, h) = (self.rng.mm(1, 4), self.rng.mm(1, 4));
                zone_text(self, "F.Cu", "(hatch edge 0.5) (keepout (tracks not_allowed) (vias allowed) (pads allowed) (copperpour allowed) (footprints allowed))", (x, y, w, h))
            }
            78..=85 => {
                let (x, y) = self.beside_existing();
                let length = self.rng.mm(3, 10);
                let layer = if self.rng.chance(70) { "Edge.Cuts" } else { "Margin" };
                format!("(gr_line (start {x} {y}) (end {} {y}) (stroke (width 0.1) (type default)) (layer \"{layer}\") (uuid \"{id}\"))", x + length)
            }
            86..=89 => {
                let (x, y) = self.lattice();
                let cell = self.id();
                format!("(table (column_count 1) (uuid \"{id}\") (layer \"Dwgs.User\") (border (external yes) (header yes) (stroke (width 0.15) (type solid))) (separators (rows no) (cols yes) (stroke (width 0.1) (type solid))) (column_widths 6) (row_heights 3) (cells (table_cell \"c\" (start {x} {y}) (end {} {}) (margins 1 1 1 1) (span 1 1) (layer \"Dwgs.User\") (uuid \"{cell}\") (effects (font (size 1.27 1.27)) (justify left)))))", x + 6.0, y + 3.0)
            }
            _ => {
                let present: Vec<Kiid> = self.engine.design().pcb().zones.iter().map(|zone| zone.teardrop_key).collect();
                let absent: Vec<Kiid> = self.seen_keys.iter().copied().filter(|key| !present.contains(key)).collect();
                if absent.is_empty() {
                    return None;
                }
                let key = absent[self.rng.below(absent.len())];
                let taken = if self.rng.chance(60) { key } else { crate::pcb::teardrop::mask_id_of(key) };
                let (x, y) = self.lattice();
                format!("(gr_line (start {x} {y}) (end {} {y}) (stroke (width 0.1) (type default)) (layer \"Dwgs.User\") (uuid \"{taken}\"))", x + 1.0)
            }
        })
    }

    fn operation(&mut self) -> Vec<(String, Call)> {
        let delta = |rng: &mut Rng| [-2.0, -1.0, -0.5, 0.5, 1.0, 2.0][rng.below(6)];
        match self.rng.below(100) {
            0..=54 => self.add_text().map(|text| vec![("add".to_string(), call("item.add", json!({ "document": "b.kicad_pcb", "text": text })))]).unwrap_or_default(),
            55..=72 => match self.pick() {
                Some(id) => {
                    let (dx, dy) = (delta(&mut self.rng), if self.rng.chance(50) { 0.0 } else { delta(&mut self.rng) });
                    let landing = self.engine.design().pcb().tracks.iter().find_map(|track| match track {
                        BoardTrack::Track(track) if track.uuid == id => Some(((track.start.x as f64 / 1e6 + dx, track.start.y as f64 / 1e6 + dy), (track.end.x as f64 / 1e6 + dx, track.end.y as f64 / 1e6 + dy))),
                        _ => None,
                    });
                    if landing.is_some_and(|(from, to)| self.overlaps_a_track(from, to, Some(id))) {
                        return Vec::new();
                    }
                    vec![(format!("move {id}"), call("item.move", json!({ "ids": [id.to_string()], "dx": (dx * 1e6) as i64, "dy": (dy * 1e6) as i64 })))]
                }
                None => Vec::new(),
            },
            73..=84 => match self.pick() {
                Some(id) => vec![(format!("delete {id}"), call("item.delete", json!({ "ids": [id.to_string()] })))],
                None => Vec::new(),
            },
            85..=86 => vec![("unfill".to_string(), call("zone.unfill", json!({})))],
            87..=89 => vec![("fill".to_string(), call("zone.fill_dirty", json!({})))],
            90..=92 => match self.pick() {
                Some(id) => vec![(format!("lock {id}"), call("item.set", json!({ "id": id.to_string(), "property": "locked", "value": self.rng.chance(50) })))],
                None => Vec::new(),
            },
            93..=94 => vec![("global".to_string(), call("board.edit_teardrops", json!({ "action": "add", "vias": true, "smd_pads": true, "pth_pads": true, "track_to_track": true, "t_junctions": true })))],
            _ => Vec::new(),
        }
    }
}

fn zone_lines(board: &crate::pcb::board::Board) -> BTreeMap<Kiid, String> {
    let lines: Vec<(Kiid, String)> = board
        .zones
        .iter()
        .filter(|zone| zone.is_teardrop_area())
        .map(|zone| {
            let mut zone = zone.clone();
            zone.priority = 0;
            zone.un_fill();
            (zone.uuid, format!("{zone:?}"))
        })
        .collect();
    let lines_count = lines.len();
    let map: BTreeMap<Kiid, String> = lines.into_iter().collect();
    assert_eq!(map.len(), lines_count, "two teardrop zones share an id");
    map
}

fn normalized_text(board: &crate::pcb::board::Board) -> String {
    let mut board = board.clone();
    let (mut generated, others): (Vec<_>, Vec<_>) = board.zones.drain(..).partition(|zone| zone.is_teardrop_area());
    generated.sort_by_key(|zone| (zone.uuid, zone.first_layer()));
    for zone in &mut generated {
        zone.priority = 0;
        zone.un_fill();
    }
    *board.zones = others.into_iter().chain(generated).collect();
    crate::pcb::write_board(&board)
}

fn full_rebuild(engine: &Engine) -> crate::pcb::board::Board {
    let mut rebuilt = engine.design().pcb().clone();
    let project = engine.project.as_ref().map_or_else(|| crate::project::project_file::ProjectFile::parse("{}").unwrap(), |project| project.file.clone());
    let rules = engine.design().rules_source();
    crate::pcb::zone_fill::update_board_teardrops(&mut rebuilt, std::path::Path::new("none.kicad_pcb"), &project, rules.text, &rules.name).expect("the rules compile");
    let extra = super::pcb_teardrops::foreign_ids(engine.design().reader_ids(DocId::Board), engine.design().pcb());
    crate::pcb::teardrop::settle_ids(&mut rebuilt, &extra);
    rebuilt
}

fn assert_equals_a_full_rebuild(engine: &Engine, seed: u64, step: usize, what: &str, before: &BTreeMap<Kiid, String>) {
    let rebuilt = full_rebuild(engine);
    let (now, expected) = (zone_lines(engine.design().pcb()), zone_lines(&rebuilt));
    let describe = |only: Vec<&Kiid>, map: &BTreeMap<Kiid, String>| {
        only.into_iter()
            .take(2)
            .map(|id| {
                let line = &map[id];
                let at = line.find("teardrop_key").unwrap_or(0);
                format!("{id}: {} ... {}", &line[..line.len().min(60)], &line[at..line.len().min(at + 80)])
            })
            .collect::<Vec<_>>()
    };
    let first_difference = |ids: &[&Kiid]| {
        ids.iter()
            .take(2)
            .map(|id| {
                let (a, b) = (&now[*id], &expected[*id]);
                let at = a.chars().zip(b.chars()).take_while(|(x, y)| x == y).count();
                let window = |text: &str| text.chars().skip(at.saturating_sub(40)).take(120).collect::<String>();
                format!("{id} at {at}: incremental `{}` rebuild `{}`", window(a), window(b))
            })
            .collect::<Vec<_>>()
    };
    let (extra, missing): (Vec<&Kiid>, Vec<&Kiid>) = (now.keys().filter(|id| !expected.contains_key(id)).collect(), expected.keys().filter(|id| !now.contains_key(id)).collect());
    let different: Vec<&Kiid> = now.keys().filter(|id| expected.get(id).is_some_and(|other| other != &now[id])).collect();
    assert!(
        extra.is_empty() && missing.is_empty() && different.is_empty(),
        "seed {seed} step {step} after {what}: (before the step: {:?} of the extra zones were there) zones only in the incremental board {:?}, only in the rebuild {:?}, different {:?}",
        extra.iter().map(|id| before.contains_key(*id)).collect::<Vec<_>>(),
        describe(extra, &now),
        describe(missing, &expected),
        first_difference(&different)
    );
    let mut composite = engine.design().pcb().clone();
    composite.zones.retain(|zone| !zone.is_teardrop_area());
    composite.zones.extend(rebuilt.zones.iter().filter(|zone| zone.is_teardrop_area()).cloned());
    let (saved, expected_saved) = (normalized_text(engine.design().pcb()), normalized_text(&composite));
    if saved != expected_saved {
        let (a, b): (Vec<&str>, Vec<&str>) = (saved.lines().collect(), expected_saved.lines().collect());
        let at = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
        let window = |lines: &[&str]| lines.iter().skip(at.saturating_sub(6)).take(14).copied().collect::<Vec<_>>().join("\n");
        panic!("seed {seed} step {step} after {what}: the saved boards differ at line {at} ({} and {} lines)\nincremental:\n{}\nrebuild:\n{}", a.len(), b.len(), window(&a), window(&b));
    }
}

fn run_one(seed: u64) -> (usize, usize, usize) {
    let mut run = Run { engine: board_with_project(&format!("teardrop-property-{seed}"), ""), rng: Rng(seed | 1), next_id: 0x1000, steps: 0, changed: 0, fillets: 0, ok: 0, failed: 0, seen_keys: Vec::new() };
    if seed % 2 == 0 {
        run.engine.apply_batch(&[call("drc_rules.set", json!({ "text": BAND_RULES }))]).unwrap();
    }
    run.engine.apply_batch(&[call("board.edit_teardrops", json!({ "action": "add", "vias": true, "smd_pads": true, "pth_pads": true, "track_to_track": true, "t_junctions": true }))]).unwrap();
    for step in 0..STEPS {
        let mut calls: Vec<(String, Call)> = run.operation();
        if run.rng.chance(25) {
            calls.extend(run.operation());
        }
        if run.rng.chance(10) {
            calls.extend(run.operation());
        }
        let before = zone_lines(run.engine.design().pcb());
        let undo = run.rng.chance(7);
        let label = if undo && !calls.is_empty() { "undo".to_string() } else { calls.iter().map(|(label, _)| label.clone()).collect::<Vec<_>>().join(" + ") };
        if undo {
            let _ = run.engine.undo();
        } else if !calls.is_empty() {
            let batch: Vec<Call> = calls.into_iter().map(|(_, call)| call).collect();
            match run.engine.apply_batch(&batch) {
                Ok(_) => run.ok += 1,
                Err(error) => {
                    run.failed += 1;
                    if run.failed <= 3 {
                        eprintln!("seed {seed} step {step} {label}: {error:?}");
                    }
                }
            }
        }
        assert_equals_a_full_rebuild(&run.engine, seed, step, &label, &before);
        let after = zone_lines(run.engine.design().pcb());
        let keys: Vec<Kiid> = run.engine.design().pcb().zones.iter().filter(|zone| zone.teardrop_key != Kiid::NIL).map(|zone| zone.teardrop_key).collect();
        for key in keys {
            if !run.seen_keys.contains(&key) {
                run.seen_keys.push(key);
            }
        }
        run.steps += 1;
        run.changed += usize::from(before != after);
        run.fillets += after.len();
    }
    eprintln!("seed {seed}: {} ok, {} refused, {} teardrop zones in the end, {} in all", run.ok, run.failed, zone_lines(run.engine.design().pcb()).len(), run.fillets);
    (run.steps, run.changed, run.fillets)
}

#[test]
fn the_teardrops_after_random_edit_sequences_equal_a_full_rebuild_of_the_board() {
    let (mut steps, mut changed, mut zones) = (0, 0, 0);
    for run in 0..RUNS {
        let (s, c, z) = run_one(SEED.wrapping_add(run * 0x9e37_79b9));
        steps += s;
        changed += c;
        zones += z;
    }
    assert_eq!(steps, RUNS as usize * STEPS);
    assert!(changed >= steps / 6, "the edits changed the teardrops in {changed} of {steps} steps");
    assert!(zones >= steps, "the boards held {zones} teardrop zones over {steps} steps");
}
