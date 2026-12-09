use std::path::Path;

use rune::{AppSpec, Env};

use super::{State, View, inspector, open, space};
use crate::theme;

use crate::test_ref::pic_project as pic_path;
const WIDTH: f32 = 1440.0;


pub(super) fn runtime(width: f32, height: f32) -> rune::Runtime<State> {
    let spec = AppSpec {
        scenes: super::SCENES,
        fonts: theme::text::FONTS,
        families: theme::text::FAMILIES,
        setup: Some(super::setup),
        poll: Some(super::poll),
        on_key: Some(super::on_key),
        hold: Some(super::holds),
        hold_input: Some(super::holds_input),
        ..AppSpec::new("Kelvin", (width, height), super::init, super::view)
    };
    let mut rt = rune::App::new(spec).headless_runtime((width, height), Env::default());
    rt.frame(0.0);
    rt
}

pub(super) fn tab_and_return(rt: &mut rune::Runtime<State>, key: &str) {
    let press = |rt: &mut rune::Runtime<State>, pressed| {
        rt.key(rune::KeyEvent { key: pressed, mods: rune::Mods::default() });
        rt.frame(1.0 / 60.0);
    };
    let reached = (0..200).any(|_| {
        press(rt, rune::Key::Tab);
        rt.elements().iter().any(|e| e.key.as_deref() == Some(key) && e.focused)
    });
    assert!(reached, "Tab reaches {key}");
    press(rt, rune::Key::Enter);
}

pub(super) fn rect_of(rt: &rune::Runtime<State>, key: &str) -> [f32; 4] {
    rt.elements().iter().find(|e| e.key.as_deref() == Some(key)).unwrap_or_else(|| panic!("{key} is on screen")).rect
}

fn the_right_column_never_cuts_a_card(width: f32, height: f32, kind: &str, compact: bool) {
    let path = Path::new(pic_path());
    let mut rt = runtime(width, height);
    rt.update(|s: &mut State, _| {
        s.install(open::open(path, s.look(), None).unwrap());
        s.manager.shown = false;
        s.ui.checks_open = true;
        inspector::scene(s, kind, false);
    });
    for _ in 0..90 {
        rt.frame(1.0 / 60.0);
    }
    let [_, inspector_y, _, inspector_h] = rect_of(&rt, "inspector");
    let [_, checks_y, _, checks_h] = rect_of(&rt, "checks-card");
    let floor = height - space::STATUS_H;
    assert!(inspector_y + inspector_h + 8.0 <= checks_y + 0.5, "the Checks card starts at {checks_y}, under the inspector that ends at {}", inspector_y + inspector_h);
    assert!(checks_y + checks_h <= floor + 0.5, "the Checks card ends at {} and the status bar starts at {floor}", checks_y + checks_h);
    assert_eq!(checks_h == super::checks::COMPACT_H, compact, "the Checks card is {checks_h} points high");
    let right = rect_of(&rt, "right");
    let strip = rect_of(&rt, "board-tools");
    assert!(strip[2] <= super::board_strip::WIDTH, "the tool strip is {} points wide", strip[2]);
    let apart = strip[0] + strip[2] <= right[0] || strip[1] + strip[3] <= right[1];
    assert!(apart, "the tool strip {strip:?} lies over the right column {right:?}");
    let [_, list_y, _, list_h] = rect_of(&rt, "inspector-list");
    assert!(list_y + list_h <= inspector_y + inspector_h + 0.5, "the list ends at {} outside its card", list_y + list_h);
    for e in rt.elements() {
        let [x, y, w, h] = e.rect;
        let inside = x >= right[0] - 0.5 && x + w <= right[0] + right[2] + 0.5 && y >= checks_y - 0.5 && y < checks_y + checks_h;
        let [_, _, _, shown] = e.visible;
        if inside && h <= space::ROW_H * 2.0 && shown > 0.5 && shown < h - 0.5 && !e.virtual_extent {
            panic!("{} at {y} is cut: {shown} of {h} points show", e.key.as_deref().or(e.text.as_deref()).unwrap_or(e.role));
        }
    }
}

#[test]
fn right_column_no_cut_cases() {
    let cases: &[(&str, fn())] = &[
        ("the_right_column_never_cuts_a_card_at_1440_by_900", || {
    the_right_column_never_cuts_a_card(1440.0, 900.0, "footprint", true);
    the_right_column_never_cuts_a_card(1440.0, 900.0, "track", false);
}),
        ("the_right_column_never_cuts_a_card_at_960_by_640", || {
    the_right_column_never_cuts_a_card(960.0, 640.0, "footprint", true);
    the_right_column_never_cuts_a_card(960.0, 640.0, "track", true);
}),
    ];
    for (label, case) in cases {
        if let Err(payload) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(*case)) {
            let message = if let Some(text) = payload.downcast_ref::<String>() {
                text.clone()
            } else if let Some(text) = payload.downcast_ref::<&str>() {
                (*text).to_owned()
            } else {
                String::new()
            };
            panic!("{label}: {message}");
        }
    }
}





#[test]
fn a_dialog_taller_than_the_window_scrolls_its_fields_and_keeps_the_report_above_the_footer() {
    let path = Path::new(pic_path());
    let mut rt = runtime(WIDTH, 900.0);
    let scene = super::SCENES.iter().find(|(name, _)| *name == "cleanup-tracks").expect("the scene exists").1;
    rt.update(|s: &mut State, _| {
        s.install(open::open(path, s.look(), None).unwrap());
        s.manager.shown = false;
        scene(s);
    });
    for _ in 0..90 {
        rt.frame(1.0 / 60.0);
    }
    let [_, report_y, _, report_h] = rect_of(&rt, "arg-messages");
    let [_, apply_y, _, apply_h] = rect_of(&rt, "dialog-apply");
    let [_, card_y, _, card_h] = rect_of(&rt, "arg-form");
    assert!(report_y + report_h <= apply_y + 0.5, "the report ends at {} and the footer starts at {apply_y}", report_y + report_h);
    assert!(apply_y + apply_h <= card_y + card_h + 0.5, "the footer ends at {} and the dialog at {}", apply_y + apply_h, card_y + card_h);
    assert!(card_y + card_h <= 900.0 - space::STATUS_H + 0.5, "the dialog ends at {}", card_y + card_h);
    assert!(((report_h - 8.0 + 4.0) / 20.0).fract() == 0.0, "the list of changes is {report_h} high: it ends on a whole row of 16 px with a 4 px gap, so that no row is cut");
    assert!(card_y + card_h - (apply_y + apply_h) <= (space::DIALOG_FOOTER_H - apply_h) / 2.0 + 0.5, "the footer ends at {} and the dialog at {}: the dialog has no empty band below the footer bar", apply_y + apply_h, card_y + card_h);
}


#[test]
fn the_traffic_lights_share_the_centre_line_of_the_bar() {
    let lights = rune::Chrome { traffic_lights: super::titlebar::mac_titlebar().traffic_lights_origin(), ..rune::Chrome::DEFAULT };
    let [_, light_y, _, light_h] = lights.traffic_light_rects().expect("the bar places the lights")[0];
    let rt = open_pic(WIDTH, 900.0);
    let [_, bar_y, _, bar_h] = rect_of(&rt, "titlebar");
    assert!((light_y + light_h / 2.0 - (bar_y + bar_h / 2.0)).abs() <= 0.5, "the lights centre at {} and the bar at {}", light_y + light_h / 2.0, bar_y + bar_h / 2.0);
}

fn overlap(a: [f32; 4], b: [f32; 4]) -> bool {
    a[0] < b[0] + b[2] && b[0] < a[0] + a[2] && a[1] < b[1] + b[3] && b[1] < a[1] + a[3]
}

fn open_pic(width: f32, height: f32) -> rune::Runtime<State> {
    let mut rt = runtime(width, height);
    rt.update(|s: &mut State, _| {
        s.install(open::open(Path::new(pic_path()), s.look(), None).unwrap());
        s.manager.shown = false;
    });
    rt.frame(1.0 / 60.0);
    rt
}

#[test]
fn no_chrome_lies_over_the_canvas() {
    let views = [View::Board, View::Schematic, View::Gerber, View::Board3d, View::Footprint, View::Symbol];
    for (width, height) in [(1440.0, 900.0), (960.0, 640.0)] {
        let mut rt = open_pic(width, height);
        for view in views {
            rt.update(move |s: &mut State, _| s.set_view(view));
            for _ in 0..3 {
                rt.frame(1.0 / 60.0);
            }
            let canvas = rect_of(&rt, "canvas");
            assert_eq!([canvas[1], canvas[3]], [52.0, height - 52.0 - space::STATUS_H], "{view:?} at {width}: the canvas starts under the bar and ends at the status bar");
            for key in ["titlebar", "search", "view-switch", "checks"] {
                assert!(!overlap(rect_of(&rt, key), canvas), "{view:?} at {width}: {key} lies over the canvas");
            }
        }
    }
}

#[test]
fn the_editor_switch_never_overlaps_the_title_or_the_right_cluster() {
    for width in [960.0, 1100.0, 1280.0, 1440.0] {
        for name in ["pic_programmer", "a_very_long_project_name_for_the_second_revision_of_the_programmer_board"] {
            let mut rt = open_pic(width, 800.0);
            rt.update(move |s: &mut State, _| s.doc.project = name.to_owned());
            for _ in 0..4 {
                rt.frame(1.0 / 60.0);
            }
            let bar = rect_of(&rt, "titlebar");
            let [title, switch, search, checks] = ["project-title", "view-switch", "search", "checks"].map(|key| rect_of(&rt, key));
            for rect in [title, switch, search, checks] {
                assert!(rect[0] >= bar[0] && rect[0] + rect[2] <= bar[0] + bar[2], "{width} {name}: {rect:?} leaves the bar {bar:?}");
            }
            assert!(title[0] + title[2] <= switch[0], "{width} {name}: the title {title:?} runs into the switch {switch:?}");
            assert!(switch[0] + switch[2] <= search[0], "{width} {name}: the switch {switch:?} runs into the search field {search:?}");
            assert!(search[0] + search[2] <= checks[0], "{width} {name}: the search field runs into Checks");
        }
    }
}
