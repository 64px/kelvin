use std::fs;

use kelvin_app::canvas::Gesture;
use kelvin_engine::project::{carry_over, env_vars::Environment};
use rune::{Key, KeyEvent, Tx, WheelEvent};

use super::habits::Habits;
use super::keymap::{Action, Area, Preset};
use super::{State, palette, stage};
use crate::first_run::FirstRun;
use crate::connect_agents::Agents;

const HOTKEYS: &str = "pcbnew.InteractiveRouter.SingleTrack\tQ\t\n";

#[test]
fn work_like_kicad_sets_keys_scroll_and_motion_and_work_like_kelvin_restores_them() {
    let dir = crate::test_ref::scratch("work-like");
    let common = b"{\"meta\":{\"version\":4}}\n";
    fs::write(dir.join("kicad_common.json"), common).unwrap();
    fs::write(dir.join("user.hotkeys"), HOTKEYS).unwrap();
    let mut s = State::blank();
    s.open_preferences();
    s.run(Action::WorkLikeKicad);
    s.close_preferences();
    assert_eq!((s.keymap.preset, s.ui.habits), (Preset::Kelvin, Habits::KELVIN));
    for (action, preset, name, on) in [
        (Action::WorkLikeKicad, Preset::KiCad, "kicad", false),
        (Action::WorkLikeKelvin, Preset::Kelvin, "kelvin", true),
    ] {
        s.open_preferences();
        s.run(action);
        s.preferences_ok_in(Some(&dir));
        assert_eq!(s.ui.toasts.len(), 1);
        assert_eq!(s.ui.toasts[0].action, (!on).then_some(("See what differs", Action::ComingFromKicad)));
        assert_eq!(s.keymap.preset, preset);
        assert_eq!(s.ui.habits, Habits { two_finger_pans: on, smooth_motion: on });
        let q = KeyEvent { key: Key::Text("q".to_owned()), mods: Default::default() };
        assert_eq!(s.keymap.actions(&q, &Tx::default(), Area::Board).contains(&Action::RouteSingleTrack), !on);
        let settings: serde_json::Value = serde_json::from_slice(&fs::read(dir.join("kelvin.json")).unwrap()).unwrap();
        assert_eq!(settings["keymap"]["preset"], name);
        assert_eq!(settings["habits"]["two_finger_pans"], on);
        assert_eq!(settings["habits"]["smooth_motion"], on);
        assert_eq!(fs::read(dir.join("kicad_common.json")).unwrap(), common);
        assert_eq!(fs::read_to_string(dir.join("user.hotkeys")).unwrap(), HOTKEYS);
        for canvas in &mut s.canvases {
            canvas.fly_to(([100.0, 200.0], canvas.points_per_nm), crate::theme::motion::SLOW.into());
            assert_eq!(canvas.flying(), on);
        }
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_two_commands_are_disabled_when_nothing_would_change() {
    let mut s = State::blank();
    for (current, other) in [(Action::WorkLikeKicad, Action::WorkLikeKelvin), (Action::WorkLikeKelvin, Action::WorkLikeKicad)] {
        s.run(current);
        assert_eq!(palette::reason_for_action(&s, current), Some("Already on."));
        assert_eq!(palette::reason_for_action(&s, other), None);
        s.ui.habits.smooth_motion = !s.ui.habits.smooth_motion;
        assert_eq!(palette::reason_for_action(&s, current), None);
    }
}

#[test]
fn a_precise_scroll_zooms_after_work_like_kicad() {
    let mut s = State::blank();
    let wheel = WheelEvent::new(0.0, 10.0).precise(true);
    if cfg!(target_os = "macos") {
        assert_eq!(stage::scroll(&s).gestures(&wheel), [Gesture::Pan(0.0, 10.0)]);
    }
    s.run(Action::WorkLikeKicad);
    let scroll = stage::scroll(&s);
    assert!(!scroll.touchpad_pans);
    assert_eq!(scroll.gestures(&wheel), [Gesture::Zoom(if cfg!(target_os = "linux") { 10 } else { 30 })]);
}

#[test]
fn the_first_run_import_with_keys_applies_the_whole_switch() {
    let base = crate::test_ref::scratch("work-like-import");
    let source = base.join("kicad/10.0");
    let dir = base.join("kelvin/10.0");
    fs::create_dir_all(&source).unwrap();
    fs::write(source.join("kicad_common.json"), r#"{"meta":{"version":4}}"#).unwrap();
    fs::write(source.join("user.hotkeys"), HOTKEYS).unwrap();
    for (name, table) in [("sym-lib-table", "sym_lib_table"), ("fp-lib-table", "fp_lib_table"), ("design-block-lib-table", "design_block_lib_table")] {
        fs::write(source.join(name), format!("({table} (version 7))")).unwrap();
    }
    let mut open = FirstRun::new(dir.clone(), Environment::new(), Agents::default()).unwrap();
    open.take_found(vec![carry_over::look(&source).unwrap()]);
    open.boards.clear();
    let mut s = State::blank();
    s.open_first_run(open);
    for _ in 0..3 {
        s.first_run_primary(false);
    }
    assert_eq!(fs::read_to_string(dir.join("user.hotkeys")).unwrap(), HOTKEYS);
    assert!(s.first_run.is_none());
    assert_eq!((s.keymap.preset, s.ui.habits), (Preset::KiCad, Habits::KICAD));
    assert_eq!(s.ui.toasts.len(), 1);
    assert_eq!(s.ui.toasts[0].action, Some(("See what differs", Action::ComingFromKicad)));
    fs::remove_dir_all(base).unwrap();
}
