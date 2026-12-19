// Port of KiCad 10.0.8 pcbnew/board_commit.cpp: the teardrop part of BOARD_COMMIT::Push.

use std::collections::{BTreeMap, BTreeSet};

use crate::geom::box2::Box2I;
use crate::kiid::Kiid;
use crate::pcb::board::Board;
use crate::pcb::design_settings::BoardDesignSettings;
use crate::pcb::dimension_geom::dimension_bbox;
use crate::pcb::drc::geometry::zone_bbox;
use crate::pcb::footprint::Footprint;
use crate::pcb::item::Drawing;
use crate::pcb::item_bbox::{drawing_bbox, footprint_bbox, text_bbox};
use crate::pcb::teardrop::{settle_ids, TeardropEdit};
use crate::pcb::track::BoardTrack;
use crate::pcb::zone::Zone;

use super::checks::rules_error_text;
use super::commit::{Commit, Seen};
use super::design::{DocId, Item};
use super::pcb_item::{BoardItem, BoardRef};
use super::CommandError;

fn drawing_region(regions: &mut Vec<Box2I>, board: &Board, footprint: Option<&Footprint>, drawing: &Drawing) {
    let bbox = match drawing {
        Drawing::Shape(shape) => Some(shape.base.bounding_box(board.design.max_error)),
        Drawing::Dimension(dimension) => Some(dimension_bbox(board, footprint, dimension)),
        _ => drawing_bbox(board, footprint, drawing),
    };
    regions.extend(bbox);
}

fn collect(commit: &Commit, board: &Board) -> TeardropEdit {
    let mut items = Vec::new();
    for (_, before, after) in commit.touched(|doc| doc == DocId::Board) {
        if let (Some(Seen::Board(BoardRef::Zone(old))), Some(Seen::Board(BoardRef::Zone(new)))) = (&before, &after) {
            let (mut old, mut new) = ((*old).clone(), (*new).clone());
            old.un_fill();
            new.un_fill();
            if old == new {
                continue;
            }
        }
        for item in [before, after] {
            if let Some(Seen::Board(item)) = item {
                items.push(item);
            }
        }
    }
    teardrop_edit(board, &items)
}

pub fn teardrop_edit(board: &Board, items: &[BoardRef]) -> TeardropEdit {
    let mut regions = Vec::new();
    for &item in items {
        match item {
            BoardRef::Footprint(footprint) => {
                for drawing in &footprint.drawings {
                    drawing_region(&mut regions, board, Some(footprint), drawing);
                }
                regions.extend(footprint.zones.iter().map(zone_bbox));
                regions.extend(footprint.fields.iter().map(|field| text_bbox(board, Some(footprint), &field.text)));
                regions.extend(footprint_bbox(board, footprint, false));
            }
            BoardRef::Track(BoardTrack::Track(track)) => regions.push(track.bounding_box(board)),
            BoardRef::Track(BoardTrack::Via(via)) => regions.push(via.bounding_box()),
            BoardRef::Drawing(drawing) => drawing_region(&mut regions, board, None, drawing),
            BoardRef::Zone(zone) => regions.push(zone_bbox(zone)),
            BoardRef::Point(_) | BoardRef::Group(_) | BoardRef::Generator(_) => {}
        }
    }
    TeardropEdit { regions }
}

pub fn teardrops_possible(board: &Board, settings: &BoardDesignSettings) -> bool {
    board.zones.iter().any(Zone::is_teardrop_area)
        || settings.track_teardrops_enabled()
        || settings.teardrop_t_junction.enabled
        || board.footprints.iter().flat_map(|footprint| &footprint.pads).any(|pad| pad.teardrop.enabled)
        || board.tracks.iter().any(|track| matches!(track, BoardTrack::Via(via) if via.teardrop.enabled))
}

pub(super) fn push_hook(commit: &mut Commit) -> Result<(), CommandError> {
    if commit.skips_teardrops() {
        return Ok(());
    }
    let Some((path, board)) = &commit.design().board else { return Ok(()) };
    if board.legacy_teardrops || commit.touched(|doc| doc == DocId::Board).is_empty() {
        return Ok(());
    }
    let project = commit.project_file().ok();
    let settings = BoardDesignSettings::load(project, board);
    if !teardrops_possible(board, &settings) {
        return Ok(());
    }
    let edit = collect(commit, board);
    let (path, mut rebuilt) = (path.clone(), (**board).clone());
    let rules = commit.design().rules_source();
    crate::pcb::zone_fill::update_board_teardrops_after_edit(&mut rebuilt, &path, project, rules.text, &rules.name, edit)
        .map_err(|error| CommandError::Refused(format!("the teardrops were not updated: {}", rules_error_text(error))))?;
    settle_ids(&mut rebuilt, &foreign_ids(commit.design().reader_ids(DocId::Board), board));
    merge_teardrops(commit, &rebuilt)
}

pub fn foreign_ids(mut taken: BTreeSet<Kiid>, board: &Board) -> BTreeSet<Kiid> {
    for zone in board.zones.iter().filter(|zone| zone.is_teardrop_area()) {
        taken.remove(&zone.uuid);
    }
    taken
}

fn teardrop_zones(board: &Board) -> BTreeMap<Kiid, &Zone> {
    board.zones.iter().filter(|zone| zone.is_teardrop_area()).map(|zone| (zone.uuid, zone)).collect()
}

fn merge_teardrops(commit: &mut Commit, rebuilt: &Board) -> Result<(), CommandError> {
    let Some((_, board)) = &commit.design().board else { return Ok(()) };
    let old = teardrop_zones(board);
    let new = teardrop_zones(rebuilt);
    let removed: Vec<Kiid> = old.keys().filter(|id| !new.contains_key(id)).copied().collect();
    let changed: Vec<Zone> = new.iter().filter(|(id, zone)| old.get(id).is_some_and(|before| before != *zone)).map(|(_, zone)| (*zone).clone()).collect();
    let added: Vec<Zone> = rebuilt.zones.iter().filter(|zone| zone.is_teardrop_area() && !old.contains_key(&zone.uuid)).cloned().collect();
    for id in removed {
        commit.remove(DocId::Board, id)?;
    }
    for zone in changed {
        commit.replace(DocId::Board, zone.uuid, Item::Board(BoardItem::Zone(zone)))?;
    }
    for zone in added {
        commit.add(DocId::Board, Item::Board(BoardItem::Zone(zone)))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::super::pcb_tests::{board, call};
    use super::super::*;

    const PARAMETERS: &str = "(teardrops (best_length_ratio 0.5) (max_length 1) (best_width_ratio 1) (max_width 2) (curved_edges no) (filter_ratio 0.9) (enabled yes) (allow_two_segments yes) (prefer_zone_connections yes))";
    const VIA: &str = "dddddddd-0000-4000-8000-000000000001";
    const TRACK: &str = "dddddddd-0000-4000-8000-000000000002";
    const FAR_VIA: &str = "dddddddd-0000-4000-8000-000000000003";
    const FAR_TRACK: &str = "dddddddd-0000-4000-8000-000000000004";

    fn via(id: &str, x: f64, y: f64) -> String {
        format!("(via (at {x} {y}) (size 1) (drill 0.3) (layers \"F.Cu\" \"B.Cu\") (net \"N1\") {PARAMETERS} (uuid \"{id}\"))")
    }

    fn track(id: &str, x: f64, y: f64) -> String {
        format!("(segment (start {x} {y}) (end {} {y}) (width 0.2) (layer \"F.Cu\") (net \"N1\") (uuid \"{id}\"))", x + 5.0)
    }

    fn add(engine: &mut Engine, text: String) {
        engine.apply_batch(&[call("item.add", json!({ "document": "b.kicad_pcb", "text": text }))]).unwrap();
    }

    fn teardrops(engine: &Engine) -> Vec<crate::pcb::zone::Zone> {
        engine.design().pcb().zones.iter().filter(|zone| zone.is_teardrop_area()).cloned().collect()
    }

    fn two_pairs() -> Engine {
        let mut engine = board("teardrop-edit", "");
        add(&mut engine, via(VIA, 10.0, 10.0));
        add(&mut engine, track(TRACK, 10.0, 10.0));
        add(&mut engine, via(FAR_VIA, 60.0, 60.0));
        add(&mut engine, track(FAR_TRACK, 60.0, 60.0));
        engine
    }

    #[test]
    fn adding_a_track_to_a_via_with_teardrops_creates_the_teardrop() {
        let engine = two_pairs();
        assert_eq!(teardrops(&engine).len(), 2, "one teardrop for each via and track");
    }

    #[test]
    fn moving_a_via_rebuilds_only_its_teardrop_and_undo_restores_it() {
        let mut engine = two_pairs();
        let before = teardrops(&engine);
        let ids = |zones: &[crate::pcb::zone::Zone]| zones.iter().map(|zone| zone.uuid).collect::<Vec<_>>();
        engine.apply_batch(&[call("item.move", json!({ "ids": [VIA], "dx": 0, "dy": 100_000 }))]).unwrap();
        let after = teardrops(&engine);
        assert_eq!(ids(&before), ids(&after));
        let changed: Vec<_> = before.iter().zip(&after).filter(|(old, new)| old != new).collect();
        assert_eq!(changed.len(), 1, "only the teardrop of the moved via changes");
        engine.undo().unwrap();
        assert_eq!(teardrops(&engine), before);
    }

    #[test]
    fn deleting_a_track_removes_its_teardrop_and_keeps_the_other() {
        let mut engine = two_pairs();
        let before = teardrops(&engine);
        engine.apply_batch(&[call("item.delete", json!({ "ids": [TRACK] }))]).unwrap();
        let after = teardrops(&engine);
        assert_eq!(after.len(), 1);
        assert!(before.contains(&after[0]));
    }

    #[test]
    fn a_teardrop_id_that_equals_another_items_id_takes_another_id_and_keeps_it_while_the_via_moves() {
        let mut engine = board("teardrop-id-collision", "");
        add(&mut engine, via("dddddddd-0000-4000-8000-000000000001", 10.0, 10.0));
        add(&mut engine, track("dddddddd-0000-4000-8000-000000000003", 10.0, 10.0));
        let own = teardrops(&engine);
        assert_eq!(own.len(), 1);
        let taken = own[0].teardrop_key;
        let mut engine = board("teardrop-id-collision-with-item", "");
        add(&mut engine, format!("(gr_line (start 0 0) (end 1 1) (stroke (width 0.1) (type default)) (layer \"Edge.Cuts\") (uuid \"{taken}\"))"));
        add(&mut engine, via("dddddddd-0000-4000-8000-000000000001", 10.0, 10.0));
        add(&mut engine, track("dddddddd-0000-4000-8000-000000000003", 10.0, 10.0));
        let made = teardrops(&engine);
        assert_eq!(made.len(), 1);
        assert_ne!(made[0].uuid, taken, "the id of the line stays with the line");
        engine.apply_batch(&[call("item.move", json!({ "ids": ["dddddddd-0000-4000-8000-000000000001"], "dx": 0, "dy": 100_000 }))]).unwrap();
        assert_eq!(teardrops(&engine).iter().map(|zone| zone.uuid).collect::<Vec<_>>(), vec![made[0].uuid]);
        assert_the_teardrops_of_a_full_rebuild(&engine, None);
    }

    const KEEPOUT: &str = "dddddddd-0000-4000-8000-0000000000a1";
    const EDGE: &str = "dddddddd-0000-4000-8000-0000000000a2";

    fn assert_the_teardrops_of_a_full_rebuild(engine: &Engine, rules: Option<&str>) {
        let mut rebuilt = engine.design().pcb().clone();
        let project = engine.project.as_ref().map_or_else(|| crate::project::project_file::ProjectFile::parse("{}").unwrap(), |project| project.file.clone());
        crate::pcb::zone_fill::update_board_teardrops(&mut rebuilt, std::path::Path::new("none.kicad_pcb"), &project, rules, "").unwrap();
        crate::pcb::teardrop::settle_ids(&mut rebuilt, &foreign_ids(engine.design().reader_ids(DocId::Board), engine.design().pcb()));
        let full: Vec<_> = rebuilt.zones.iter().filter(|zone| zone.is_teardrop_area()).collect();
        let incremental = teardrops(engine);
        assert_eq!(full.len(), incremental.len());
        for zone in full {
            let found = incremental.iter().find(|other| other.uuid == zone.uuid).expect("the same teardrop ids");
            assert_eq!(found.outline, zone.outline, "the outline of the incremental teardrop is the one of the full rebuild");
        }
    }

    fn near_the_first_via(engine: &Engine) -> Vec<crate::pcb::zone::Zone> {
        teardrops(engine).into_iter().filter(|zone| zone.outline[0].points.iter().all(|point| point.x < 30_000_000)).collect()
    }

    #[test]
    fn a_keepout_for_tracks_moved_over_a_teardrop_removes_it_and_moved_away_brings_it_back() {
        let mut engine = two_pairs();
        let before = near_the_first_via(&engine);
        let keepout = format!("(zone (net 0) (net_name \"\") (layers \"F.Cu\") (uuid \"{KEEPOUT}\") (hatch edge 0.5) (keepout (tracks not_allowed) (vias allowed) (pads allowed) (copperpour allowed) (footprints allowed)) (polygon (pts (xy 10.7 8) (xy 13 8) (xy 13 12) (xy 10.7 12))))");
        add(&mut engine, keepout);
        assert_eq!(teardrops(&engine).len(), 1, "the teardrop that reaches the keepout is gone");
        assert!(near_the_first_via(&engine).is_empty());
        engine.apply_batch(&[call("item.move", json!({ "ids": [KEEPOUT], "dx": 20_000_000, "dy": 0 }))]).unwrap();
        assert_eq!(teardrops(&engine).len(), 2);
        let restored = near_the_first_via(&engine);
        assert_eq!(restored.iter().map(|zone| (zone.uuid, &zone.outline)).collect::<Vec<_>>(), before.iter().map(|zone| (zone.uuid, &zone.outline)).collect::<Vec<_>>(), "the keepout no longer reaches the teardrop");
    }

    #[test]
    fn a_footprint_with_a_keepout_for_tracks_removes_a_teardrop_it_covers_and_moving_it_away_brings_it_back() {
        const HOLDER: &str = "dddddddd-0000-4000-8000-0000000000a3";
        let mut engine = two_pairs();
        let before = near_the_first_via(&engine);
        assert_eq!(before.len(), 1);
        add(&mut engine, format!("(footprint \"K\" (layer \"F.Cu\") (uuid \"{HOLDER}\") (at 0 0) (zone (net 0) (net_name \"\") (layers \"F.Cu\") (uuid \"dddddddd-0000-4000-8000-0000000000a4\") (hatch edge 0.5) (keepout (tracks not_allowed) (vias allowed) (pads allowed) (copperpour allowed) (footprints allowed)) (polygon (pts (xy 10.7 8) (xy 13 8) (xy 13 12) (xy 10.7 12)))))"));
        assert!(near_the_first_via(&engine).is_empty(), "the keepout of the footprint covers the teardrop");
        engine.apply_batch(&[call("item.move", json!({ "ids": [HOLDER], "dx": 30_000_000, "dy": 0 }))]).unwrap();
        let restored = near_the_first_via(&engine);
        assert_eq!(restored.iter().map(|zone| (zone.uuid, &zone.outline)).collect::<Vec<_>>(), before.iter().map(|zone| (zone.uuid, &zone.outline)).collect::<Vec<_>>());
    }

    #[test]
    fn an_edge_line_added_near_a_teardrop_narrows_it_and_deleting_the_line_restores_it() {
        let mut engine = two_pairs();
        let before = teardrops(&engine);
        let before_near = near_the_first_via(&engine);
        add(&mut engine, format!("(gr_line (start 5 10.9) (end 20 10.9) (stroke (width 0.1) (type default)) (layer \"Edge.Cuts\") (uuid \"{EDGE}\"))"));
        let narrowed = near_the_first_via(&engine);
        assert_eq!(narrowed.len(), 1);
        assert!(narrowed[0].outline[0].points.iter().all(|point| point.y <= 10_400_000), "the teardrop keeps 0.5 mm from the edge");
        assert_ne!(narrowed[0].outline, before_near[0].outline, "the teardrop changed");
        assert_the_teardrops_of_a_full_rebuild(&engine, None);
        engine.apply_batch(&[call("item.delete", json!({ "ids": [EDGE] }))]).unwrap();
        assert_eq!(teardrops(&engine), before);
    }

    #[test]
    fn custom_rules_that_are_not_saved_yet_decide_the_edge_clearance_of_the_teardrops() {
        let mut engine = two_pairs();
        engine.apply_batch(&[call("drc_rules.set", json!({ "text": "(version 1)\n(rule \"wide\" (constraint edge_clearance (min 0.7mm)))\n" }))]).unwrap();
        add(&mut engine, format!("(gr_line (start 5 10.9) (end 20 10.9) (stroke (width 0.1) (type default)) (layer \"Edge.Cuts\") (uuid \"{EDGE}\"))"));
        let narrowed = near_the_first_via(&engine);
        assert_eq!(narrowed.len(), 1);
        assert!(narrowed[0].outline[0].points.iter().all(|point| point.y <= 10_200_000), "the teardrop keeps 0.7 mm from the edge");
        assert_the_teardrops_of_a_full_rebuild(&engine, Some("(version 1)\n(rule \"wide\" (constraint edge_clearance (min 0.7mm)))\n"));
    }

    #[test]
    fn a_saved_t_junction_option_does_not_block_the_specified_action_but_an_explicit_one_does() {
        let mut engine = super::super::pcb_tests::board_with_project("global-t-junction", "");
        engine.apply_batch(&[call("board.edit_teardrops", json!({ "action": "add", "t_junctions": true }))]).unwrap();
        engine.apply_batch(&[call("board.edit_teardrops", json!({ "action": "specified", "max_length": 2_500_000 }))]).unwrap();
        assert!(engine.apply_batch(&[call("board.edit_teardrops", json!({ "action": "specified", "t_junctions": true }))]).is_err());
        let page = engine.query("setup", &json!({ "page": "teardrops" })).unwrap();
        assert_eq!(page["t_junction"]["enabled"], json!(true), "the first add switched the target on");
        engine.apply_batch(&[call("board.edit_teardrops", json!({ "action": "remove" }))]).unwrap();
        let page = engine.query("setup", &json!({ "page": "teardrops" })).unwrap();
        assert_eq!(page["t_junction"]["enabled"], json!(false), "the implicit remove switched the target off through the saved option");
    }

    const LEFT: &str = "dddddddd-0000-4000-8000-000000000010";
    const RIGHT: &str = "dddddddd-0000-4000-8000-000000000011";
    const UP: &str = "dddddddd-0000-4000-8000-000000000012";
    const DOWN: &str = "dddddddd-0000-4000-8000-000000000013";

    fn arm(id: &str, from: (f64, f64), to: (f64, f64)) -> String {
        format!("(segment (start {} {}) (end {} {}) (width 0.4) (layer \"F.Cu\") (net \"N1\") (uuid \"{id}\"))", from.0, from.1, to.0, to.1)
    }

    fn split_t() -> Engine {
        let mut engine = super::super::pcb_tests::board_with_project("t-fourth-arm", "");
        add(&mut engine, arm(LEFT, (5.0, 10.0), (10.0, 10.0)));
        add(&mut engine, arm(RIGHT, (10.0, 10.0), (15.0, 10.0)));
        add(&mut engine, arm(UP, (10.0, 6.0), (10.0, 10.0)));
        engine.apply_batch(&[call("board.edit_teardrops", json!({ "action": "add", "t_junctions": true }))]).unwrap();
        engine
    }

    fn assert_distinct_ids(engine: &Engine) {
        let zones = teardrops(engine);
        let ids: std::collections::BTreeSet<_> = zones.iter().map(|zone| zone.uuid).collect();
        assert_eq!(ids.len(), zones.len(), "no two teardrop zones share an id");
    }

    #[test]
    fn a_fourth_arm_regenerates_every_fillet_of_the_junction_and_deleting_it_restores_the_three_arm_fillets() {
        let mut engine = split_t();
        let copper = |engine: &Engine| teardrops(engine).iter().filter(|zone| zone.is_on_copper_layer()).count();
        assert_eq!(copper(&engine), 2, "the stem has a fillet in each upper corner");
        let three_arms: Vec<_> = teardrops(&engine).iter().map(|zone| (zone.uuid, zone.outline.clone())).collect();
        add(&mut engine, arm(DOWN, (10.0, 10.0), (10.0, 14.0)));
        assert_eq!(copper(&engine), 4, "one fillet in each of the four corners, none left from the three arms");
        assert_distinct_ids(&engine);
        assert_the_teardrops_of_a_full_rebuild(&engine, None);
        engine.apply_batch(&[call("item.delete", json!({ "ids": [DOWN] }))]).unwrap();
        assert_eq!(copper(&engine), 2);
        assert_the_teardrops_of_a_full_rebuild(&engine, None);
        let restored: Vec<_> = teardrops(&engine).iter().map(|zone| (zone.uuid, zone.outline.clone())).collect();
        assert_eq!(restored, three_arms, "the fillets of the three arms come back as they were");
    }

    #[test]
    fn moving_the_crossing_track_of_a_t_regenerates_the_fillets_of_the_stem_that_stayed() {
        let mut engine = super::super::pcb_tests::board_with_project("t-crossing-moves", "");
        add(&mut engine, arm(LEFT, (5.0, 10.0), (15.0, 10.0)));
        add(&mut engine, arm(UP, (10.0, 6.0), (10.0, 10.0)));
        engine.apply_batch(&[call("board.edit_teardrops", json!({ "action": "add", "t_junctions": true }))]).unwrap();
        let before = teardrops(&engine);
        assert_eq!(before.iter().filter(|zone| zone.is_on_copper_layer()).count(), 2);
        engine.apply_batch(&[call("item.move", json!({ "ids": [LEFT], "dx": 0, "dy": 100_000 }))]).unwrap();
        let after = teardrops(&engine);
        assert_eq!(after.len(), before.len());
        assert_ne!(after.iter().map(|zone| &zone.outline).collect::<Vec<_>>(), before.iter().map(|zone| &zone.outline).collect::<Vec<_>>(), "the junction moved with the crossing track");
        assert_the_teardrops_of_a_full_rebuild(&engine, None);
    }

    #[test]
    fn a_zone_fill_with_rules_that_do_not_compile_is_refused_and_changes_nothing() {
        let dir = crate::test_ref::scratch("teardrop-broken-rules");
        let file = dir.join("b.kicad_pcb");
        std::fs::write(&file, crate::pcb::write_board(&crate::pcb::board::Board::default())).unwrap();
        std::fs::write(dir.join("b.kicad_dru"), "(version 1)\n(rule \"tight\" (constraint clearance (min 5mm)))\n(rule \"broken\" (constraint clearance (min").unwrap();
        let mut engine = Engine::open(&file).unwrap();
        add(&mut engine, "(segment (start 10 10) (end 15 10) (width 0.2) (layer \"F.Cu\") (net 1) (uuid \"dddddddd-0000-4000-8000-0000000000b1\"))".to_string());
        let before = engine.design().render(super::DocId::Board);
        let error = engine.apply_batch(&[call("zone.fill", json!({}))]).unwrap_err().to_string();
        assert!(error.contains("custom rules do not compile"), "{error}");
        assert_eq!(engine.design().render(super::DocId::Board), before);
        let background = engine.zone_fill_input().unwrap().run(&crate::progress_reporter::ProgressReporter::new(0));
        assert!(background.unwrap_err().contains("custom rules do not compile"), "the background fill refuses too");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_zone_and_route_commands_that_refill_refuse_rules_that_do_not_compile_and_say_why() {
        let dir = crate::test_ref::scratch("teardrop-broken-rules-callers");
        let file = dir.join("b.kicad_pcb");
        std::fs::write(&file, crate::pcb::write_board(&crate::pcb::board::Board::default())).unwrap();
        std::fs::write(dir.join("b.kicad_dru"), "(version 1)\n(rule \"broken\" (constraint clearance (min").unwrap();
        let mut engine = Engine::open(&file).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        let zone = "eeeeeeee-0000-4000-8000-0000000000a1";
        add(&mut engine, format!("(zone (net 0) (net_name \"\") (layer \"F.Cu\") (uuid \"{zone}\") (hatch edge 0.5) (connect_pads (clearance 0.5)) (min_thickness 0.25) (fill yes (thermal_gap 0.5) (thermal_bridge_width 0.5)) (polygon (pts (xy 0 0) (xy 5 0) (xy 5 5) (xy 0 5))))"));
        let before = engine.design().render(super::DocId::Board);
        let error = engine.apply_batch(&[call("zone.fill_selected", json!({ "zones": [zone] }))]).unwrap_err().to_string();
        assert!(error.contains("custom rules do not compile"), "{error}");
        assert_eq!(engine.design().render(super::DocId::Board), before);
        let inputs = super::super::pcb_route::RouterInputs::of(engine.design(), engine.project.as_ref(), None, None);
        let mut board = engine.design().pcb().clone();
        let error = super::super::pcb_route_auto::planes::refill(&mut board, &inputs, &super::super::job::Job::default(), false).unwrap_err();
        assert!(error.contains("custom rules do not compile"), "{error}");
    }

    fn copper_teardrops(engine: &Engine) -> Vec<crate::pcb::zone::Zone> {
        teardrops(engine).into_iter().filter(|zone| zone.is_on_copper_layer()).collect()
    }

    fn bare_t(name: &str) -> Engine {
        let mut engine = super::super::pcb_tests::board_with_project(name, "");
        add(&mut engine, arm(LEFT, (5.0, 10.0), (10.0, 10.0)));
        add(&mut engine, arm(RIGHT, (10.0, 10.0), (15.0, 10.0)));
        add(&mut engine, arm(UP, (10.0, 6.0), (10.0, 10.0)));
        engine
    }

    fn enable_t_junctions() -> Call {
        call("board.edit_teardrops", json!({ "action": "add", "t_junctions": true }))
    }

    #[test]
    fn deleting_the_stem_in_the_batch_that_adds_the_fillets_leaves_no_fillet_behind() {
        let mut control = bare_t("t-batch-control");
        control.apply_batch(&[enable_t_junctions()]).unwrap();
        assert_eq!(copper_teardrops(&control).len(), 2, "without the deletion the batch gives the two fillets");
        let mut engine = bare_t("t-batch-delete");
        engine.apply_batch(&[enable_t_junctions(), call("item.delete", json!({ "ids": [UP] }))]).unwrap();
        assert!(copper_teardrops(&engine).is_empty(), "the fillets of a deleted stem are gone");
        assert_the_teardrops_of_a_full_rebuild(&engine, None);
    }

    #[test]
    fn a_stem_that_moves_after_its_fillets_were_made_in_the_same_batch_has_the_fillets_of_its_new_place() {
        let mut engine = bare_t("t-add-fill-move");
        engine.apply_batch(&[enable_t_junctions(), call("item.move", json!({ "ids": [UP], "dx": 1_000_000, "dy": 0 }))]).unwrap();
        assert_eq!(copper_teardrops(&engine).len(), 2, "the stem still ends on the crossing track");
        assert_the_teardrops_of_a_full_rebuild(&engine, None);
        let mut away = bare_t("t-add-fill-move-away");
        away.apply_batch(&[enable_t_junctions(), call("item.move", json!({ "ids": [UP], "dx": 0, "dy": -1_000_000 }))]).unwrap();
        assert!(copper_teardrops(&away).is_empty(), "a stem 1 mm off the crossing track has no fillet");
        assert_the_teardrops_of_a_full_rebuild(&away, None);
    }

    #[test]
    fn a_command_that_does_not_regenerate_teardrops_does_not_hide_the_edits_before_it() {
        let mut engine = split_t();
        assert_eq!(copper_teardrops(&engine).len(), 2);
        engine.apply_batch(&[call("item.delete", json!({ "ids": [UP] })), call("item.set", json!({ "id": LEFT, "property": "locked", "value": true }))]).unwrap();
        assert!(copper_teardrops(&engine).is_empty(), "locking another track after the deletion leaves the fillets of the deleted stem gone");
        let mut filled = split_t();
        filled.apply_batch(&[call("item.delete", json!({ "ids": [UP] })), call("zone.fill_dirty", json!({}))]).unwrap();
        assert!(copper_teardrops(&filled).is_empty(), "a fill after the deletion does too");
    }

    #[test]
    fn fillets_that_are_unfilled_still_follow_a_fourth_arm_and_a_deleted_stem() {
        let mut engine = split_t();
        assert_eq!(copper_teardrops(&engine).len(), 2);
        assert!(teardrops(&engine).iter().all(|zone| zone.is_filled), "the fillets start filled");
        engine.apply_batch(&[call("zone.unfill", json!({}))]).unwrap();
        assert_eq!(copper_teardrops(&engine).len(), 2, "unfilling keeps the fillets");
        assert!(teardrops(&engine).iter().all(|zone| !zone.is_filled), "the fillets are unfilled");
        add(&mut engine, arm(DOWN, (10.0, 10.0), (10.0, 14.0)));
        assert_eq!(copper_teardrops(&engine).len(), 4, "the fourth arm gives a fillet in each of the four corners");
        assert_distinct_ids(&engine);
        assert_the_teardrops_of_a_full_rebuild(&engine, None);
        engine.apply_batch(&[call("zone.unfill", json!({}))]).unwrap();
        assert_eq!(copper_teardrops(&engine).len(), 4);
        engine.apply_batch(&[call("item.delete", json!({ "ids": [DOWN, UP] }))]).unwrap();
        assert!(copper_teardrops(&engine).is_empty(), "no unfilled fillet is left without its stem");
        assert_the_teardrops_of_a_full_rebuild(&engine, None);
    }

    #[test]
    fn a_via_of_the_same_net_added_at_a_junction_replaces_its_fillets_and_deleting_it_brings_them_back() {
        const PLAIN_VIA: &str = "dddddddd-0000-4000-8000-0000000000c1";
        let mut engine = split_t();
        let before: Vec<_> = teardrops(&engine).iter().map(|zone| (zone.uuid, zone.outline.clone())).collect();
        add(&mut engine, format!("(via (at 10 10) (size 1) (drill 0.3) (layers \"F.Cu\" \"B.Cu\") (net \"N1\") (uuid \"{PLAIN_VIA}\"))"));
        let with_via: Vec<_> = teardrops(&engine).iter().map(|zone| (zone.uuid, zone.outline.clone())).collect();
        assert_ne!(with_via, before, "the junction is a via contact now and the fillets of the bare junction are gone");
        assert_the_teardrops_of_a_full_rebuild(&engine, None);
        engine.apply_batch(&[call("item.delete", json!({ "ids": [PLAIN_VIA] }))]).unwrap();
        let restored: Vec<_> = teardrops(&engine).iter().map(|zone| (zone.uuid, zone.outline.clone())).collect();
        assert_eq!(restored, before);
    }

    fn pad_footprint(id: u32, at: (f64, f64), shape: &str, size: f64) -> String {
        let (footprint, first, second, pad) = (format!("eeeeeeee-0000-4000-8000-{id:012x}"), format!("eeeeeeee-0000-4000-8000-{:012x}", id + 1), format!("eeeeeeee-0000-4000-8000-{:012x}", id + 2), format!("eeeeeeee-0000-4000-8000-{:012x}", id + 3));
        format!(
            "(footprint \"R\" (layer \"F.Cu\") (uuid \"{footprint}\") (at {} {}) (property \"Reference\" \"R{id}\" (at 0 -2 0) (layer \"F.Fab\") (uuid \"{first}\") (effects (font (size 1 1) (thickness 0.15)))) (property \"Value\" \"1k\" (at 0 2 0) (layer \"F.Fab\") (uuid \"{second}\") (effects (font (size 1 1) (thickness 0.15)))) (pad \"1\" smd {shape} (at 0 0) (size {size} {size}) (layers \"F.Cu\" \"F.Mask\") (net \"N1\") (uuid \"{pad}\")))",
            at.0, at.1
        )
    }

    #[test]
    fn deleting_a_pad_that_sits_beside_a_t_regenerates_the_fillets_of_the_t() {
        let mut engine = bare_t("t-pad-beside");
        add(&mut engine, pad_footprint(0x100, (11.0, 9.0), "circle", 0.9));
        engine.apply_batch(&[enable_t_junctions()]).unwrap();
        let with_pad = copper_teardrops(&engine).len();
        engine.apply_batch(&[call("item.delete", json!({ "ids": ["eeeeeeee-0000-4000-8000-000000000100"] }))]).unwrap();
        assert_eq!(copper_teardrops(&engine).len(), 2, "the two fillets of the bare T, {with_pad} with the pad beside it");
        assert_the_teardrops_of_a_full_rebuild(&engine, None);
        assert_distinct_ids(&engine);
    }

    #[test]
    fn deleting_a_square_pad_under_the_corner_of_a_diagonal_t_gives_the_fillets_of_a_board_that_never_had_it() {
        const PAD: &str = "eeeeeeee-0000-4000-8000-000000000200";
        let diagonal = |name: &str| {
            let mut engine = super::super::pcb_tests::board_with_project(name, "");
            add(&mut engine, arm(LEFT, (7.0, 13.0), (13.0, 7.0)));
            add(&mut engine, format!("(segment (start 10 10) (end 13 13) (width 0.2) (layer \"F.Cu\") (net \"N1\") (uuid \"{UP}\"))"));
            engine
        };
        let outlines = |engine: &Engine| {
            let mut all: Vec<_> = copper_teardrops(engine).iter().map(|zone| (zone.uuid, zone.outline.clone())).collect();
            all.sort_by_key(|(id, _)| *id);
            all
        };
        let mut never = diagonal("t-square-pad-never");
        never.apply_batch(&[enable_t_junctions()]).unwrap();
        let mut engine = diagonal("t-square-pad");
        add(&mut engine, pad_footprint(0x200, (9.05, 9.05), "rect", 2.0));
        engine.apply_batch(&[enable_t_junctions()]).unwrap();
        engine.apply_batch(&[call("item.delete", json!({ "ids": [PAD] }))]).unwrap();
        assert!(!copper_teardrops(&never).is_empty());
        assert_eq!(outlines(&engine), outlines(&never), "with the pad gone the fillets are those of the board that never had it");
        assert_the_teardrops_of_a_full_rebuild(&engine, None);
    }

    #[test]
    fn a_fillet_that_was_moved_off_the_id_of_a_deleted_table_cell_gets_its_own_id_back() {
        const TABLE: &str = "dddddddd-0000-4000-8000-0000000000d1";
        let own: Vec<Kiid> = copper_teardrops(&split_t()).iter().map(|zone| zone.uuid).collect();
        assert_eq!(own.len(), 2);
        let mut engine = bare_t("t-table-cell");
        add(&mut engine, format!("(table (column_count 1) (uuid \"{TABLE}\") (layer \"Dwgs.User\") (border (external yes) (header yes) (stroke (width 0.15) (type solid))) (separators (rows no) (cols yes) (stroke (width 0.1) (type solid))) (column_widths 6) (row_heights 3) (cells (table_cell \"c\" (start 30 30) (end 36 33) (margins 1 1 1 1) (span 1 1) (layer \"Dwgs.User\") (uuid \"{}\") (effects (font (size 1.27 1.27)) (justify left)))))", own[0]));
        engine.apply_batch(&[enable_t_junctions()]).unwrap();
        let moved: Vec<Kiid> = copper_teardrops(&engine).iter().map(|zone| zone.uuid).collect();
        assert_eq!(moved.len(), 2);
        assert!(!moved.contains(&own[0]), "the id of the table cell stays with the cell");
        assert_distinct_ids(&engine);
        assert_the_teardrops_of_a_full_rebuild(&engine, None);
        engine.apply_batch(&[call("item.delete", json!({ "ids": [TABLE] }))]).unwrap();
        let mut back: Vec<Kiid> = copper_teardrops(&engine).iter().map(|zone| zone.uuid).collect();
        back.sort();
        let mut own = own;
        own.sort();
        assert_eq!(back, own, "with the table gone the fillet has its own id again, as a full rebuild gives it");
        assert_the_teardrops_of_a_full_rebuild(&engine, None);
    }

    #[test]
    fn an_ordinary_zone_that_a_rule_names_regenerates_the_teardrop_it_encloses() {
        const BAND: &str = "dddddddd-0000-4000-8000-0000000000c3";
        let rules = "(version 1)\n(rule \"band\" (constraint edge_clearance (min 0.7mm)) (condition \"B.enclosedByArea('Band')\"))\n";
        let mut engine = two_pairs();
        engine.apply_batch(&[call("drc_rules.set", json!({ "text": rules }))]).unwrap();
        add(&mut engine, format!("(gr_line (start 5 10.9) (end 20 10.9) (stroke (width 0.1) (type default)) (layer \"Edge.Cuts\") (uuid \"{EDGE}\"))"));
        assert!(near_the_first_via(&engine)[0].outline[0].points.iter().any(|point| point.y > 10_200_000), "without the zone only 0.5 mm are kept from the edge");
        add(&mut engine, format!("(zone (net 0) (net_name \"\") (layer \"F.Cu\") (uuid \"{BAND}\") (name \"Band\") (hatch edge 0.5) (connect_pads (clearance 0.2)) (min_thickness 0.2) (fill (thermal_gap 0.5) (thermal_bridge_width 0.5)) (polygon (pts (xy 9 8) (xy 12.5 8) (xy 12.5 12) (xy 9 12))))"));
        assert!(near_the_first_via(&engine)[0].outline[0].points.iter().all(|point| point.y <= 10_200_000), "the zone makes the rule apply and the teardrop keeps 0.7 mm from the edge");
        assert_the_teardrops_of_a_full_rebuild(&engine, Some(rules));
    }

    #[test]
    fn group_leaves_out_a_teardrop_zone_that_the_file_holds() {
        use super::super::pcb_tests::{line, line_id};
        let zone_id = "eeeeeeee-0000-4000-8000-000000000001";
        let zone = format!("(zone (net 0) (net_name \"\") (layer \"F.Cu\") (uuid \"{zone_id}\") (hatch none 0.1) (attr (teardrop (type padvia))) (connect_pads yes (clearance 0)) (min_thickness 0.0254) (fill yes) (polygon (pts (xy 0 0) (xy 1 0) (xy 1 1))))");
        let empty = crate::pcb::write_board(&crate::pcb::board::Board::default());
        let dir = crate::test_ref::scratch("teardrop-group");
        let file = dir.join("b.kicad_pcb");
        let end = empty.rfind(')').unwrap();
        std::fs::write(&file, format!("{}{}\n{}\n{zone}\n)\n", &empty[..end], line(1, 0.0, 1.0, 0.0), line(2, 0.0, 1.0, 1.0))).unwrap();
        let mut engine = Engine::open(&file).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert!(engine.apply_batch(&[call("board_item.group", json!({ "ids": [line_id(1), zone_id] }))]).is_err());
        engine.apply_batch(&[call("board_item.group", json!({ "ids": [line_id(1), zone_id, line_id(2)] }))]).unwrap();
        let group = engine.design().parent_group(DocId::Board, Kiid::parse(&line_id(1)).unwrap()).unwrap();
        assert_eq!(engine.design().parent_group(DocId::Board, Kiid::parse(&line_id(2)).unwrap()), Some(group));
        assert_eq!(engine.design().parent_group(DocId::Board, Kiid::parse(zone_id).unwrap()), None);
    }

    fn loaded_pairs(name: &str) -> Engine {
        let made = two_pairs();
        let dir = crate::test_ref::scratch(name);
        let file = dir.join("b.kicad_pcb");
        std::fs::write(&file, crate::pcb::write_board(made.design().pcb())).unwrap();
        std::fs::write(dir.join("b.kicad_pro"), "{}").unwrap();
        let engine = Engine::open(&file).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert!(copper_teardrops(&engine).len() == 2 && copper_teardrops(&engine).iter().all(|zone| zone.teardrop_key == Kiid::NIL), "the file holds two teardrops that Kelvin did not make");
        engine
    }

    fn assert_the_copper_teardrops_of_a_full_rebuild(engine: &Engine, message: &str) {
        let outlines = |zones: Vec<crate::pcb::zone::Zone>| {
            let mut outlines: Vec<_> = zones.into_iter().map(|zone| format!("{:?}", zone.outline)).collect();
            outlines.sort();
            outlines
        };
        let mut rebuilt = engine.design().pcb().clone();
        let project = crate::project::project_file::ProjectFile::parse("{}").unwrap();
        crate::pcb::zone_fill::update_board_teardrops(&mut rebuilt, std::path::Path::new("none.kicad_pcb"), &project, None, "").unwrap();
        let expected = outlines(rebuilt.zones.iter().filter(|zone| zone.is_teardrop_area() && zone.is_on_copper_layer()).cloned().collect());
        assert_eq!(outlines(copper_teardrops(engine)), expected, "{message}");
    }

    #[test]
    fn teardrops_loaded_from_a_file_are_replaced_and_not_doubled_by_an_edit_beside_them() {
        let mut engine = loaded_pairs("teardrop-loaded");
        engine.apply_batch(&[call("item.move", json!({ "ids": [VIA], "dx": 0, "dy": 100_000 }))]).unwrap();
        assert_the_copper_teardrops_of_a_full_rebuild(&engine, "no teardrop of the file stays beside the one that was made again");
    }

    #[test]
    fn a_loaded_teardrop_that_the_edit_does_not_reach_is_replaced_when_its_via_is_regenerated() {
        let mut engine = loaded_pairs("teardrop-loaded-reach");
        add(&mut engine, "(gr_line (start 8.7 9.9) (end 8.7 10.1) (stroke (width 0.1) (type default)) (layer \"Dwgs.User\") (uuid \"dddddddd-0000-4000-8000-0000000000a3\"))".to_string());
        assert_eq!(copper_teardrops(&engine).len(), 2, "the via has its two teardrops and no third");
        assert_the_copper_teardrops_of_a_full_rebuild(&engine, "the teardrop of the file does not stay beside the regenerated one");
    }

    #[test]
    fn a_rule_area_added_near_a_teardrop_regenerates_it_when_a_rule_tests_the_area() {
        const BAND: &str = "dddddddd-0000-4000-8000-0000000000c2";
        let rules = "(version 1)\n(rule \"band\" (constraint edge_clearance (min 0.7mm)) (condition \"B.intersectsArea('Band')\"))\n";
        let mut engine = two_pairs();
        engine.apply_batch(&[call("drc_rules.set", json!({ "text": rules }))]).unwrap();
        add(&mut engine, format!("(gr_line (start 5 10.9) (end 20 10.9) (stroke (width 0.1) (type default)) (layer \"Edge.Cuts\") (uuid \"{EDGE}\"))"));
        let before = near_the_first_via(&engine);
        assert!(before[0].outline[0].points.iter().any(|point| point.y > 10_200_000), "without the area the teardrop keeps only 0.5 mm from the edge");
        add(&mut engine, format!("(zone (net 0) (net_name \"\") (layers \"F.Cu\") (uuid \"{BAND}\") (name \"Band\") (hatch edge 0.5) (keepout (tracks allowed) (vias allowed) (pads allowed) (copperpour allowed) (footprints allowed)) (polygon (pts (xy 10.3 8) (xy 13 8) (xy 13 12) (xy 10.3 12))))"));
        let after = near_the_first_via(&engine);
        assert!(after[0].outline[0].points.iter().all(|point| point.y <= 10_200_000), "the area makes the rule apply and the teardrop keeps 0.7 mm from the edge");
        assert_the_teardrops_of_a_full_rebuild(&engine, Some(rules));
    }

    #[test]
    fn the_ids_of_a_fillet_do_not_depend_on_which_junction_was_edited_before() {
        let (first, second) = ((("dddddddd-0000-4000-8000-000000000110", "dddddddd-0000-4000-8000-000000000111"), "dddddddd-0000-4000-8000-000000000112"), (("dddddddd-0000-4000-8000-000000000120", "dddddddd-0000-4000-8000-000000000121"), "dddddddd-0000-4000-8000-000000000122"));
        let mut engine = super::super::pcb_tests::board_with_project("t-history-free-ids", "");
        for (((left, right), up), y) in [(first, 10.0), (second, 30.0)] {
            add(&mut engine, arm(left, (5.0, y), (10.0, y)));
            add(&mut engine, arm(right, (10.0, y), (15.0, y)));
            add(&mut engine, arm(up, (10.0, y - 4.0), (10.0, y)));
        }
        engine.apply_batch(&[call("board.edit_teardrops", json!({ "action": "add", "t_junctions": true }))]).unwrap();
        assert_eq!(copper_teardrops(&engine).len(), 4);
        assert_distinct_ids(&engine);
        engine.apply_batch(&[call("item.delete", json!({ "ids": [first.0.0, first.0.1, first.1] }))]).unwrap();
        assert_eq!(copper_teardrops(&engine).len(), 2, "the second junction keeps its fillets");
        assert_the_teardrops_of_a_full_rebuild(&engine, None);
    }

    #[test]
    fn locking_a_via_leaves_the_teardrops_alone() {
        let mut engine = two_pairs();
        let before = teardrops(&engine);
        engine.apply_batch(&[call("item.set", json!({ "id": VIA, "property": "locked", "value": true }))]).unwrap();
        assert_eq!(teardrops(&engine), before);
    }

    #[test]
    fn an_edit_gives_the_teardrops_of_a_full_rebuild() {
        let mut engine = two_pairs();
        engine.apply_batch(&[call("item.move", json!({ "ids": [VIA, FAR_TRACK], "dx": 100_000, "dy": 150_000 }))]).unwrap();
        let mut rebuilt = engine.design().pcb().clone();
        let project = crate::project::project_file::ProjectFile::parse("{}").unwrap();
        crate::pcb::zone_fill::update_board_teardrops(&mut rebuilt, std::path::Path::new("none.kicad_pcb"), &project, None, "").expect("the rules compile");
        let full: Vec<_> = rebuilt.zones.iter().filter(|zone| zone.is_teardrop_area()).collect();
        let incremental = teardrops(&engine);
        assert_eq!(full.len(), incremental.len());
        for zone in full {
            let found = incremental.iter().find(|other| other.uuid == zone.uuid).expect("the same teardrop ids");
            assert_eq!(found.outline, zone.outline);
        }
    }
}
