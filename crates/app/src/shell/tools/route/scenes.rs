use kelvin_engine::core::job::Phase;

use super::*;

pub fn unrouted_pad(s: &mut State) -> (Kiid, usize) {
    let track = {
        let board = s.engine.as_ref().and_then(|e| e.design().board.as_ref()).map(|(_, board)| &**board).unwrap();
        board.tracks.iter().find_map(|t| match t {
            BoardTrack::Track(t) if t.mid.is_none() && t.start.y == t.end.y && (t.end.x - t.start.x).abs() > 3_000_000 => Some(t.uuid),
            _ => None,
        })
    }
    .expect("the board has a horizontal track");
    s.engine_apply(Call { command: "board_item.delete".into(), args: json!({ "ids": [track.to_string()] }) }).unwrap();
    let design = s.engine.as_ref().unwrap().design();
    let edge = design.connectivity().unwrap().unconnected_edges().into_iter().next().expect("the deleted track left an unrouted connection");
    let board = design.board.as_ref().map(|(_, board)| &**board).unwrap();
    (board.item_uuid(edge.source), board.tracks.len())
}

pub fn scene(s: &mut State, kind: &str) {
    s.ui.view = super::super::super::View::Board;
    s.tools.router_mode = match kind {
        "shove" => Mode::Shove,
        "highlight" => Mode::MarkObstacles,
        _ => Mode::Walkaround,
    };
    s.tools.active = Some(Active::Route(Route { dragging: kind.starts_with("drag"), free_angle: kind == "drag-free", diff_pair: kind == "pair", ..Route::default() }));
    let Some(layer) = s.doc.layer(s.doc.active_layer).map(|l| l.name.clone()) else {
        eprintln!("kelvin: scene set-up route {kind}: no active layer");
        return;
    };
    let mode = s.tools.router_mode.name();
    match kind {
        "idle" => {}
        "selected" => scene_selected(s),
        "autoroute" => scene_autoroute(s),
        "autoroute-running" => scene_autoroute_running(s, Phase::Routing, false),
        "autoroute-checking" => scene_autoroute_running(s, Phase::Checking, false),
        "autoroute-stopping" => scene_autoroute_running(s, Phase::Checking, true),
        "autoroute-setup" | "autoroute-setup-pairs" | "autoroute-setup-nothing" | "autoroute-setup-nets" | "autoroute-setup-reading" => scene_autoroute_setup(s, kind),
        "autoroute-review" | "autoroute-review-open" | "autoroute-review-stopped" | "autoroute-review-shoved" => scene_autoroute_review(s, kind),
        "pair" => scene_pair(s, &layer, mode),
        "drag" | "drag-free" => scene_drag(s, kind == "drag-free", mode),
        "drag-footprint" => scene_drag_footprint(s, &layer, mode),
        _ => {
            let pairs = scene_pairs(s, kind == "highlight");
            let chosen = if kind == "shove" { pairs.iter().position(|&(a, b)| scene_shoves(s, a, b, &layer)) } else { Some(0).filter(|_| !pairs.is_empty()) };
            if let Some(&(start, head)) = chosen.and_then(|i| pairs.get(i)) {
                if step(s, "route.start", json!({ "at": [start.x, start.y], "layer": layer, "mode": mode })) {
                    step(s, "route.move", json!({ "at": [head.x, head.y] }));
                    if let Some(r) = route(s) {
                        r.cursor = Some((head, None));
                        r.start = Some(start);
                    }
                }
            }
        }
    }
}

fn bar_the_way(s: &mut State) {
    let edge = s.engine.as_ref().unwrap().design().connectivity().unwrap().unconnected_edges().into_iter().next().unwrap();
    let (a, b) = (edge.source_pos, edge.target_pos);
    let (x, y) = (f64::from(a.x + b.x) / 2e6, f64::from(a.y + b.y) / 2e6);
    let (half_x, half_y) = if (a.x - b.x).abs() >= (a.y - b.y).abs() { (0.25, 100.0) } else { (100.0, 0.25) };
    let text = format!(
        "(zone (net \"\") (layers \"F.Cu\" \"B.Cu\") (uuid \"eeeeeeee-0000-4000-8000-000000000501\") (hatch edge 0.5) (connect_pads (clearance 0)) (min_thickness 0.25) (filled_areas_thickness no) \
         (keepout (tracks not_allowed) (vias not_allowed) (pads allowed) (copperpour allowed) (footprints allowed)) (polygon (pts (xy {l} {t}) (xy {r} {t}) (xy {r} {d}) (xy {l} {d}))))",
        l = x - half_x,
        r = x + half_x,
        t = y - half_y,
        d = y + half_y,
    );
    s.engine_apply(Call { command: "item.add".into(), args: json!({ "document": "pic_programmer.kicad_pcb", "text": text }) }).unwrap();
}

fn dump_note(text: &str) {
    use std::io::Write;
    eprintln!("kelvin: scene note: {text}");
    let path = std::env::temp_dir().join("r0c-scene-dump.txt");
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "{text}");
    }
}

fn wait_plan(s: &mut State) {
    let began = std::time::Instant::now();
    while s.tools.autoroute.reading {
        super::super::autoroute_panel::take_plan(s);
        assert!(began.elapsed() < std::time::Duration::from_secs(60), "the describe ends");
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
}

fn scene_autoroute(s: &mut State) {
    s.tools.active = None;
    let (id, _) = unrouted_pad(s);
    bar_the_way(s);
    s.set_selection(std::iter::once(id).collect());
    super::super::autoroute_panel::open(s);
    s.tools.autoroute.options.preview = false;
    super::super::autoroute_panel::start_run(s);
    let began = std::time::Instant::now();
    while s.tools.autoroute_run.is_some() {
        take_autoroute(s);
        assert!(began.elapsed() < std::time::Duration::from_secs(120), "the scene run ends");
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    if s.tools.active.is_none() {
        finish_by_hand(s);
    }
    if let Some(target) = s.engine.as_ref().and_then(|engine| engine.design().connectivity()).and_then(|connectivity| connectivity.unconnected_edges().into_iter().next()).map(|edge| edge.target_pos) {
        step(s, "route.move", json!({ "at": [target.x, target.y] }));
    }
}

fn scene_autoroute_running(s: &mut State, phase: Phase, stopped: bool) {
    s.tools.active = None;
    let (id, _) = unrouted_pad(s);
    s.set_selection(std::collections::HashSet::from([id]));
    let job = std::sync::Arc::new(kelvin_engine::core::job::Job::default());
    job.begin_phase(phase, 12);
    for _ in 0..5 {
        job.step();
    }
    job.freeze_elapsed(std::time::Duration::from_millis(2400));
    if stopped {
        job.cancel();
    }
    s.tools.autoroute_run = Some(super::AutorouteRun::shown(job));
    crate::shell::dock::open_tab(s, crate::shell::dock::BottomTab::Autoroute, crate::shell::dock::Via::Key);
}

fn scene_autoroute_setup(s: &mut State, kind: &str) {
    s.tools.active = None;
    match kind {
        "autoroute-setup-pairs" => {
            let path = crate::test_ref::demo("stickhub/StickHub.kicad_pro");
            s.install(crate::shell::open::open(std::path::Path::new(path), s.look(), None).unwrap());
            s.ui.view = super::super::super::View::Board;
            s.tools.active = None;
            let ids: Vec<String> = {
                let board = s.engine.as_ref().unwrap().design().pcb();
                board.tracks.iter().filter(|track| ["/D+", "/D-"].contains(&board.nets[track.net() as usize].as_str())).map(|track| track.uuid().to_string()).collect()
            };
            s.engine_apply(Call { command: "board_item.delete".into(), args: json!({ "ids": ids }) }).unwrap();
            s.set_selection(Default::default());
        }
        "autoroute-setup-nothing" => {
            unrouted_pad(s);
            s.set_selection(Default::default());
        }
        "autoroute-setup-nets" => {
            delete_open_tracks(s, 10);
            s.set_selection(Default::default());
        }
        _ => {
            let (id, _) = unrouted_pad(s);
            s.set_selection(std::iter::once(id).collect());
        }
    }
    super::super::autoroute_panel::open(s);
    if kind == "autoroute-setup-reading" {
        let a = &mut s.tools.autoroute;
        a.whole = None;
        a.selected_desc = None;
        a.nets_desc = None;
        a.plan = None;
        a.reading = true;
        return;
    }
    wait_plan(s);
    match kind {
        "autoroute-setup-pairs" | "autoroute-setup-nothing" => s.tools.autoroute.more = true,
        "autoroute-setup-nets" => {
            s.ui.docks[crate::shell::dock::kind_of(super::super::super::View::Board)].bottom_h = 340.0;
            let all: Vec<String> = s.tools.autoroute.whole.as_ref().map_or_else(Vec::new, |whole| whole["nets"].as_array().map_or_else(Vec::new, |nets| nets.iter().filter_map(|net| net["net"].as_str().map(str::to_owned)).collect()));
            dump_note(&format!("setup-nets nets: {all:?}"));
            let names: Vec<String> = all.into_iter().take(3).collect();
            s.tools.autoroute.options.scope = super::super::autoroute_options::Scope::Nets(names.into_iter().collect());
            super::super::autoroute_panel::refresh(s);
            wait_plan(s);
        }
        _ => {}
    }
}

fn delete_open_tracks(s: &mut State, nets_wanted: usize) -> Vec<Kiid> {
    let mut tracks: Vec<(Kiid, i32)> = Vec::new();
    for track in &s.engine.as_ref().unwrap().design().pcb().tracks {
        if let BoardTrack::Track(track) = track
            && track.mid.is_none()
            && track.start.y == track.end.y
            && (track.end.x - track.start.x).abs() > 3_000_000
            && !tracks.iter().any(|&(_, net)| net == track.net)
        {
            tracks.push((track.uuid, track.net));
            if tracks.len() == (nets_wanted + 8).min(40) {
                break;
            }
        }
    }
    s.engine_apply(Call { command: "board_item.delete".into(), args: json!({ "ids": tracks.iter().map(|(id, _)| id.to_string()).collect::<Vec<_>>() }) }).unwrap();
    let design = s.engine.as_ref().unwrap().design();
    let board = design.board.as_ref().map(|(_, board)| &**board).unwrap();
    let edges = design.connectivity().unwrap().unconnected_edges();
    let mut pads: Vec<Kiid> = Vec::new();
    for &(_, net) in &tracks {
        if pads.len() == nets_wanted {
            break;
        }
        if let Some(edge) = edges.iter().find(|edge| edge.net == net) {
            pads.push(board.item_uuid(edge.source));
        }
    }
    eprintln!("kelvin: scene delete_open_tracks wanted {nets_wanted} got {} of {} candidates, {} edges", pads.len(), tracks.len(), edges.len());
    pads
}

fn flank_track(s: &mut State, uuid: &str, x0: f64, y: f64, x1: f64, layer: &str) {
    let text = format!("(segment (start {x0} {y}) (end {x1} {y}) (width 0.25) (layer \"{layer}\") (net \"Net-(D1-K)\") (uuid \"{uuid}\"))");
    s.engine_apply(Call { command: "item.add".into(), args: json!({ "document": "pic_programmer.kicad_pcb", "text": text }) }).unwrap();
}

fn scene_open_board(s: &mut State) {
    let edges: Vec<(String, V2, V2)> = {
        let design = s.engine.as_ref().unwrap().design();
        let board = design.board.as_ref().map(|(_, board)| &**board).unwrap();
        design
            .connectivity()
            .unwrap()
            .unconnected_edges()
            .iter()
            .map(|edge| (board.nets[edge.net as usize].clone(), edge.source_pos, edge.target_pos))
            .collect()
    };
    dump_note(&format!("review-open edges: {edges:?}"));
    if let Some(desc) = s.engine.as_ref().and_then(|engine| engine.autoroute_input(&json!({})).ok()).and_then(|input| input.describe().ok()) {
        let widths: Vec<String> = desc["nets"].as_array().map_or_else(Vec::new, |nets| nets.iter().map(|net| format!("{} class={} w={}", net["net"], net["class"], net["width_nm"])).collect());
        dump_note(&format!("review-open describe widths: {widths:?}"));
    }
    {
        let board = s.engine.as_ref().unwrap().design().pcb();
        let outline = kelvin_engine::pcb::board_outline::update_board_outline(board);
        let mut lo = V2::new(i32::MAX, i32::MAX);
        let mut hi = V2::new(i32::MIN, i32::MIN);
        for o in 0..outline.outline_count() {
            for i in 0..outline.vertex_count(o, -1) {
                let p = outline.cvertex(i, o, -1);
                lo = V2::new(lo.x.min(p.x), lo.y.min(p.y));
                hi = V2::new(hi.x.max(p.x), hi.y.max(p.y));
            }
        }
        let classes: Vec<String> = board.legacy.net_classes.iter().map(|class| format!("{} clr={:?} tw={:?}", class.name, class.values.clearance, class.values.track_width)).collect();
        dump_note(&format!("review-open outline lo={lo:?} hi={hi:?} polys={} classes={classes:?} legacy_default_clr={:?} legacy_default_tw={:?} legacy_min={:?} legacy_zone_clr={:?}", outline.outline_count(), board.legacy.default_net_class.clearance, board.legacy.default_net_class.track_width, board.legacy.min_clearance, board.legacy.zone_clearance));
    }
    bar_the_way(s);
    if let Some((_, a, b)) = edges
        .iter()
        .filter(|(_, a, b)| (a.x - b.x).abs() > 2 * (a.y - b.y).abs())
        .max_by_key(|(_, a, b)| (a.x - b.x).abs())
    {
        let (a, b) = (*a, *b);
        let (x, y) = (f64::from(a.x) / 1e6, f64::from(a.y) / 1e6);
        let end = if b.x >= a.x { x + 4.0 } else { x - 4.0 };
        let (x0, x1) = if end < x { (end, x + 1.0) } else { (x - 1.0, end) };
        for (slot, layer) in ["F.Cu", "F.Cu", "B.Cu", "B.Cu"].iter().enumerate() {
            let side = if slot % 2 == 0 { y + 0.625 } else { y - 0.625 };
            flank_track(s, &format!("eeeeeeee-0000-4000-8000-{:012}", 503 + slot), x0, side, x1, layer);
        }
        dump_note(&format!("review-open flanks at {x},{y} offset=0.625"));
    }
    if let Some((_, a, b)) = edges.iter().find(|(net, _, _)| net == "/CLOCK-RB6") {
        let (a, b) = (*a, *b);
        let (x, y) = (f64::from(a.x) / 1e6, f64::from(a.y) / 1e6);
        let end = if b.x >= a.x { x + 4.0 } else { x - 4.0 };
        let (x0, x1) = if end < x { (end, x + 1.0) } else { (x - 1.0, end) };
        for (slot, layer) in ["F.Cu", "F.Cu", "B.Cu", "B.Cu"].iter().enumerate() {
            let side = if slot % 2 == 0 { y + 0.37 } else { y - 0.37 };
            flank_track(s, &format!("eeeeeeee-0000-4000-8000-{:012}", 513 + slot), x0, side, x1, layer);
        }
        dump_note(&format!("review-open clock flanks at {x},{y} offset=0.37"));
    }
    let lone_pad: Option<(String, V2, Kiid)> = {
        let board = s.engine.as_ref().unwrap().design().pcb();
        board.footprints.iter().find_map(|footprint| {
            footprint.pads.iter().find_map(|pad| {
                if pad.net <= 0 {
                    return None;
                }
                let net = &board.nets[pad.net as usize];
                if net == "VCC" || net.starts_with("/VPP") {
                    return None;
                }
                let incident: Vec<Kiid> = board.tracks.iter().filter_map(|track| match track {
                    BoardTrack::Track(track) if track.start == pad.pos || track.end == pad.pos => Some(track.uuid),
                    _ => None,
                }).collect();
                (incident.len() == 1).then(|| (net.clone(), pad.pos, incident[0]))
            })
        })
    };
    if let Some((net, at, track)) = lone_pad {
        s.engine_apply(Call { command: "board_item.delete".into(), args: json!({ "ids": [track.to_string()] }) }).unwrap();
        let (x, y) = (f64::from(at.x) / 1e6, f64::from(at.y) / 1e6);
        let name = net.replace('"', "");
        dump_note(&format!("review-open lone pad net={net} at={x},{y}"));
        let text = format!(
            "(zone (net \"{name}\") (layers \"F.Cu\" \"B.Cu\") (uuid \"eeeeeeee-0000-4000-8000-000000000507\") (hatch none 0.5) (priority 0) (connect_pads yes) (min_thickness 0.25) (filled_areas_thickness no) \
             (keepout (tracks allowed) (vias allowed) (pads allowed) (copperpour allowed) (footprints allowed)) (polygon (pts (xy {} {}) (xy {} {}) (xy {} {}) (xy {} {}))))",
            x - 4.0,
            y - 4.0,
            x + 0.5,
            y - 4.0,
            x + 0.5,
            y + 0.5,
            x - 4.0,
            y + 0.5,
        );
        s.engine_apply(Call { command: "item.add".into(), args: json!({ "document": "pic_programmer.kicad_pcb", "text": text }) }).unwrap();
        s.engine_apply(Call { command: "zone.fill".into(), args: json!({}) }).unwrap();
    }
    let island: Option<V2> = {
        let board = s.engine.as_ref().unwrap().design().pcb();
        board.nets.iter().position(|net| net == "VCC").map(|vcc| {
            let mut points: Vec<V2> = Vec::new();
            for footprint in &board.footprints {
                for pad in &footprint.pads {
                    if pad.net as usize == vcc {
                        points.push(pad.pos);
                    }
                }
            }
            let mut segments: Vec<(V2, V2)> = Vec::new();
            for track in &board.tracks {
                if track.net() as usize == vcc {
                    match track {
                        BoardTrack::Track(track) => segments.push((track.start, track.end)),
                        BoardTrack::Via(via) => points.push(via.pos),
                    }
                }
            }
            let outline = kelvin_engine::pcb::board_outline::update_board_outline(board);
            let inside = |at: V2| {
                let mut crossings = 0;
                for o in 0..outline.outline_count() {
                    let count = outline.vertex_count(o, -1);
                    for i in 0..count {
                        let a = outline.cvertex(i, o, -1);
                        let b = outline.cvertex((i + 1) % count.max(1), o, -1);
                        if (a.y > at.y) != (b.y > at.y) {
                            let cross = f64::from(a.x) + (f64::from(at.y - a.y) / f64::from(b.y - a.y)) * f64::from(b.x - a.x);
                            if cross > f64::from(at.x) {
                                crossings += 1;
                            }
                        }
                    }
                }
                crossings % 2 == 1
            };
            let mut best: Option<(i32, V2)> = None;
            let mut y = 42_000_000;
            while y <= 138_000_000 {
                let mut x = 75_000_000;
                while x <= 232_000_000 {
                    let at = V2::new(x, y);
                    let corners = [V2::new(x - 2_500_000, y - 2_500_000), V2::new(x + 2_500_000, y - 2_500_000), V2::new(x + 2_500_000, y + 2_500_000), V2::new(x - 2_500_000, y + 2_500_000)];
                    if corners.iter().all(|corner| inside(*corner)) {
                        let seg_dist = |a: V2, b: V2| {
                            let (px, py) = (f64::from(at.x), f64::from(at.y));
                            let (ax, ay) = (f64::from(a.x), f64::from(a.y));
                            let (dx, dy) = (f64::from(b.x - a.x), f64::from(b.y - a.y));
                            let len2 = dx * dx + dy * dy;
                            let t = if len2 <= 0.0 { 0.0 } else { (((px - ax) * dx + (py - ay) * dy) / len2).clamp(0.0, 1.0) };
                            (((px - ax - t * dx).powi(2) + (py - ay - t * dy).powi(2)).sqrt()) as i32
                        };
                        let nearest = points.iter().map(|point| (point.x - at.x).abs().max((point.y - at.y).abs())).chain(segments.iter().map(|&(a, b)| seg_dist(a, b))).min().unwrap_or(i32::MAX);
                        if nearest >= 5_000_000 && best.is_none_or(|(score, _)| nearest > score) {
                            best = Some((nearest, at));
                        }
                    }
                    x += 2_000_000;
                }
                y += 2_000_000;
            }
            best.map(|(_, at)| at)
        }).flatten()
    };
    if let Some(at) = island {
        let (x, y) = (f64::from(at.x) / 1e6, f64::from(at.y) / 1e6);
        dump_note(&format!("review-open zone island at={x},{y}"));
        let text = format!(
            "(zone (net \"VCC\") (layers \"F.Cu\" \"B.Cu\") (uuid \"eeeeeeee-0000-4000-8000-000000000502\") (hatch none 0.5) (priority 0) (connect_pads yes) (min_thickness 0.25) (filled_areas_thickness no) \
             (keepout (tracks allowed) (vias allowed) (pads allowed) (copperpour allowed) (footprints allowed)) (polygon (pts (xy {} {}) (xy {} {}) (xy {} {}) (xy {} {}))))",
            x - 2.5,
            y - 2.5,
            x + 2.5,
            y - 2.5,
            x + 2.5,
            y + 2.5,
            x - 2.5,
            y + 2.5,
        );
        s.engine_apply(Call { command: "item.add".into(), args: json!({ "document": "pic_programmer.kicad_pcb", "text": text }) }).unwrap();
        s.engine_apply(Call { command: "zone.fill".into(), args: json!({}) }).unwrap();
    }
}

fn scene_autoroute_review(s: &mut State, kind: &str) {
    s.tools.active = None;
    let pads = delete_open_tracks(s, match kind {
        "autoroute-review-open" => 5,
        "autoroute-review" => 2,
        _ => 1,
    });
    if kind == "autoroute-review-open" {
        scene_open_board(s);
    }
    s.set_selection(pads.into_iter().collect());
    let args = if kind == "autoroute-review-shoved" { json!({ "shove": true }) } else { json!({}) };
    let pairs = s
        .engine
        .as_ref()
        .and_then(|engine| engine.autoroute_input(&args).ok())
        .and_then(|input| input.describe().ok())
        .map_or_else(Vec::new, |value| super::super::autoroute_panel::pairs_of(&value));
    let job = std::sync::Arc::new(kelvin_engine::core::job::Job::default());
    if kind == "autoroute-review-stopped" {
        job.cancel();
    }
    job.freeze_elapsed(std::time::Duration::from_millis(4200));
    let done = s.engine.as_ref().unwrap().autoroute_input(&args).unwrap().run(&job).unwrap();
    if kind == "autoroute-review-open" {
        let out = done.output();
        dump_note(&format!(
            "review-open routed={} failed={} skipped={} narrowed={} warnings={} entries={}",
            out["routed"].as_u64().unwrap_or(0),
            out["failed"].as_array().map_or(0, Vec::len),
            out["skipped"].as_array().map_or(0, Vec::len),
            out["narrowed"].as_array().map_or(0, Vec::len),
            out["warnings"].as_array().map_or(0, Vec::len),
            done.entries().len()
        ));
        dump_note(&format!("review-open output: {out}"));
    }
    super::super::autoroute_review::store(s, done, pairs);
    if kind == "autoroute-review-open"
        && let Some(first) = s.tools.autoroute.review.as_ref().and_then(|review| review.ticked.first().cloned())
    {
        s.tools.autoroute.review.as_mut().unwrap().ticked.remove(&first);
    }
}

fn scene_selected(s: &mut State) {
    s.tools.active = None;
    let track = s.engine.as_ref().and_then(|engine| engine.design().board.as_ref()).and_then(|(_, board)| board.tracks.iter().find_map(|track| match track {
        BoardTrack::Track(track) if track.mid.is_none() && track.start.y == track.end.y && (track.end.x - track.start.x).abs() > 3_000_000 => Some(track.uuid),
        _ => None,
    }));
    let Some(track) = track else {
        eprintln!("kelvin: scene set-up route-selected: the board has no long track");
        return;
    };
    s.set_selection(std::collections::HashSet::from([track]));
    s.zoom_to_selection(false);
}

fn scene_pairs(s: &State, across: bool) -> Vec<(V2, V2)> {
    let Some(board) = s.engine.as_ref().and_then(|e| e.design().board.as_ref()).map(|(_, b)| b) else { return Vec::new() };
    let pads = || board.footprints.iter().flat_map(|f| f.pads.iter().map(move |p| (f.reference() == "P1", p))).filter(|(_, p)| p.net > 0);
    let squared = |a: V2, b: V2| i64::from(a.x - b.x) * i64::from(a.x - b.x) + i64::from(a.y - b.y) * i64::from(a.y - b.y);
    let mut out: Vec<(bool, i64, V2, V2)> = Vec::new();
    for (from_p1, from) in pads() {
        for (_, to) in pads() {
            let distance = squared(from.pos, to.pos);
            if (across && to.net == from.net) || (!across && (to.net != from.net || to.uuid == from.uuid)) {
                continue;
            }
            if (3_000_000i64 * 3_000_000..40_000_000i64 * 40_000_000).contains(&distance) {
                out.push((!from_p1, distance, from.pos, to.pos));
            }
        }
    }
    out.sort_by_key(|&(not_p1, distance, ..)| (not_p1, distance));
    out.into_iter().take(60).map(|(_, _, a, b)| (a, b)).collect()
}

fn scene_pair(s: &mut State, layer: &str, mode: &str) {
    let Some(start) = super::super::pair_fixture::add_pads(s) else {
        eprintln!("kelvin: scene set-up route-pair: the pair fixture made no pads");
        return;
    };
    if step(s, "route.start", json!({ "at": [start.x, start.y], "layer": layer, "mode": mode, "diff_pair": true })) {
        step(s, "route.move", json!({ "at": [start.x + 14_000_000, start.y + 400_000] }));
    }
}

fn scene_shoves(s: &mut State, a: V2, b: V2, layer: &str) -> bool {
    let Some(engine) = s.engine.as_mut() else { return false };
    let started = engine.route_step("route.start", &json!({ "at": [a.x, a.y], "layer": layer, "mode": "shove" })).is_ok()
        && engine.route_step("route.move", &json!({ "at": [b.x, b.y] })).is_ok();
    let pushed = started && engine.route_preview().is_some_and(|p| !p.hidden.is_empty() && p.items.iter().any(|i| !i.head));
    engine.route_step("route.cancel", &json!({})).expect("scene route shove: route.cancel");
    pushed
}

fn scene_drag(s: &mut State, free_angle: bool, mode: &str) {
    let Some((id, layer, at, to)) = s.engine.as_ref().and_then(|e| e.design().board.as_ref()).and_then(|(_, board)| {
        board.tracks.iter().find_map(|t| match t {
            BoardTrack::Track(t) if t.mid.is_none() && V2::new(t.end.x - t.start.x, t.end.y - t.start.y).squared_euclidean_norm() > 8_000_000i64 * 8_000_000 => {
                let fraction = if free_angle { 0.0 } else { 0.5 };
                let at = V2::new(t.start.x + ((t.end.x - t.start.x) as f64 * fraction) as i32, t.start.y + ((t.end.y - t.start.y) as f64 * fraction) as i32);
                Some((t.uuid, board.layer_name(t.layer).to_string(), at, V2::new(at.x, at.y + 2_500_000)))
            }
            _ => None,
        })
    }) else {
        return;
    };
    if step(s, "route.drag", json!({ "at": [at.x, at.y], "items": [id.to_string()], "layer": layer, "free_angle": free_angle, "mode": mode })) {
        step(s, "route.move", json!({ "at": [to.x, to.y] }));
    }
}

fn scene_drag_footprint(s: &mut State, layer: &str, mode: &str) {
    let Some((id, at)) = s.engine.as_ref().and_then(|e| e.design().board.as_ref()).and_then(|(_, board)| {
        board.footprints.iter().find_map(|footprint| {
            let joined = footprint.pads.iter().any(|pad| {
                board.tracks.iter().any(|t| matches!(t, BoardTrack::Track(t) if t.start == pad.pos || t.end == pad.pos))
            });
            joined.then_some((footprint.uuid, footprint.pos))
        })
    }) else {
        return;
    };
    s.set_selection(std::iter::once(id).collect());
    if step(s, "route.drag", json!({ "at": [at.x, at.y], "items": [id.to_string()], "layer": layer, "free_angle": false, "mode": mode })) {
        step(s, "route.move", json!({ "at": [at.x + 2_000_000, at.y + 1_500_000] }));
    }
}

pub fn settings_scene(s: &mut State, mode: &str) {
    s.ui.view = super::super::super::View::Board;
    open_settings(s);
    if let Some(form) = s.palette.form.as_mut() {
        form.choose("mode", mode);
    }
    crate::shell::palette::form::check(s);
}

pub fn pair_dimensions_scene(s: &mut State) {
    s.ui.view = super::super::super::View::Board;
    open_pair_dimensions(s);
}
