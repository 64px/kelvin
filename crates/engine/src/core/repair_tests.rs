use super::Engine;
use super::pcb_tests::{board, call};
use super::route_tests::{footprint, pair_pad};
use crate::pcb::item_bbox::{footprint_bbox, track_bbox};
use crate::pcb::write_board;
use serde_json::json;

fn connected(name: &str) -> Engine {
    let mut engine = board(
        name,
        &format!(
            "{} {}",
            footprint(1, (10.0, 10.0), &pair_pad(1, "A")),
            footprint(2, (12.0, 10.0), &pair_pad(2, "A"))
        ),
    );
    let routed = engine.apply_batch(&[call("board.autoroute", json!({}))]).unwrap();
    assert_eq!(routed.output[0]["routed"], 1);
    engine
}

#[test]
fn a_footprint_that_was_not_moved_gives_an_empty_scope() {
    let mut engine = connected("repair-connected");
    let before = write_board(engine.design().pcb());
    let depth = engine.undo_depth();
    let applied = engine.apply_batch(&[call("board.autoroute", json!({"moved":["P1"]}))]).unwrap();
    assert_eq!(applied.output[0]["repair"]["status"], "nothing to repair");
    assert_eq!(applied.output[0]["repair"]["ripped"], 0);
    for args in [
        json!({"moved":["P3"]}),
        json!({"moved":["P1"],"nets":["A"]}),
        json!({"moved":["P1"],"unlock_regions_mm":[[0,0,20,20]]}),
    ] {
        assert!(engine.apply_batch(&[call("board.autoroute", args)]).is_err());
    }
    assert_eq!(engine.undo_depth(), depth);
    assert_eq!(write_board(engine.design().pcb()), before);
}

#[test]
fn a_repair_leaves_a_locked_and_a_kept_track_in_the_halo_alone() {
    for locked in [true, false] {
        let mut engine = connected(if locked { "repair-locked" } else { "repair-kept" });
        let pcb = engine.design().pcb();
        let id = pcb.footprints[0].uuid.to_string();
        let track = pcb.tracks[0].uuid();
        if locked {
            let crate::pcb::track::BoardTrack::Track(t) = &mut engine.design.pcb_mut().tracks[0] else {
                panic!()
            };
            t.locked = true;
        }
        engine.apply_batch(&[call("item.move", json!({"ids":[id],"dy":1_000_000}))]).unwrap();
        let before = engine.design().pcb().tracks[0].clone();
        let keep = if locked { vec![] } else { vec!["A"] };
        let applied = engine
            .apply_batch(&[call("board.autoroute", json!({"moved":["P1"],"keep_nets":keep}))])
            .unwrap();
        assert_eq!(applied.output[0]["repair"]["ripped"], 0);
        assert_eq!(engine.design().pcb().tracks.iter().find(|t| t.uuid() == track), Some(&before));
    }
}

#[test]
#[ignore = "routes the pic_programmer corpus board"]
fn moving_a_part_and_repairing_touches_only_copper_near_it() {
    let path = crate::test_ref::reference("kicad/demos/pic_programmer");
    let dir = crate::test_ref::scratch("repair-pic");
    for entry in std::fs::read_dir(path).unwrap() {
        let entry = entry.unwrap();
        if entry.path().is_file() {
            std::fs::copy(entry.path(), dir.join(entry.file_name())).unwrap();
        }
    }
    let mut engine = Engine::open(&dir.join("pic_programmer.kicad_pro")).unwrap();
    let id = engine.design().pcb().footprints.iter().find(|fp| fp.reference() == "U5").unwrap().uuid;
    engine.apply_batch(&[call("item.move", json!({"ids":[id.to_string()],"dx":500_000}))]).unwrap();
    let before = engine.design().pcb().clone();
    let fp = before.footprints.iter().find(|fp| fp.uuid == id).unwrap();
    let mut region = footprint_bbox(&before, fp, false).unwrap();
    let halo = ((region.width() as f64).hypot(region.height() as f64) / 2.).round() as i32;
    region.inflate_by(halo.max(3_000_000));
    let result = engine.apply_batch(&[call("board.autoroute", json!({"moved":["U5"]}))]).unwrap();
    let report = &result.output[0];
    assert_eq!(
        report["repair"]["region"],
        json!([region.left(), region.top(), region.right(), region.bottom()])
    );
    let after = engine.design().pcb();
    let mut changed = 0;
    for (source, other) in [(&before, after), (after, &before)] {
        for track in source.tracks.iter().filter(|track| !other.tracks.contains(track)) {
            assert!(region.contains_box(&track_bbox(source, track)));
            changed += 1;
        }
    }
    assert!(changed * 20 <= before.tracks.len(), "{changed} of {}", before.tracks.len());
    assert_eq!(report["repair"]["status"], "routed");
    assert!(changed > 2);
    assert!(report["repair"]["ripped"].as_u64().unwrap() < changed as u64);
    assert_eq!(report["repair"]["drc_new"], 0, "{report}");
    let nets: std::collections::BTreeSet<_> = fp.pads.iter().map(|pad| pad.net).filter(|&net| net > 0).collect();
    let open = crate::pcb::connectivity::ConnectivityData::build(&mut after.clone()).unconnected_edges();
    assert!(open.iter().all(|edge| !nets.contains(&edge.net)), "{report}");
    engine.undo().unwrap();
    assert_eq!(write_board(engine.design().pcb()), write_board(&before));
    std::fs::remove_dir_all(dir).unwrap();
}
