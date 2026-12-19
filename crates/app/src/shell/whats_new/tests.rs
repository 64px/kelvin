use std::path::Path;

use kelvin_engine::core::Call;
use rune::Runtime;
use serde_json::{Value, json};

use super::*;
use crate::shell::feedback::Kind;
use crate::shell::keymap::Action;
use crate::shell::layout_tests::{rect_of, runtime, tab_and_return};
use crate::shell::palette::{self, Target};
use crate::shell::{BOARD, open, select_footprints};
use crate::test_ref::{pic_project, scratch};

fn seen(dir: &Path) -> Option<String> {
    crate::kelvin_json::read(dir).pointer("/whats_new/seen").and_then(Value::as_str).map(str::to_owned)
}

fn owed(notice: &Notice) -> bool {
    matches!(notice, Notice::Pending { .. })
}

fn press(rt: &mut Runtime<State>, key: &str) {
    let (x, y) = rt.find(key).unwrap_or_else(|| panic!("{key} is on screen"));
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.05);
}

fn frames(rt: &mut Runtime<State>, count: usize) {
    for _ in 0..count {
        rt.frame(0.05);
    }
}

fn install_board(rt: &mut Runtime<State>) {
    rt.update(|s: &mut State, _| {
        s.install(open::open(Path::new(pic_project()), s.look(), None).unwrap());
        s.manager.shown = false;
        s.set_view(View::Board);
        s.ui.ai = true;
        let [_, _, width, height] = crate::shell::frame::Frame::of(s, s.ui.window_size).free();
        s.canvases.iter_mut().for_each(|canvas| canvas.set_viewport([f64::from(width), f64::from(height)]));
    });
    frames(rt, 3);
}

fn owe(rt: &mut Runtime<State>, dir: &Path) {
    let dir = dir.to_path_buf();
    rt.update(move |s: &mut State, _| s.whats_new = begin(&dir, "0.2.1", 5));
    frames(rt, 4);
}

fn board_with_the_line(dir: &Path) -> Runtime<State> {
    let mut rt = runtime(1440.0, 900.0);
    install_board(&mut rt);
    owe(&mut rt, dir);
    rt
}

fn board_with_the_list(rt_size: (f32, f32)) -> Runtime<State> {
    let mut rt = runtime(rt_size.0, rt_size.1);
    install_board(&mut rt);
    rt.update(|s: &mut State, _| open_list_of(s, "0.2.1"));
    frames(&mut rt, 2);
    rt
}

fn pad_in_the_window(rt: &mut Runtime<State>) -> [f64; 2] {
    let canvas = rect_of(rt, "canvas");
    let seen = std::rc::Rc::new(std::cell::Cell::new([0.0; 2]));
    let out = seen.clone();
    rt.update(move |s: &mut State, _| {
        let at = s.engine.as_ref().unwrap().design().board.as_ref().unwrap().1.footprints[0].pos;
        let on_canvas = s.canvases[BOARD].screen_at([f64::from(at.x), f64::from(at.y)]);
        out.set([f64::from(canvas[0]) + on_canvas[0], f64::from(canvas[1]) + on_canvas[1]]);
    });
    seen.get()
}

fn assert_still_through(rt: &mut Runtime<State>, home: [f64; 2], frames_to_check: usize, what: &str) {
    for frame in 0..frames_to_check {
        rt.frame(0.05);
        let now = pad_in_the_window(rt);
        assert!((now[0] - home[0]).abs() < 0.6 && (now[1] - home[1]).abs() < 0.6, "{what}, frame {frame}: the pad moved in the window from {home:?} to {now:?}");
    }
}

#[test]
fn the_line_is_owed_after_an_update_and_never_on_a_fresh_install_twice_or_after_a_downgrade() {
    let fresh = scratch("whats-new-fresh");
    assert!(!owed(&begin(&fresh, "0.2.1", 1)), "a fresh install gets the tour, not the line");
    assert_eq!(seen(&fresh).as_deref(), Some("0.2.1"), "a fresh install records the version it started on");
    assert!(!owed(&begin(&fresh, "0.2.1", 2)), "the second start of the same version");

    let before_records = scratch("whats-new-unrecorded");
    assert!(owed(&begin(&before_records, "0.2.1", 7)), "0.2.0 recorded no version: a used install that runs 0.2.1 is an update");
    assert_eq!(seen(&before_records), None, "nothing is recorded before the line is on screen");

    let recorded = scratch("whats-new-recorded");
    assert!(claim(&recorded, "0.2.0"));
    assert!(owed(&begin(&recorded, "0.2.1", 9)), "an update from a recorded version");

    let downgrade = scratch("whats-new-downgrade");
    assert!(claim(&downgrade, "0.2.2"));
    assert!(!owed(&begin(&downgrade, "0.2.1", 9)), "a downgrade never shows it");
    assert_eq!(seen(&downgrade).as_deref(), Some("0.2.2"), "and does not forget the newer version, so the way back up stays quiet");

    let unlisted = scratch("whats-new-unlisted");
    assert!(claim(&unlisted, "0.2.1"));
    assert!(!owed(&begin(&unlisted, "0.2.2", 9)), "a version without a list shows nothing");
    assert_eq!(seen(&unlisted).as_deref(), Some("0.2.2"), "and is recorded so a skipped list does not appear later");
}

#[test]
fn two_windows_that_both_owe_the_line_show_it_once() {
    let dir = scratch("whats-new-two-launches");
    let (first, second) = (begin(&dir, "0.2.1", 5), begin(&dir, "0.2.1", 5));
    assert!(owed(&first) && owed(&second), "both starts see the version unrecorded");
    assert!(claim(&dir, "0.2.1"), "the first window to present it claims the version");
    assert!(!claim(&dir, "0.2.1"), "the second finds it claimed and shows nothing");
    assert_eq!(seen(&dir).as_deref(), Some("0.2.1"));
    let held = scratch("whats-new-unwritable");
    std::fs::create_dir_all(&held).unwrap();
    std::fs::write(held.join("kelvin.json"), "[1]").unwrap();
    assert!(!claim(&held, "0.2.1"), "a record that cannot be written means the line is not shown");
}

#[test]
fn the_pad_stays_where_it_was_in_the_window_when_the_line_comes_and_goes() {
    for (width, height) in [(1440.0, 900.0), (960.0, 640.0)] {
        let dir = scratch(&format!("whats-new-still-{width}"));
        let mut rt = runtime(width, height);
        install_board(&mut rt);
        frames(&mut rt, 20);
        let canvas_before = rect_of(&rt, "canvas");
        let home = pad_in_the_window(&mut rt);
        owe(&mut rt, &dir);
        let canvas = rect_of(&rt, "canvas");
        assert!((canvas[1] - canvas_before[1] - ROW).abs() < 0.5 && (canvas[3] - (canvas_before[3] - ROW)).abs() < 0.5, "{width}: the canvas gave up exactly the row");
        assert_eq!(rect_of(&rt, "whats-new-row")[1], crate::shell::frame::BAR_H, "{width}: the row starts under the bar");
        assert_still_through(&mut rt, home, 10, &format!("{width}: with the line"));
        assert_eq!(seen(&dir).as_deref(), Some("0.2.1"), "{width}: showing the line records the version");
        assert!(!owed(&begin(&dir, "0.2.1", 6)), "{width}: the next start does not show it again");
        press(&mut rt, "whats-new-dismiss");
        assert!(rt.find("whats-new-row").is_none(), "{width}: Dismiss takes the line away");
        assert_still_through(&mut rt, home, 12, &format!("{width}: after Dismiss by pointer"));

        let mut rt = runtime(width, height);
        install_board(&mut rt);
        frames(&mut rt, 20);
        let home = pad_in_the_window(&mut rt);
        owe(&mut rt, &scratch(&format!("whats-new-still-keys-{width}")));
        tab_and_return(&mut rt, "whats-new-dismiss");
        assert!(rt.find("whats-new-row").is_none(), "{width}: Dismiss works from the keyboard");
        assert_still_through(&mut rt, home, 12, &format!("{width}: after Dismiss by keyboard"));

        let delete_second = |rt: &mut Runtime<State>| {
            rt.update(|s: &mut State, _| {
                let id = s.engine.as_ref().unwrap().design().board.as_ref().unwrap().1.footprints[1].uuid;
                s.engine_call(Call { command: "item.delete".into(), args: json!({ "ids": [id.to_string()] }) });
            });
            frames(rt, 1);
        };
        let mut control = runtime(width, height);
        install_board(&mut control);
        frames(&mut control, 20);
        delete_second(&mut control);
        frames(&mut control, 12);
        let without_the_line = pad_in_the_window(&mut control);

        let mut rt = runtime(width, height);
        install_board(&mut rt);
        frames(&mut rt, 20);
        owe(&mut rt, &scratch(&format!("whats-new-still-edit-{width}")));
        delete_second(&mut rt);
        assert!(rt.find("whats-new-row").is_none(), "{width}: an edit takes the line away");
        frames(&mut rt, 12);
        let after = pad_in_the_window(&mut rt);
        assert!((after[0] - without_the_line[0]).abs() < 0.6 && (after[1] - without_the_line[1]).abs() < 0.6, "{width}: an edit that takes the line away leaves the pad where it is without the line: {without_the_line:?} against {after:?}");
    }
}

#[test]
fn work_that_happens_before_the_line_is_due_cancels_it_and_it_is_not_recorded() {
    let dir = scratch("whats-new-late");
    let mut rt = runtime(1440.0, 900.0);
    install_board(&mut rt);
    rt.update(|s: &mut State, _| s.say(Kind::Info, "Something is on screen", ""));
    let owed_dir = dir.clone();
    rt.update(move |s: &mut State, _| s.whats_new = begin(&owed_dir, "0.2.1", 5));
    frames(&mut rt, 3);
    rt.update(|s: &mut State, _| assert!(matches!(s.whats_new, Notice::Armed { .. }), "a toast holds the line back, with the start context kept"));
    rt.update(|s: &mut State, _| {
        let id = s.engine.as_ref().unwrap().design().board.as_ref().unwrap().1.footprints[0].uuid;
        s.engine_call(Call { command: "item.delete".into(), args: json!({ "ids": [id.to_string()] }) });
    });
    frames(&mut rt, 2);
    rt.update(|s: &mut State, _| s.ui.toasts.clear());
    frames(&mut rt, 6);
    assert!(rt.find("whats-new-row").is_none(), "the edit during the wait cancelled the line");
    rt.update(|s: &mut State, _| assert!(matches!(s.whats_new, Notice::Idle)));
    assert_eq!(seen(&dir), None, "a line that never showed is not recorded, so the next start owes it again");
}

#[test]
fn see_whats_new_opens_a_card_beside_the_board_and_the_board_stays_usable() {
    let dir = scratch("whats-new-card");
    let mut rt = board_with_the_line(&dir);
    let home = pad_in_the_window(&mut rt);
    press(&mut rt, "whats-new-open");
    assert!(rt.find("whats-new-card").is_some(), "the list is open");
    assert!(rt.find("whats-new-row").is_none(), "the line is replaced by the list");
    assert!(rt.find("palette-scrim").is_none() && rt.find("dialog-scrim").is_none(), "nothing dims the board");
    assert_still_through(&mut rt, home, 10, "opening the list");
    rt.update(|s: &mut State, _| assert!(!s.ui.palette_open, "the palette is not open, so canvas keys still work"));
    rt.key(crate::shell::test_keys::event_of("x"));
    frames(&mut rt, 2);
    rt.update(|s: &mut State, _| assert!(s.tools.active.is_some(), "a canvas key starts the route tool while the list is open"));
    assert!(rt.find("whats-new-card").is_some(), "the list stays open while the person works");
    for item in &release_for("0.2.1").unwrap().items {
        let key = format!("whats-new-item-{}", item.id);
        assert!(rt.elements().iter().any(|e| e.key.as_deref() == Some(key.as_str())), "{} has its row", item.id);
    }
    press(&mut rt, "whats-new-close");
    assert!(rt.find("whats-new-card").is_none(), "Close closes it");
}

#[test]
fn the_card_fits_above_the_palette_scrolls_when_it_must_and_shows_the_count() {
    for (width, height) in [(1440.0, 900.0), (960.0, 640.0)] {
        let rt = board_with_the_list((width, height));
        let card = rect_of(&rt, "whats-new-card");
        let room = height - crate::shell::frame::ABOVE_PALETTE;
        assert!(card[1] + card[3] <= room + 0.5, "{width}: the card ends above the palette: {card:?}");
        assert!(card[0] + card[2] <= width, "{width}: the card is inside the window");
        let body = rect_of(&rt, "whats-new-body");
        let last = rect_of(&rt, "whats-new-item-manual");
        let below_the_fold = last[1] + last[3] > body[1] + body[3] + 0.5;
        assert_eq!(below_the_fold, width < 1000.0, "{width}: only the small window needs the scroll");
    }
}

#[test]
fn an_item_that_cannot_run_is_greyed_with_its_reason_and_pressing_it_changes_nothing() {
    let s = &mut State::blank();
    s.install(open::open(Path::new(pic_project()), s.look(), None).unwrap());
    s.ui.ai = true;
    s.set_view(View::Board);
    let item = |id: &str| release_for("0.2.1").unwrap().items.iter().find(|item| item.id == id).unwrap();
    assert_eq!(view::unavailable(s, item("rotate-by-angle")).as_deref(), Some("Select something first."));
    select_footprints(s, &["U1"]);
    assert_eq!(view::unavailable(s, item("rotate-by-angle")), None);
    s.ui.ai = false;
    assert_eq!(view::unavailable(s, item("trusted-agent")).as_deref(), Some("AI is off. Turn it on first."));
    s.ui.ai = true;
    assert_eq!(view::unavailable(s, item("trusted-agent")), None);
    s.set_view(View::Schematic);
    assert_eq!(view::unavailable(s, item("auto-pan")).as_deref(), Some("The board editor does this."));
    assert_eq!(view::unavailable(s, item("optimize-tracks")).as_deref(), Some("The board editor does this."));
    assert_eq!(view::unavailable(s, item("pad-exits")).as_deref(), Some("The board editor does this."));
    assert_eq!(view::unavailable(s, item("manual")), None);

    let mut rt = board_with_the_list((1440.0, 900.0));
    press(&mut rt, "whats-new-try-rotate-by-angle");
    assert!(rt.find("whats-new-card").is_some(), "a greyed Try it leaves the list open");
    assert!(rt.find("rotate-card").is_none(), "and runs nothing");
}

#[test]
fn each_item_points_at_its_own_command() {
    let expected: [(&str, Resolved, Option<&str>); 7] = [
        ("rotate-by-angle", Resolved::Keymap(Action::Command("kelvin.Edit.rotateByAngle")), None),
        ("auto-pan", Resolved::Keymap(Action::RouteSingleTrack), None),
        ("pad-exits", Resolved::Keymap(Action::RouteSettings), Some("arg-orthogonal_pad_entry")),
        ("optimize-tracks", Resolved::Engine("board.optimize_tracks"), None),
        ("fabrication-notes", Resolved::Plugin("fab-bundle".to_owned()), None),
        ("trusted-agent", Resolved::Keymap(Action::AgentMode), Some("agent-mode-trusted")),
        ("manual", Resolved::Keymap(Action::GettingStarted), None),
    ];
    let items = &release_for("0.2.1").unwrap().items;
    assert_eq!(items.len(), expected.len());
    for (item, (id, destination, focus)) in items.iter().zip(expected) {
        assert_eq!((item.id.as_str(), resolve(&item.action), item.focus.as_deref()), (id, destination, focus));
    }
}

#[test]
fn try_it_does_what_the_item_says_for_every_item_and_changes_no_setting_by_itself() {
    let try_item = |id: &str, ready: fn(&mut State)| {
        let mut rt = board_with_the_list((1440.0, 900.0));
        rt.update(move |s: &mut State, _| ready(s));
        frames(&mut rt, 2);
        press(&mut rt, &format!("whats-new-try-{id}"));
        frames(&mut rt, 2);
        assert!(rt.find("whats-new-card").is_none(), "{id}: Try it closes the list");
        rt
    };
    let mut rt = try_item("rotate-by-angle", |s| select_footprints(s, &["U1"]));
    assert!(rt.find("rotate-card").is_some(), "rotate: the angle input opens over the selection");
    let mut rt = try_item("auto-pan", |_| {});
    rt.update(|s: &mut State, _| assert!(s.tools.active.is_some(), "auto-pan: the route tool starts"));
    let mut rt = try_item("pad-exits", |_| {});
    rt.update(|s: &mut State, _| assert!(s.palette.form.as_ref().and_then(|form| form.dialog).is_some_and(|dialog| dialog.title == "Interactive Router Settings"), "pad-exits: the router settings open"));
    assert!(rt.elements().iter().any(|e| e.key.as_deref() == Some("arg-orthogonal_pad_entry") && e.focused), "pad-exits: the option itself has the focus");
    let mut rt = try_item("optimize-tracks", |_| {});
    rt.update(|s: &mut State, _| assert_eq!(s.palette.form.as_ref().map(|form| form.name), Some("board.optimize_tracks")));
    let mut rt = try_item("fabrication-notes", |_| {});
    rt.update(|s: &mut State, _| assert!(s.native.panel.is_some(), "fabrication-notes: the Fab Bundle panel opens"));
    let mut rt = try_item("trusted-agent", |_| {});
    assert!(rt.find("agent-mode-menu").is_some(), "trusted-agent: the mode menu is open");
    assert!(rt.elements().iter().any(|e| e.key.as_deref() == Some("agent-mode-trusted") && e.focused), "trusted-agent: Trusted has the focus");
    rt.update(|s: &mut State, _| assert_eq!(s.doc.agent.mode, crate::shell::model::AgentMode::Review, "trusted-agent: nothing was switched on"));
    let mut rt = try_item("manual", |_| {});
    rt.update(|s: &mut State, _| assert!(s.ui.toasts.is_empty(), "manual: no refusal"));
}

#[test]
fn an_optimize_form_opened_from_the_list_returns_to_the_canvas_when_cancelled() {
    let mut rt = board_with_the_list((1440.0, 900.0));
    press(&mut rt, "whats-new-try-optimize-tracks");
    rt.update(|s: &mut State, _| assert!(s.ui.palette_open && s.palette.form.is_some()));
    rt.key(rune::KeyEvent { key: rune::Key::Escape, mods: rune::Mods::default() });
    frames(&mut rt, 2);
    rt.update(|s: &mut State, _| assert!(!s.ui.palette_open && s.palette.form.is_none(), "Cancel leaves no palette behind"));
}

#[test]
fn help_and_search_find_the_command_in_every_editor_and_the_project_manager() {
    for view in [None, Some(View::Board), Some(View::Schematic), Some(View::Symbol), Some(View::Footprint), Some(View::Gerber), Some(View::Board3d)] {
        let mut s = State::blank();
        if let Some(view) = view {
            s.manager.shown = false;
            s.set_view(view);
        }
        let groups = palette::menubar::groups(&s, "What's new");
        let help: Vec<_> = groups.iter().filter(|group| group.title == "Help").flat_map(|group| &group.hits).collect();
        assert!(help.iter().any(|hit| hit.target == Target::Command(Action::WhatsNew) && hit.disabled.is_none()), "{view:?}: Help lists What's new, enabled; groups {:?}", groups.iter().map(|group| group.title.clone()).collect::<Vec<_>>());
        s.ui.query = rune::TextEdit::new("whats new");
        assert!(palette::hits(&s).iter().any(|hit| hit.target == Target::Command(Action::WhatsNew) && hit.disabled.is_none()), "{view:?}: search finds it");
        s.run(Action::WhatsNew);
        assert!(matches!(s.whats_new, Notice::Listed { .. }), "{view:?}: the command opens the list");
    }
}

#[test]
fn a_version_without_a_file_says_so_instead_of_showing_another_release() {
    let mut rt = runtime(1440.0, 900.0);
    install_board(&mut rt);
    rt.update(|s: &mut State, _| s.whats_new = Notice::Listed { version: "0.0.1", release: None });
    frames(&mut rt, 2);
    assert!(rt.find("whats-new-card").is_some() && rt.find("whats-new-item-manual").is_none(), "the card names the version and lists nothing");
}

#[test]
fn the_row_and_the_list_work_from_the_keyboard_alone() {
    let dir = scratch("whats-new-keys");
    let mut rt = board_with_the_line(&dir);
    tab_and_return(&mut rt, "whats-new-open");
    assert!(rt.find("whats-new-card").is_some(), "Tab reaches See what's new and Enter opens the list");
    rt.key(rune::KeyEvent { key: rune::Key::Escape, mods: rune::Mods::default() });
    frames(&mut rt, 2);
    assert!(rt.find("whats-new-card").is_none(), "Escape closes the list");
    rt.update(|s: &mut State, _| open_list_of(s, "0.2.1"));
    frames(&mut rt, 2);
    tab_and_return(&mut rt, "whats-new-try-optimize-tracks");
    rt.update(|s: &mut State, _| assert_eq!(s.palette.form.as_ref().map(|form| form.name), Some("board.optimize_tracks"), "Enter on Try it runs the command"));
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
            if let Resolved::Plugin(id) = resolve(&item.action) {
                assert!(s.native.listed().any(|plugin| plugin.manifest.id == id), "{}: {} runs {id}, which is no keymap command, engine command or built-in plugin", release.version, item.id);
            }
        }
    }
}
