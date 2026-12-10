use std::collections::BTreeMap;

use serde_json::{Value, json};

use crate::geom::V2;
use crate::jobs::{RPT_SEVERITY_ERROR, RPT_SEVERITY_EXCLUSION, RPT_SEVERITY_WARNING};
use crate::kiid::Kiid;
use crate::libeval::units::EdaUnits;
use crate::pcb::connectivity::ConnectivityData;
use crate::pcb::drc::job::DrcBoard;
use crate::pcb::drc::provider::RunOptions;
use crate::pcb::drc::report::{Providers, effective_exclusions, resolve_exclusions};
use crate::pcb::drc::run::run_tests;
use crate::pcb::layer::F_CU;
use crate::pcb::track::{BoardTrack, Track};
use crate::router::pns_kicad_iface::BoardChange;

use super::Engine;
use super::args::Args;
use super::pcb_route::RouterInputs;
use super::pcb_route_auto::{AUTOROUTE, Entry, Plan};
use super::pcb_route_check::settle;
use super::pcb_tests::call;
use super::route_critic_tests::on_disk;

fn open_items(path: &std::path::Path) -> Vec<String> {
    let mut drc = DrcBoard::load(path).unwrap();
    drc.refill_zones();
    drc.rebuild_connectivity();
    let expr = drc.expr_board();
    let engine = drc.engine(&expr);
    let options = RunOptions { units: EdaUnits::Mm, report_all_track_errors: false, test_footprints: false };
    let mut violations = run_tests(&engine, &expr, &drc.state, options, None);
    resolve_exclusions(&mut violations, &effective_exclusions(&expr));
    let providers = Providers::new(&violations, &drc.design, RPT_SEVERITY_ERROR | RPT_SEVERITY_WARNING | RPT_SEVERITY_EXCLUSION);
    providers
        .markers
        .iter()
        .chain(&providers.ratsnest)
        .map(|&index| &violations[index])
        .filter(|violation| format!("{:?}", violation.code).contains("Dangling") || format!("{:?}", violation.code) == "UnconnectedItems")
        .map(|violation| format!("{:?} at {:?} {:?}", violation.code, violation.position, violation.message))
        .collect()
}

#[test]
#[ignore = "release: probe of a whole-board run on pic_programmer from nothing"]
fn probe_pic_programmer_from_nothing() {
    let dir = crate::test_ref::scratch("route-probe-pic");
    crate::test_ref::copy_dir(&crate::test_ref::reference("kicad/demos/pic_programmer"), &dir);
    let file = dir.join("pic_programmer.kicad_pcb");
    let mut engine = Engine::open(&file).unwrap();
    let ids: Vec<Value> = engine.design().pcb().tracks.iter().map(|track| json!(track.uuid().to_string())).collect();
    engine.apply_batch(&[call("item.delete", json!({ "ids": ids }))]).unwrap();
    let started = std::time::Instant::now();
    let output = engine.apply_batch(&[call("board.autoroute", json!({ "timing": true }))]).unwrap().output.remove(0);
    let took = started.elapsed();
    let board = engine.design().pcb();
    let mut layers = std::collections::BTreeMap::new();
    let mut vias = 0;
    for track in board.tracks.iter() {
        match track {
            BoardTrack::Track(track) => *layers.entry(board.layer_name(track.layer).to_string()).or_insert(0) += 1,
            BoardTrack::Via(_) => vias += 1,
        }
    }
    let open = ConnectivityData::build(&mut board.clone()).unconnected_edges().len();
    println!("routed {} of {}; vias {} (output {}); segments {layers:?}; open after {open}; {took:?}", output["routed"], output["connections"], vias, output["vias"]);
    println!("failed {}", output["failed"]);
    println!("skipped {}", output["skipped"]);
    println!("narrowed {}", output["narrowed"]);
    println!("read_back {}", output["read_back"]);
    println!("timing {}", output["timing"]);
    println!("field {}", output["field"]);
    engine.save().unwrap();
    for line in open_items(&file) {
        println!("{line}");
    }
}

fn id(group: u32, index: u32) -> String {
    format!("eeeeeeee-{group:04}-4000-8000-{index:012}")
}

fn smd(index: u32, at: (f64, f64), size: (f64, f64), net: &str) -> String {
    format!(
        "(footprint \"P\" (layer \"F.Cu\") (uuid \"{}\") (at {} {}) (pad \"1\" smd rect (at 0 0) (size {} {}) (layers \"F.Cu\") (net \"{net}\") (uuid \"{}\"))) ",
        id(1, index), at.0, at.1, size.0, size.1, id(2, index)
    )
}

fn outline(a: (f64, f64), b: (f64, f64)) -> String {
    format!("(gr_rect (start {} {}) (end {} {}) (stroke (width 0.05) (type default)) (fill no) (layer \"Edge.Cuts\") (uuid \"{}\")) ", a.0, a.1, b.0, b.1, id(3, 1))
}

fn pour(index: u32, net: &str, layer: &str, a: (f64, f64), b: (f64, f64)) -> String {
    format!(
        "(zone (net \"{net}\") (layer \"{layer}\") (uuid \"{}\") (hatch edge 0.5) (connect_pads yes (clearance 0.2)) (min_thickness 0.2) (filled_areas_thickness no) (fill yes (thermal_gap 0.3) (thermal_bridge_width 0.3)) (polygon (pts (xy {x0} {y0}) (xy {x1} {y0}) (xy {x1} {y1}) (xy {x0} {y1})))) ",
        id(4, index), x0 = a.0, y0 = a.1, x1 = b.0, y1 = b.1
    )
}

fn rule_area(name: &str, tracks: &str, a: (f64, f64), b: (f64, f64)) -> String {
    format!(
        "(zone (net 0) (net_name \"\") (layers \"F.Cu\" \"B.Cu\") (uuid \"{}\") (name \"{name}\") (hatch edge 0.5) (connect_pads (clearance 0)) (min_thickness 0.25) (keepout (tracks {tracks}) (vias {tracks}) (pads allowed) (copperpour allowed) (footprints allowed)) (fill (thermal_gap 0.5) (thermal_bridge_width 0.5)) (polygon (pts (xy {x0} {y0}) (xy {x1} {y0}) (xy {x1} {y1}) (xy {x0} {y1})))) ",
        id(5, 1), x0 = a.0, y0 = a.1, x1 = b.0, y1 = b.1
    )
}

fn project(class_width: f64, clearance: f64, min_track: f64) -> String {
    format!(r#"{{"meta":{{"filename":"b.kicad_pro","version":3}},"board":{{"design_settings":{{"rules":{{"min_track_width":{min_track}}}}}}},"net_settings":{{"classes":[{{"name":"Default","clearance":{clearance},"track_width":{class_width},"via_diameter":0.8,"via_drill":0.4,"priority":2147483647}}],"meta":{{"version":4}}}}}}"#)
}

fn run(engine: &mut Engine, args: Value) -> Value {
    engine.apply_batch(&[call("board.autoroute", args)]).unwrap().output.remove(0)
}

fn laid(engine: &Engine) -> (Vec<(i32, i32)>, usize) {
    let mut widths = Vec::new();
    let mut vias = 0;
    for track in engine.design().pcb().tracks.iter() {
        match track {
            BoardTrack::Track(track) => widths.push((track.layer.0 as i32, track.width)),
            BoardTrack::Via(_) => vias += 1,
        }
    }
    (widths, vias)
}

#[test]
fn a_layer_with_a_pour_and_no_tracks_is_searched() {
    let items = [outline((96.0, 96.0), (120.0, 112.0)), smd(1, (100.0, 104.0), (1.0, 1.0), "A"), smd(2, (116.0, 104.0), (1.0, 1.0), "A"), smd(3, (108.0, 104.0), (1.0, 16.0), "WALL"), pour(1, "GND", "B.Cu", (97.0, 97.0), (119.0, 111.0))].concat();
    let (mut engine, _) = on_disk("inputs-pour", &items, "", "{}");
    let output = run(&mut engine, json!({}));
    assert_eq!((output["routed"].as_u64(), output["vias"].as_u64()), (Some(1), Some(2)), "{output}");
}

#[test]
fn a_pad_that_leaves_no_room_for_the_class_width_gets_a_narrower_track() {
    let items = [outline((96.0, 96.0), (120.0, 112.0)), smd(1, (100.0, 104.0), (0.3, 0.3), "A"), smd(2, (99.05, 104.0), (1.0, 1.0), "B"), smd(3, (108.0, 104.0), (1.5, 1.5), "A")].concat();
    let (mut engine, _) = on_disk("inputs-narrow", &items, "", &project(0.5, 0.25, 0.25));
    let output = run(&mut engine, json!({}));
    assert_eq!(output["routed"].as_u64(), Some(1), "{output}");
    let narrowed = output["narrowed"].as_array().unwrap();
    let width = narrowed.first().and_then(|entry| entry["width_nm"].as_i64()).unwrap_or(0);
    assert!(narrowed.len() == 1 && (250_000..400_000).contains(&width), "{output}");
    assert!(laid(&engine).0.iter().all(|&(_, track)| i64::from(track) == width), "{output}");

    let first = [smd(3, (100.0, 104.0), (1.5, 1.5), "A"), smd(4, (97.5, 104.0), (1.0, 1.0), "A")].concat();
    let narrow = [smd(1, (108.0, 104.0), (0.3, 0.3), "A"), smd(2, (108.95, 104.0), (1.0, 1.0), "B")].concat();
    let (mut tracked, _) = on_disk("inputs-narrow-tracked", &format!("{}{first}{narrow}", outline((96.0, 96.0), (120.0, 112.0))), "", &project(0.5, 0.25, 0.25));
    let output = run(&mut tracked, json!({}));
    assert_eq!(output["routed"].as_u64(), Some(2), "{output}");

    let (mut strict, _) = on_disk("inputs-narrow-floor", &items, "", &project(0.5, 0.25, 0.45));
    let output = run(&mut strict, json!({}));
    assert_eq!(output["routed"].as_u64(), Some(0), "{output}");
    assert!(output["failed"][0]["reason"].as_str().unwrap().contains("no room"), "{output}");
}

#[test]
fn read_back_removes_a_dangling_stub_and_reports_an_unjoined_connection() {
    let items = [outline((96.0, 96.0), (120.0, 112.0)), smd(1, (100.0, 104.0), (1.0, 1.0), "A"), smd(2, (116.0, 104.0), (1.0, 1.0), "A")].concat();
    let (engine, file) = on_disk("inputs-read-back", &items, "", "{}");
    let board = engine.design().pcb();
    let plan = Plan::read(board, &file, &Args::parse(AUTOROUTE.args, &json!({})).unwrap()).unwrap();
    let stub = Track { uuid: Kiid::random(), locked: false, net: plan.connections[0].net, start: plan.connections[0].from, end: V2::new(plan.connections[0].from.x + 2_000_000, plan.connections[0].from.y + 2_000_000), mid: None, width: 800_000, layer: F_CU, has_solder_mask: false, local_solder_mask_margin: None };
    let mut log = vec![Entry { of: vec![0], changes: vec![BoardChange::Add { item: BoardTrack::Track(stub), group: None }], narrowed: None }];
    let mut failed = BTreeMap::new();
    let inputs = RouterInputs::of(engine.design(), engine.project.as_ref(), None, None);
    let report = settle(&plan, board, &inputs, &mut log, &mut failed, &super::job::Job::default());
    assert_eq!((report.unjoined, report.dangling_removed), (1, 1));
    assert!(log.is_empty(), "no change is left");
    assert_eq!(failed.get(&0).map(String::as_str), Some("the laid copper does not join its two ends"));
}

pub(super) fn a_pad_outside_a_poured_zone() -> String {
    [outline((96.0, 96.0), (120.0, 112.0)), pour(1, "GND", "F.Cu", (100.0, 100.0), (106.0, 108.0)), smd(1, (101.0, 104.0), (1.0, 1.0), "GND"), smd(2, (112.0, 104.0), (1.0, 1.0), "GND")].concat()
}

#[test]
fn a_connection_that_ends_in_a_zone_is_listed_as_skipped() {
    let (mut engine, _) = on_disk("inputs-zone", &a_pad_outside_a_poured_zone(), "", "{}");
    engine.apply_batch(&[call("zone.fill", json!({}))]).unwrap();
    let output = run(&mut engine, json!({}));
    let skipped = output["skipped"].as_array().unwrap();
    assert_eq!(skipped.len(), 1, "{output}");
    assert!([&skipped[0]["from_name"], &skipped[0]["to_name"]].iter().any(|name| name.as_str().is_some_and(|name| name.contains("zone F.Cu"))), "{output}");
    assert_eq!((output["connections"].as_u64(), output["routed"].as_u64()), (Some(0), Some(0)), "{output}");
}

#[test]
fn a_detour_longer_than_the_window_is_found() {
    let items = [outline((90.0, 50.0), (140.0, 170.0)), smd(1, (100.0, 100.0), (1.0, 1.0), "A"), smd(2, (120.0, 100.0), (1.0, 1.0), "A"), rule_area("wall", "not_allowed", (108.0, 65.0), (112.0, 170.0))].concat();
    let (mut engine, _) = on_disk("inputs-detour", &items, "", "{}");
    let output = run(&mut engine, json!({}));
    assert_eq!(output["routed"].as_u64(), Some(1), "{output}");
}

#[test]
fn the_width_that_a_rule_sets_at_the_target_end_is_read() {
    let items = [outline((96.0, 96.0), (120.0, 112.0)), smd(1, (100.0, 104.0), (1.0, 1.0), "A"), smd(2, (116.0, 104.0), (0.5, 0.5), "A"), rule_area("narrow", "allowed", (113.0, 101.0), (119.0, 107.0))].concat();
    let rules = "(version 1)\n(rule n (condition \"A.intersectsArea('narrow')\") (constraint track_width (min 0.15mm) (opt 0.15mm) (max 0.15mm)))\n";
    let (mut engine, _) = on_disk("inputs-rule-width", &items, rules, &project(0.25, 0.2, 0.1));
    let output = run(&mut engine, json!({}));
    assert_eq!(output["routed"].as_u64(), Some(1), "{output}");
    let widths = laid(&engine).0;
    assert!(!widths.is_empty() && widths.iter().all(|&(_, width)| width == 150_000), "{widths:?} {output}");
}

#[test]
fn plan_only_reports_without_changing_the_board() {
    let items = [outline((96.0, 96.0), (120.0, 112.0)), smd(1, (100.0, 100.0), (1.0, 1.0), "A"), smd(2, (116.0, 100.0), (1.0, 1.0), "A"), smd(3, (100.0, 104.0), (1.0, 1.0), "B"), smd(4, (116.0, 104.0), (1.0, 1.0), "B"), smd(5, (100.0, 108.0), (1.0, 1.0), "C"), smd(6, (116.0, 108.0), (1.0, 1.0), "C")].concat();
    let (mut engine, path) = on_disk("inputs-plan", &items, "", "{}");
    let before = std::fs::read_to_string(&path).unwrap();
    let started = std::time::Instant::now();
    let output = run(&mut engine, json!({ "plan_only": true }));
    assert!(started.elapsed().as_secs() < 2, "{:?}", started.elapsed());
    engine.save().unwrap();
    assert_eq!(output["connections"].as_u64(), Some(3), "{output}");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), before);
}
