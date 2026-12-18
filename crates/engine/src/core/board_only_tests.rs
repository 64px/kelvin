use std::fs;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::args::{ArgDef, ArgKind};
use super::commands::COMMANDS;
use super::queries::QUERIES;
use super::{Call, CommandError, Effect, Engine};

const ISSUE_9_BOARD: &str = r#"(kicad_pcb (version 20241229) (generator "pcbnew") (generator_version "9.0")
  (general (thickness 1.6)) (paper "A4")
  (layers (0 "F.Cu" signal) (2 "B.Cu" signal) (25 "Edge.Cuts" user))
  (setup (pad_to_mask_clearance 0)) (net 0 "")
  (gr_rect (start 100 100) (end 120 110) (stroke (width 0.1) (type default)) (fill no)
    (layer "Edge.Cuts") (uuid "6c1f3f0e-6b0d-4c9a-9d55-1d2f1f2a0001")))
"#;

const ISSUE_9_PROJECT: &str = r#"{"meta":{"filename":"boardonly.kicad_pro","version":3}}"#;

const CORPUS_BOARDS: &[&str] = &["kicad/demos/pic_programmer/pic_programmer.kicad_pcb", "kicad/demos/microwave/microwave.kicad_pcb"];

fn filler(def: &ArgDef, place: i64, id: &str, scratch: &Path) -> Value {
    if def.file.is_some() {
        return json!(scratch.join("out.txt").to_string_lossy());
    }
    match def.kind {
        ArgKind::Id => json!(id),
        ArgKind::Ids => json!([id]),
        ArgKind::Text => def.values.first().map_or_else(|| json!("x"), |value| json!(value)),
        ArgKind::Texts => json!(["x"]),
        ArgKind::Json => json!({}),
        ArgKind::Box => json!([0, 0, 1_000_000, 1_000_000]),
        ArgKind::Bool => json!(true),
        ArgKind::Point => json!([place * 1_000_000, 0]),
        ArgKind::Points => json!([[0, 0], [1_000_000, 1_000_000]]),
        ArgKind::Anchor => json!([0, 0]),
        ArgKind::Anchors => json!([[0, 0]]),
        ArgKind::FieldEdits => json!([{ "reference": "R1", "field": "Value", "value": "x" }]),
        ArgKind::Angle => json!(90),
        ArgKind::Integer | ArgKind::Length | ArgKind::Number => json!(1),
    }
}

fn argument_sets(defs: &[ArgDef], id: &str, scratch: &Path) -> Vec<Value> {
    let build = |keep: &dyn Fn(&ArgDef) -> bool| {
        let object: serde_json::Map<String, Value> = defs.iter().enumerate().filter(|(_, def)| keep(def)).map(|(place, def)| (def.name.to_string(), filler(def, place as i64, id, scratch))).collect();
        Value::Object(object)
    };
    vec![json!({}), build(&|def| def.required), build(&|_| true)]
}

fn leaves_the_machine(effects: &[Effect]) -> bool {
    effects.iter().any(|effect| matches!(effect, Effect::DownloadsPart | Effect::SearchesParts | Effect::ContactsLibraryServer | Effect::RunsSimulator | Effect::RunsGit))
}

struct Fixture {
    name: String,
    board: PathBuf,
    open: PathBuf,
}

fn fixtures() -> Vec<Fixture> {
    let mut found = Vec::new();
    let minimal = crate::test_ref::scratch("board-only-issue-9");
    fs::write(minimal.join("boardonly.kicad_pcb"), ISSUE_9_BOARD).unwrap();
    fs::write(minimal.join("boardonly.kicad_pro"), ISSUE_9_PROJECT).unwrap();
    found.push(Fixture { name: "issue 9 project".to_string(), board: minimal.join("boardonly.kicad_pcb"), open: minimal.join("boardonly.kicad_pro") });
    let modern = crate::test_ref::scratch("board-only-modern");
    fs::copy(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/board-project/modern.kicad_pcb"), modern.join("modern.kicad_pcb")).unwrap();
    found.push(Fixture { name: "modern.kicad_pcb".to_string(), board: modern.join("modern.kicad_pcb"), open: modern.join("modern.kicad_pcb") });
    for relative in CORPUS_BOARDS {
        let source = crate::test_ref::reference(relative);
        let folder = crate::test_ref::scratch("board-only-corpus");
        let name = source.file_name().unwrap().to_string_lossy().into_owned();
        fs::copy(&source, folder.join(&name)).unwrap();
        found.push(Fixture { name: name.clone(), board: folder.join(&name), open: folder.join(&name) });
    }
    found
}

fn open(fixture: &Fixture) -> Engine {
    let engine = Engine::open(&fixture.open).unwrap_or_else(|error| panic!("{}: {error:?}", fixture.name));
    assert!(engine.design().schematic.is_none(), "{} is a board on its own", fixture.name);
    engine
}

fn some_board_item(engine: &Engine) -> String {
    engine.design().pcb().footprints.first().map_or_else(|| "cccccccc-0000-4000-8000-000000000099".to_string(), |footprint| footprint.uuid.to_string())
}

fn panicked_query(engine: &Engine, name: &str, args: &Value) -> Option<String> {
    match catch_unwind(AssertUnwindSafe(|| engine.query(name, args))) {
        Ok(Err(CommandError::Internal(text))) => Some(text),
        Ok(_) => None,
        Err(panic) => Some(crate::threads::panic_message(&panic)),
    }
}

fn panicked_command(engine: &mut Engine, name: &str, args: &Value) -> (Option<String>, bool) {
    let call = Call { command: name.to_string(), args: args.clone() };
    match catch_unwind(AssertUnwindSafe(|| engine.apply_batch(&[call]))) {
        Ok(Err(error)) => (if let CommandError::Internal(text) = error.error { Some(text) } else { None }, false),
        Ok(Ok(_)) => (None, true),
        Err(panic) => (Some(crate::threads::panic_message(&panic)), true),
    }
}

fn first_line(text: &str) -> String {
    text.lines().next().unwrap_or_default().chars().take(110).collect()
}

#[test]
fn no_query_or_command_panics_on_a_project_without_a_schematic_issue_9() {
    let mut panics = Vec::new();
    for fixture in fixtures() {
        let scratch = fixture.board.parent().unwrap().to_path_buf();
        let engine = open(&fixture);
        let id = some_board_item(&engine);
        for def in QUERIES.iter().chain(super::vcs::VCS_QUERIES).filter(|def| !leaves_the_machine(def.effects)) {
            for args in argument_sets(def.args, &id, &scratch) {
                if let Some(text) = panicked_query(&engine, def.name, &args) {
                    panics.push(format!("query {} on {}: {}", def.name, fixture.name, first_line(&text)));
                    break;
                }
            }
        }
        let mut engine = open(&fixture);
        for def in COMMANDS {
            if leaves_the_machine(def.effects) {
                continue;
            }
            for args in argument_sets(def.args, &id, &scratch) {
                let (panicked, changed) = panicked_command(&mut engine, def.name, &args);
                if changed && engine.undo().is_none() {
                    engine = open(&fixture);
                }
                if let Some(text) = panicked {
                    panics.push(format!("command {} on {}: {}", def.name, fixture.name, first_line(&text)));
                    break;
                }
            }
        }
    }
    panics.sort();
    panics.dedup();
    assert!(panics.is_empty(), "{} panics:\n{}", panics.len(), panics.join("\n"));
}
