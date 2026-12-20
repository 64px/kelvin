use super::{copied, scratch};
use crate::ax::{Grid, SpatialArgs};
use crate::core::Engine;
use crate::pcb::item_bbox::footprint_bbox;

const BOARD: &str = r#"(kicad_pcb (version 20260206) (generator "pcbnew") (generator_version "10.0") (general (thickness 1.6)) (paper "A4")
  (layers (0 "F.Cu" signal) (2 "B.Cu" signal) (1 "F.Mask" user) (3 "B.Mask" user) (5 "F.SilkS" user "F.Silkscreen") (25 "Edge.Cuts" user))
  (net 0 "") (net 1 "SIG")
  (gr_rect (start 0 0) (end 40 20) (stroke (width 0.1) (type solid)) (fill no) (layer "Edge.Cuts") (uuid "00000000-0000-4000-8000-0000000000e1"))
  (footprint "T:A" (layer "F.Cu") (uuid "11111111-0000-4000-8000-000000000001") (at 5.1 5.1)
    (property "Reference" "A1" (at 0 0 0) (layer "F.SilkS") (hide yes) (uuid "11111111-0000-4000-8000-0000000000a1") (effects (font (size 1 1) (thickness 0.15))))
    (property "Value" "A" (at 0 0 0) (layer "F.SilkS") (hide yes) (uuid "11111111-0000-4000-8000-0000000000a2") (effects (font (size 1 1) (thickness 0.15))))
    (pad "1" smd rect (at 0 0) (size 2 2) (layers "F.Cu" "F.Mask") (net 1 "SIG") (uuid "11111111-0000-4000-8000-000000000011"))
  )
  (footprint "T:B" (layer "F.Cu") (uuid "22222222-0000-4000-8000-000000000001") (at 34.9 15.1)
    (property "Reference" "B1" (at 0 0 0) (layer "F.SilkS") (hide yes) (uuid "22222222-0000-4000-8000-0000000000a1") (effects (font (size 1 1) (thickness 0.15))))
    (property "Value" "B" (at 0 0 0) (layer "F.SilkS") (hide yes) (uuid "22222222-0000-4000-8000-0000000000a2") (effects (font (size 1 1) (thickness 0.15))))
    (pad "1" smd rect (at 0 0) (size 2 2) (layers "F.Cu" "F.Mask") (net 1 "SIG") (uuid "22222222-0000-4000-8000-000000000011"))
  )
  (zone (net 0) (net_name "") (layers "F.Cu") (uuid "33333333-0000-4000-8000-000000000001") (hatch edge 0.5) (connect_pads (clearance 0.5)) (min_thickness 0.25) (filled_areas_thickness no)
    (keepout (tracks not_allowed) (vias not_allowed) (pads allowed) (copperpour allowed) (footprints allowed))
    (fill (thermal_gap 0.5) (thermal_bridge_width 0.5))
    (polygon (pts (xy 20.2 0.2) (xy 24.2 0.2) (xy 24.2 3.7) (xy 20.2 3.7))))
)
"#;

fn through(from: [f64; 2], to: [f64; 2], [x1, y1, x2, y2]: [f64; 4]) -> bool {
    let (mut near, mut far) = (0.0_f64, 1.0_f64);
    for (start, delta, low, high) in [(from[0], to[0] - from[0], x1, x2), (from[1], to[1] - from[1], y1, y2)] {
        if delta.abs() < 1e-12 {
            if start < low || start > high {
                return false;
            }
            continue;
        }
        let (a, b) = ((low - start) / delta, (high - start) / delta);
        near = near.max(a.min(b));
        far = far.min(a.max(b));
    }
    near <= far
}

fn nm(mm: f64) -> i64 {
    (mm * 1_000_000.0).round() as i64
}

const WINDOW_ORIGIN_NM: i64 = -50_000;

fn cell_of(grid: &Grid, column: usize, row: usize) -> [i64; 4] {
    let cell = nm(grid.cell_mm);
    let (left, top) = (WINDOW_ORIGIN_NM + cell * column as i64, WINDOW_ORIGIN_NM + cell * row as i64);
    [left, top, left + cell - 1, top + cell - 1]
}

fn overlaps(a: [i64; 4], b: [i64; 4]) -> bool {
    a[0] <= b[2] && b[0] <= a[2] && a[1] <= b[3] && b[1] <= a[3]
}

#[test]
fn grid_cells_sit_where_the_parts_the_airwire_and_the_keepout_are_in_millimetres() {
    let file = scratch("grid").join("g.kicad_pcb");
    std::fs::write(&file, BOARD).unwrap();
    let engine = Engine::open(&file).unwrap();
    let grid = engine.ax().grid(&SpatialArgs::default()).unwrap();
    assert_eq!(grid.box_mm, [-0.1, -0.1, 40.1, 20.1], "the outline's stroke widens the box by half a line (50 um, shown to a tenth)");
    assert_eq!(nm(grid.cell_mm), 2_000_000);
    assert_eq!(grid.airwires, 1);
    let board = engine.ax().board().unwrap();
    let parts: Vec<[i64; 4]> = board.footprints.iter().map(|part| footprint_bbox(board, part, false).unwrap()).map(|b| [b.left().into(), b.top().into(), b.right().into(), b.bottom().into()]).collect();
    let (from, to) = ([5.1, 5.1], [34.9, 15.1]);
    let keepout = [20.2, 0.2, 24.2, 3.7].map(nm);
    assert!(grid.rows.iter().all(|row| row.len() == grid.rows[0].len()));
    let (mut hashes, mut wires, mut keeps) = (0, 0, 0);
    for (row, line) in grid.rows.iter().enumerate() {
        for (column, glyph) in line.chars().enumerate() {
            let cell = cell_of(&grid, column, row);
            let expected = if parts.iter().any(|part| overlaps(*part, cell)) {
                '#'
            } else if overlaps(keepout, cell) {
                'k'
            } else if through(from.map(|value| value * 1e6), to.map(|value| value * 1e6), cell.map(|value| value as f64)) {
                '1'
            } else {
                '.'
            };
            assert_eq!(glyph, expected, "cell {column},{row} spans {cell:?}\n{}", grid.text());
            hashes += usize::from(glyph == '#');
            wires += usize::from(glyph == '1');
            keeps += usize::from(glyph == 'k');
        }
    }
    assert!(hashes > 0 && wires > 3 && keeps > 0, "the board shows a part, an airwire and a keepout:\n{}", grid.text());
    assert_eq!(grid.keepout_mm, vec![[20.2, 0.2, 24.2, 3.7]]);
}

#[test]
fn the_grid_of_a_sixty_part_board_stays_under_six_hundred_bytes() {
    let engine = Engine::open(&copied("pic_programmer", "pic_programmer")).unwrap();
    assert!(engine.ax().board().unwrap().footprints.len() >= 60);
    let grid = engine.ax().grid(&SpatialArgs::default()).unwrap();
    let text = grid.text();
    assert!(text.len() < 600, "{} bytes:\n{text}", text.len());
    assert!(grid.rows.iter().any(|row| row.contains('#')) && !grid.open_mm.is_empty(), "{text}");
}
