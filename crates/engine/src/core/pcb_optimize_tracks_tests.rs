use serde_json::{Value, json};

use super::Engine;
use super::design::DocId;
use super::pcb_tests::{board, call};
use crate::pcb::track::BoardTrack;

fn pad(n: u32, at: (f64, f64), net: &str) -> String {
    format!(
        "(footprint \"P\" (layer \"F.Cu\") (uuid \"dddddddd-0000-4000-8000-0000000003{n:02}\") (at {} {}) \
         (pad \"1\" smd rect (at 0 0) (size 0.4 0.4) (layers \"F.Cu\") (net \"{net}\") (uuid \"dddddddd-0000-4000-8000-0000000004{n:02}\")))",
        at.0, at.1
    )
}

fn uuid(n: u32) -> String {
    format!("dddddddd-0000-4000-8000-{n:012}")
}

fn segment(n: u32, from: (f64, f64), to: (f64, f64), net: &str, locked: bool) -> String {
    let lock = if locked { " (locked yes)" } else { "" };
    format!("(segment (start {} {}) (end {} {}) (width 0.25) (layer \"F.Cu\") (net \"{net}\"){lock} (uuid \"{}\"))", from.0, from.1, to.0, to.1, uuid(n))
}

fn staircase(first: u32, origin: (f64, f64), net: &str, locked: bool) -> Vec<String> {
    let points: Vec<(f64, f64)> = (0..=4).flat_map(|step| [(origin.0 + 2.0 * step as f64, origin.1 + 2.0 * step as f64)]).collect();
    let mut corners = vec![points[0]];
    for pair in points.windows(2) {
        corners.push((pair[1].0, pair[0].1));
        corners.push(pair[1]);
    }
    corners.windows(2).enumerate().map(|(index, pair)| segment(first + index as u32, pair[0], pair[1], net, locked)).collect()
}

fn copper_length(engine: &Engine) -> f64 {
    engine
        .design()
        .pcb()
        .tracks
        .iter()
        .map(|track| match track {
            BoardTrack::Track(track) => crate::pcb::drc::describe::track_length(track),
            BoardTrack::Via(_) => 0.0,
        })
        .sum()
}

fn track_count(engine: &Engine) -> usize {
    engine.design().pcb().tracks.len()
}

fn violations(engine: &Engine) -> Vec<String> {
    let markers = engine.query("drc.markers", &json!({ "severities": ["error", "warning", "exclusion"] })).unwrap();
    let mut texts: Vec<String> = markers["pages"][0]["markers"].as_array().unwrap().iter().map(|marker| marker["text"].as_str().unwrap().to_string()).collect();
    texts.sort();
    texts
}

fn optimize(engine: &mut Engine, args: Value) -> Value {
    engine.apply_batch(&[call("board.optimize_tracks", args)]).unwrap().output.remove(0)
}

fn zigzag_board(name: &str) -> Engine {
    let route = [(10.0, 10.0), (12.0, 10.0), (12.0, 12.0), (14.0, 12.0), (14.0, 14.0), (16.0, 14.0), (16.0, 12.0), (18.0, 12.0), (18.0, 10.0), (20.0, 10.0)];
    let mut items = vec![pad(1, route[0], "N1"), pad(2, route[9], "N1")];
    items.extend((6..=13).map(|y| pad(y as u32 - 3, (15.0, y as f64), "N2")));
    items.extend(route.windows(2).enumerate().map(|(index, pair)| segment(1 + index as u32, pair[0], pair[1], "N1", false)));
    board(name, &items.join("\n"))
}

#[test]
fn a_zigzag_track_becomes_shorter_with_fewer_segments_and_never_crosses_a_wall_of_foreign_pads_and_one_undo_restores_it() {
    let mut engine = zigzag_board("optimize-zigzag");
    let before = engine.design().render(DocId::Board);
    let markers = violations(&engine);
    let (tracks, length) = (track_count(&engine), copper_length(&engine));

    let report = optimize(&mut engine, json!({ "nets": ["N1"] }));

    assert_eq!((report["considered"].as_u64(), report["optimized"].as_u64()), (Some(1), Some(1)));
    assert!(track_count(&engine) < tracks, "{tracks} tracks became {}", track_count(&engine));
    let saved = report["length_saved"].as_i64().unwrap();
    assert!(saved > 0 && (length - copper_length(&engine) - saved as f64).abs() < 2.0, "saved {saved} of {length}");
    assert_eq!(report["tracks_before"].as_u64().unwrap() as usize, tracks);
    assert_eq!(report["tracks_after"].as_u64().unwrap() as usize, track_count(&engine));
    assert_eq!(violations(&engine), markers, "the shorter route adds no violation next to the wall of foreign pads");

    engine.undo().unwrap();
    assert_eq!(engine.design().render(DocId::Board), before, "one undo step");
}

#[test]
fn locked_tracks_stay_and_lines_of_other_nets_stay_and_the_report_counts_each_locked_track_as_skipped() {
    let mut items = vec![pad(1, (10.0, 10.0), "N1"), pad(2, (18.0, 18.0), "N1"), pad(3, (10.0, 30.0), "N2"), pad(4, (18.0, 38.0), "N2")];
    items.extend(staircase(1, (10.0, 10.0), "N1", true));
    items.extend(staircase(11, (10.0, 30.0), "N2", false));
    let mut engine = board("optimize-locked", &items.join("\n"));
    let before = engine.design().render(DocId::Board);

    let report = optimize(&mut engine, json!({ "nets": ["N1"] }));
    assert_eq!((report["considered"].as_u64(), report["optimized"].as_u64(), report["skipped"]["locked"].as_u64()), (Some(8), Some(0), Some(8)), "a line is cut at each locked track");
    assert_eq!(engine.design().render(DocId::Board), before, "a locked line is not touched");

    let first_of_other_net = uuid(11);
    let report = optimize(&mut engine, json!({ "items": [first_of_other_net] }));
    assert_eq!(report["optimized"].as_u64(), Some(1));
    let remaining_locked = engine.design().pcb().tracks.iter().filter(|track| matches!(track, BoardTrack::Track(track) if track.locked)).count();
    assert_eq!(remaining_locked, 8, "the locked staircase keeps its eight segments");
}

#[test]
fn items_and_nets_together_are_refused_and_an_unknown_net_is_named() {
    let mut engine = zigzag_board("optimize-arguments");
    let both = engine.apply_batch(&[call("board.optimize_tracks", json!({ "items": [uuid(1)], "nets": ["N1"] }))]).unwrap_err().to_string();
    assert!(both.contains("items or nets"), "{both}");
    let unknown = engine.apply_batch(&[call("board.optimize_tracks", json!({ "nets": ["NOPE"] }))]).unwrap_err().to_string();
    assert!(unknown.contains("NOPE"), "{unknown}");
}
