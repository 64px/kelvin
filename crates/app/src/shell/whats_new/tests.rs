use std::path::Path;

use kelvin_engine::core::Call;
use rune::Runtime;
use serde_json::{Value, json};

use super::*;
use crate::shell::keymap::Action;
use crate::shell::layout_tests::{rect_of, runtime, tab_and_return};
use crate::shell::palette::{self, Target};
use crate::shell::{BOARD, open};
use crate::test_ref::{pic_project, scratch};

fn seen(dir: &Path) -> Option<String> {
    crate::kelvin_json::read(dir).pointer("/whats_new/seen").and_then(Value::as_str).map(str::to_owned)
}

fn pending(notice: &Notice) -> bool {
    matches!(notice, Notice::Pending { .. })
}

fn press(rt: &mut Runtime<State>, key: &str) {
    let (x, y) = rt.find(key).unwrap_or_else(|| panic!("{key} is on screen"));
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.05);
}

fn install_board(rt: &mut Runtime<State>) {
    rt.update(|s: &mut State, _| {
        s.install(open::open(Path::new(pic_project()), s.look(), None).unwrap());
        s.manager.shown = false;
        s.set_view(View::Board);
    });
    for _ in 0..3 {
        rt.frame(0.05);
    }
}

fn owe(rt: &mut Runtime<State>, dir: &Path, sessions: u64) {
    let dir = dir.to_path_buf();
    rt.update(move |s: &mut State, _| s.whats_new = begin(&dir, "0.2.1", sessions));
    for _ in 0..3 {
        rt.frame(0.05);
    }
}

fn board_with_the_line(dir: &Path) -> Runtime<State> {
    let mut rt = runtime(1440.0, 900.0);
    install_board(&mut rt);
    owe(&mut rt, dir, 5);
    rt
}

#[test]
fn the_line_is_owed_after_an_update_and_never_on_a_fresh_install_twice_or_after_a_downgrade() {
    let fresh = scratch("whats-new-fresh");
    assert!(!pending(&begin(&fresh, "0.2.1", 1)), "a fresh install gets the tour, not the line");
    assert_eq!(seen(&fresh).as_deref(), Some("0.2.1"), "a fresh install records the version it started on");
    assert!(!pending(&begin(&fresh, "0.2.1", 2)), "the second start of the same version");

    let before_records = scratch("whats-new-unrecorded");
    assert!(pending(&begin(&before_records, "0.2.1", 7)), "0.2.0 recorded no version: a used install that runs 0.2.1 is an update");
    assert_eq!(seen(&before_records), None, "nothing is recorded before the line is on screen");

    let recorded = scratch("whats-new-recorded");
    remember(&recorded, "0.2.0");
    assert!(pending(&begin(&recorded, "0.2.1", 9)), "an update from a recorded version");

    let downgrade = scratch("whats-new-downgrade");
    remember(&downgrade, "0.2.2");
    assert!(!pending(&begin(&downgrade, "0.2.1", 9)), "a downgrade never shows it");
    assert_eq!(seen(&downgrade).as_deref(), Some("0.2.2"), "and does not forget the newer version, so the way back up stays quiet");

    let unlisted = scratch("whats-new-unlisted");
    remember(&unlisted, "0.2.1");
    assert!(!pending(&begin(&unlisted, "0.2.2", 9)), "a version without a list shows nothing");
    assert_eq!(seen(&unlisted).as_deref(), Some("0.2.2"), "and is recorded so a skipped list does not appear later");
}

#[test]
fn the_line_records_itself_when_it_shows_takes_a_row_and_leaves_the_camera_and_goes_when_work_begins() {
    for (width, height) in [(1440.0, 900.0), (960.0, 640.0)] {
        let dir = scratch(&format!("whats-new-row-{width}"));
        let mut rt = runtime(width, height);
        install_board(&mut rt);
        let canvas_before = rect_of(&rt, "canvas");
        let camera = |rt: &mut Runtime<State>| {
            let seen = std::rc::Rc::new(std::cell::Cell::new((0.0, 0.0)));
            let out = seen.clone();
            rt.update(move |s: &mut State, _| out.set((s.canvases[BOARD].center[0], s.canvases[BOARD].points_per_nm)));
            seen.get()
        };
        let before = camera(&mut rt);
        owe(&mut rt, &dir, 5);
        let (row, canvas) = (rect_of(&rt, "whats-new-row"), rect_of(&rt, "canvas"));
        assert_eq!(row[1], crate::shell::frame::BAR_H, "{width}: the row starts under the bar");
        assert!(row[1] + row[3] <= canvas[1] + 0.5, "{width}: the row ends where the canvas begins: {row:?} {canvas:?}");
        assert!((canvas[1] - canvas_before[1] - ROW).abs() < 0.5 && (canvas[3] - (canvas_before[3] - ROW)).abs() < 0.5, "{width}: the canvas gave up exactly the row");
        let open = rect_of(&rt, "whats-new-open");
        assert!(open[0] + open[2] <= width, "{width}: the button is not cut off");
        assert_eq!(camera(&mut rt), before, "{width}: the camera did not move");
        assert_eq!(seen(&dir).as_deref(), Some("0.2.1"), "{width}: showing the line records the version");
        assert!(!pending(&begin(&dir, "0.2.1", 6)), "{width}: the next start does not show it again");

        rt.update(|s: &mut State, _| {
            let id = s.engine.as_ref().unwrap().design().board.as_ref().unwrap().1.footprints[0].uuid;
            s.engine_call(Call { command: "item.delete".into(), args: json!({ "ids": [id.to_string()] }) });
        });
        for _ in 0..30 {
            rt.frame(0.05);
        }
        assert!(rt.find("whats-new-row").is_none(), "{width}: an edit takes the line away");
        let after = rect_of(&rt, "canvas");
        assert!((after[1] - canvas_before[1]).abs() < 0.5, "{width}: the canvas has the row back: {after:?} against {canvas_before:?}");
    }
}

#[test]
fn see_whats_new_opens_the_list_and_the_line_does_not_come_back() {
    let dir = scratch("whats-new-open");
    let mut rt = board_with_the_line(&dir);
    press(&mut rt, "whats-new-open");
    assert!(rt.find("whats-new-dialog").is_some(), "the list is open");
    assert!(rt.find("whats-new-row").is_none(), "the line is gone once the list is open");
    for item in &shown_release().items {
        assert!(rt.find(&format!("whats-new-try-{}", item.id)).is_some(), "{} has its Try it", item.id);
    }
    press(&mut rt, "whats-new-close");
    assert!(rt.find("whats-new-dialog").is_none() && rt.find("whats-new-row").is_none(), "closing the list leaves the editor clean");
}

#[test]
fn the_row_and_the_list_work_from_the_keyboard_alone() {
    let dir = scratch("whats-new-keys");
    let mut rt = board_with_the_line(&dir);
    tab_and_return(&mut rt, "whats-new-open");
    assert!(rt.find("whats-new-dialog").is_some(), "Tab reaches See what's new and Enter opens the list");
    tab_and_return(&mut rt, "whats-new-try-optimize-tracks");
    rt.update(|s: &mut State, _| assert_eq!(s.palette.form.as_ref().map(|form| form.name), Some("board.optimize_tracks"), "Enter on Try it runs the command"));
    let mut rt = board_with_the_line(&scratch("whats-new-keys-escape"));
    press(&mut rt, "whats-new-open");
    rt.key(rune::KeyEvent { key: rune::Key::Escape, mods: rune::Mods::default() });
    rt.frame(0.05);
    assert!(rt.find("whats-new-dialog").is_none(), "Escape closes the list");
}

#[test]
fn try_it_closes_the_list_and_runs_the_command_that_the_item_names() {
    let dir = scratch("whats-new-try");
    let mut rt = board_with_the_line(&dir);
    rt.update(|s: &mut State, _| open_list(s));
    rt.frame(0.05);
    press(&mut rt, "whats-new-try-optimize-tracks");
    rt.update(|s: &mut State, _| {
        assert!(s.palette.whats_new.is_none(), "the list closed");
        assert_eq!(s.palette.form.as_ref().map(|form| form.name), Some("board.optimize_tracks"), "the engine command's form is open");
    });
}

#[test]
fn the_command_is_in_the_help_menu_and_in_search_and_opens_the_list() {
    let mut s = State::blank();
    let hits: Vec<_> = palette::menubar::groups(&s, "What's New").into_iter().flat_map(|group| group.hits).collect();
    assert!(hits.iter().any(|hit| hit.target == Target::Command(Action::Command("kelvin.Shell.whatsNew")) && hit.disabled.is_none()), "Help > What's New: {hits:?}");
    s.ui.query = rune::TextEdit::new("whats new");
    assert!(palette::hits(&s).iter().any(|hit| hit.target == Target::Command(Action::Command("kelvin.Shell.whatsNew"))), "search finds it without the apostrophe");
    s.run(Action::Command("kelvin.Shell.whatsNew"));
    assert!(s.ui.palette_open && s.palette.whats_new.is_some(), "the command opens the list");
}

#[test]
fn the_embedded_files_are_every_file_of_the_folder_and_each_item_is_plain_and_unique() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/release/whats-new");
    let mut named: Vec<String> = std::fs::read_dir(&folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "toml"))
        .map(|path| path.file_stem().unwrap().to_string_lossy().into_owned())
        .collect();
    named.sort();
    let embedded: Vec<&str> = releases().iter().map(|release| release.version.as_str()).collect();
    assert_eq!(named, embedded, "a file in docs/release/whats-new is missing from RELEASES, or the version inside it differs from its name, or RELEASES is not in ascending order");
    for release in releases() {
        let mut ids: Vec<&str> = release.items.iter().map(|item| item.id.as_str()).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), release.items.len(), "{}: ids are unique", release.version);
        for item in &release.items {
            assert!(!item.title.is_empty() && item.sentence.ends_with('.') && !item.sentence.contains('!'), "{}: {} is a plain sentence", release.version, item.id);
        }
    }
}

#[test]
fn every_item_action_names_a_command_the_app_has() {
    let mut s = State::blank();
    s.install(open::open(Path::new(pic_project()), s.look(), None).unwrap());
    for release in releases() {
        for item in &release.items {
            match resolve(&item.action) {
                Resolved::Keymap(_) | Resolved::Engine(_) => {}
                Resolved::Plugin(id) => assert!(s.native.listed().any(|plugin| plugin.manifest.id == id), "{}: {} runs {id}, which is no keymap command, engine command or built-in plugin", release.version, item.id),
            }
        }
    }
}
