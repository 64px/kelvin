use super::*;
use crate::ax::{Place, SpatialArgs};
use crate::geom::V2;
use crate::geom::box2::Box2I;
use crate::pcb::item_bbox::footprint_bbox;

#[test]
fn the_text_view_names_the_part_first_and_offers_only_space_that_no_part_covers() {
    let engine = Engine::open(&copied("pic_programmer", "pic_programmer")).unwrap();
    let spatial = engine.ax().spatial(&SpatialArgs { area: None, focus: Some(Place::Name("U1".into())) }).unwrap();
    assert_eq!(spatial.parts[0].reference, "U1");
    assert!(spatial.parts[0].pads.values().map(Vec::len).sum::<usize>() > 0, "the pads of U1 are listed by side");
    let board = engine.ax().board().unwrap();
    let covered: Vec<Box2I> = board.footprints.iter().filter_map(|footprint| footprint_bbox(board, footprint, false)).collect();
    assert!(!spatial.open_mm.is_empty(), "a board this size has free space near U1");
    for [x1, y1, x2, y2] in &spatial.open_mm {
        let slack = 0.06;
        let open = Box2I::by_corners(V2::new(crate::ax::nm(x1 + slack), crate::ax::nm(y1 + slack)), V2::new(crate::ax::nm(x2 - slack), crate::ax::nm(y2 - slack)));
        assert!(covered.iter().all(|part| !part.intersects(&open)), "{open:?} lies on a part");
    }
    assert!(serde_json::to_string(&spatial).unwrap().len() < 3000, "the text view stays short");
}
