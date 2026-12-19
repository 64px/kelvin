// Port of KiCad 10.0.8 pcbnew/board_commit.cpp: the teardrop part of BOARD_COMMIT::Push.

use std::collections::{BTreeMap, BTreeSet};

use crate::kiid::Kiid;
use crate::pcb::board::Board;
use crate::pcb::design_settings::BoardDesignSettings;
use crate::pcb::item::Drawing;
use crate::pcb::dimension_geom::dimension_bbox;
use crate::pcb::footprint::Footprint;
use crate::geom::box2::Box2I;
use crate::pcb::item_bbox::{drawing_bbox, footprint_bbox, text_bbox};
use crate::pcb::drc::geometry::zone_bbox;
use crate::pcb::layer::{Lset, PcbLayerId, EDGE_CUTS, MARGIN};
use crate::pcb::pad::PadAttrib;
use crate::pcb::teardrop::{Contact, DirtyCopper, TeardropEdit};
use crate::pcb::track::BoardTrack;
use crate::pcb::zone::Zone;

use super::checks::rules_error_text;
use super::commit::{Commit, Seen};
use super::design::{DocId, Item};
use super::pcb_item::{BoardItem, BoardRef};
use super::CommandError;

fn copper_layers(board: &Board, set: Lset) -> Vec<PcbLayerId> {
    let board_copper = Lset::all_cu_mask(board.copper_layer_count);
    set.cu_stack().into_iter().filter(|layer| board_copper.contains(*layer)).collect()
}

fn drawing_copper(edit: &mut TeardropEdit, board: &Board, footprint: Option<&Footprint>, drawing: &Drawing) {
    let layers = drawing.layer_set();
    if let Drawing::Shape(shape) = drawing
        && (layers.contains(EDGE_CUTS) || layers.contains(MARGIN))
    {
        edit.obstacles.push(shape.base.bounding_box(board.design.max_error));
    }
    let layers = copper_layers(board, drawing.layer_set());
    if layers.is_empty() {
        return;
    }
    let (bbox, net) = match drawing {
        Drawing::Shape(shape) => (shape.base.bounding_box(board.design.max_error), shape.net),
        Drawing::Dimension(dimension) => (dimension_bbox(board, footprint, dimension), 0),
        _ => match drawing_bbox(board, footprint, drawing) {
            Some(bbox) => (bbox, 0),
            None => return,
        },
    };
    edit.copper.push(DirtyCopper { bbox, net, layers });
}

fn collect(commit: &Commit, board: &Board, max_error: i32) -> TeardropEdit {
    let mut items = Vec::new();
    for (_, before, after) in commit.touched_after_fills(|doc| doc == DocId::Board) {
        for item in [before, after] {
            if let Some(Seen::Board(item)) = item {
                items.push(item);
            }
        }
    }
    teardrop_edit(board, &items, |track| commit.track_links(track).copied().collect(), |footprint| commit.design().pad_boxes(footprint, max_error))
}

pub fn teardrop_edit(board: &Board, items: &[BoardRef], track_links: impl Fn(&Kiid) -> Vec<Kiid>, pad_boxes: impl Fn(&Footprint) -> std::sync::Arc<Vec<crate::geom::box2::Box2I>>) -> TeardropEdit {
    let mut edit = TeardropEdit::default();
    for &item in items {
        match item {
            BoardRef::Footprint(footprint) => {
                for (pad, &bbox) in footprint.pads.iter().zip(pad_boxes(footprint).iter()) {
                    edit.pads_and_vias.insert(pad.uuid);
                    let layers = copper_layers(board, pad.padstack.layer_set);
                    edit.contacts.push(Contact { area: bbox, layers: layers.clone() });
                    edit.copper.push(DirtyCopper { bbox, net: pad.net, layers });
                    if pad.attribute == PadAttrib::Npth {
                        edit.obstacles.push(bbox);
                    }
                }
                for drawing in &footprint.drawings {
                    drawing_copper(&mut edit, board, Some(footprint), drawing);
                }
                edit.obstacles.extend(footprint.zones.iter().filter(|zone| zone.is_track_keepout()).map(zone_bbox));
                edit.areas.extend(footprint.zones.iter().filter(|zone| zone.is_rule_area).map(zone_bbox));
                edit.areas.extend(footprint_bbox(board, footprint, false));
                for field in &footprint.fields {
                    let layers = copper_layers(board, Lset::of(&[field.text.layer]));
                    if !layers.is_empty() {
                        edit.copper.push(DirtyCopper { bbox: text_bbox(board, Some(footprint), &field.text), net: 0, layers });
                    }
                }
            }
            BoardRef::Track(BoardTrack::Track(track)) => {
                edit.tracks.insert(track.uuid);
                for end in [track.start, track.end] {
                    edit.contacts.push(Contact { area: Box2I::by_corners(end, end), layers: vec![track.layer] });
                }
                edit.copper.push(DirtyCopper { bbox: track.bounding_box(board), net: track.net, layers: vec![track.layer] });
                edit.pads_and_vias.extend(track_links(&track.uuid));
            }
            BoardRef::Track(BoardTrack::Via(via)) => {
                edit.pads_and_vias.insert(via.uuid);
                let board_copper = Lset::all_cu_mask(board.copper_layer_count);
                let layers: Vec<PcbLayerId> = board_copper.cu_stack().into_iter().filter(|layer| via.is_on_layer(*layer, board)).collect();
                edit.contacts.push(Contact { area: via.bounding_box(), layers: layers.clone() });
                edit.copper.push(DirtyCopper { bbox: via.bounding_box(), net: via.net, layers });
            }
            BoardRef::Drawing(drawing) => drawing_copper(&mut edit, board, None, drawing),
            BoardRef::Zone(zone) if zone.is_track_keepout() => edit.obstacles.push(zone_bbox(zone)),
            BoardRef::Zone(zone) if zone.is_rule_area => edit.areas.push(zone_bbox(zone)),
            _ => {}
        }
    }
    edit
}

pub fn teardrops_possible(board: &Board, anchored: bool, track_enabled: bool) -> bool {
    anchored
        || track_enabled
        || board.footprints.iter().flat_map(|footprint| &footprint.pads).any(|pad| pad.teardrop.enabled)
        || board.tracks.iter().any(|track| matches!(track, BoardTrack::Via(via) if via.teardrop.enabled))
}

pub(super) fn push_hook(commit: &mut Commit) -> Result<(), CommandError> {
    if commit.skips_teardrops() {
        return Ok(());
    }
    let Some(anchors) = commit.teardrop_anchors().cloned() else { return Ok(()) };
    let Some((path, board)) = &commit.design().board else { return Ok(()) };
    if board.legacy_teardrops {
        return Ok(());
    }
    let project = commit.project_file().ok();
    let settings = BoardDesignSettings::load(project, board);
    if !teardrops_possible(board, !anchors.is_empty(), settings.track_teardrops_enabled()) {
        return Ok(());
    }
    let edit = collect(commit, board, settings.max_error);
    if edit.is_empty() {
        return Ok(());
    }
    let (path, mut rebuilt) = (path.clone(), (**board).clone());
    let mut taken = commit.design().reader_ids(DocId::Board);
    for id in teardrop_zones(board).keys() {
        taken.remove(id);
    }
    let rules = commit.design().rules_source();
    crate::pcb::zone_fill::update_board_teardrops_after_edit(&mut rebuilt, &path, project, rules.text, &rules.name, &anchors, edit)
        .map_err(|error| CommandError::Refused(format!("the teardrops were not updated: {}", rules_error_text(error))))?;
    free_teardrop_ids(&mut rebuilt, taken);
    merge_teardrops(commit, &rebuilt)
}

pub fn free_teardrop_ids(rebuilt: &mut Board, mut taken: BTreeSet<Kiid>) {
    for zone in rebuilt.zones.iter_mut().filter(|zone| zone.is_teardrop_area()) {
        // Forced by the item ids of Kelvin's boards: every id is unique, and the id of a teardrop (the combined ids of a track and a pad) can equal the id of another item, so the teardrop takes the next free id.
        while taken.contains(&zone.uuid) {
            zone.uuid.increment();
        }
        taken.insert(zone.uuid);
    }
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
    fn a_teardrop_id_that_equals_another_items_id_takes_the_next_free_id() {
        let taken = "00000000-0000-0000-0000-000000000002";
        let mut engine = board("teardrop-id-collision", "");
        add(&mut engine, format!("(gr_line (start 0 0) (end 1 1) (stroke (width 0.1) (type default)) (layer \"Edge.Cuts\") (uuid \"{taken}\"))"));
        add(&mut engine, via("dddddddd-0000-4000-8000-000000000001", 10.0, 10.0));
        add(&mut engine, track("dddddddd-0000-4000-8000-000000000003", 10.0, 10.0));
        let made = teardrops(&engine);
        assert_eq!(made.len(), 1);
        assert_ne!(made[0].uuid.to_string(), taken);
        engine.apply_batch(&[call("item.move", json!({ "ids": ["dddddddd-0000-4000-8000-000000000001"], "dx": 0, "dy": 100_000 }))]).unwrap();
        assert_eq!(teardrops(&engine).iter().map(|zone| zone.uuid).collect::<Vec<_>>(), vec![made[0].uuid]);
    }

    const KEEPOUT: &str = "dddddddd-0000-4000-8000-0000000000a1";
    const EDGE: &str = "dddddddd-0000-4000-8000-0000000000a2";

    fn assert_the_teardrops_of_a_full_rebuild(engine: &Engine, rules: Option<&str>) {
        let mut rebuilt = engine.design().pcb().clone();
        let project = engine.project.as_ref().map_or_else(|| crate::project::project_file::ProjectFile::parse("{}").unwrap(), |project| project.file.clone());
        crate::pcb::zone_fill::update_board_teardrops(&mut rebuilt, std::path::Path::new("none.kicad_pcb"), &project, rules, "").unwrap();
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

    #[test]
    fn deleting_the_stem_in_the_batch_that_adds_the_fillets_leaves_no_fillet_behind() {
        let mut engine = super::super::pcb_tests::board_with_project("t-batch-delete", "");
        add(&mut engine, arm(LEFT, (5.0, 10.0), (10.0, 10.0)));
        add(&mut engine, arm(RIGHT, (10.0, 10.0), (15.0, 10.0)));
        add(&mut engine, arm(UP, (10.0, 6.0), (10.0, 10.0)));
        engine
            .apply_batch(&[call("board.edit_teardrops", json!({ "action": "add", "t_junctions": true })), call("item.delete", json!({ "ids": [UP] }))])
            .unwrap();
        assert!(copper_teardrops(&engine).is_empty(), "the fillets of a deleted stem are gone");
        assert_the_teardrops_of_a_full_rebuild(&engine, None);
    }

    #[test]
    fn fillets_that_are_unfilled_still_follow_a_fourth_arm_and_a_deleted_stem() {
        let mut engine = split_t();
        assert!(teardrops(&engine).iter().all(|zone| zone.is_filled), "the fillets start filled");
        engine.apply_batch(&[call("zone.unfill", json!({}))]).unwrap();
        assert!(teardrops(&engine).iter().all(|zone| !zone.is_filled), "the fillets are unfilled");
        add(&mut engine, arm(DOWN, (10.0, 10.0), (10.0, 14.0)));
        assert_eq!(copper_teardrops(&engine).len(), 4, "the fourth arm gives a fillet in each of the four corners");
        assert_distinct_ids(&engine);
        assert_the_teardrops_of_a_full_rebuild(&engine, None);
        engine.apply_batch(&[call("zone.unfill", json!({}))]).unwrap();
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

    #[test]
    fn copper_text_barcodes_and_dimensions_are_dirty_copper_and_silk_is_not() {
        let item = |layer: &str| {
            format!(
                "(gr_text \"T\" (at 10 10 0) (layer \"{layer}\") (uuid \"dddddddd-0000-4000-8000-0000000000a1\") (effects (font (size 1 1) (thickness 0.15))))
(barcode (at 20 20 0) (layer \"{layer}\") (size 5 5) (text \"a\") (text_height 1) (type qr) (ecc_level M) (hide no) (knockout no) (uuid \"dddddddd-0000-4000-8000-0000000000a2\"))
(dimension (type orthogonal) (layer \"{layer}\") (uuid \"dddddddd-0000-4000-8000-0000000000a3\") (pts (xy 30 30) (xy 40 33)) (height 3) (orientation 0) (format (prefix \"\") (suffix \"\") (units 3) (units_format 1) (precision 4)) (style (thickness 0.2) (arrow_length 1.27) (text_position_mode 0) (arrow_direction outward) (extension_height 0.5) (extension_offset 0.5) (keep_text_aligned yes)) (gr_text \"3\" (at 35 35 0) (layer \"{layer}\") (uuid \"dddddddd-0000-4000-8000-0000000000a4\") (effects (font (size 1 1) (thickness 0.15)))))"
            )
        };
        let dirty = |layer: &str| {
            let text = format!("(kicad_pcb (version 20260206) (generator \"pcbnew\") (generator_version \"10.0\") (general (thickness 1.6)) (paper \"A3\") (layers (0 \"F.Cu\" signal) (2 \"B.Cu\" signal) (25 \"Edge.Cuts\" user) (37 \"F.SilkS\" user)) (setup (pad_to_mask_clearance 0)) {})", item(layer));
            let board = crate::pcb::parse_board(&text).expect("the board parses");
            let mut edit = crate::pcb::teardrop::TeardropEdit::default();
            for drawing in &board.drawings {
                super::drawing_copper(&mut edit, &board, None, drawing);
            }
            edit.copper.len()
        };
        assert_eq!(dirty("F.Cu"), 3);
        assert_eq!(dirty("F.SilkS"), 0);
    }
}
