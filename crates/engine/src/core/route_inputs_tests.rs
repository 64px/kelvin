use serde_json::{Value, json};

use crate::pcb::connectivity::ConnectivityData;
use crate::pcb::drc::job::DrcBoard;
use crate::pcb::drc::provider::RunOptions;
use crate::pcb::drc::report::{Providers, effective_exclusions, resolve_exclusions};
use crate::pcb::drc::run::run_tests;
use crate::jobs::{RPT_SEVERITY_ERROR, RPT_SEVERITY_EXCLUSION, RPT_SEVERITY_WARNING};
use crate::libeval::units::EdaUnits;
use crate::pcb::track::BoardTrack;

use super::Engine;
use super::pcb_tests::call;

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
        .map(|violation| format!("{:?} at {:?} {:?}", violation.code, violation.pos, violation.message))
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
