// Port of KiCad 10.0.8 qa/tests/pcbnew/test_teardrop_uuid.cpp and qa/tests/pcbnew/test_teardrop_shorts.cpp.

use std::path::PathBuf;

use crate::geom::shape::ErrorLoc;
use crate::geom::shape_poly_set::ShapePolySet;
use crate::kiid::Kiid;
use crate::pcb::design_settings::BoardDesignSettings;
use crate::pcb::drc::geometry::zone_outline_poly_set;
use crate::pcb::layer::F_CU;
use crate::pcb::units::mm_to_iu;
use crate::pcb::teardrop::update_teardrops;
use crate::pcb::zone_fill::{fill_board_zones, with_board_rules, FillReport};
use crate::project::project_file::ProjectFile;

#[test]
fn combine_track_and_pad_uuids() {
    let (track, pad) = (Kiid::random(), Kiid::random());
    let teardrop = Kiid::combine(&track, &pad);
    assert_ne!(teardrop, track);
    assert_ne!(teardrop, pad);
    assert_eq!(teardrop, Kiid::combine(&track, &pad));
}

#[test]
fn mask_uuid_is_incremented_from_teardrop_uuid() {
    let (track, pad) = (Kiid::random(), Kiid::random());
    let teardrop = Kiid::combine(&track, &pad);
    let mut mask = Kiid::combine(&track, &pad);
    mask.increment();
    assert_ne!(mask, teardrop);
    let mut mask_again = Kiid::combine(&track, &pad);
    mask_again.increment();
    assert_eq!(mask, mask_again);
}

#[test]
fn different_tracks_produce_different_teardrop_uuids() {
    let (first, second, pad) = (Kiid::random(), Kiid::random(), Kiid::random());
    assert_ne!(Kiid::combine(&first, &pad), Kiid::combine(&second, &pad));
    assert_eq!(Kiid::combine(&first, &pad), Kiid::combine(&first, &pad));
}

#[test]
fn no_teardrop_on_zone_connected_thermal_pad() {
    let root = PathBuf::from(std::env::var("KELVIN_REF").expect("KELVIN_REF is set in .cargo/config.toml"));
    let path = root.join("kicad/qa/data/pcbnew/teardrop_qfn_thermal_pad_zone.kicad_pcb");
    let text = std::fs::read_to_string(&path).expect("the board exists");
    let mut board = crate::pcb::parse_board(&text).expect("the board parses");
    fill_board_zones(&mut board, &path);
    let project = std::fs::read_to_string(path.with_extension("kicad_pro")).ok().and_then(|text| ProjectFile::parse(&text).ok());
    with_board_rules(&mut board, &path, |board, rules| {
        update_teardrops(board, rules);
        FillReport { refill_converged: true, refused: Vec::new() }
    });

    let max_error = BoardDesignSettings::load(project.as_ref(), &board).max_error;
    let exposed = board
        .footprints
        .iter()
        .filter(|footprint| footprint.reference() == "U2")
        .flat_map(|footprint| footprint.pads.iter())
        .filter(|pad| pad.number == "33" && pad.padstack.copper_layer(F_CU).shape.size.x > mm_to_iu(3.0))
        .last()
        .expect("U2 has the exposed pad");
    let mut pad_poly = ShapePolySet::new();
    exposed.transform_shape_to_polygon(&mut pad_poly, F_CU, 0, max_error, ErrorLoc::Inside, max_error);

    let on_pad = board
        .zones
        .iter()
        .filter(|zone| zone.is_teardrop_area() && zone.first_layer() == F_CU)
        .filter(|zone| {
            let mut overlap = zone_outline_poly_set(zone);
            overlap.boolean_intersection(&pad_poly);
            !overlap.is_empty()
        })
        .count();
    assert_eq!(on_pad, 0);
}

#[test]
fn zero_curve_segcount_loads_as_straight_edges_after_a_curved_legacy_option() {
    let text = r#"{ "board": { "design_settings": {
        "teardrop_options": [{ "td_curve_segcount": 1 }],
        "teardrop_parameters": [{ "td_target_name": "td_track_end", "td_curve_segcount": 0 }]
    } } }"#;
    let file = ProjectFile::parse(text).expect("the project parses");
    let settings = BoardDesignSettings::load(Some(&file), &crate::pcb::board::Board::default());
    assert!(!settings.teardrop_track.curved_edges);
}

const TEARDROP_PARAMETERS: &str = "(teardrops (best_length_ratio 0.5) (max_length 1) (best_width_ratio 1) (max_width 2) (curved_edges no) (filter_ratio 0.9) (enabled yes) (allow_two_segments yes) (prefer_zone_connections yes))";

fn via_and_track_board(extra: &str) -> crate::pcb::board::Board {
    let text = format!(
        "(kicad_pcb (version 20241229) (generator \"pcbnew\") (generator_version \"9.0\") (general (thickness 1.6)) (paper \"A4\")
  (layers (0 \"F.Cu\" signal) (2 \"B.Cu\" signal) (25 \"Edge.Cuts\" user))
  (setup (pad_to_mask_clearance 0))
  (net 0 \"\") (net 1 \"N1\")
  (via (at 10 10) (size 1) (drill 0.3) (layers \"F.Cu\" \"B.Cu\") (net 1) {TEARDROP_PARAMETERS} (uuid \"dddddddd-0000-4000-8000-000000000001\"))
  (segment (start 10 10) (end 15 10) (width 0.2) (layer \"F.Cu\") (net 1) (uuid \"dddddddd-0000-4000-8000-000000000002\"))
{extra})"
    );
    let mut board = crate::pcb::parse_board(&text).expect("the board parses");
    let project = ProjectFile::parse("{}").unwrap();
    crate::pcb::zone_fill::update_board_teardrops(&mut board, std::path::Path::new("none.kicad_pcb"), &project);
    board
}

fn teardrop_boxes(board: &crate::pcb::board::Board) -> Vec<crate::geom::box2::Box2I> {
    board.zones.iter().filter(|zone| zone.is_teardrop_area() && zone.is_on_copper_layer()).map(|zone| zone_outline_poly_set(zone).bbox(0)).collect()
}

#[test]
fn a_teardrop_that_would_reach_a_keepout_for_tracks_is_left_out() {
    let keepout = "(zone (net 0) (net_name \"\") (layers \"F.Cu\") (uuid \"cccccccc-0000-4000-8000-000000000001\") (hatch edge 0.5) (keepout (tracks not_allowed) (vias allowed) (pads allowed) (copperpour allowed) (footprints allowed)) (polygon (pts (xy 10.7 8) (xy 13 8) (xy 13 12) (xy 10.7 12))))";
    assert_eq!(teardrop_boxes(&via_and_track_board("")).len(), 1);
    assert_eq!(teardrop_boxes(&via_and_track_board(keepout)).len(), 0);
}

#[test]
fn a_teardrop_is_narrowed_until_it_keeps_the_copper_to_edge_clearance() {
    let edge = |y: f64| format!("(gr_line (start 5 {y}) (end 20 {y}) (stroke (width 0.1) (type default)) (layer \"Edge.Cuts\") (uuid \"cccccccc-0000-4000-8000-000000000002\"))");
    let free = teardrop_boxes(&via_and_track_board(&edge(40.0)));
    let near = teardrop_boxes(&via_and_track_board(&edge(10.9)));
    assert_eq!((free.len(), near.len()), (1, 1));
    assert!(free[0].bottom() > mm_to_iu(10.4), "the unclipped teardrop reaches {}", free[0].bottom());
    assert!(near[0].bottom() <= mm_to_iu(10.9 - 0.05 - 0.5), "the clipped teardrop reaches {}", near[0].bottom());
}

fn t_junction_board(project: &str, extra: &str) -> crate::pcb::board::Board {
    let text = format!(
        "(kicad_pcb (version 20241229) (generator \"pcbnew\") (generator_version \"9.0\") (general (thickness 1.6)) (paper \"A4\")
  (layers (0 \"F.Cu\" signal) (2 \"B.Cu\" signal) (25 \"Edge.Cuts\" user))
  (setup (pad_to_mask_clearance 0))
  (net 0 \"\") (net 1 \"N1\")
  (segment (start 5 10) (end 15 10) (width 0.4) (layer \"F.Cu\") (net 1) (uuid \"dddddddd-0000-4000-8000-000000000001\"))
  (segment (start 10 6) (end 10 10) (width 0.2) (layer \"F.Cu\") (net 1) (uuid \"dddddddd-0000-4000-8000-000000000002\"))
{extra})"
    );
    let mut board = crate::pcb::parse_board(&text).expect("the board parses");
    let project = ProjectFile::parse(project).unwrap();
    crate::pcb::zone_fill::update_board_teardrops(&mut board, std::path::Path::new("none.kicad_pcb"), &project);
    board
}

const STRAIGHT_T_JUNCTION: &str = r#"{ "board": { "design_settings": { "teardrop_parameters": [
    { "td_target_name": "td_t_junction", "td_enabled": true, "td_curve_segcount": 0 } ] } } }"#;

fn sorted_boxes(board: &crate::pcb::board::Board) -> Vec<[i32; 4]> {
    let mut boxes: Vec<[i32; 4]> = teardrop_boxes(board).iter().map(|b| [b.left(), b.top(), b.right(), b.bottom()]).collect();
    boxes.sort();
    boxes
}

fn mm4(left: f64, top: f64, right: f64, bottom: f64) -> [i32; 4] {
    [mm_to_iu(left), mm_to_iu(top), mm_to_iu(right), mm_to_iu(bottom)]
}

#[test]
fn a_stem_ending_on_a_track_gets_a_fillet_in_each_inside_corner_of_the_hand_computed_size() {
    let board = t_junction_board(STRAIGHT_T_JUNCTION, "");
    assert_eq!(sorted_boxes(&board), vec![mm4(9.4, 9.4, 10.0, 10.0), mm4(10.0, 9.4, 10.6, 10.0)]);
}

#[test]
fn t_junction_fillets_are_off_until_the_target_is_enabled() {
    assert!(teardrop_boxes(&t_junction_board("{}", "")).is_empty());
}

#[test]
fn a_t_junction_fillet_shrinks_to_stay_out_of_a_keepout_for_tracks() {
    let keepout = "(zone (net 0) (net_name \"\") (layers \"F.Cu\") (uuid \"cccccccc-0000-4000-8000-000000000001\") (hatch edge 0.5) (keepout (tracks not_allowed) (vias allowed) (pads allowed) (copperpour allowed) (footprints allowed)) (polygon (pts (xy 10.3 8) (xy 12 8) (xy 12 12) (xy 10.3 12))))";
    let boxes = sorted_boxes(&t_junction_board(STRAIGHT_T_JUNCTION, keepout));
    assert_eq!(boxes.len(), 2);
    assert_eq!(boxes[0], mm4(9.4, 9.4, 10.0, 10.0));
    assert!(boxes[1][2] > mm_to_iu(10.2) && boxes[1][2] <= mm_to_iu(10.3), "the right fillet reaches {}", boxes[1][2]);
}
