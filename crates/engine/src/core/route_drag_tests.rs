use super::*;
use crate::router::pns_kicad_iface::PreviewShape;

fn drag_board(name: &str, items: &str) -> (Engine, std::path::PathBuf) {
    let file = crate::test_ref::scratch(name).join("b.kicad_pcb");
    std::fs::write(&file, crate::pcb::write_board(&crate::pcb::board::Board::default())).unwrap();
    let mut engine = Engine::open(&file).unwrap();
    engine.apply_batch(&[call("item.add", json!({ "document": "b.kicad_pcb", "text": items }))]).unwrap();
    engine.save().unwrap();
    (Engine::open(&file).unwrap(), file)
}

const END: &str = r#"
(segment (start 10 20) (end 15 20) (width 0.25) (layer "F.Cu") (net "N1") (uuid "dddddddd-0000-4000-8000-000000000005"))
(segment (start 18 20) (end 18 20.1) (width 0.25) (layer "F.Cu") (net "N2") (uuid "dddddddd-0000-4000-8000-000000000006"))"#;

fn approach(engine: &mut Engine, samples: &[f64]) {
    step(engine, "route.drag", json!({"at":mm(15.,20.), "items":["dddddddd-0000-4000-8000-000000000005"]}));
    for &x in samples {
        step(engine, "route.move", json!({"at":mm(x,20.)}));
    }
}

#[test]
fn drag_boundary_survives_drop_and_reopen_across_mouse_histories() {
    let mut boundary = None;
    for (index, x) in [15.1, 16., 17., 17.4, 17.5, 17.6, 15., 19.].into_iter().enumerate() {
        let (mut engine, file) = drag_board(&format!("drag-end-{index}"), END);
        let original = segments(&engine);
        let revision = engine.revision();
        approach(&mut engine, &[x, 18.]);
        let preview = engine.route_preview().unwrap();
        let chain = preview.items.iter().find_map(|item| match &item.shape {
            PreviewShape::Chain { points, .. } if points.contains(&V2::new(10_000_000, 20_000_000)) => Some(points),
            _ => None,
        }).unwrap();
        let end = chain.iter().max_by_key(|p| p.x).unwrap();
        assert_eq!(chain.len(), 2);
        assert_eq!(end.y, 20_000_000);
        assert!((17_500_000..18_000_000).contains(&end.x), "{x}: {chain:?}");
        assert_eq!(*boundary.get_or_insert(end.x), end.x);
        assert_eq!(engine.revision(), revision);
        step(&mut engine, "route.drag_fix", json!({"at":mm(18.,20.)}));
        let saved = segments(&engine);
        assert_eq!(saved.len(), 2);
        assert!(saved.contains(&(chain[0], chain[1], 250_000)));
        engine.save().unwrap();
        assert_eq!(segments(&Engine::open(&file).unwrap()), saved);
        engine.undo().unwrap();
        assert_eq!(segments(&engine), original);
    }
}

#[test]
fn drag_cannot_apply_a_preview_after_the_obstacle_moves() {
    let mut engine = board("drag-stale", END);
    approach(&mut engine, &[18.]);
    engine.apply_batch(&[call("item.move", json!({"ids":["dddddddd-0000-4000-8000-000000000006"],"dx":-1_000_000,"dy":0}))]).unwrap();
    let revision = engine.revision();
    let edited = segments(&engine);
    assert_eq!(edited[0].1.x, 15_000_000);
    assert_eq!(edited[1].0.x, 17_000_000);
    let drop = step(&mut engine, "route.drag_fix", json!({"at":mm(18.,20.)}));
    assert!(drop.applied.is_none());
    assert_eq!(engine.revision(), revision);
    assert_eq!(segments(&engine), edited);
}
