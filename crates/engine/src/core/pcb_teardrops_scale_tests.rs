use serde_json::json;

use super::pcb_tests::call;
use super::*;

const COLUMNS: usize = 100;
const ROWS: usize = 100;

fn board_text() -> String {
    let mut text = String::from(
        "(kicad_pcb (version 20241229) (generator \"pcbnew\") (generator_version \"9.0\") (general (thickness 1.6)) (paper \"A3\")
  (layers (0 \"F.Cu\" signal) (2 \"B.Cu\" signal) (25 \"Edge.Cuts\" user))
  (setup (pad_to_mask_clearance 0))
  (net 0 \"\") (net 1 \"N1\")\n",
    );
    for row in 0..ROWS {
        for column in 0..COLUMNS {
            let (x, y) = (column as f64 * 1.5, row as f64 * 1.5);
            let id = row * COLUMNS + column + 1;
            text.push_str(&format!("(segment (start {x} {y}) (end {} {y}) (width 0.2) (layer \"F.Cu\") (net 1) (uuid \"dddddddd-0000-4000-8000-{id:012x}\"))\n", x + 1.0));
        }
    }
    text.push(')');
    text
}

#[test]
#[ignore = "release: times one edit of a board with 10,000 same-net tracks that have open ends"]
fn one_edit_of_a_board_with_ten_thousand_same_net_tracks_stays_incremental() {
    let dir = crate::test_ref::scratch("teardrop-scale");
    let file = dir.join("b.kicad_pcb");
    std::fs::write(&file, board_text()).unwrap();
    std::fs::write(dir.join("b.kicad_pro"), r#"{ "board": { "design_settings": { "teardrop_t_junction": { "td_enabled": true, "td_curve_segcount": 0 } } } }"#).unwrap();
    let mut engine = Engine::open(&file).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    let first = format!("dddddddd-0000-4000-8000-{:012x}", 1);
    let start = std::time::Instant::now();
    engine.apply_batch(&[call("item.move", json!({ "ids": [first], "dx": 100_000, "dy": 0 }))]).unwrap();
    let seconds = start.elapsed().as_secs_f64();
    eprintln!("TRACE one edit of {} tracks: {seconds:.2} s", ROWS * COLUMNS);
    assert!(seconds < 60.0, "one edit took {seconds:.1} s");
}
