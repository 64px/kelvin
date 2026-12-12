use std::path::{Path, PathBuf};

use kelvin_ax::ax::{Client, Machine, Os};
use kelvin_engine::project::carry_over;
use kelvin_engine::project::env_vars::Environment;
use kelvin_engine::settings::settings_manager::Platform;

use super::boards::{self, Thumbs};
use super::{Failure, FirstRun, Step, sample_agents};
use crate::shell::State;
use crate::start_wizard::Agents;

const KELVIN: &str = "/Applications/Kelvin.app/Contents/MacOS/kelvin";
const BOARDS: [(&str, &str); 3] = [("pic_programmer", "pic_programmer"), ("stickhub", "StickHub"), ("ecc83", "ecc83-pp")];
const CHANGED_KEYS: [&str; 3] = ["pcbnew.InteractiveRouter.SingleTrack\tQ\t", "pcbnew.InteractiveEdit.moveExact\tShift+Q\t", "common.Control.zoomFitScreen\tShift+Home\t"];

fn put(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap_or(path)).expect("scene first_run put: create fixture directory");
    std::fs::write(path, text).expect("scene first_run put: write fixture file");
}

fn projects() -> Vec<PathBuf> {
    BOARDS.iter().map(|(folder, name)| PathBuf::from(crate::test_ref::demo_for("first-run", &format!("{folder}/{name}.kicad_pro")))).collect()
}

fn table(kind: &str, names: &[&str]) -> String {
    let rows: String = names.iter().map(|name| format!("  (lib (name \"{name}\")(type \"KiCad\")(uri \"${{VENDOR}}/{name}\")(options \"\")(descr \"\"))\n")).collect();
    format!("({kind}_lib_table\n{rows})\n")
}

fn kicad_folder(home: &Path, version: &str, history: &str) {
    let folder = home.join("Library/Preferences/kicad").join(version);
    put(&folder.join("kicad_common.json"), "{\"meta\":{\"version\":4},\"environment\":{\"vars\":{\"MY_PARTS\":\"/Users/you/parts\",\"VENDOR\":\"/Users/you/vendor\"}}}");
    put(&folder.join("kicad.json"), &format!("{{\"system\":{{\"file_history\":[{history}]}}}}"));
    put(&folder.join("pcbnew.json"), "{\"appearance\":{\"color_theme\":\"Work\"}}");
    put(&folder.join("user.hotkeys"), &CHANGED_KEYS.join("\n"));
    put(&folder.join("colors/Dracula.json"), "{}");
    put(&folder.join("colors/Work.json"), "{}");
    put(&folder.join("sym-lib-table"), &table("sym", &["Sensors", "Power", "Connectors_Own"]));
    put(&folder.join("fp-lib-table"), &table("fp", &["Sensors", "Mechanical"]));
}

fn fixtures(name: &str, versions: &[&str]) -> (Machine, PathBuf, PathBuf) {
    let home = std::env::temp_dir().join("kelvin-first-run-scene").join(name);
    let _ = std::fs::remove_dir_all(&home);
    let history = projects().iter().map(|file| format!("\"{}\"", file.to_string_lossy().replace('\\', "/"))).collect::<Vec<_>>().join(",");
    for version in versions {
        kicad_folder(&home, version, &history);
    }
    let mut machine = Machine::at(&home);
    machine.os = Os::Mac;
    machine.app_data = home.join("Library/Application Support");
    put(&Client::ClaudeCode.config(&machine), "{}");
    put(&home.join(".claude/settings.json"), "{}");
    put(&Client::Cursor.config(&machine), "{\n  \"mcpServers\": {}\n}\n");
    put(&home.join(".codex/config.toml"), "");
    let dir = home.join("settings");
    (machine, home, dir)
}

fn open(s: &mut State, name: &str, versions: &[&str]) {
    let (machine, home, dir) = fixtures(name, versions);
    let home_text = home.to_string_lossy().into_owned();
    let found = carry_over::scan(Platform::Mac, &|key| (key == "HOME").then(|| home_text.clone())).found;
    let mut open = FirstRun::new(dir, Environment::new(), Agents::of(machine, Some(KELVIN.to_owned()))).expect("an empty settings folder needs the first run");
    open.take_found(found);
    Thumbs::draw_now(&mut open.boards);
    s.open_first_run(open);
    boards::show_now(s);
}

fn at(s: &mut State, step: Step) {
    if let Some(open) = s.first_run.as_mut() {
        open.step = step;
    }
    sample_agents(s);
}

pub fn kicad(s: &mut State) {
    open(s, "kicad", &["10.0"]);
}

pub fn choose_parts(s: &mut State) {
    kicad(s);
    s.first_run_choose_parts();
}

pub fn two_versions(s: &mut State) {
    open(s, "two-versions", &["10.0", "9.0"]);
    s.first_run_see_missing();
}

pub fn old_format(s: &mut State) {
    open(s, "old-format", &["9.0"]);
}

pub fn ai(s: &mut State) {
    kicad(s);
    at(s, Step::Ai);
}

pub fn no_ai(s: &mut State) {
    kicad(s);
    at(s, Step::Ai);
    s.first_run_ai(false);
}

pub fn board_list(s: &mut State) {
    kicad(s);
    at(s, Step::Boards);
}

pub fn second_board(s: &mut State) {
    board_list(s);
    s.first_run_pick_board(1);
    boards::show_now(s);
}

pub fn failed_part(s: &mut State) {
    kicad(s);
    if let Some(open) = s.first_run.as_mut() {
        open.failures = vec![Failure { what: "Settings".to_owned(), file: "/Users/you/Library/Preferences/kicad/10.0/pcbnew.json".to_owned(), cause: "Permission denied".to_owned(), part: None, agent: None }];
        open.step = Step::Failed;
    }
}
