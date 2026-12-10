use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use kelvin_engine::core::Engine;
use serde_json::json;

use crate::Mode;
use crate::tests::{go, value};

const SCHEMATIC: &str = "(kicad_sch (version 20260306) (generator \"eeschema\") (generator_version \"10.0\") (uuid \"eeeeeeee-0000-4000-8000-0000000000ff\") (paper \"A4\") (lib_symbols) (sheet_instances (path \"/\" (page \"1\"))) (embedded_fonts no))\n";

const BOARD: &str = "(kicad_pcb\n\t(version 20260206)\n\t(generator \"pcbnew\")\n\t(generator_version \"10.0\")\n\t(general (thickness 1.6))\n\t(paper \"A4\")\n\t(layers (0 \"F.Cu\" signal) (2 \"B.Cu\" signal) (25 \"Edge.Cuts\" user))\n\t(net 0 \"\")\n)\n";

fn project(name: &str) -> (PathBuf, Engine) {
    let dir = crate::testing::scratch(name);
    std::fs::write(dir.join("t.kicad_pro"), "{}\n").unwrap();
    std::fs::write(dir.join("t.kicad_sch"), SCHEMATIC).unwrap();
    std::fs::write(dir.join("t.kicad_pcb"), BOARD).unwrap();
    let engine = Engine::open(&dir.join("t.kicad_pro")).unwrap();
    (dir, engine)
}

const SPEC: &str = r##"return kelvin.build({
  parts: [
    {ref: "J1", symbol: "Connector:USB_C_Receptacle_PowerOnly_6P", footprint: "Connector_USB:USB_C_Receptacle_GCT_USB4125-xx-x_6P_TopMnt_Horizontal"},
    {ref: "SW1", pick: "button"},
    {ref: "R1", pick: "res 330 0603"},
    {ref: "R2", pick: "res 10k 0603"},
    {ref: "D1", pick: "led 0603"},
    {ref: "C1", pick: "cap 100nF 0603"},
  ],
  nets: {
    "+5V": ["J1.A9", "J1.B9", "C1.1", "R1.1", "R2.1"],
    "GND": ["J1.A12", "J1.B12", "C1.2", "SW1.2"],
    "LED_A": ["R1.2", "D1.A"],
    "LED_K": ["D1.K", "SW1.1", "R2.2"],
  },
})"##;

fn netlist(engine: &Engine) -> String {
    let reply = engine.query("schematic.kicad_netlist", &json!({})).unwrap();
    reply["text"].as_str().unwrap().lines().filter(|line| !line.trim_start().starts_with("(date ")).collect::<Vec<_>>().join("\n")
}

fn value_after(text: &str, marker: &str) -> Option<String> {
    let rest = &text[text.find(marker)? + marker.len()..];
    if let Some(quoted) = rest.strip_prefix('"') {
        let end = quoted.find('"')?;
        Some(quoted[..end].to_owned())
    } else {
        let token: String = rest.chars().take_while(|c| !c.is_whitespace() && *c != ')' && *c != '(').collect();
        (!token.is_empty()).then_some(token)
    }
}

fn nets_of(text: &str) -> BTreeMap<String, BTreeSet<String>> {
    let mut nets: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut current: Option<String> = None;
    let mut from = text.find("(nets").unwrap_or(0);
    while from < text.len() {
        let name_at = text[from..].find("(name ").map(|at| from + at);
        let node_at = text[from..].find("(node").map(|at| from + at);
        match (name_at, node_at) {
            (Some(at), Some(node)) if at < node => {
                let Some(name) = value_after(&text[at..], "(name ") else { break };
                current = Some(name.trim_start_matches('/').to_owned());
                from = at + 6;
            }
            (_, Some(node)) => {
                if let (Some(net_name), Some(reference), Some(pin)) = (&current, value_after(&text[node..], "(ref "), value_after(&text[node..], "(pin ")) {
                    nets.entry(net_name.clone()).or_default().insert(format!("{reference}.{pin}"));
                }
                from = node + 5;
            }
            _ => break,
        }
    }
    nets
}

fn expected_nets() -> BTreeMap<String, BTreeSet<String>> {
    let pairs: [(&str, &[&str]); 4] = [
        ("+5V", &["J1.A9", "J1.B9", "C1.1", "R1.1", "R2.1"]),
        ("GND", &["J1.A12", "J1.B12", "C1.2", "SW1.2"]),
        ("LED_A", &["R1.2", "D1.2"]),
        ("LED_K", &["D1.1", "SW1.1", "R2.2"]),
    ];
    pairs.into_iter().map(|(name, pins)| (name.to_owned(), pins.iter().map(|pin| (*pin).to_owned()).collect())).collect()
}

fn spec_nets(engine: &Engine) -> BTreeMap<String, BTreeSet<String>> {
    let spec_refs = ["J1", "SW1", "R1", "R2", "D1", "C1"];
    let mut nets = nets_of(&netlist(engine));
    for pins in nets.values_mut() {
        pins.retain(|pin| spec_refs.iter().any(|reference| pin.starts_with(&format!("{reference}."))));
    }
    nets.retain(|name, pins| expected_nets().contains_key(name) && !pins.is_empty());
    nets
}

#[test]
fn build_gives_exactly_the_nets_of_the_spec_as_kicad_reads_them() {
    let (_dir, mut engine) = project("build-nets");
    let dry = value(go(&mut engine, &SPEC.replace("kelvin.build({", "kelvin.build({dry_run: true, "), Mode::Apply));
    assert_eq!(dry["parts"], json!(6), "{dry}");
    assert_eq!(dry["placed"], json!(6), "{dry}");
    assert!(!engine.can_undo(), "dry_run changes nothing");
    assert_eq!(value(go(&mut engine, "return kelvin.find({kind: \"symbol\"}).length", Mode::Apply)), json!(0));
    let reply = value(go(&mut engine, SPEC, Mode::Apply));
    assert_eq!(reply["parts"], json!(6), "{reply}");
    assert_eq!(reply["placed"], json!(6), "{reply}");
    assert_eq!(reply["kept"], json!(0), "{reply}");
    assert_eq!(reply["labels"], json!(5), "signal pins only: {reply}");
    assert_eq!(reply["power_symbols"], json!(9), "one per rail pin place and one flag per rail: {reply}");
    assert_eq!(reply["no_connects"], json!(3), "J1 A5, B5 and SH: {reply}");
    assert_eq!(reply["nets"], json!(4), "{reply}");
    assert_eq!(reply["rails"], json!(["+5V", "GND"]), "{reply}");
    assert_eq!(reply["unresolved"], json!(["SW1"]), "the button pick has no footprint: {reply}");
    assert_eq!(reply["board_net_names"], json!({"LED_A": "/LED_A", "LED_K": "/LED_K"}), "{reply}");
    assert_eq!(spec_nets(&engine), expected_nets());
}

#[test]
fn build_twice_changes_nothing() {
    let (_dir, mut engine) = project("build-twice");
    value(go(&mut engine, SPEC, Mode::Apply));
    let before = netlist(&engine);
    assert_eq!(engine.undo_depth(), 1);
    let second = value(go(&mut engine, SPEC, Mode::Apply));
    assert_eq!(second["placed"], json!(0), "{second}");
    assert_eq!(second["kept"], json!(6), "{second}");
    assert_eq!(second["labels"], json!(0), "{second}");
    assert_eq!(second["power_symbols"], json!(0), "{second}");
    assert_eq!(second["no_connects"], json!(0), "{second}");
    assert_eq!(netlist(&engine), before);
    assert_eq!(engine.undo_depth(), 1, "the second build is not an undo step");
}

#[test]
fn a_spec_with_an_unknown_pin_name_lists_every_problem_at_once() {
    let (_dir, mut engine) = project("build-problems");
    let bad = SPEC.replace("\"D1.A\"", "\"D1.ZZ\"").replace("\"SW1.1\"", "\"SW1.9\"").replace("\"R2.1\"]", "\"R2.1\", \"R2.2\"]");
    let reply = value(go(&mut engine, &bad, Mode::Apply));
    assert_eq!(reply["error"], json!("spec"), "{reply}");
    let problems = reply["problems"].as_array().unwrap();
    assert!(problems.len() >= 3, "{reply}");
    let whys: Vec<&str> = problems.iter().filter_map(|problem| problem["why"].as_str()).collect();
    assert!(whys.iter().any(|why| why.contains("ZZ")), "{reply}");
    assert!(whys.iter().any(|why| why.contains("SW1") && why.contains("9")), "{reply}");
    assert!(whys.iter().any(|why| why.contains("already in net")), "{reply}");
    assert!(problems.iter().all(|problem| problem["fix"].as_str().is_some_and(|fix| !fix.is_empty())), "{reply}");
    assert!(!engine.can_undo(), "a refused spec changes nothing");
}

#[test]
fn a_failing_build_changes_nothing() {
    let (_dir, mut engine) = project("build-failing");
    value(go(&mut engine, SPEC, Mode::Apply));
    let before = netlist(&engine);
    let depth = engine.undo_depth();
    let conflict = SPEC.replace("{ref: \"R1\", pick: \"res 330 0603\"}", "{ref: \"R1\", symbol: \"Device:C\"}");
    let reply = value(go(&mut engine, &conflict, Mode::Apply));
    assert_eq!(reply["error"], json!("spec"), "{reply}");
    assert_eq!(reply["problems"][0]["part"], json!("R1"), "{reply}");
    assert_eq!(netlist(&engine), before);
    assert_eq!(engine.undo_depth(), depth);
}

#[test]
fn a_built_schematic_has_one_name_per_rail_and_no_erc_error() {
    let (_dir, mut engine) = project("build-flag");
    value(go(&mut engine, SPEC, Mode::Apply));
    let grown = SPEC
        .replace("{ref: \"C1\", pick: \"cap 100nF 0603\"},", "{ref: \"C1\", pick: \"cap 100nF 0603\"}, {ref: \"C2\", pick: \"cap 100nF 0603\"},")
        .replace("\"R2.1\"]", "\"R2.1\", \"C2.1\"]")
        .replace("\"SW1.2\"]", "\"SW1.2\", \"C2.2\"]");
    for spec in [None, Some(&grown)] {
        if let Some(spec) = spec {
            let reply = value(go(&mut engine, spec, Mode::Apply));
            assert_eq!(reply["placed"], json!(1), "{reply}");
        }
        let erc = value(go(&mut engine, "return kelvin.erc()", Mode::Apply));
        assert_eq!(erc["errors"], json!(0), "{erc}");
        let rules: Vec<&str> = erc["rules"].as_array().unwrap().iter().filter_map(|rule| rule["rule"].as_str()).collect();
        assert!(!rules.contains(&"same_local_global_label") && !rules.contains(&"power_pin_not_driven"), "{erc}");
    }
    let nets = nets_of(&netlist(&engine));
    assert!(nets["+5V"].contains("C2.1") && nets["+5V"].contains("R1.1"), "{nets:?}");
    let gap = value(go(&mut engine, "const pins = kelvin.find({kind: \"pin\", fields: [\"ref\", \"y\"], limit: 1000}); const ys = (added) => pins.filter((pin) => (pin.ref === \"C2\") === added).map((pin) => pin.y); return [Math.min(...ys(false)), Math.max(...ys(false)), Math.min(...ys(true))]", Mode::Apply));
    assert!(gap[0].as_f64().unwrap() > 0.0, "the first parts are on the sheet: {gap}");
    assert!(gap[2].as_f64().unwrap() > gap[1].as_f64().unwrap(), "the added part is below the earlier ones: {gap}");
}

const BOARD_SPEC: &str = r##"const r = kelvin.build({
  parts: [
    {ref: "J1", symbol: "Connector:USB_C_Receptacle_PowerOnly_6P", footprint: "Connector_USB:USB_C_Receptacle_GCT_USB4125-xx-x_6P_TopMnt_Horizontal"},
    {ref: "U1", symbol: "Regulator_Linear:AP2112K-3.3"},
    {ref: "C1", pick: "cap 100nF 0603"},
    {ref: "C2", pick: "cap 100nF 0603"},
    {ref: "R1", pick: "res 10k 0603"},
  ],
  nets: {
    "+5V": ["J1.A9", "J1.B9", "U1.1", "C1.1", "R1.1"],
    "GND": ["J1.A12", "J1.B12", "U1.2", "C2.2"],
    "+3V3": ["U1.5", "C2.1"],
    "EN": ["U1.3", "R1.2"],
  },
  board: {place: "auto", size_mm: [40, 30], holes: 4},
});
const pads = kelvin.pads(["U1"]);
const at = (number) => pads.find((pad) => String(pad.number) === number);
const dist = (cap, pad) => Math.hypot(cap.x - pad.x, cap.y - pad.y) / 1e6;
return {board: r.board, unresolved: r.unresolved, c1_vin: dist(kelvin.footprint("C1"), at("1")), c2_gnd: dist(kelvin.footprint("C2"), at("2")), c2_vout: dist(kelvin.footprint("C2"), at("5"))};"##;

#[test]
fn the_first_placement_puts_decoupling_near_its_pin() {
    let (_dir, mut engine) = project("build-placement");
    let reply = value(go(&mut engine, BOARD_SPEC, Mode::Apply));
    assert_eq!(reply["board"]["footprints"], json!(5), "{reply}");
    assert_eq!(reply["board"]["outside_outline"], json!([]), "{reply}");
    assert_eq!(reply["board"]["courtyard_overlaps"], json!(0), "{reply}");
    assert_eq!(reply["unresolved"], json!([]), "{reply}");
    let vin = reply["c1_vin"].as_f64().unwrap();
    let gnd = reply["c2_gnd"].as_f64().unwrap();
    let vout = reply["c2_vout"].as_f64().unwrap();
    assert!(vin <= 6.0, "C1 ends {vin} mm from U1.1");
    assert!(gnd.min(vout) <= 6.0, "C2 ends {} mm from its U1 pin", gnd.min(vout));
}

#[test]
fn a_second_build_leaves_moved_footprints_where_they_are() {
    let (_dir, mut engine) = project("build-moved");
    value(go(&mut engine, BOARD_SPEC, Mode::Apply));
    value(go(&mut engine, "kelvin.apply(\"board.set_footprint_properties\", {selection: [\"R1\"], x: 128000000, y: 121000000}); return 0", Mode::Apply));
    let again = value(go(&mut engine, BOARD_SPEC, Mode::Apply));
    assert_eq!(again["board"]["footprints"], json!(5), "{again}");
    let at = value(go(&mut engine, "const r = kelvin.footprint(\"R1\"); return [r.x, r.y]", Mode::Apply));
    assert_eq!(at, json!([128000000, 121000000]), "R1 was moved back");
}

const STACKED_SPEC: &str = r##"kelvin.build({
  parts: [{ref: "U1", symbol: "RF_Module:ESP32-S3-MINI-1"}, {ref: "C1", pick: "cap 100nF 0603"}],
  nets: {"GND": ["U1.1", "C1.2"], "+3V3": ["U1.3", "C1.1"]},
});
const at = (x, y) => `${Math.round(x * 100)},${Math.round(y * 100)}`;
const wired = new Set(kelvin.find({kind: "pin", fields: ["net", "x", "y"], limit: 1000}).filter((pin) => pin.net === "GND" || pin.net === "+3V3").map((pin) => at(pin.x, pin.y)));
const marks = kelvin.items({kind: "no_connect"}).map((mark) => at(mark.x / 1e6, mark.y / 1e6));
return {marks: marks.length, spots: new Set(marks).size, on_wired: marks.filter((mark) => wired.has(mark)).length};"##;

#[test]
fn a_pin_stacked_under_a_connected_pin_gets_no_no_connect() {
    let (_dir, mut engine) = project("build-stacked");
    let reply = value(go(&mut engine, STACKED_SPEC, Mode::Apply));
    assert_eq!(reply["on_wired"], json!(0), "{reply}");
    assert!(reply["marks"].as_u64().unwrap() > 30, "{reply}");
    assert_eq!(reply["marks"], reply["spots"], "one mark per place: {reply}");
}
