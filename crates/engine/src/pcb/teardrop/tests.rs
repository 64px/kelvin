// Port of KiCad 10.0.8 qa/tests/pcbnew/test_teardrop_uuid.cpp and qa/tests/pcbnew/test_teardrop_shorts.cpp.

use std::path::PathBuf;

use crate::geom::shape::ErrorLoc;
use crate::geom::V2;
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
        update_teardrops(board, rules).expect("the test rules compile");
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

const BOARD_HEAD: &str = "(kicad_pcb (version 20241229) (generator \"pcbnew\") (generator_version \"9.0\") (general (thickness 1.6)) (paper \"A4\")
  (layers (0 \"F.Cu\" signal) (2 \"B.Cu\" signal) (25 \"Edge.Cuts\" user) (39 \"Margin\" user))
  (setup (pad_to_mask_clearance 0))
  (net 0 \"\") (net 1 \"N1\")";

fn teardrops_of(items: &str, project: &str, rules: Option<&str>) -> Result<crate::pcb::board::Board, crate::pcb::drc::engine::RulesError> {
    let mut board = crate::pcb::parse_board(&format!("{BOARD_HEAD}\n{items})")).expect("the board parses");
    let project = ProjectFile::parse(project).unwrap();
    crate::pcb::zone_fill::update_board_teardrops(&mut board, std::path::Path::new("none.kicad_pcb"), &project, rules, "").map(|()| board)
}

fn via_and_track_board(extra: &str) -> crate::pcb::board::Board {
    via_and_track_board_with_rules(extra, None)
}

fn via_and_track_board_with_rules(extra: &str, rules: Option<&str>) -> crate::pcb::board::Board {
    let items = format!(
        "(via (at 10 10) (size 1) (drill 0.3) (layers \"F.Cu\" \"B.Cu\") (net 1) {TEARDROP_PARAMETERS} (uuid \"dddddddd-0000-4000-8000-000000000001\"))
  (segment (start 10 10) (end 15 10) (width 0.2) (layer \"F.Cu\") (net 1) (uuid \"dddddddd-0000-4000-8000-000000000002\"))
{extra}"
    );
    teardrops_of(&items, "{}", rules).expect("the rules compile")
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

fn edge_line(layer: &str, y: f64, width: f64) -> String {
    format!("(gr_line (start 5 {y}) (end 20 {y}) (stroke (width {width}) (type default)) (layer \"{layer}\") (uuid \"cccccccc-0000-4000-8000-000000000002\"))")
}

#[test]
fn a_teardrop_is_narrowed_until_it_keeps_the_copper_to_edge_clearance() {
    let free = teardrop_boxes(&via_and_track_board(&edge_line("Edge.Cuts", 40.0, 0.1)));
    let near = teardrop_boxes(&via_and_track_board(&edge_line("Edge.Cuts", 10.9, 0.1)));
    assert_eq!((free.len(), near.len()), (1, 1));
    assert!(free[0].bottom() > mm_to_iu(10.4), "the unclipped teardrop reaches {}", free[0].bottom());
    assert!(near[0].bottom() <= mm_to_iu(10.9 - 0.5), "the clipped teardrop reaches {}", near[0].bottom());
}

#[test]
fn the_stroke_width_of_the_edge_line_does_not_change_the_teardrop_the_way_the_drc_sees_no_stroke() {
    let thin = teardrop_boxes(&via_and_track_board(&edge_line("Edge.Cuts", 10.9, 0.1)));
    let thick = teardrop_boxes(&via_and_track_board(&edge_line("Edge.Cuts", 10.9, 0.8)));
    assert_eq!(thin.len(), 1);
    assert_eq!(thin, thick);
}

#[test]
fn a_margin_line_clips_the_teardrop_like_an_edge_line() {
    let margin = teardrop_boxes(&via_and_track_board(&edge_line("Margin", 10.9, 0.1)));
    assert_eq!(margin.len(), 1);
    assert!(margin[0].bottom() <= mm_to_iu(10.9 - 0.5), "the clipped teardrop reaches {}", margin[0].bottom());
}

#[test]
fn custom_rules_given_in_memory_decide_the_edge_clearance_of_a_teardrop() {
    let rules = "(version 1)\n(rule \"wide\" (constraint edge_clearance (min 0.7mm)))\n";
    let strict = teardrop_boxes(&via_and_track_board_with_rules(&edge_line("Edge.Cuts", 10.9, 0.1), Some(rules)));
    assert_eq!(strict.len(), 1);
    assert!(strict[0].bottom() <= mm_to_iu(10.9 - 0.7), "the clipped teardrop reaches {}", strict[0].bottom());
    let off = "(version 1)\n(rule \"off\" (constraint edge_clearance (min -1mm)))\n";
    let unclipped = teardrop_boxes(&via_and_track_board_with_rules(&edge_line("Edge.Cuts", 10.3, 0.1), Some(off)));
    let free = teardrop_boxes(&via_and_track_board(&edge_line("Edge.Cuts", 40.0, 0.1)));
    assert_eq!(unclipped, free, "a negative constraint is no constraint, as in the DRC");
}

#[test]
fn rules_that_do_not_compile_leave_the_teardrops_as_they_were() {
    let mut board = via_and_track_board("");
    let before = board.zones.clone();
    assert!(!before.is_empty());
    let project = ProjectFile::parse("{}").unwrap();
    let outcome = crate::pcb::zone_fill::update_board_teardrops(&mut board, std::path::Path::new("none.kicad_pcb"), &project, Some("(version 1)\n(rule \"x\" (constraint clearance (min"), "");
    assert!(outcome.is_err());
    assert_eq!(board.zones, before);
}

fn t_junction_board(project: &str, extra: &str) -> crate::pcb::board::Board {
    let items = format!(
        "(segment (start 5 10) (end 15 10) (width 0.4) (layer \"F.Cu\") (net 1) (uuid \"dddddddd-0000-4000-8000-000000000001\"))
  (segment (start 10 6) (end 10 10) (width 0.2) (layer \"F.Cu\") (net 1) (uuid \"dddddddd-0000-4000-8000-000000000002\"))
{extra}"
    );
    teardrops_of(&items, project, None).expect("the rules compile")
}

const STRAIGHT_T_JUNCTION: &str = r#"{ "board": { "design_settings": { "teardrop_t_junction": { "td_enabled": true, "td_curve_segcount": 0 } } } }"#;

fn sorted_boxes(board: &crate::pcb::board::Board) -> Vec<[i32; 4]> {
    let mut boxes: Vec<[i32; 4]> = teardrop_boxes(board).iter().map(|b| [b.left(), b.top(), b.right(), b.bottom()]).collect();
    boxes.sort();
    boxes
}

fn mm4(left: f64, top: f64, right: f64, bottom: f64) -> [i32; 4] {
    [mm_to_iu(left), mm_to_iu(top), mm_to_iu(right), mm_to_iu(bottom)]
}

fn copper_outlines(board: &crate::pcb::board::Board) -> Vec<Vec<(i32, i32)>> {
    let mut outlines: Vec<Vec<(i32, i32)>> = board
        .zones
        .iter()
        .filter(|zone| zone.is_teardrop_area() && zone.is_on_copper_layer())
        .map(|zone| {
            let mut points: Vec<(i32, i32)> = zone.outline.iter().flat_map(|chain| chain.points.iter()).map(|p| (p.x, p.y)).collect();
            points.sort();
            points
        })
        .collect();
    outlines.sort();
    outlines
}

fn shoelace_area(points: &[V2]) -> i128 {
    let twice: i128 = points.iter().zip(points.iter().cycle().skip(1)).map(|(a, b)| i128::from(a.x) * i128::from(b.y) - i128::from(b.x) * i128::from(a.y)).sum();
    twice.abs() / 2
}

fn outline_areas(board: &crate::pcb::board::Board) -> Vec<i128> {
    let mut areas: Vec<i128> = board.zones.iter().filter(|zone| zone.is_teardrop_area() && zone.is_on_copper_layer()).map(|zone| shoelace_area(&zone.outline.iter().flat_map(|chain| chain.points.iter().copied()).collect::<Vec<_>>())).collect();
    areas.sort();
    areas
}

fn mm_points(points: &[(f64, f64)]) -> Vec<(i32, i32)> {
    let mut points: Vec<(i32, i32)> = points.iter().map(|&(x, y)| (mm_to_iu(x), mm_to_iu(y))).collect();
    points.sort();
    points
}

#[test]
fn a_stem_ending_on_a_track_gets_a_fillet_in_each_inside_corner_of_the_hand_computed_size() {
    let board = t_junction_board(STRAIGHT_T_JUNCTION, "");
    assert_eq!(sorted_boxes(&board), vec![mm4(9.4, 9.4, 10.0, 10.0), mm4(10.0, 9.4, 10.6, 10.0)]);
}

#[test]
fn a_straight_t_junction_fillet_has_the_five_hand_computed_corners_and_a_positive_simple_area() {
    let board = t_junction_board(STRAIGHT_T_JUNCTION, "");
    let left = mm_points(&[(10.0, 10.0), (10.0, 9.4), (9.9, 9.4), (9.4, 9.8), (9.4, 10.0)]);
    let right = mm_points(&[(10.0, 10.0), (10.0, 9.4), (10.1, 9.4), (10.6, 9.8), (10.6, 10.0)]);
    let mut expected = vec![left, right];
    expected.sort();
    assert_eq!(copper_outlines(&board), expected);
    assert_eq!(outline_areas(&board), vec![260_000_000_000, 260_000_000_000]);
    for zone in board.zones.iter().filter(|zone| zone.is_teardrop_area() && zone.is_on_copper_layer()) {
        assert!(!zone_outline_poly_set(zone).is_self_intersecting());
    }
}

#[test]
fn a_curved_t_junction_fillet_has_the_area_of_the_straight_one_minus_the_parabola_segment() {
    let project = r#"{ "board": { "design_settings": { "teardrop_t_junction": { "td_enabled": true, "td_curve_segcount": 1 } } } }"#;
    let areas = outline_areas(&t_junction_board(project, ""));
    assert_eq!(areas.len(), 2);
    let expected = 0.26 - 0.1 * 2.0 / 3.0;
    for area in areas {
        let mm2 = area as f64 / 1e12;
        assert!((mm2 - expected).abs() < 0.0015, "the curved fillet has {mm2} mm2, expected {expected}");
    }
}

#[test]
fn four_tracks_meeting_at_a_point_get_one_fillet_in_each_of_the_four_corners() {
    let tracks = "(segment (start 5 10) (end 10 10) (width 0.4) (layer \"F.Cu\") (net 1) (uuid \"dddddddd-0000-4000-8000-000000000011\"))
  (segment (start 10 10) (end 15 10) (width 0.4) (layer \"F.Cu\") (net 1) (uuid \"dddddddd-0000-4000-8000-000000000012\"))
  (segment (start 10 6) (end 10 10) (width 0.4) (layer \"F.Cu\") (net 1) (uuid \"dddddddd-0000-4000-8000-000000000013\"))
  (segment (start 10 10) (end 10 14) (width 0.4) (layer \"F.Cu\") (net 1) (uuid \"dddddddd-0000-4000-8000-000000000014\"))";
    let board = teardrops_of(tracks, STRAIGHT_T_JUNCTION, None).expect("the rules compile");
    assert_eq!(sorted_boxes(&board), vec![mm4(9.4, 9.4, 10.0, 10.0), mm4(9.4, 10.0, 10.0, 10.6), mm4(10.0, 9.4, 10.6, 10.0), mm4(10.0, 10.0, 10.6, 10.6)]);
    let ids: std::collections::BTreeSet<_> = board.zones.iter().filter(|zone| zone.is_teardrop_area()).map(|zone| zone.uuid).collect();
    assert_eq!(ids.len(), board.zones.iter().filter(|zone| zone.is_teardrop_area()).count(), "no two teardrops share an id");
}

#[test]
fn a_fillet_that_is_valid_only_at_half_size_is_kept_when_the_full_size_hits_a_keepout() {
    let project = r#"{ "board": { "design_settings": { "teardrop_t_junction": { "td_enabled": true, "td_curve_segcount": 0, "td_maxlen": 0.03 } } } }"#;
    let keepout = "(zone (net 0) (net_name \"\") (layers \"F.Cu\") (uuid \"cccccccc-0000-4000-8000-000000000001\") (hatch edge 0.5) (keepout (tracks not_allowed) (vias allowed) (pads allowed) (copperpour allowed) (footprints allowed)) (polygon (pts (xy 9 8) (xy 9.6 8) (xy 9.6 12) (xy 9 12))))";
    assert_eq!(sorted_boxes(&t_junction_board(project, "")), vec![mm4(9.4, 9.77, 10.0, 10.0), mm4(10.0, 9.77, 10.6, 10.0)]);
    let boxes = sorted_boxes(&t_junction_board(project, keepout));
    assert_eq!(boxes.len(), 2, "the left fillet shrinks and stays");
    assert!(boxes[0][0] > mm_to_iu(9.6) && boxes[0][0] < mm_to_iu(9.7), "the left fillet reaches {}", boxes[0][0]);
    assert_eq!(boxes[1], mm4(10.0, 9.77, 10.6, 10.0));
}

#[test]
fn t_junction_fillets_are_off_until_the_target_is_enabled() {
    assert!(teardrop_boxes(&t_junction_board("{}", "")).is_empty());
}

#[test]
fn a_t_junction_fillet_shrinks_to_stay_out_of_a_keepout_for_tracks() {
    let keepout = "(zone (net 0) (net_name \"\") (layers \"F.Cu\") (uuid \"cccccccc-0000-4000-8000-000000000001\") (hatch edge 0.5) (keepout (tracks not_allowed) (vias allowed) (pads allowed) (copperpour allowed) (footprints allowed)) (polygon (pts (xy 10.3 8) (xy 12 8) (xy 12 12) (xy 10.3 12))))";
    let board = t_junction_board(STRAIGHT_T_JUNCTION, keepout);
    let boxes = sorted_boxes(&board);
    assert_eq!(boxes.len(), 2);
    assert_eq!(boxes[0], mm4(9.4, 9.4, 10.0, 10.0));
    assert!(boxes[1][2] > mm_to_iu(10.2) && boxes[1][2] <= mm_to_iu(10.3), "the right fillet reaches {}", boxes[1][2]);
    let shrunk: Vec<V2> = board
        .zones
        .iter()
        .filter(|zone| zone.is_teardrop_area() && zone.is_on_copper_layer() && zone_outline_poly_set(zone).bbox(0).left() >= mm_to_iu(10.0))
        .flat_map(|zone| zone.outline.iter().flat_map(|chain| chain.points.iter().copied()))
        .collect();
    assert!(shoelace_area(&shrunk) > 0);
    assert!(shrunk.iter().all(|point| point.x <= mm_to_iu(10.3)), "no corner of the shrunk fillet is inside the keepout, which starts at x 10.3");
}
