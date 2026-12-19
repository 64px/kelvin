use kelvin_engine::core::Call;
use rune::Runtime;
use serde_json::json;

use super::tests::*;
use super::*;
use crate::shell::feedback::Kind;
use crate::shell::keymap::Action;
use crate::shell::layout_tests::{rect_of, runtime};
use crate::shell::{BOARD, State, View};
use crate::test_ref::scratch;

const SIZES: [(f32, f32); 2] = [(1440.0, 900.0), (960.0, 640.0)];

fn board_ready(width: f32, height: f32) -> Runtime<State> {
    let mut rt = runtime(width, height);
    install_board(&mut rt);
    frames(&mut rt, 20);
    rt
}

fn owe_now(rt: &mut Runtime<State>, dir: &std::path::Path) {
    let dir = dir.to_path_buf();
    rt.update(move |s: &mut State, _| s.whats_new = begin(&dir, "0.2.1", 5));
}

fn tab_to(rt: &mut Runtime<State>, key: &str) {
    let reached = (0..200).any(|_| {
        rt.key(rune::KeyEvent { key: rune::Key::Tab, mods: rune::Mods::default() });
        rt.frame(1.0 / 60.0);
        rt.elements().iter().any(|e| e.key.as_deref() == Some(key) && e.focused)
    });
    assert!(reached, "Tab reaches {key}");
}

fn pointer_press(rt: &mut Runtime<State>, key: &str) {
    let (x, y) = rt.find(key).unwrap_or_else(|| panic!("{key} is on screen"));
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
}

fn row_is_up(rt: &Runtime<State>) -> bool {
    rt.elements().iter().any(|e| e.key.as_deref() == Some("whats-new-row"))
}

#[test]
fn a_real_pad_stays_where_it_was_in_the_window_on_every_frame_as_the_line_comes_and_goes() {
    for (width, height) in SIZES {
        let mut rt = board_ready(width, height);
        let home = pad_in_the_window(&mut rt);
        let canvas = rect_of(&rt, "canvas");
        assert!(home[0] > f64::from(canvas[0]) && home[0] < f64::from(canvas[0] + canvas[2]) && home[1] > f64::from(canvas[1]) && home[1] < f64::from(canvas[1] + canvas[3]), "{width}: the pad is on screen at {home:?}");
        owe_now(&mut rt, &scratch(&format!("whats-new-still-{width}")));
        assert_still_through(&mut rt, home, 14, &format!("{width}: the line arrives"));
        assert!(row_is_up(&rt), "{width}: the line is up");
        assert_eq!(rect_of(&rt, "whats-new-row")[1], crate::shell::frame::BAR_H, "{width}: the row starts under the bar");

        pointer_press(&mut rt, "whats-new-dismiss");
        assert_still_through(&mut rt, home, 14, &format!("{width}: Dismiss by pointer"));
        assert!(!row_is_up(&rt), "{width}: Dismiss takes the line away");

        let mut rt = board_ready(width, height);
        let home = pad_in_the_window(&mut rt);
        owe_now(&mut rt, &scratch(&format!("whats-new-still-keys-{width}")));
        assert_still_through(&mut rt, home, 14, &format!("{width}: the line arrives again"));
        tab_to(&mut rt, "whats-new-dismiss");
        rt.key(rune::KeyEvent { key: rune::Key::Enter, mods: rune::Mods::default() });
        assert_still_through(&mut rt, home, 14, &format!("{width}: Dismiss by keyboard"));
        assert!(!row_is_up(&rt), "{width}: Dismiss from the keyboard takes the line away");
    }
}

#[test]
fn an_edit_that_withdraws_the_line_moves_the_pad_exactly_as_the_same_edit_does_without_a_line() {
    for (width, height) in SIZES {
        let delete_second = |rt: &mut Runtime<State>| {
            rt.update(|s: &mut State, _| {
                let id = s.engine.as_ref().unwrap().design().board.as_ref().unwrap().1.footprints[1].uuid;
                s.engine_call(Call { command: "item.delete".into(), args: json!({ "ids": [id.to_string()] }) });
            });
        };
        let mut control = board_ready(width, height);
        delete_second(&mut control);
        let without_the_line: Vec<[f64; 2]> = (0..14)
            .map(|_| {
                control.frame(0.05);
                pad_in_the_window(&mut control)
            })
            .collect();

        let mut rt = board_ready(width, height);
        owe_now(&mut rt, &scratch(&format!("whats-new-still-edit-{width}")));
        frames(&mut rt, 8);
        assert!(row_is_up(&rt), "{width}: the line is up before the edit");
        delete_second(&mut rt);
        for (frame, expected) in without_the_line.iter().enumerate() {
            rt.frame(0.05);
            let now = pad_in_the_window(&mut rt);
            assert!((now[0] - expected[0]).abs() < 0.6 && (now[1] - expected[1]).abs() < 0.6, "{width}: frame {frame} after the edit, the pad is at {now:?} and without a line it is at {expected:?}");
        }
        assert!(!row_is_up(&rt), "{width}: an edit takes the line away");
    }
}

#[test]
fn opening_the_list_from_help_keeps_the_pad_still_from_the_first_frame() {
    for (width, height) in SIZES {
        let mut rt = board_ready(width, height);
        let home = pad_in_the_window(&mut rt);
        owe_now(&mut rt, &scratch(&format!("whats-new-help-open-{width}")));
        assert_still_through(&mut rt, home, 10, &format!("{width}: the line arrives"));
        rt.update(|s: &mut State, _| s.run(Action::WhatsNew));
        assert_still_through(&mut rt, home, 14, &format!("{width}: What's new from the Help menu"));
        assert!(rt.find("whats-new-card").is_some() && !row_is_up(&rt), "{width}: the card replaced the line");
    }
}

#[test]
fn both_cameras_stay_still_when_the_view_changes_and_changes_back_with_the_line_up() {
    let mut rt = board_ready(1440.0, 900.0);
    let schematic = View::Schematic.canvas();
    rt.update(|s: &mut State, _| s.set_view(View::Schematic));
    frames(&mut rt, 6);
    let schematic_home = world_in_the_window(&mut rt, schematic, [0.0, 0.0]);
    rt.update(|s: &mut State, _| s.set_view(View::Board));
    frames(&mut rt, 6);
    let board_home = pad_in_the_window(&mut rt);

    owe_now(&mut rt, &scratch("whats-new-round-trip"));
    assert_still_through(&mut rt, board_home, 12, "the line arrives on the board");
    assert!(row_is_up(&rt));
    rt.update(|s: &mut State, _| s.set_view(View::Schematic));
    for frame in 0..14 {
        rt.frame(0.05);
        let now = world_in_the_window(&mut rt, schematic, [0.0, 0.0]);
        assert!((now[0] - schematic_home[0]).abs() < 0.6 && (now[1] - schematic_home[1]).abs() < 0.6, "frame {frame} on the schematic: its camera is at {now:?}, it was at {schematic_home:?}");
    }
    assert!(!row_is_up(&rt), "the line left with the view change");
    rt.update(|s: &mut State, _| s.set_view(View::Board));
    assert_still_through(&mut rt, board_home, 14, "back on the board");
}

#[test]
fn parking_a_tab_with_the_line_up_leaves_the_parked_board_where_it_was() {
    let mut rt = board_ready(1440.0, 900.0);
    let home = pad_in_the_window(&mut rt);
    owe_now(&mut rt, &scratch("whats-new-tabs"));
    assert_still_through(&mut rt, home, 12, "the line arrives");
    rt.update(|s: &mut State, _| crate::shell::workspace::park_and_add(s));
    frames(&mut rt, 4);
    rt.update(|s: &mut State, _| {
        assert!(matches!(s.whats_new, Notice::Idle), "the line left before the tab was parked");
        crate::shell::workspace::activate(s, 0);
    });
    assert_still_through(&mut rt, home, 14, "back on the parked tab");
}

#[test]
fn a_box_selection_a_lasso_or_a_pan_in_progress_holds_the_line_back_and_cancels_it() {
    for gesture in ["box", "lasso", "pan"] {
        let dir = scratch(&format!("whats-new-gesture-{gesture}"));
        let mut rt = board_ready(1440.0, 900.0);
        rt.update(|s: &mut State, _| s.say(Kind::Info, "Something is on screen", ""));
        owe_now(&mut rt, &dir);
        frames(&mut rt, 3);
        rt.update(|s: &mut State, _| assert!(matches!(s.whats_new, Notice::Armed { .. }), "the toast holds the line back"));
        let canvas = rect_of(&rt, "canvas");
        let (x, y) = (canvas[0] + 20.0, canvas[1] + 20.0);
        match gesture {
            "pan" => rt.update(|s: &mut State, _| s.tools.select.panning = true),
            other => {
                if other == "lasso" {
                    rt.update(|s: &mut State, _| crate::shell::tools::set_lasso_mode(s, true));
                }
                rt.pointer_move(x, y);
                rt.pointer_down(x, y);
                for step in 1..=6 {
                    rt.pointer_move(x + 30.0 * step as f32, y + 20.0 * step as f32);
                    rt.frame(0.05);
                }
                rt.update(|s: &mut State, _| assert!(s.tools.select.gesturing(), "{gesture}: the drag is a gesture in progress"));
            }
        }
        rt.update(|s: &mut State, _| s.ui.toasts.clear());
        frames(&mut rt, 8);
        assert!(!row_is_up(&rt), "{gesture}: no row appears during the gesture");
        rt.update(|s: &mut State, _| assert!(!matches!(s.whats_new, Notice::Shown { .. }), "{gesture}: not shown"));
        assert_eq!(seen(&dir), None, "{gesture}: a line that never showed is not recorded");
        if gesture != "pan" {
            rt.pointer_up(x + 180.0, y + 120.0);
        }
        frames(&mut rt, 6);
        rt.update(|s: &mut State, _| assert!(matches!(s.whats_new, Notice::Idle), "{gesture}: the work cancelled the line for good"));
    }
}

#[test]
fn a_hidden_project_manager_never_claims_and_the_line_waits_for_the_editor() {
    let dir = scratch("whats-new-manager");
    let mut rt = board_ready(1440.0, 900.0);
    rt.update(|s: &mut State, _| s.say(Kind::Info, "Something is on screen", ""));
    owe_now(&mut rt, &dir);
    frames(&mut rt, 3);
    rt.update(|s: &mut State, _| {
        assert!(matches!(s.whats_new, Notice::Armed { .. }));
        crate::project_manager::run(s, Action::ProjectManager);
        assert!(s.manager.shown, "the real project manager is up");
        s.ui.toasts.clear();
    });
    frames(&mut rt, 12);
    assert_eq!(seen(&dir), None, "the hidden manager claimed nothing");
    rt.update(|s: &mut State, _| assert!(matches!(s.whats_new, Notice::Armed { .. }), "the line still waits"));
    rt.update(|s: &mut State, _| crate::project_manager::run(s, Action::ProjectManager));
    frames(&mut rt, 6);
    assert!(row_is_up(&rt), "back in the editor the line shows");
    assert_eq!(seen(&dir).as_deref(), Some("0.2.1"), "and only now it is recorded");
}

#[test]
fn two_windows_that_start_together_present_the_line_in_one_of_them() {
    let dir = scratch("whats-new-two-presenters");
    let mut first = board_ready(1440.0, 900.0);
    let mut second = board_ready(1440.0, 900.0);
    owe_now(&mut first, &dir);
    owe_now(&mut second, &dir);
    for _ in 0..8 {
        first.frame(0.05);
        second.frame(0.05);
    }
    assert_ne!(row_is_up(&first), row_is_up(&second), "exactly one window shows the line");
    assert_eq!(seen(&dir).as_deref(), Some("0.2.1"));
    let _ = BOARD;
}
