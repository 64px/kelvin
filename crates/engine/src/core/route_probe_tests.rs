use serde_json::json;

use crate::geom::V2;
use crate::geom::seg::Seg;
use crate::pcb::layer::F_CU;
use crate::pcb::track::BoardTrack;
use crate::router::pns_kicad_iface::net_handle;
use crate::router::router_tool::FieldProbe;

use super::pcb_route::RouterInputs;
use super::pcb_route_field::{CAP, TILE, stamp};
use super::pcb_tests::call;
use super::route_critic_tests::on_disk;

fn smd(index: u32, at: (f64, f64), net: &str) -> String {
    format!(
        "(footprint \"P\" (layer \"F.Cu\") (uuid \"eeeeeeee-0001-4000-8000-{index:012}\") (at {} {}) (pad \"1\" smd rect (at 0 0) (size 1 1) (layers \"F.Cu\") (net \"{net}\") (uuid \"eeeeeeee-0002-4000-8000-{index:012}\"))) ",
        at.0, at.1
    )
}

#[test]
fn a_via_probe_sees_the_wide_back_side_of_a_via_with_one_size_per_layer() {
    let items = [
        smd(1, (100.0, 100.0), "A"),
        "(via (at 110 106) (size 0.6) (drill 0.3) (layers \"F.Cu\" \"B.Cu\") (padstack (mode front_inner_back) (layer \"B.Cu\" (size 3))) (net \"C\") (uuid \"eeeeeeee-0000-4000-8000-000000000302\")) ".to_string(),
    ]
    .concat();
    let (engine, _) = on_disk("probe-stack", &items, "", "{}");
    let board = engine.design().pcb();
    let mut tool = RouterInputs::of(engine.design(), engine.project.as_ref(), None, None).build(board).unwrap();
    tool.use_command_settings();
    let net = net_handle(board.find_net_by_name("A").unwrap());
    let (diameter, pitch) = (600_000, 50_000);
    let at = V2::new(111_500_000, 106_000_000);
    let corner = V2::new(at.x - TILE / 2 * pitch, at.y - TILE / 2 * pitch);
    let mut cells = vec![CAP; (TILE * TILE) as usize];
    tool.visit_obstacles(net, None, None, FieldProbe::Via { diameter, drill: 300_000 }, at, 3_000_000, &mut |shape, reach, _| {
        stamp(&mut cells, corner, pitch, &shape, reach);
    });
    assert!(cells[(TILE / 2 * TILE + TILE / 2) as usize] < 0, "a 0.6 mm via 1.5 mm from a 3 mm annulus overlaps it");
}

fn outline() -> &'static str {
    "(gr_rect (start 90 80) (end 130 115) (stroke (width 0.05) (type default)) (fill no) (layer \"Edge.Cuts\") (uuid \"eeeeeeee-0000-4000-8000-000000000401\")) "
}

#[test]
fn a_net_does_not_route_across_its_own_existing_branch() {
    let branch = "(segment (start 100 100) (end 120 100) (width 0.2) (layer \"F.Cu\") (net \"A\") (uuid \"eeeeeeee-0000-4000-8000-000000000303\")) ".to_string();
    let items = [outline().to_string(), smd(1, (100.0, 100.0), "A"), smd(2, (120.0, 100.0), "A"), smd(3, (110.0, 97.0), "A"), smd(4, (110.0, 103.0), "A"), branch].concat();
    let (mut engine, _) = on_disk("probe-own-net", &items, "", "{}");
    let output = engine.apply_batch(&[call("board.autoroute", json!({ "nets": ["A"] }))]).unwrap().output[0].clone();
    assert_eq!(output["routed"], output["connections"], "{output}");
    let net = engine.design().pcb().find_net_by_name("A").unwrap();
    let laid: Vec<Seg> = engine
        .design()
        .pcb()
        .tracks
        .iter()
        .filter_map(|track| match track {
            BoardTrack::Track(track) if track.net == net && track.layer == F_CU => Some(Seg::new(track.start, track.end)),
            _ => None,
        })
        .collect();
    let side = |a: V2, b: V2, c: V2| (i64::from(b.x - a.x) * i64::from(c.y - a.y) - i64::from(b.y - a.y) * i64::from(c.x - a.x)).signum();
    for (index, one) in laid.iter().enumerate() {
        for other in &laid[index + 1..] {
            let proper = side(one.a, one.b, other.a) * side(one.a, one.b, other.b) < 0 && side(other.a, other.b, one.a) * side(other.a, other.b, one.b) < 0;
            assert!(!proper, "{one:?} crosses {other:?}");
        }
    }
}
