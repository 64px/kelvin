use super::{State, board, fill, select_footprints};
use super::super::focus_tests::frames;
use super::super::palette::form;
use super::super::right_drag_tests::board as running_board;
use crate::shell::feedback::Kind;

fn primary(s: &State, risky: bool) -> String {
    use super::super::dialog_shell::Primary;
    match super::super::palette::form_footer::primary_of(s.palette.form.as_ref().expect("a form is open"), false, risky) {
        Primary::Ready { label, .. } => format!("ready {label}"),
        Primary::Risky { label, .. } => format!("risky {label}"),
        Primary::Blocked { label, reason, .. } => format!("blocked {label}: {reason}"),
        Primary::Built(_) => "built".to_owned(),
        Primary::None => "none".to_owned(),
    }
}

#[test]
fn the_primary_button_of_a_form_follows_what_the_dry_run_found() {
    let mut s = board();
    crate::dialogs::open(&mut s, &crate::dialogs::pcb::CLEANUP_GRAPHICS);
    assert_eq!(primary(&s, false), "blocked Update PCB: Nothing would change.");
    form::close(&mut s);
    select_footprints(&mut s, &["U1"]);
    crate::dialogs::open(&mut s, &crate::dialogs::pcb::BOARD_FOOTPRINT_PROPERTIES);
    assert_eq!(primary(&s, false), "ready Save footprint changes", "KiCad's OK closes an unchanged properties dialog, whatever its words");
    assert_eq!(primary(&s, true), "risky Save footprint changes Anyway");
    fill(&mut s, "x", "abc");
    assert_eq!(primary(&s, false), "blocked Save footprint changes: Enter a length such as 2.54, 100mil or 1.5in.");
}

#[test]
fn a_properties_dialog_names_the_footprint_that_it_edits() {
    let mut s = board();
    select_footprints(&mut s, &["C1"]);
    crate::dialogs::open(&mut s, &crate::dialogs::pcb::BOARD_FOOTPRINT_PROPERTIES);
    assert_eq!(s.palette.form.as_ref().expect("a form is open").subject, "C1 \u{b7} 100\u{b5}F \u{b7} F.Cu");
}

fn dialog_node<'a>(node: &'a serde_json::Value, title: &str) -> Option<&'a serde_json::Value> {
    if node["role"] == "dialog" && node["name"] == title {
        return Some(node);
    }
    node["children"].as_array().into_iter().flatten().find_map(|child| dialog_node(child, title))
}

#[test]
fn a_notice_raised_while_a_dialog_is_open_is_shown_inside_the_dialog() {
    let (mut rt, _) = running_board();
    rt.update(|s: &mut State, _| crate::dialogs::open(s, &crate::dialogs::pcb::CLEANUP_GRAPHICS));
    rt.update(|s: &mut State, _| s.say(Kind::Refusal { near: None }, "Python interpreter not changed", "The file is not a program."));
    frames(&mut rt, 10);
    let tree = rt.accessibility_json();
    let dialog = dialog_node(&tree, "Cleanup Graphics").expect("the dialog is in the tree");
    assert!(dialog.to_string().contains("Python interpreter not changed. The file is not a program."));
}

#[test]
fn a_preview_of_a_cleanup_does_not_say_that_nothing_changed() {
    let mut s = board();
    s.engine_call(kelvin_engine::core::Call { command: "board.add_track".into(), args: serde_json::json!({ "layer": "F.Cu", "start": [100_000_000, 90_000_000], "end": [105_000_000, 90_000_000], "width": 250_000 }) });
    crate::dialogs::open(&mut s, &crate::dialogs::pcb::CLEANUP_TRACKS_AND_VIAS);
    (crate::dialogs::pcb::CLEANUP_TRACKS_AND_VIAS.buttons[0].press)(&mut s);
    assert!(s.palette.form.as_ref().is_some_and(|form| !form.messages.is_empty()), "the preview lists changes");
    assert!(s.ui.toasts.iter().all(|toast| toast.detail != super::super::words::NOTHING_CHANGED), "a preview that lists changes does not say that nothing changed");
}
