use std::path::PathBuf;

use serde_json::{Value, json};

use super::{Call, Engine};

const ROOT: &str = "aaaaaaaa-0000-4000-8000-0000000000ff";
const WIRE: &str = "aaaaaaaa-0000-4000-8000-000000000001";
const LABEL: &str = "bbbbbbbb-0000-4000-8000-0000000000aa";

fn call(command: &str, args: Value) -> Call {
    Call { command: command.to_string(), args }
}

fn minimal_schematic(uuid: &str, extra: &str) -> String {
    format!("(kicad_sch (version 20260306) (generator \"eeschema\") (generator_version \"10.0\") (uuid \"{uuid}\") (paper \"A4\") (lib_symbols) {extra} (embedded_fonts no))\n")
}

fn one_schematic(name: &str) -> (PathBuf, Engine) {
    let dir = crate::test_ref::scratch(&format!("document-inference-{name}"));
    let file = dir.join("t.kicad_sch");
    std::fs::write(&file, minimal_schematic(ROOT, "")).unwrap();
    (dir, Engine::open(&file).unwrap())
}

fn three_schematics(name: &str) -> Engine {
    let (_dir, mut engine) = one_schematic(name);
    for sheet in ["a.kicad_sch", "b.kicad_sch"] {
        engine
            .apply_batch(&[call(
                "sheet.add",
                json!({ "document": "t.kicad_sch", "name": sheet.trim_end_matches(".kicad_sch"), "file": sheet, "at": [25_400_000, 25_400_000], "size": [25_400_000, 12_700_000] }),
            )])
            .unwrap();
    }
    engine
}

fn runs_without_document(engine: &mut Engine, command: &str, args: Value) {
    let applied = engine.apply_batch(&[call(command, args)]).unwrap_or_else(|error| panic!("{command} without document: {error}"));
    assert!(
        applied.output.iter().any(|value| value["document"] == "t.kicad_sch"),
        "{command} names the inferred document in its reply: {:?}",
        applied.output
    );
}

#[test]
fn a_command_without_document_runs_on_the_only_schematic() {
    let point = [25_400_000, 25_400_000];
    let segment = [[0, 0], [25_400_000, 0]];

    let (_dir, mut engine) = one_schematic("symbol-place");
    runs_without_document(&mut engine, "symbol.place", json!({ "lib_id": "Device:R", "at": point }));

    let (_dir, mut engine) = one_schematic("wire-add");
    runs_without_document(&mut engine, "wire.add", json!({ "points": segment }));

    let (_dir, mut engine) = one_schematic("bus-add");
    runs_without_document(&mut engine, "bus.add", json!({ "points": segment }));

    let (_dir, mut engine) = one_schematic("line-add");
    runs_without_document(&mut engine, "line.add", json!({ "points": segment }));

    let (_dir, mut engine) = one_schematic("junction-add");
    runs_without_document(&mut engine, "junction.add", json!({ "at": point }));

    let (_dir, mut engine) = one_schematic("sheet-add");
    runs_without_document(
        &mut engine,
        "sheet.add",
        json!({ "name": "Sub", "file": "sub.kicad_sch", "at": point, "size": [25_400_000, 12_700_000] }),
    );

    let (_dir, mut engine) = one_schematic("bus-entry-add");
    runs_without_document(&mut engine, "bus_entry.add", json!({ "at": point }));

    let (_dir, mut engine) = one_schematic("text-add");
    runs_without_document(&mut engine, "text.add", json!({ "text": "hello", "at": point }));

    let (_dir, mut engine) = one_schematic("text-box-add");
    runs_without_document(&mut engine, "text_box.add", json!({ "text": "hello", "start": point, "end": [76_200_000, 50_800_000] }));

    let (_dir, mut engine) = one_schematic("shape-add");
    runs_without_document(&mut engine, "shape.add", json!({ "kind": "circle", "points": [point, [50_800_000, 25_400_000]] }));

    let (_dir, mut engine) = one_schematic("table-add");
    runs_without_document(&mut engine, "table.add", json!({ "start": point, "end": [127_000_000, 76_200_000] }));

    let (_dir, mut engine) = one_schematic("rule-area-add");
    runs_without_document(&mut engine, "rule_area.add", json!({ "points": [[0, 0], [25_400_000, 0], [25_400_000, 25_400_000]] }));

    let (dir, mut engine) = one_schematic("image-add");
    std::fs::write(dir.join("i.png"), crate::core::pcb_image_tests::png_header(2, 1)).unwrap();
    runs_without_document(&mut engine, "image.add", json!({ "file": "i.png", "at": point }));

    let (dir, mut engine) = one_schematic("graphics-import");
    std::fs::write(
        dir.join("two.svg"),
        "<svg width=\"20mm\" height=\"10mm\" viewBox=\"0 0 20 10\"><rect x=\"2\" y=\"2\" width=\"4\" height=\"4\" fill=\"#ff0000\"/></svg>",
    )
    .unwrap();
    runs_without_document(&mut engine, "graphics.import", json!({ "file": "two.svg" }));

    let (dir, mut engine) = one_schematic("sheet-import");
    std::fs::write(
        dir.join("imp.kicad_sch"),
        minimal_schematic(
            "cccccccc-0000-4000-8000-0000000000ff",
            &format!("(wire (pts (xy 0 0) (xy 100 0)) (stroke (width 0) (type default)) (uuid \"{WIRE}\"))"),
        ),
    )
    .unwrap();
    runs_without_document(&mut engine, "sheet.import", json!({ "file": "imp.kicad_sch" }));

    let (dir, mut engine) = one_schematic("sheet-add-from-file");
    std::fs::write(dir.join("src.kicad_sch"), minimal_schematic("cccccccc-0000-4000-8000-0000000000ff", "")).unwrap();
    runs_without_document(
        &mut engine,
        "sheet.add_from_file",
        json!({ "source": "src.kicad_sch", "file": "fromfile.kicad_sch", "at": point, "size": [25_400_000, 12_700_000] }),
    );

    let (_dir, mut engine) = one_schematic("sheet-save-copy");
    runs_without_document(&mut engine, "sheet.save_copy", json!({ "path": "copyout.kicad_sch" }));

    let (_dir, mut engine) = one_schematic("item-add");
    runs_without_document(
        &mut engine,
        "item.add",
        json!({ "text": format!("(wire (pts (xy 0 0) (xy 100 0)) (stroke (width 0) (type default)) (uuid \"{WIRE}\"))") }),
    );

    let (_dir, mut engine) = one_schematic("clipboard-paste");
    runs_without_document(&mut engine, "clipboard.paste", json!({ "text": "Hello (world" }));
}

#[test]
fn queries_without_document_run_on_the_only_schematic() {
    let (_dir, mut engine) = one_schematic("queries");
    engine
        .apply_batch(&[call(
            "item.add",
            json!({ "document": "t.kicad_sch", "text": format!("(wire (pts (xy 0 0) (xy 100 0)) (stroke (width 0) (type default)) (uuid \"{WIRE}\"))") }),
        )])
        .unwrap();

    let grid = engine.query("grid.snap", &json!({ "at": [25_400_000, 25_400_000] })).unwrap();
    assert_eq!(grid["document"], "t.kicad_sch");
    let terminal = engine.query("terminal.point", &json!({ "at": [0, 0], "layer": "wire" })).unwrap();
    assert_eq!(terminal["document"], "t.kicad_sch");
    let label = engine.query("schematic.wire_label_name", &json!({ "at": [5000, 0] })).unwrap();
    assert_eq!(label["document"], "t.kicad_sch");
    let items = engine.query("items", &json!({})).unwrap();
    assert_eq!(items["document"], "t.kicad_sch");
}

#[test]
fn design_block_commands_run_without_document_on_the_only_document() {
    let dir = crate::test_ref::scratch("document-inference-blocks");
    std::fs::write(dir.join("p.kicad_pro"), "{}\n").unwrap();
    std::fs::write(dir.join("p.kicad_sch"), minimal_schematic(ROOT, "")).unwrap();
    let mut engine = Engine::open(&dir.join("p.kicad_pro")).unwrap();
    engine.apply_batch(&[call("design_block.create_library", json!({ "path": "Blocks.kicad_blocks", "description": "test" }))]).unwrap();
    engine
        .apply_batch(&[call("symbol.place", json!({ "document": "p.kicad_sch", "lib_id": "Device:R", "at": [25_400_000, 25_400_000], "id": "dddddddd-0000-4000-8000-000000000001" }))])
        .unwrap();
    engine
        .apply_batch(&[call("design_block.save_selection", json!({ "ids": ["dddddddd-0000-4000-8000-000000000001"], "library": "Blocks", "name": "divider" }))])
        .unwrap();

    let placed = engine
        .apply_batch(&[call("design_block.place", json!({ "block": "Blocks:divider", "at": [76_200_000, 25_400_000] }))])
        .unwrap();
    assert!(placed.output.iter().any(|value| value["document"] == "p.kicad_sch"), "{:?}", placed.output);
    let sheet = engine
        .apply_batch(&[call(
            "design_block.place_as_sheet",
            json!({ "block": "Blocks:divider", "at": [25_400_000, 76_200_000], "size": [25_400_000, 12_700_000] }),
        )])
        .unwrap();
    assert!(sheet.output.iter().any(|value| value["document"] == "p.kicad_sch"), "{:?}", sheet.output);
}

#[test]
fn with_three_schematics_the_refusal_lists_them_by_name() {
    let mut engine = three_schematics("refusal");
    let refused = engine.apply_batch(&[call("wire.add", json!({ "points": [[0, 0], [25_400_000, 0]] }))]).unwrap_err();
    let text = refused.to_string();
    for expected in ["3 schematic documents", "t.kicad_sch", "a.kicad_sch", "b.kicad_sch", "give one"] {
        assert!(text.contains(expected), "{text} names {expected:?}");
    }
}

#[test]
fn a_wrong_document_is_still_an_error() {
    let (_dir, mut engine) = one_schematic("wrong-document");
    let refused = engine
        .apply_batch(&[call("wire.add", json!({ "document": "nope.kicad_sch", "points": [[0, 0], [25_400_000, 0]] }))])
        .unwrap_err();
    assert!(refused.to_string().contains("nope.kicad_sch"), "{refused}");
}

#[test]
fn an_item_names_its_schematic_document() {
    let mut engine = three_schematics("item-names");
    engine
        .apply_batch(&[call(
            "sheet.add",
            json!({ "document": "t.kicad_sch", "name": "Sub", "file": "sub.kicad_sch", "at": [76_200_000, 25_400_000], "size": [25_400_000, 12_700_000] }),
        )])
        .unwrap();
    engine
        .apply_batch(&[call("label.add", json!({ "document": "sub.kicad_sch", "text": "NET1", "at": [25_400_000, 25_400_000], "id": LABEL }))])
        .unwrap();

    let applied = engine
        .apply_batch(&[call("schematic.replace", json!({ "find": "NET1", "replace": "NET2", "item": LABEL }))])
        .unwrap();
    assert!(applied.output.iter().any(|value| value["document"] == "sub.kicad_sch"), "{:?}", applied.output);
    let items = engine.query("items", &json!({ "document": "sub.kicad_sch" })).unwrap();
    assert!(items["items"].as_array().unwrap().iter().any(|item| item["label"] == "NET2"), "{items}");
}
