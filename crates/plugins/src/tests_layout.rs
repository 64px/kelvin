use serde_json::json;

use crate::Mode;
use crate::tests::{error, go, value};
use crate::tests_build::project;

const PARTS: &str = r##"const built = kelvin.build({
  parts: [
    {ref: "J1", symbol: "Connector_Generic:Conn_01x04", footprint: "Connector_PinHeader_2.54mm:PinHeader_1x04_P2.54mm_Vertical"},
    {ref: "U1", symbol: "Regulator_Linear:AMS1117-3.3", footprint: "Package_TO_SOT_SMD:SOT-223-3_TabPin2"},
    {ref: "C1", pick: "cap 10uF 0805"}, {ref: "C2", pick: "cap 10uF 0805"},
    {ref: "R1", pick: "res 1k 0603"}, {ref: "D1", pick: "led 0603"},
  ],
  rails: ["+5V", "+3V3", "GND"],
  nets: {"+5V": ["J1.1", "U1.3", "C1.1"], "+3V3": ["U1.2", "C2.1", "R1.1", "J1.2"], "LED_A": ["R1.2", "D1.A"], "GND": ["J1.4", "U1.1", "C1.2", "C2.2", "D1.K"]},
  board: {place: "auto", size_mm: [40, 30]},
  FINISH
});
"##;

fn spec(finish: &str) -> String {
    PARTS.replace("FINISH", finish)
}

const ROUTED: &str = r#"finish: {pour: {net: "GND", layers: ["F.Cu"]}},"#;

const PAD_GAP: &str = r##"const pad = (ref, number) => [...kelvin.find({kind: "pad", ref, fields: ["pad", "x", "y"]})].find(row => row.pad === ref + "." + number);
const gap = (a, b) => { const p = pad(a[0], a[1]); const q = pad(b[0], b[1]); return Math.hypot(p.x - q.x, p.y - q.y); };
"##;

#[test]
fn decoupling_capacitors_scattered_across_the_board_come_back_to_their_power_pins_in_one_undo_step() {
    let (_dir, mut engine) = project("layout-decouple");
    value(go(&mut engine, &format!("{}return built.placed", spec("")), Mode::Apply));
    let moved = format!("{PAD_GAP}kelvin.apply('item.move', {{ids: [kelvin.footprint('C1').id], dx: mm(14), dy: mm(9)}}); kelvin.apply('item.move', {{ids: [kelvin.footprint('C2').id], dx: mm(-12), dy: mm(-8)}}); return [gap(['C1', 1], ['U1', 3]), gap(['C2', 1], ['U1', 2])]");
    let far = value(go(&mut engine, &moved, Mode::Apply));
    assert!(far[0].as_f64().unwrap() > 8.0 && far[1].as_f64().unwrap() > 8.0, "the capacitors start far from their pins: {far}");
    let depth = engine.undo_depth();
    let script = format!("{PAD_GAP}const r = kelvin.layout.decouple({{ic: 'U1', caps: ['C1', 'C2'], max_dist_mm: 3}}); return {{r, c1: gap(['C1', 1], ['U1', 3]), c2: gap(['C2', 1], ['U1', 2])}}");
    let reply = value(go(&mut engine, &script, Mode::Apply));
    assert!(reply["r"].get("applied").is_none(), "{reply}");
    assert!(reply["c1"].as_f64().unwrap() < 4.0 && reply["c2"].as_f64().unwrap() < 4.0, "{reply}");
    assert_eq!(reply["r"]["placed"].as_array().map(Vec::len), Some(2), "{reply}");
    assert_eq!(engine.undo_depth(), depth + 1, "the scattered parts and the call are separate steps; the call is one: {reply}");
}

#[test]
fn a_reroute_that_opens_a_connection_or_adds_a_drc_error_is_rolled_back_whole() {
    let (_dir, mut engine) = project("layout-rollback");
    value(go(&mut engine, &format!("{}return built.finish.unconnected.total", spec(ROUTED)), Mode::Apply));
    let before = kelvin_engine::pcb::write_board(engine.design().pcb());
    let depth = engine.undo_depth();
    let script = r#"return kelvin.board.reroute({class: {name: "Fat", track_mm: 12, clearance_mm: 0.2, nets: ["+3V3"]}, nets: ["+3V3"]})"#;
    let reply = value(go(&mut engine, script, Mode::Apply));
    assert_eq!((reply["applied"].clone(), reply["rolled_back"].clone()), (json!(false), json!(true)), "{reply}");
    assert!(reply["opens_added"].as_u64().unwrap_or(0) > 0, "{reply}");
    assert_eq!(kelvin_engine::pcb::write_board(engine.design().pcb()), before, "{reply}");
    assert_eq!(engine.undo_depth(), depth, "{reply}");
    assert!(reply["new_errors"].is_null(), "only connections were lost: {reply}");
    let roomy = r#"return kelvin.board.reroute({class: {name: "Roomy", track_mm: 4, clearance_mm: 6, nets: ["+3V3"]}, nets: ["+3V3"]})"#;
    let reply = value(go(&mut engine, roomy, Mode::Apply));
    assert_eq!((reply["applied"].clone(), reply["rolled_back"].clone()), (json!(false), json!(true)), "{reply}");
    assert!(reply["new_errors"]["clearance"].as_u64().unwrap_or(0) > 0, "{reply}");
    assert_eq!(kelvin_engine::pcb::write_board(engine.design().pcb()), before, "{reply}");
    assert_eq!(engine.undo_depth(), depth, "{reply}");
}

#[test]
fn rerouting_a_class_widens_it_routes_it_and_leaves_nothing_open_in_one_step() {
    let (_dir, mut engine) = project("layout-reroute");
    value(go(&mut engine, &format!("{}return built.finish.unconnected.total", spec(ROUTED)), Mode::Apply));
    let depth = engine.undo_depth();
    let script = r#"const r = kelvin.board.reroute({class: {name: "Power", track_mm: 0.5, clearance_mm: 0.2, nets: ["+3V3"]}, nets: ["+3V3"]});
const widths = [...kelvin.find({kind: "track", fields: ["net", "width"], limit: 1000})].filter(t => t.net === "+3V3").map(t => t.width);
return {r, widths, opens: kelvin.board.opens({limit: 0}).total};"#;
    let reply = value(go(&mut engine, script, Mode::Apply));
    assert!(reply["r"].get("applied").is_none(), "{reply}");
    assert_eq!(reply["opens"], json!(0), "{reply}");
    assert!(!reply["widths"].as_array().unwrap().is_empty() && reply["widths"].as_array().unwrap().iter().all(|w| w.as_f64().unwrap() >= 0.2), "{reply}");
    assert!(reply["widths"].as_array().unwrap().iter().any(|w| (w.as_f64().unwrap() - 0.5).abs() < 1e-6), "the power nets take the width of their class: {reply}");
    assert_eq!(engine.undo_depth(), depth + 1, "{reply}");
}

#[test]
fn converge_routes_an_open_board_in_one_call_and_a_second_call_changes_nothing() {
    let (_dir, mut engine) = project("layout-converge");
    value(go(&mut engine, &format!("{}return built.placed", spec("")), Mode::Apply));
    let depth = engine.undo_depth();
    let reply = value(go(&mut engine, "return kelvin.converge({budget_s: 60, max_iters: 4})", Mode::Apply));
    assert_eq!(reply["converged"], json!(true), "{reply}");
    assert_eq!(reply["opens"][1], json!(0), "{reply}");
    assert!(reply["opens"][0].as_u64().unwrap() > 0, "the board started with open connections: {reply}");
    assert_eq!(engine.undo_depth(), depth + 1, "{reply}");
    let board = kelvin_engine::pcb::write_board(engine.design().pcb());
    let again = value(go(&mut engine, "return kelvin.converge({budget_s: 60})", Mode::Apply));
    assert_eq!((again["converged"].clone(), again["iterations"].clone()), (json!(true), json!(0)), "{again}");
    assert_eq!(kelvin_engine::pcb::write_board(engine.design().pcb()), board);
    assert_eq!(engine.undo_depth(), depth + 1);
}

#[test]
fn a_converge_with_no_iterations_to_spend_changes_nothing_and_names_what_is_left() {
    let (_dir, mut engine) = project("layout-converge-bound");
    value(go(&mut engine, &format!("{}return built.placed", spec("")), Mode::Apply));
    let board = kelvin_engine::pcb::write_board(engine.design().pcb());
    let reply = value(go(&mut engine, "return kelvin.converge({max_iters: 0})", Mode::Apply));
    assert_eq!((reply["converged"].clone(), reply["iterations"].clone()), (json!(false), json!(0)), "{reply}");
    assert!(reply["blocked"]["opens"].as_array().is_some_and(|nets| !nets.is_empty()), "{reply}");
    assert_eq!(kelvin_engine::pcb::write_board(engine.design().pcb()), board);
}

#[test]
fn a_pour_takes_thermal_and_mode_words_and_refuses_others_before_it_changes_anything() {
    let (_dir, mut engine) = project("layout-pour-words");
    value(go(&mut engine, &format!("{}return built.placed", spec(ROUTED)), Mode::Apply));
    let depth = engine.undo_depth();
    for (words, wanted) in [(r#"thermal: "hot""#, "thermal takes"), (r#"mode: "replace""#, "mode takes"), (r#"thermal: "solid", pad_connection: "full""#, "thermal or pad_connection")] {
        let refused = error(go(&mut engine, &format!(r#"return kelvin.board.pour({{net: "GND", layers: ["F.Cu"], {words}}})"#), Mode::Apply));
        assert!(refused.contains(wanted), "{words}: {refused}");
    }
    assert_eq!(engine.undo_depth(), depth);
    let solid = value(go(&mut engine, r#"const r = kelvin.board.pour({net: "GND", layers: ["F.Cu"], mode: "upsert", thermal: "solid"}); return [r.kept, kelvin.query("item", {id: r.zones[0].id}).text.includes("(connect_pads yes")]"#, Mode::Apply));
    assert_eq!(solid, json!([["F.Cu"], true]));
}

#[test]
fn reading_the_board_gives_the_lines_the_dsl_writes() {
    let (_dir, mut engine) = project("layout-read");
    value(go(&mut engine, &format!("{}return built.placed", spec(ROUTED)), Mode::Apply));
    let text = value(go(&mut engine, "return kelvin.layout.read()", Mode::Apply));
    let lines: Vec<&str> = text.as_str().unwrap().lines().collect();
    assert!(lines[0].starts_with("board 40x30mm 2L (F.Cu,B.Cu) opens=0"), "{text}");
    assert!(lines[1].starts_with("parts: ") && ["J1(", "U1(", "C1(", "C2(", "R1(", "D1("].iter().all(|part| lines[1].contains(part)) && lines[1].contains("@") && lines[1].contains("r0"), "{text}");
    assert!(lines[2].starts_with("classes: Default(w="), "{text}");
    assert!(lines[3].starts_with("zones: GND[F.Cu]"), "{text}");
}

const ZONE_TEXTS: &str = r##"const bare = (text) => { let out = text; for (;;) { const at = out.indexOf("(filled_polygon"); if (at < 0) return out; let depth = 0; let end = at; for (; end < out.length; end++) { if (out[end] === "(") depth++; else if (out[end] === ")" && --depth === 0) break; } out = out.slice(0, at) + out.slice(end + 1); } };
const zoneTexts = () => [...kelvin.find({kind: "zone", fields: ["id"], limit: 10})].map(z => bare(kelvin.query("item", {id: z.id}).text)).sort();
"##;

#[test]
fn a_pour_with_settings_of_its_own_comes_back_from_reroute_and_converge_as_the_same_zone() {
    let (_dir, mut engine) = project("layout-zone-kept");
    value(go(&mut engine, &format!("{}return built.placed", spec(ROUTED)), Mode::Apply));
    let custom = format!(
        r#"{ZONE_TEXTS}const ids = [...kelvin.find({{kind: "zone", fields: ["id"], limit: 10}})].map(z => z.id);
kelvin.apply("board.edit_zone", {{selection: ids, name: "gnd-main", locked: true, clearance: mm(0.3), min_width: mm(0.25), thermal_gap: mm(0.35), spoke_width: mm(0.4), island_removal: "area", min_island_area: 2.5, outline_style: "full", outline_hatch_pitch: mm(0.75)}});
return zoneTexts();"#
    );
    let before = value(go(&mut engine, &custom, Mode::Apply));
    let text = before[0].as_str().unwrap();
    for held in ["(name \"gnd-main\")", "(locked yes)", "(thermal_gap 0.35)", "(thermal_bridge_width 0.4)", "(min_thickness 0.25)", "(island_area_min 2.5)"] {
        assert!(text.contains(held), "the zone is edited away from the defaults: {held} in {text}");
    }
    let rerouted = format!(r#"{ZONE_TEXTS}const r = kelvin.board.reroute({{nets: ["+3V3"]}}); return {{r, zones: zoneTexts()}};"#);
    let reply = value(go(&mut engine, &rerouted, Mode::Apply));
    assert!(reply["r"].get("applied").is_none() && reply["r"]["refilled"] == json!(["GND"]), "{reply}");
    assert_eq!(reply["zones"], before, "reroute puts the zone back as it was");
    let opened = format!(
        r#"{ZONE_TEXTS}const ids = [...kelvin.find({{kind: "track", fields: ["id", "net"], limit: 1000}})].filter(t => t.net === "+3V3").map(t => t.id); kelvin.apply("item.delete", {{ids}});
const opens = kelvin.board.opens({{limit: 0}}).total; const r = kelvin.converge({{}}); return {{opens, r, after: kelvin.board.opens({{limit: 0}}).total, zones: zoneTexts()}};"#
    );
    let reply = value(go(&mut engine, &opened, Mode::Apply));
    assert!(reply["opens"].as_u64().unwrap() > 0 && reply["after"] == json!(0) && reply["r"]["converged"] == json!(true), "{reply}");
    assert_eq!(reply["zones"], before, "converge puts the zone back as it was");
}
