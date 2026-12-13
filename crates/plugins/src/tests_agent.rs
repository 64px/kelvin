use std::path::PathBuf;

use kelvin_engine::core::Engine;
use serde_json::{Value, json};

use crate::{Mode, Outcome, Script, run};

pub(crate) const BOARD: &str = r#"(kicad_pcb
	(version 20260206)
	(generator "pcbnew")
	(generator_version "10.0")
	(general (thickness 1.6))
	(paper "A4")
	(layers (0 "F.Cu" signal) (2 "B.Cu" signal) (25 "Edge.Cuts" user))
	(net 0 "")
	(net 1 "VCC")
	(gr_rect (start 100 100) (end 140 130) (stroke (width 0.1) (type default)) (fill no) (layer "Edge.Cuts") (uuid "11111111-1111-1111-1111-111111111111"))
	(footprint "R" (layer "F.Cu") (uuid "22222222-2222-2222-2222-222222222222") (at 110 110)
		(property "Reference" "R1" (at 0 0 0) (layer "F.SilkS") (uuid "33333333-3333-3333-3333-333333333333") (effects (font (size 1 1))))
		(property "Value" "10k" (at 0 1 0) (layer "F.Fab") (uuid "44444444-4444-4444-4444-444444444444") (effects (font (size 1 1))))
		(pad "1" smd rect (at -1 0) (size 1 1) (layers "F.Cu" "F.Mask" "F.Paste") (net 1 "VCC") (uuid "55555555-5555-5555-5555-555555555551"))
		(pad "2" smd rect (at 1 0) (size 1 1) (layers "F.Cu" "F.Mask" "F.Paste") (net 1 "VCC") (uuid "55555555-5555-5555-5555-555555555552"))
	)
)
"#;

pub(crate) fn engine(name: &str) -> Engine {
    let dir = crate::testing::scratch(name);
    let file: PathBuf = dir.join("t.kicad_pcb");
    std::fs::write(&file, BOARD).unwrap();
    Engine::open(&file).unwrap()
}

pub(crate) fn go(engine: &mut Engine, source: &str) -> Outcome {
    run(engine, Script::agent(source, crate::Permissions::all()), Mode::Apply)
}

fn value(outcome: Outcome) -> Value {
    match outcome.result {
        Ok(value) => value.unwrap_or(Value::Null),
        Err(failure) => panic!("{failure}"),
    }
}

fn error(outcome: Outcome) -> String {
    match outcome.result {
        Ok(value) => panic!("the script succeeded with {value:?}"),
        Err(failure) => failure.to_string(),
    }
}

#[test]
fn a_promise_chain_on_a_synchronous_call_says_what_to_do() {
    let mut engine = engine("chain");
    let text = error(go(&mut engine, "return kelvin.pads(['R1']).then(p => p.length)"));
    assert!(text.contains("synchronous") && text.contains(".catch") && text.contains("try/catch"), "{text}");
    let sliced = value(go(&mut engine, "const found = kelvin.find({kind: 'part'});\nreturn [found.length, found.slice(0, 2).map(p => p.ref), found.parts]"));
    assert_eq!((&sliced[0], &sliced[1], sliced[2][0]["ref"].as_str()), (&json!(1), &json!(["R1"]), Some("R1")));
}

#[test]
fn the_names_an_agent_guesses_for_a_kind_or_a_column_are_taken() {
    let mut engine = engine("aliases");
    let by_footprint = value(go(&mut engine, "return kelvin.find({kind: 'footprint'}).parts.map(p => p.ref)"));
    assert_eq!(by_footprint, json!(["R1"]));
    let rows = value(go(&mut engine, "return kelvin.find({kind: 'part', fields: ['ref', 'rotation']}).parts"));
    assert_eq!(rows, json!([{ "ref": "R1", "rot": 0 }]));
}

#[test]
fn help_describes_the_script_api_as_well_as_the_engine() {
    let mut engine = engine("help");
    let found = value(go(&mut engine, "return kelvin.help('find')"));
    assert_eq!(found["kind"], "script api");
    assert!(found["about"].as_str().unwrap().contains("kind?:"), "{found}");
    let engine_name = value(go(&mut engine, "return kelvin.help('item.move').kind"));
    assert_eq!(engine_name, "command");
}

#[test]
fn a_route_takes_pad_names_and_a_wrong_pad_lists_the_pads() {
    let mut engine = engine("route");
    let text = error(go(&mut engine, "kelvin.apply('board.route', {from: 'R1.9', to: 'R1.2', net: 'VCC'})"));
    assert!(text.contains("R1 has no pad 9") && text.contains("the pads of R1 are 1, 2"), "{text}");
    let text = error(go(&mut engine, "kelvin.apply('board.route', {from: 'R1.1', to: 'R1.2', net: 'VCC', mode: 'sideways'})"));
    assert!(!text.contains("is not [x, y]") && !text.contains("not a length"), "{text}");
}

const MANY_PARTS: &str = r#"(kicad_pcb
	(version 20260206)
	(generator "pcbnew")
	(generator_version "10.0")
	(general (thickness 1.6))
	(paper "A4")
	(layers (0 "F.Cu" signal) (2 "B.Cu" signal) (25 "Edge.Cuts" user))
	(net 0 "")
	(footprint "R" (layer "F.Cu") (uuid "22222222-2222-2222-2222-222222222221") (at 100 100)
		(property "Reference" "R1" (at 0 0 0) (layer "F.SilkS") (uuid "33333333-3333-3333-3333-333333333331") (effects (font (size 1 1))))
		(property "Value" "10k" (at 0 1 0) (layer "F.Fab") (uuid "44444444-4444-4444-4444-444444444441") (effects (font (size 1 1))))
	)
	(footprint "R" (layer "F.Cu") (uuid "22222222-2222-2222-2222-222222222222") (at 110 100)
		(property "Reference" "R2" (at 0 0 0) (layer "F.SilkS") (uuid "33333333-3333-3333-3333-333333333332") (effects (font (size 1 1))))
		(property "Value" "10k" (at 0 1 0) (layer "F.Fab") (uuid "44444444-4444-4444-4444-444444444442") (effects (font (size 1 1))))
	)
	(footprint "R" (layer "F.Cu") (uuid "22222222-2222-2222-2222-222222222223") (at 120 100)
		(property "Reference" "R10" (at 0 0 0) (layer "F.SilkS") (uuid "33333333-3333-3333-3333-333333333333") (effects (font (size 1 1))))
		(property "Value" "10k" (at 0 1 0) (layer "F.Fab") (uuid "44444444-4444-4444-4444-444444444443") (effects (font (size 1 1))))
	)
)
"#;

#[test]
fn find_pages_the_distinct_union_once_even_when_identity_is_projected_out() {
    let file = crate::testing::scratch("find-pages").join("t.kicad_pcb");
    let board = MANY_PARTS.replace("(net 0 \"\")", "(net 0 \"\") (net 1 \"GND\") (net 2 \"+1V8\")");
    let extra: String = (3..=65).map(|n| format!("(net {n} \"N{n}\")")).collect();
    std::fs::write(&file, board.replacen("(footprint", &format!("{extra}(footprint"), 1)).unwrap();
    let mut engine = Engine::open(&file).unwrap();
    let pages = value(go(&mut engine, r#"
        const page = (ref, from) => {
            const p = kelvin.find({ref, from, limit: 2, fields: ["ref"]});
            return [p.slice(), p.matches, p.next_from];
        };
        const refs = ["R2", "R*", "R1"];
        const nets = net => kelvin.find({kind: "net", net, fields: ["vias"]}).slice();
        return [page("R*", 0), page(refs, 0), page(refs, 2), page(refs, 3), page([], 0),
            nets(["N*", "N3"]).length, nets(["GND", "+1V8", "GND"]), kelvin.find({kind: "net", net: ["GND", "+1V8"]}).map(n => n.net)];
    "#));
    assert_eq!(pages, json!([
        [[{"ref":"R1"},{"ref":"R2"}],3,2], [[{"ref":"R2"},{"ref":"R1"}],3,2],
        [[{"ref":"R10"}],3,null], [[],3,null], [[],0,null],
        63, [{"vias":0},{"vias":0}], ["GND","+1V8"]
    ]));
}

#[test]
fn a_find_by_two_overlapping_globs_lists_each_part_once() {
    let file = crate::testing::scratch("find-list").join("t.kicad_pcb");
    std::fs::write(&file, MANY_PARTS).unwrap();
    let mut engine = Engine::open(&file).unwrap();
    let both = value(go(&mut engine, r#"const found = kelvin.find({ref: ["R*", "R1"]}); return [found.length, found.matches, found.parts.map(p => p.ref)]"#));
    assert_eq!((&both[0], &both[1]), (&json!(3), &json!(3)), "{both}");
    let mut refs: Vec<&str> = both[2].as_array().unwrap().iter().map(|ref_| ref_.as_str().unwrap()).collect();
    refs.sort_unstable();
    assert_eq!(refs, ["R1", "R10", "R2"]);
    let one = value(go(&mut engine, r#"const found = kelvin.find({ref: "R*"}); return [found.length, found.matches]"#));
    assert_eq!(both[0], one[0]);
    assert_eq!(both[1], one[1]);
    let limited = value(go(&mut engine, r#"const found = kelvin.find({ref: ["R*", "R1"], limit: 2}); return [found.length, found.matches]"#));
    assert_eq!(limited, json!([2, 3]));
    let mut text = String::from("(kicad_pcb\n\t(version 20260206)\n\t(generator \"pcbnew\")\n\t(generator_version \"10.0\")\n\t(general (thickness 1.6))\n\t(paper \"A4\")\n\t(layers (0 \"F.Cu\" signal) (2 \"B.Cu\" signal) (25 \"Edge.Cuts\" user))\n\t(net 0 \"\")\n");
    for n in 1..=60 {
        text.push_str(&format!("\t(footprint \"R\" (layer \"F.Cu\") (uuid \"22222222-2222-2222-2222-{:012x}\") (at {} 100)\n\t\t(property \"Reference\" \"R{n}\" (at 0 0 0) (layer \"F.SilkS\") (uuid \"33333333-3333-3333-3333-{:012x}\") (effects (font (size 1 1))))\n\t\t(property \"Value\" \"10k\" (at 0 1 0) (layer \"F.Fab\") (uuid \"44444444-4444-4444-4444-{:012x}\") (effects (font (size 1 1))))\n\t)\n", 0x2200 + n, 100 + n, 0x3300 + n, 0x4400 + n));
    }
    text.push_str(")\n");
    let many_file = crate::testing::scratch("find-list-many").join("t.kicad_pcb");
    std::fs::write(&many_file, text).unwrap();
    let mut many_engine = Engine::open(&many_file).unwrap();
    let wide = value(go(&mut many_engine, r#"const found = kelvin.find({ref: ["R*", "R1"]}); return [found.length, found.matches]"#));
    assert_eq!(wide, json!([60, 60]), "without a limit the script receives every distinct part");
    let page = value(go(&mut many_engine, r#"const found = kelvin.find({ref: ["R*", "R1"], limit: 50}); return [found.length, found.matches, found.next_from]"#));
    assert_eq!(page, json!([50, 60, 50]));
}

#[test]
fn a_failed_query_names_itself_and_suggests_the_call_that_answers() {
    let mut engine = engine("query-guess");
    let text = error(go(&mut engine, "kelvin.query('net.list', {})"));
    assert!(text.contains("net.list") && text.contains("did you mean kelvin.find({kind: \"net\"})") && text.contains("use it directly"), "{text}");
    let plain = error(go(&mut engine, "kelvin.query('zzz_nope', {})"));
    assert!(!plain.contains("did you mean"), "{plain}");
}

#[test]
fn board_add_track_net_is_checked_against_the_net_at_its_start() {
    let mut engine = engine("track-net");
    let wrong = error(go(&mut engine, "kelvin.apply('board.add_track', {layer: 'F.Cu', start: [109000000, 110000000], end: [109000000, 105000000], net: 'GND'})"));
    assert!(wrong.contains("wrong net") && wrong.contains("VCC") && wrong.contains("GND"), "{wrong}");
    value(go(&mut engine, "kelvin.apply('board.add_track', {layer: 'F.Cu', start: [109000000, 110000000], end: [109000000, 105000000], net: 'VCC'})"));
    value(go(&mut engine, "kelvin.apply('board.add_track', {layer: 'F.Cu', start: 'R1.1', end: [109000000, 104000000], net: 'VCC'})"));
    value(go(&mut engine, "kelvin.apply('board.add_track', {layer: 'F.Cu', start: ['109mm', '110mm'], end: [109000000, 103000000], net: 'VCC'})"));
    let tracks = value(go(&mut engine, "return kelvin.find({kind: 'track'}).length"));
    assert_eq!(tracks, json!(3));
}

#[test]
fn board_route_waypoints_lay_straight_segments_through_them() {
    let mut engine = engine("route-waypoints");
    value(go(&mut engine, "kelvin.apply('board.route', {from: 'R1.1', to: 'R1.2', layer: 'F.Cu', waypoints: [[110000000, 105000000]]})"));
    let lines = value(go(&mut engine, "return kelvin.find({kind: 'track', fields: ['x1', 'y1', 'x2', 'y2']}).tracks.map(t => [t.x1, t.y1, t.x2, t.y2])"));
    assert_eq!(lines.as_array().unwrap().len(), 2, "{lines}");
    let touches = |point: f64| lines.as_array().unwrap().iter().any(|line| line.as_array().unwrap().iter().any(|value| value.as_f64() == Some(point)));
    assert!(touches(105.0), "{lines}");
    let wrong_net = error(go(&mut engine, "kelvin.apply('board.route', {from: 'R1.1', to: 'R1.2', layer: 'F.Cu', waypoints: [[110000000, 105000000]], net: 'GND'})"));
    assert!(wrong_net.contains("wrong net") && wrong_net.contains("VCC"), "{wrong_net}");
    let no_layer = error(go(&mut engine, "kelvin.apply('board.route', {from: 'R1.1', to: 'R1.2', waypoints: [[110000000, 105000000]]})"));
    assert!(no_layer.contains("waypoint route takes") && no_layer.contains("layer"), "{no_layer}");
    let extra = error(go(&mut engine, "kelvin.apply('board.route', {from: 'R1.1', to: 'R1.2', layer: 'F.Cu', waypoints: [[110000000, 105000000]], mode: 'shove'})"));
    assert!(extra.contains("waypoint route takes") && extra.contains("mode"), "{extra}");
}

#[test]
fn a_plain_integer_under_a_micrometre_names_mm() {
    let mut engine = engine("tiny-length");
    let refused = error(go(&mut engine, "kelvin.apply('item.move', {ids: ['R1'], dx: 500})"));
    assert!(refused.contains("under a micrometre") && refused.contains("did you mean mm(500)?"), "{refused}");
    value(go(&mut engine, "kelvin.apply('item.move', {ids: ['R1'], dx: '500nm'})"));
    value(go(&mut engine, "kelvin.apply('item.move', {ids: ['R1'], dx: 1000})"));
}

#[test]
fn a_bad_argument_shows_the_signature_of_the_command() {
    let mut engine = engine("usage");
    let text = error(go(&mut engine, "kelvin.apply('item.delete', {document: 'x.kicad_pcb', ids: ['id:22222222-2222-2222-2222-222222222222']})"));
    assert!(text.contains("item.delete({ids"), "{text}");
}

const WALLED: &str = r#"(kicad_pcb
	(version 20260206)
	(generator "pcbnew")
	(generator_version "10.0")
	(general (thickness 1.6))
	(paper "A4")
	(layers (0 "F.Cu" signal) (2 "B.Cu" signal) (25 "Edge.Cuts" user))
	(net 0 "")
	(net 1 "GND")
	(net 2 "A")
	(gr_rect (start 100 96) (end 120 114) (stroke (width 0.05) (type default)) (fill no) (layer "Edge.Cuts") (uuid "11111111-1111-1111-1111-111111111401"))
	(zone (net "GND") (layer "F.Cu") (uuid "11111111-1111-1111-1111-111111111402") (hatch edge 0.5) (connect_pads yes (clearance 0.2)) (min_thickness 0.2) (filled_areas_thickness no) (fill yes (thermal_gap 0.3) (thermal_bridge_width 0.3)) (polygon (pts (xy 100 100) (xy 120 100) (xy 120 110) (xy 100 110))))
	(footprint "P" (layer "F.Cu") (uuid "11111111-1111-1111-1111-111111111407") (at 103 105)
		(pad "1" smd rect (at 0 0) (size 1 1) (layers "F.Cu") (net 1 "GND") (uuid "11111111-1111-1111-1111-111111111408")))
	(footprint "P" (layer "F.Cu") (uuid "11111111-1111-1111-1111-111111111409") (at 117 105)
		(pad "1" smd rect (at 0 0) (size 1 1) (layers "F.Cu") (net 1 "GND") (uuid "11111111-1111-1111-1111-111111111410")))
	(footprint "P" (layer "F.Cu") (uuid "11111111-1111-1111-1111-111111111403") (at 110 98)
		(pad "1" smd rect (at 0 0) (size 1 1) (layers "F.Cu") (net 2 "A") (uuid "11111111-1111-1111-1111-111111111404")))
	(footprint "P" (layer "F.Cu") (uuid "11111111-1111-1111-1111-111111111405") (at 110 112)
		(pad "1" smd rect (at 0 0) (size 1 1) (layers "F.Cu") (net 2 "A") (uuid "11111111-1111-1111-1111-111111111406")))
)
"#;

#[test]
fn an_autoroute_that_fails_some_connections_says_which_even_if_the_script_returns_nothing() {
    let file = crate::testing::scratch("autoroute-left").join("t.kicad_pcb");
    std::fs::write(&file, WALLED).unwrap();
    let mut engine = Engine::open(&file).unwrap();
    let outcome = go(&mut engine, "kelvin.apply('board.autoroute', {nets: ['A'], vias: false}); return 1;");
    match &outcome.result {
        Ok(Some(returned)) => assert_eq!(*returned, json!(1), "the script returned only 1"),
        Ok(None) => panic!("the script returned nothing"),
        Err(failure) => panic!("the script failed: {failure}"),
    }
    let report = crate::reply(&outcome);
    let autoroute = &report["reports"][0];
    assert_eq!(autoroute["command"], "board.autoroute", "{report}");
    assert_eq!((autoroute["routed"].as_u64(), autoroute["of"].as_u64(), report["left_undone"].as_u64()), (Some(0), Some(1), Some(1)), "{report}");
    let left = &autoroute["left"][0];
    assert_eq!(left["net"], "A", "{report}");
    let at = left["at"].as_array().unwrap();
    assert_eq!(at[0].as_f64(), Some(110.0), "{report}");
    assert!(matches!(at[1].as_f64(), Some(98.0) | Some(112.0)), "{report}");
    assert!(left["reason"].as_str().unwrap().contains("cut a zone"), "{report}");
    assert_eq!(report["left"][0]["command"], "board.autoroute", "{report}");
    assert!(report["reports"].to_string().len() < 700, "{}", report["reports"].to_string().len());
}

const TWO_CONNECTIONS: &str = r#"(kicad_pcb
	(version 20260206)
	(generator "pcbnew")
	(generator_version "10.0")
	(general (thickness 1.6))
	(paper "A4")
	(layers (0 "F.Cu" signal) (2 "B.Cu" signal) (25 "Edge.Cuts" user))
	(net 1 "GND")
	(net 2 "A")
	(net 3 "B")
	(gr_rect (start 100 96) (end 140 130) (stroke (width 0.05) (type default)) (fill no) (layer "Edge.Cuts") (uuid "11111111-1111-1111-1111-111111111401"))
	(zone (net "GND") (layer "F.Cu") (uuid "11111111-1111-1111-1111-111111111402") (hatch edge 0.5) (connect_pads yes (clearance 0.2)) (min_thickness 0.2) (filled_areas_thickness no) (fill yes (thermal_gap 0.3) (thermal_bridge_width 0.3)) (polygon (pts (xy 100 100) (xy 140 100) (xy 140 110) (xy 100 110))))
	(footprint "P" (layer "F.Cu") (uuid "22222222-0000-4000-8000-000000000001") (at 101.2 105)
		(pad "1" smd rect (at 0 0) (size 1 1) (layers "F.Cu") (net 1 "GND") (uuid "22222222-0000-4000-8000-000000000002")))
	(footprint "P" (layer "F.Cu") (uuid "22222222-0000-4000-8000-000000000003") (at 138.8 105)
		(pad "1" smd rect (at 0 0) (size 1 1) (layers "F.Cu") (net 1 "GND") (uuid "22222222-0000-4000-8000-000000000004")))
	(footprint "P" (layer "F.Cu") (uuid "22222222-0000-4000-8000-000000000005") (at 110 98)
		(pad "1" smd rect (at 0 0) (size 1 1) (layers "F.Cu") (net 2 "A") (uuid "22222222-0000-4000-8000-000000000006")))
	(footprint "P" (layer "F.Cu") (uuid "22222222-0000-4000-8000-000000000007") (at 110 112)
		(pad "1" smd rect (at 0 0) (size 1 1) (layers "F.Cu") (net 2 "A") (uuid "22222222-0000-4000-8000-000000000008")))
	(footprint "P" (layer "F.Cu") (uuid "22222222-0000-4000-8000-000000000009") (at 125 120)
		(pad "1" smd rect (at 0 0) (size 1 1) (layers "F.Cu") (net 3 "B") (uuid "22222222-0000-4000-8000-00000000000a")))
	(footprint "P" (layer "F.Cu") (uuid "22222222-0000-4000-8000-00000000000b") (at 135 120)
		(pad "1" smd rect (at 0 0) (size 1 1) (layers "F.Cu") (net 3 "B") (uuid "22222222-0000-4000-8000-00000000000c")))
)
"#;

#[test]
fn a_dry_route_survives_until_the_next_script_accepts_it() {
    let file = crate::testing::scratch("autoroute-held").join("t.kicad_pcb");
    std::fs::write(&file, TWO_CONNECTIONS).unwrap();
    let mut engine = Engine::open(&file).unwrap();
    let before = kelvin_engine::pcb::write_board(engine.design().pcb());
    let preview = value(go(&mut engine, "return kelvin.apply('board.autoroute', {nets:['B'], dry_run:true, vias:false});"));
    let id = preview["output"][0]["run_id"].as_str().unwrap();
    assert_eq!(kelvin_engine::pcb::write_board(engine.design().pcb()), before);
    let kept = value(go(&mut engine, &format!("return kelvin.apply('board.autoroute_accept', {{run_id:'{id}', mode:'all'}});")));
    assert_eq!(kept["output"][0]["kept"], json!(["B"]));
    assert_ne!(kelvin_engine::pcb::write_board(engine.design().pcb()), before);
    engine.undo().unwrap();
    assert_eq!(kelvin_engine::pcb::write_board(engine.design().pcb()), before);
}

#[test]
fn a_do_that_autoroutes_shows_what_stayed_open() {
    let file = crate::testing::scratch("autoroute-digest").join("t.kicad_pcb");
    std::fs::write(&file, TWO_CONNECTIONS).unwrap();
    let mut engine = Engine::open(&file).unwrap();
    let outcome = go(&mut engine, "kelvin.apply('board.autoroute', {nets: ['A', 'B'], vias: false}); return 1;");
    let report = crate::reply(&outcome);
    let autoroute = &report["autoroute"];
    assert_eq!((autoroute["routed"].as_u64(), autoroute["of"].as_u64(), autoroute["open_count"].as_u64()), (Some(1), Some(2), Some(1)), "{report}");
    assert_eq!(autoroute["open"][0]["net"], "A", "{report}");
    assert!(autoroute["open"][0]["why"].as_str().unwrap().contains("zone"), "{report}");
    assert!(autoroute["open"][0]["from"].as_str().is_some_and(|name| !name.is_empty()), "{report}");
    assert_eq!(report["left_undone"].as_u64(), Some(1), "the reports digest stays next to the autoroute digest: {report}");
}

const POWER_SCH: &str = r##"(kicad_sch (version 20260306) (generator "eeschema") (generator_version "10.0")
(uuid "aaaaaaaa-0000-4000-8000-0000000000ff") (paper "A4")
(lib_symbols
(symbol "Lib:R" (exclude_from_sim no) (in_bom yes) (on_board yes)
(property "Reference" "R" (at 2.032 0 90) (effects (font (size 1.27 1.27)))) (property "Value" "R" (at 0 0 90) (effects (font (size 1.27 1.27))))
(symbol "R_1_1" (rectangle (start -1.016 -2.54) (end 1.016 2.54) (stroke (width 0.254) (type default)) (fill (type none)))
(pin passive line (at 0 3.81 270) (length 1.27) (name "~" (effects (font (size 1.27 1.27)))) (number "1" (effects (font (size 1.27 1.27)))))
(pin passive line (at 0 -3.81 90) (length 1.27) (name "~" (effects (font (size 1.27 1.27)))) (number "2" (effects (font (size 1.27 1.27)))))))
(symbol "Lib:+3V3" (power global) (exclude_from_sim no) (in_bom yes) (on_board yes)
(property "Reference" "#PWR" (at 0 -3.81 0) (effects (font (size 1.27 1.27)))) (property "Value" "+3V3" (at 0 3.81 0) (effects (font (size 1.27 1.27))))
(symbol "+3V3_1_1" (pin power_in line (at 0 0 0) (length 1.27) (name "+3V3" (effects (font (size 1.27 1.27)))) (number "1" (effects (font (size 1.27 1.27)))))))
(symbol "Lib:PWR_FLAG" (power global) (exclude_from_sim no) (in_bom yes) (on_board yes)
(property "Reference" "#FLG" (at 0 -3.81 0) (effects (font (size 1.27 1.27)))) (property "Value" "PWR_FLAG" (at 0 3.81 0) (effects (font (size 1.27 1.27))))
(symbol "PWR_FLAG_1_1" (pin power_in line (at 0 0 0) (length 1.27) (name "PWR_FLAG" (effects (font (size 1.27 1.27)))) (number "1" (effects (font (size 1.27 1.27))))))))
(symbol (lib_id "Lib:R") (at 50.8 93.98 0) (unit 1) (exclude_from_sim no) (in_bom yes) (on_board yes) (dnp no)
(uuid "aaaaaaaa-0000-4000-8000-000000000001") (property "Reference" "R1" (at 0 0 0) (effects (font (size 1.27 1.27)))) (property "Value" "R" (at 0 0 0) (effects (font (size 1.27 1.27))))
(pin "1" (uuid "aaaaaaaa-0000-4000-8000-000000000002")) (pin "2" (uuid "aaaaaaaa-0000-4000-8000-000000000003"))
(instances (project "t" (path "/aaaaaaaa-0000-4000-8000-0000000000ff" (reference "R1") (unit 1)))))
(symbol (lib_id "Lib:+3V3") (at 101.6 25.4 0) (unit 1) (exclude_from_sim no) (in_bom yes) (on_board yes) (dnp no)
(uuid "aaaaaaaa-0000-4000-8000-000000000004") (property "Reference" "#PWR01" (at 0 0 0) (effects (font (size 1.27 1.27)))) (property "Value" "+3V3" (at 0 0 0) (effects (font (size 1.27 1.27))))
(pin "1" (uuid "aaaaaaaa-0000-4000-8000-000000000005"))
(instances (project "t" (path "/aaaaaaaa-0000-4000-8000-0000000000ff" (reference "#PWR01") (unit 1)))))
(symbol (lib_id "Lib:PWR_FLAG") (at 101.6 50.8 0) (unit 1) (exclude_from_sim no) (in_bom yes) (on_board yes) (dnp no)
(uuid "aaaaaaaa-0000-4000-8000-000000000006") (property "Reference" "#FLG01" (at 0 0 0) (effects (font (size 1.27 1.27)))) (property "Value" "PWR_FLAG" (at 0 0 0) (effects (font (size 1.27 1.27))))
(pin "1" (uuid "aaaaaaaa-0000-4000-8000-000000000007"))
(instances (project "t" (path "/aaaaaaaa-0000-4000-8000-0000000000ff" (reference "#FLG01") (unit 1)))))
(wire (pts (xy 101.6 25.4) (xy 101.6 97.79)) (stroke (width 0) (type default)) (uuid "aaaaaaaa-0000-4000-8000-000000000008"))
(junction (at 101.6 50.8) (diameter 0) (color 0 0 0 0) (uuid "aaaaaaaa-0000-4000-8000-000000000009"))
(wire (pts (xy 50.8 97.79) (xy 101.6 97.79)) (stroke (width 0) (type default)) (uuid "aaaaaaaa-0000-4000-8000-00000000000a"))
(embedded_fonts no))
"##;

#[test]
fn a_rename_that_leaves_a_power_flag_says_so_in_the_script_reply() {
    let file = crate::testing::scratch("rename-left").join("t.kicad_sch");
    std::fs::write(&file, POWER_SCH).unwrap();
    let mut engine = Engine::open(&file).unwrap();
    let outcome = go(&mut engine, "kelvin.apply('net.rename', {from: '+3V3', to: '+5V'}); return 1;");
    let report = crate::reply(&outcome);
    let renamed = &report["reports"][0];
    assert_eq!(renamed["command"], "net.rename", "{report}");
    assert_eq!(renamed["changed"].as_u64(), Some(1), "{report}");
    assert_eq!(report["left_undone"].as_u64(), Some(1), "{report}");
    assert_eq!(renamed["left"][0]["why"], "its name is the library's", "{report}");
}
