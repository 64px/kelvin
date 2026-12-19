use serde_json::json;

use super::pcb_tests::call;
use super::*;

const SIDE: usize = 50;
const STEM: &str = "dddddddd-0000-4000-8000-00000000f001";

fn board_text() -> String {
    let mut text = String::from(
        "(kicad_pcb (version 20241229) (generator \"pcbnew\") (generator_version \"9.0\") (general (thickness 1.6)) (paper \"A3\")
  (layers (0 \"F.Cu\" signal) (2 \"B.Cu\" signal) (25 \"Edge.Cuts\" user))
  (setup (pad_to_mask_clearance 0))
  (net 0 \"\") (net 1 \"N1\")\n",
    );
    for row in 0..SIDE {
        for column in 0..SIDE {
            let (x, y) = (column as f64 * 1.5, row as f64 * 3.0);
            let (id, width) = (row * SIDE + column + 1, if row == 0 && column == 0 { 0.4 } else { 0.2 });
            text.push_str(&format!("(segment (start {x} {y}) (end {} {y}) (width {width}) (layer \"F.Cu\") (net 1) (uuid \"dddddddd-0000-4000-8000-{id:012x}\"))\n", x + 1.0));
        }
    }
    text.push_str(&format!("(segment (start 0.5 -1) (end 0.5 0) (width 0.2) (layer \"F.Cu\") (net 1) (uuid \"{STEM}\"))\n)"));
    text
}

#[test]
fn one_edit_of_a_board_of_open_ended_same_net_tracks_visits_only_the_tracks_near_it_and_gives_the_fillets_of_a_full_rebuild() {
    let dir = crate::test_ref::scratch("teardrop-scale");
    let file = dir.join("b.kicad_pcb");
    std::fs::write(&file, board_text()).unwrap();
    std::fs::write(dir.join("b.kicad_pro"), r#"{ "board": { "design_settings": { "teardrop_t_junction": { "td_enabled": true, "td_curve_segcount": 0 } } } }"#).unwrap();
    let mut engine = Engine::open(&file).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    engine.apply_batch(&[call("board.edit_teardrops", json!({ "action": "add", "t_junctions": true }))]).unwrap();
    let fillets = |engine: &Engine| engine.design().pcb().zones.iter().filter(|zone| zone.is_teardrop_area() && zone.is_on_copper_layer()).count();
    assert_eq!(fillets(&engine), 2, "the stem on the wide track has a fillet in each corner");
    crate::pcb::teardrop::tjunction_visits_reset();
    engine.apply_batch(&[call("item.move", json!({ "ids": [STEM], "dx": 100_000, "dy": 0 }))]).unwrap();
    let (stems, arms) = crate::pcb::teardrop::tjunction_visits();
    assert!(stems <= 8 && arms <= 40, "{stems} stems and {arms} arms were visited on a board of {} tracks", SIDE * SIDE);
    assert_eq!(fillets(&engine), 2);
    let mut rebuilt = engine.design().pcb().clone();
    let project = engine.project.as_ref().map(|project| project.file.clone()).unwrap();
    crate::pcb::zone_fill::update_board_teardrops(&mut rebuilt, std::path::Path::new("none.kicad_pcb"), &project, None, "").unwrap();
    let outlines = |board: &crate::pcb::board::Board| {
        let mut outlines: Vec<_> = board.zones.iter().filter(|zone| zone.is_teardrop_area()).map(|zone| (zone.uuid, zone.outline.clone())).collect();
        outlines.sort_by_key(|(id, _)| *id);
        outlines
    };
    assert_eq!(outlines(engine.design().pcb()), outlines(&rebuilt));
}
