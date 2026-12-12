use std::path::Path;

use rune::{AppSpec, Env};

use serde_json::json;

use super::dock::{BottomTab, Layout, Resolved, Side, Via, resolve};
use super::frame::Frame;
use super::{BOARD, State, View, inspector, net_inspector, net_navigator, open, search_pane, space};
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

pub(super) fn open_pic(width: f32, height: f32) -> rune::Runtime<State> {
    let mut rt = runtime(width, height);
    rt.update(|s: &mut State, _| {
        s.install(open::open(Path::new(pic_path()), s.look(), None).unwrap());
        s.manager.shown = false;
    });
    rt.frame(1.0 / 60.0);
    rt
}

fn rect_opt(rt: &rune::Runtime<State>, key: &str) -> Option<[f32; 4]> {
    rt.elements().iter().find(|e| e.key.as_deref() == Some(key)).map(|e| e.rect)
}

fn inside(inner: [f32; 4], outer: [f32; 4]) -> bool {
    inner[0] >= outer[0] - 0.6 && inner[1] >= outer[1] - 0.6 && inner[0] + inner[2] <= outer[0] + outer[2] + 0.6 && inner[1] + inner[3] <= outer[1] + outer[3] + 0.6
}

fn frames(rt: &mut rune::Runtime<State>, count: usize) {
    for _ in 0..count {
        rt.frame(1.0 / 60.0);
    }
}

#[test]
fn the_canvas_is_the_free_rectangle_at_every_window_size() {
    let views = [View::Board, View::Schematic, View::Gerber, View::Board3d, View::Footprint, View::Symbol];
    for (width, height) in [(1440.0, 900.0), (1280.0, 720.0), (960.0, 640.0)] {
        let mut rt = open_pic(width, height);
        for view in views {
            rt.update(move |s: &mut State, _| {
                s.set_view(view);
            });
            for _ in 0..3 {
                rt.frame(1.0 / 60.0);
            }
            let mut expected = [0.0; 4];
            rt.update(|s: &mut State, _| {
                expected = Frame::of(s, [width, height]).free();
            });
            let canvas = rect_of(&rt, "canvas");
            for i in 0..4 {
                assert!((canvas[i] - expected[i]).abs() <= 0.6, "{view:?} at {width}x{height}: canvas {canvas:?} is not the free rectangle {expected:?}");
            }
            for key in ["sidebar", "inspector-dock", "bottom-dock", "titlebar", "rail", "search", "view-switch", "checks"] {
                if let Some(rect) = rect_opt(&rt, key) {
                    assert!(!overlap(rect, canvas), "{view:?} at {width}: {key} {rect:?} lies over the canvas {canvas:?}");
                }
            }
            for key in ["board-tools-row", "sch-tools-row", "sym-tools-row", "gerber-tools-row", "viewer3d-tools-row"] {
                if let Some(rect) = rect_opt(&rt, key) {
                    assert!(inside(rect, canvas), "{view:?} at {width}: the tool strip {key} {rect:?} leaves the free rectangle {canvas:?} and would cover a dock or panel control");
                }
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

#[test]
fn the_dock_sizes_clamp_and_give_way_to_the_canvas() {
    let content = [true, true, true];
    let layout = Layout::defaults(0);
    let at = |layout: &Layout, w: f32, h: f32| resolve(layout, [w, h], space::STATUS_H, (None, None), content, false);
    assert_eq!(at(&layout, 1440.0, 900.0), Resolved { sidebar: 244.0, inspector: 272.0, dock: 0.0 });
    assert_eq!(at(&layout, 1280.0, 720.0), Resolved { sidebar: 244.0, inspector: 272.0, dock: 0.0 });
    assert_eq!(at(&layout, 2560.0, 900.0), Resolved { sidebar: 244.0, inspector: 272.0, dock: 0.0 });
    assert_eq!(at(&layout, 960.0, 640.0), Resolved { sidebar: 0.0, inspector: 272.0, dock: 0.0 }, "960 wide: 960-244-272=444 is under 480, so the sidebar gives way");
    assert_eq!(at(&layout, 700.0, 900.0), Resolved { sidebar: 0.0, inspector: 0.0, dock: 0.0 }, "700 wide: the inspector gives way next");
    let mut open_bottom = layout;
    open_bottom.bottom = true;
    assert_eq!(at(&open_bottom, 1440.0, 640.0), Resolved { sidebar: 244.0, inspector: 272.0, dock: 248.0 });
    assert_eq!(at(&open_bottom, 900.0, 500.0), Resolved { sidebar: 0.0, inspector: 272.0, dock: 0.0 }, "500 high: 500-52-26-248=174 is under 240, so the bottom dock gives way");
    let mut clamped = layout;
    clamped.sidebar_w = 999.0;
    clamped.inspector_w = 999.0;
    assert_eq!(at(&clamped, 1440.0, 900.0), Resolved { sidebar: 360.0, inspector: 400.0, dock: 0.0 });
    clamped.sidebar_w = 10.0;
    clamped.inspector_w = 10.0;
    assert_eq!(at(&clamped, 1440.0, 900.0), Resolved { sidebar: 200.0, inspector: 240.0, dock: 0.0 });
    let mut tall_bottom = open_bottom;
    tall_bottom.bottom_h = 9999.0;
    let resolved = at(&tall_bottom, 1440.0, 900.0);
    assert!((resolved.dock - 493.2).abs() < 0.01, "the bottom dock clamps to 60% of the height left: {}", resolved.dock);
    let wanted = resolve(&layout, [1440.0, 900.0], space::STATUS_H, (Some(360.0), Some(520.0)), content, false);
    assert_eq!(wanted, Resolved { sidebar: 360.0, inspector: 520.0, dock: 0.0 });
    let wanted_narrow = resolve(&layout, [960.0, 900.0], space::STATUS_H, (None, Some(520.0)), content, false);
    assert_eq!(wanted_narrow, Resolved { sidebar: 0.0, inspector: 384.0, dock: 0.0 }, "want width clamps to 40% of the window");
    assert_eq!(resolve(&layout, [1440.0, 900.0], space::STATUS_H, (None, None), content, true), Resolved { sidebar: 0.0, inspector: 0.0, dock: 0.0 }, "focus closes every dock");
    assert_eq!(resolve(&layout, [1440.0, 900.0], space::STATUS_H, (None, None), [false, true, true], false).sidebar, 0.0, "an editor with no sidebar content collapses it");
}

#[test]
fn docks_section_round_trips() {
    for kind in 0..6 {
        let layout = Layout::defaults(kind);
        assert_eq!(Layout::from_value(&layout.to_value(), kind), layout, "kind {kind} round-trips");
    }
    let mut layout = Layout::defaults(0);
    layout.sidebar_w = 300.0;
    layout.bottom = true;
    layout.tab = BottomTab::Search;
    let stored = json!({ "sidebar_w": 300.0, "tab": "search", "bottom": true, "unknown-key": 42 });
    assert_eq!(Layout::from_value(&stored, 0), layout, "unknown keys are ignored");
}

#[test]
fn a_keyboard_toggle_does_not_animate_and_a_pointer_toggle_does() {
    let mut rt = open_pic(WIDTH, 900.0);
    let mut seen = (0.0f32, 0.0f32, 0.0f32, true, 0.0f32);
    rt.update(|s: &mut State, _| {
        s.set_view(View::Board);
        super::dock::toggle(s, Side::Left, Via::Key);
        let after_key = Frame::of(s, [WIDTH, 900.0]).sidebar;
        let key_sliding = s.ui.slide.is_some();
        super::dock::toggle(s, Side::Left, Via::Key);
        super::dock::toggle(s, Side::Left, Via::Pointer);
        let started = s.ui.slide.map_or(0.0, |slide| slide.started);
        let at_start = Frame::of(s, [WIDTH, 900.0]).sidebar;
        s.ui.now = started + 0.12;
        let at_mid = Frame::of(s, [WIDTH, 900.0]).sidebar;
        s.ui.now = started + 0.24;
        let at_end = Frame::of(s, [WIDTH, 900.0]).sidebar;
        seen = (after_key, at_start, at_mid, key_sliding, at_end);
    });
    let (after_key, at_start, at_mid, key_sliding, at_end) = seen;
    assert!(!key_sliding && after_key == 0.0, "a keyboard toggle is instant: sliding={key_sliding}, width={after_key}");
    assert_eq!(at_start, 244.0, "a pointer toggle starts at the old width");
    assert!(at_mid > 0.0 && at_mid < 244.0, "halfway through, the width is strictly between: {at_mid}");
    assert_eq!(at_end, 0.0, "a pointer toggle ends at the new width");
}

#[test]
fn a_closing_sidebar_slides_out_whole_and_leaves_the_menu_clear() {
    let mut rt = open_pic(WIDTH, 900.0);
    let open = rect_of(&rt, "sidebar-body")[2];
    rt.update(|s: &mut State, _| {
        s.set_view(View::Board);
        super::dock::toggle(s, Side::Left, Via::Pointer);
    });
    frames(&mut rt, 8);
    let [panel_x, _, panel_w, _] = rect_of(&rt, "sidebar");
    let [body_x, _, body_w, _] = rect_of(&rt, "sidebar-body");
    assert!(panel_w > 0.0 && panel_w < 60.0, "the sidebar is most of the way shut: {panel_w}");
    assert_eq!(body_w, open, "the content keeps its width");
    assert!((body_x + body_w - (panel_x + panel_w)).abs() <= 0.5, "the content leaves with the edge: it ends at {} and the panel at {}", body_x + body_w, panel_x + panel_w);
    let [menu_x, _, menu_w, _] = rect_of(&rt, "menu-bar");
    let [toggle_x, _, toggle_w, _] = rect_of(&rt, "bar-sidebar");
    let [title_x, ..] = rect_of(&rt, "project-title");
    if !cfg!(target_os = "macos") {
        assert!(toggle_x >= menu_x + menu_w, "the toggle starts at {toggle_x} and the Menu button ends at {}", menu_x + menu_w);
    }
    assert!(title_x >= toggle_x + toggle_w, "the title starts at {title_x} and the toggle ends at {}", toggle_x + toggle_w);
}

#[test]
fn the_fitted_board_is_centred_in_the_free_rectangle_after_each_toggle() {
    let mut rt = open_pic(WIDTH, 900.0);
    rt.update(|s: &mut State, _| {
        s.set_view(View::Board);
        s.fit(View::Board, false);
    });
    frames(&mut rt, 3);
    for sidebar in [true, false] {
        for inspector in [true, false] {
            for bottom in [true, false] {
                rt.update(|s: &mut State, _| {
                    let kind = super::dock::kind_of(View::Board);
                    s.ui.docks[kind].sidebar = sidebar;
                    s.ui.docks[kind].inspector = inspector;
                    s.ui.docks[kind].bottom = bottom;
                    s.ui.docks[kind].tab = BottomTab::Checks;
                    super::dock::reflect(s);
                    super::dock::refit_fitted(s);
                });
                frames(&mut rt, 3);
                let mut measured = (0_i32, 0_i32, 0_i32, 0_i32, [0.0f64; 2], 0.0f64, false);
                rt.update(|s: &mut State, _| {
                    let (lo, hi) = s.view_extent(View::Board).expect("the board extent");
                    measured = (lo.x, lo.y, hi.x, hi.y, s.canvases[BOARD].center, s.canvases[BOARD].points_per_nm, s.appearance.flipped);
                });
                let canvas = rect_of(&rt, "canvas");
                let (lox, loy, hix, hiy, world_centre, ppn, flipped) = measured;
                let mirror = if flipped { -1.0 } else { 1.0 };
                let screen = |x: i32, y: i32| [canvas[0] + canvas[2] / 2.0 + mirror * (f64::from(x) - world_centre[0]) as f32 * ppn as f32, canvas[1] + canvas[3] / 2.0 + (f64::from(y) - world_centre[1]) as f32 * ppn as f32];
                let (a, b) = (screen(lox, loy), screen(hix, hiy));
                let bbox = [a[0].min(b[0]), a[1].min(b[1]), (a[0] - b[0]).abs(), (a[1] - b[1]).abs()];
                let centre = [bbox[0] + bbox[2] / 2.0, bbox[1] + bbox[3] / 2.0];
                let area = [canvas[0] + 30.0, canvas[1] + 64.0, canvas[2] - 60.0, canvas[3] - 86.0];
                assert!(inside(bbox, area), "sidebar={sidebar} inspector={inspector} bottom={bottom}: the board {bbox:?} leaves the fit area {area:?} of the canvas {canvas:?}");
                assert!((centre[0] - (canvas[0] + canvas[2] / 2.0)).abs() <= 1.0, "centred in x: board centre {} canvas centre {}", centre[0], canvas[0] + canvas[2] / 2.0);
                assert!((centre[1] - (area[1] + area[3] / 2.0)).abs() <= 1.0, "centred below the strip: board centre {} area centre {}", centre[1], area[1] + area[3] / 2.0);
            }
        }
    }
}

#[test]
fn a_zoomed_camera_keeps_its_scale_when_a_dock_toggles() {
    let mut rt = open_pic(WIDTH, 900.0);
    let mut seen = (0.0f64, [0.0; 2], 0.0f64, [0.0; 2], true);
    rt.update(|s: &mut State, _| {
        s.set_view(View::Board);
        s.fit(View::Board, false);
        s.canvases[BOARD].zoom_about([200.0, 200.0], 2.0);
        let before = (s.canvases[BOARD].points_per_nm, s.canvases[BOARD].center);
        super::dock::toggle(s, Side::Right, Via::Key);
        seen = (before.0, before.1, s.canvases[BOARD].points_per_nm, s.canvases[BOARD].center, s.ui.slide.is_some());
    });
    let (scale_before, centre_before, scale_after, centre_after, sliding) = seen;
    assert!(!sliding, "a keyboard toggle does not animate");
    assert_eq!(scale_after, scale_before, "the zoomed scale survives an inspector toggle");
    assert_eq!(centre_after, centre_before, "the world point at the centre stays at the centre");
}

#[test]
fn the_docks_never_cut_a_panel() {
    let mut rt = open_pic(WIDTH, 900.0);
    rt.update(|s: &mut State, _| {
        inspector::scene(s, "footprint", false);
    });
    frames(&mut rt, 90);
    let dock = rect_of(&rt, "inspector-dock");
    assert_eq!([dock[1], dock[1] + dock[3]], [52.0, 900.0], "the inspector dock runs from below the bar to the bottom of the window: {dock:?}");
    let card = rect_of(&rt, "inspector");
    assert!(inside(card, dock), "the inspector card {card:?} leaves its dock {dock:?}");
    let list = rect_of(&rt, "inspector-list");
    assert!(inside(list, card), "the list {list:?} leaves its card {card:?}");
    let visible_rows = rt.elements().iter().filter(|e| e.key.as_deref().is_some_and(|k| k.starts_with("prop-")) && inside(e.rect, list)).count();
    assert!(visible_rows >= 4, "the inspector keeps its first four rows: {visible_rows} show");
    for e in rt.elements() {
        let [x, y, w, h] = e.rect;
        let within = x >= card[0] - 0.5 && x + w <= card[0] + card[2] + 0.5 && y >= card[1] - 0.5 && y + h <= card[1] + card[3] + 0.5;
        let shown = e.visible[3];
        if within && h <= space::ROW_H * 2.0 && shown > 0.5 && shown < h - 0.5 && !e.virtual_extent {
            panic!("{} at {y} is cut: {shown} of {h} points show", e.key.as_deref().or(e.text.as_deref()).unwrap_or(e.role));
        }
    }
}

#[test]
fn the_right_dock_runs_to_the_bottom_of_the_window() {
    let mut rt = open_pic(1280.0, 720.0);
    frames(&mut rt, 3);
    let dock = rect_of(&rt, "inspector-dock");
    assert!((dock[3] - 668.0).abs() <= 0.6, "at 1280x720 with no toast the right dock is 668 high (720-52): {dock:?}");
    assert!((dock[1] - 52.0).abs() <= 0.6, "it starts below the bar: {dock:?}");
    let status = rect_of(&rt, "rail");
    assert!(!overlap(status, dock) && !overlap(status, rect_of(&rt, "sidebar")), "the rail covers the foot of neither dock: {status:?}");
}

#[test]
fn a_panel_never_exceeds_its_dock() {
    let mut rt = open_pic(WIDTH, 900.0);
    rt.update(|s: &mut State, _| s.set_view(View::Board));
    frames(&mut rt, 3);
    assert!(inside(rect_of(&rt, "layers"), rect_of(&rt, "sidebar")), "the layers panel stays in the sidebar");
    rt.update(|s: &mut State, _| {
        s.set_view(View::Schematic);
        net_navigator::toggle(s);
    });
    frames(&mut rt, 10);
    assert!(inside(rect_of(&rt, "net-navigator"), rect_of(&rt, "sidebar")), "the net navigator stays in the sidebar");
    rt.update(|s: &mut State, _| {
        s.set_view(View::Board);
        search_pane::scene(s, View::Board, 0);
    });
    frames(&mut rt, 10);
    let pane = rect_of(&rt, "search-pane");
    assert!(inside(pane, rect_of(&rt, "bottom-dock")), "the search pane {pane:?} stays in the bottom dock");
    assert!(!overlap(pane, rect_of(&rt, "canvas")), "the search pane does not lie over the canvas");
    rt.update(|s: &mut State, _| {
        s.search_pane = None;
        net_inspector::scene(s, false);
    });
    frames(&mut rt, 10);
    let inspector = rect_of(&rt, "net-inspector");
    assert!(inside(inspector, rect_of(&rt, "bottom-dock")), "the net inspector {inspector:?} stays in the bottom dock");
    assert!(!overlap(inspector, rect_of(&rt, "canvas")), "the net inspector does not lie over the canvas");
    let mut narrow = open_pic(960.0, 640.0);
    narrow.update(|s: &mut State, _| {
        s.set_view(View::Schematic);
        net_navigator::toggle(s);
        search_pane::scene(s, View::Schematic, 0);
    });
    frames(&mut narrow, 10);
    let canvas = rect_of(&narrow, "canvas");
    for key in ["search-pane", "net-navigator", "net-inspector"] {
        if let Some(rect) = rect_opt(&narrow, key) {
            assert!(rect[0] >= -0.6 && rect[1] >= -0.6 && rect[0] + rect[2] <= 960.6 && rect[1] + rect[3] <= 640.6, "{key} {rect:?} leaves the window");
            assert!(!overlap(rect, canvas), "{key} {rect:?} lies over the canvas {canvas:?}");
        }
    }
    assert!(rect_opt(&narrow, "search-pane").is_some(), "the search pane shows at 960x640");
}

fn scene_of(name: &str) -> fn(&mut State) {
    super::SCENES.iter().find(|(held, _)| *held == name).expect("the scene exists").1
}

#[test]
fn the_checks_list_stays_while_an_item_is_selected() {
    for (width, height) in [(1440.0, 900.0), (1280.0, 720.0), (960.0, 640.0)] {
        let mut rt = open_pic(width, height);
        let scene = scene_of("checks-drc-selected");
        rt.update(move |s: &mut State, _| scene(s));
        frames(&mut rt, 10);
        let dock = rect_of(&rt, "bottom-dock");
        let header = rect_of(&rt, "checks-header");
        assert!(inside(header, dock), "{width}x{height}: the checks header {header:?} leaves the dock {dock:?}");
        let list = rect_of(&rt, "checks-list");
        assert!(list[3] >= 3.0 * space::ROW_H - 0.6, "{width}x{height}: the checks list {list:?} is shorter than 3 rows");
        let visible = rt.elements().iter().filter(|e| e.key.as_deref().is_some_and(|k| k.starts_with("violation")) && inside(e.rect, list)).count();
        assert!(visible >= 3, "{width}x{height}: only {visible} marker rows show while a footprint is selected");
        let mut picked = false;
        rt.update(|s: &mut State, _| picked = s.doc.selection.is_some());
        assert!(picked, "{width}x{height}: the footprint stays selected on the canvas");
    }
}

#[test]
fn the_list_moves_with_the_arrow_keys() {
    let mut rt = open_pic(WIDTH, 900.0);
    let scene = scene_of("checks-drc");
    rt.update(move |s: &mut State, _| scene(s));
    frames(&mut rt, 10);
    let mut rows_before: Vec<super::checks::Row> = Vec::new();
    let mut markers: Vec<u32> = Vec::new();
    rt.update(|s: &mut State, _| {
        rows_before = s.checks.rows.clone();
        markers = s.checks.rows.iter().filter_map(|row| match row { super::checks::Row::Marker(id) => Some(*id), _ => None }).collect();
    });
    assert!(markers.len() >= 2, "the DRC list has at least two markers: {}", markers.len());
    let mut first_footprint = None;
    rt.update(|s: &mut State, _| {
        first_footprint = s.engine.as_ref().and_then(|engine| engine.design().pcb().footprints.first().map(|fp| fp.uuid));
        if let Some(id) = first_footprint {
            s.set_selection(std::iter::once(id).collect());
        }
    });
    frames(&mut rt, 6);
    let mut rows_after: Vec<super::checks::Row> = Vec::new();
    rt.update(|s: &mut State, _| rows_after = s.checks.rows.clone());
    assert_eq!(rows_after, rows_before, "selecting a footprint on the canvas does not rebuild the checks list");
    let press = |rt: &mut rune::Runtime<State>, key: rune::Key| {
        rt.key(rune::KeyEvent { key, mods: rune::Mods::default() });
        rt.frame(1.0 / 60.0);
    };
    let reached = (0..200).any(|_| {
        press(&mut rt, rune::Key::Tab);
        rt.elements().iter().any(|e| e.key.as_deref() == Some("checks-list") && e.focused)
    });
    assert!(reached, "Tab reaches the checks list");
    let second = markers[1];
    press(&mut rt, rune::Key::Down);
    frames(&mut rt, 3);
    let mut seen = (0u32, 0usize);
    rt.update(|s: &mut State, _| seen = (s.ui.selected_violation.unwrap_or(0), s.selected.len()));
    assert_eq!(seen.0, second, "Down selects the next marker");
    assert!(seen.1 > 0, "Down selects the marker items on the canvas");
    press(&mut rt, rune::Key::Enter);
    frames(&mut rt, 3);
    let focused_canvas = rt.elements().iter().any(|e| e.focused && e.key.as_deref().is_some_and(|k| k.starts_with("canvas")));
    assert!(focused_canvas, "Enter returns the focus to the canvas");
}

#[test]
fn the_checks_header_never_clips_a_control() {
    for dock_w in [1168.0, 820.0, 700.0, 560.0] {
        let width = dock_w + 244.0 + 272.0;
        let mut rt = open_pic(width, 900.0);
        let scene = scene_of("checks-drc");
        rt.update(move |s: &mut State, _| scene(s));
        frames(&mut rt, 10);
        let header = rect_of(&rt, "checks-header");
        for key in ["checks-checker", "checks-show-errors", "checks-show-warnings", "checks-ignored-chip", "checks-previous", "checks-next", "checks-run", "checks-more"] {
            let rect = rect_of(&rt, key);
            assert!(inside(rect, header), "dock {dock_w}: {key} {rect:?} leaves the checks header {header:?}");
        }
        let stamped = rt.elements().iter().any(|e| e.key.as_deref() == Some("checks-stamp"));
        assert_eq!(stamped, dock_w >= 820.0, "a dock {dock_w} wide shows the time of the last run from 820");
    }
}

#[test]
fn the_find_bar_and_the_autoplace_panel_do_not_intersect() {
    let mut rt = open_pic(WIDTH, 900.0);
    rt.update(|s: &mut State, _| {
        s.set_view(View::Board);
        super::find_bar::open(s);
        super::autoplace::progress_scene(s);
    });
    frames(&mut rt, 3);
    let find = rect_of(&rt, "find-bar");
    let autoplace = rect_of(&rt, "autoplace-progress");
    assert!(!overlap(find, autoplace), "the find bar {find:?} and the autoplace panel {autoplace:?} share one anchor row");
}


#[test]
fn a_zoom_warp_without_a_window_pointer_lands_in_the_middle_of_the_canvas_beside_the_sidebar() {
    let mut rt = open_pic(1280.0, 720.0);
    frames(&mut rt, 3);
    let mut warped = None;
    rt.update(|s: &mut State, _| {
        s.canvases[BOARD].set_viewport([764.0, 642.0]);
        s.ui.common.input_center_on_zoom = true;
        s.ui.pointer = Some([200.0, 150.0]);
        s.ui.pointer_window = None;
        s.run(super::keymap::Action::ZoomIn);
        warped = s.pointer_warp;
    });
    assert_eq!(warped, Some([626.0, 373.0]), "244 sidebar and half of the 764 wide canvas; 52 bar and half of the 642 high one");
}

fn on_screen(rt: &rune::Runtime<State>, key: &str) -> bool {
    rt.elements().iter().any(|element| element.key.as_deref() == Some(key))
}

#[test]
fn the_tool_hint_is_not_drawn_under_an_open_context_menu() {
    let (mut rt, _) = super::right_drag_tests::board();
    rt.update(|s: &mut State, _| super::tools::draw_scene(s, "polygon", "started"));
    rt.frame(1.0 / 60.0);
    assert!(on_screen(&rt, "tool-hint"), "the running tool shows its hint");
    rt.update(|s: &mut State, _| super::palette::menu::open(s, [720.0, 420.0]));
    rt.frame(1.0 / 60.0);
    rt.update(|s: &mut State, _| assert!(s.palette.menu.is_some(), "the context menu is open"));
    assert!(!on_screen(&rt, "tool-hint"), "the hint would show from behind the menu with its first words hidden");
}

#[test]
fn a_history_of_one_step_has_no_timeline() {
    let (mut rt, _) = super::right_drag_tests::board();
    let delete = |s: &mut State| {
        let id = s.engine.as_ref().unwrap().design().pcb().footprints[0].uuid.to_string();
        s.engine_call(kelvin_engine::core::Call { command: "item.delete".into(), args: json!({ "ids": [id] }) });
    };
    rt.update(move |s: &mut State, _| {
        delete(s);
        s.ui.feedback.history_open = true;
    });
    rt.frame(1.0 / 60.0);
    assert!(on_screen(&rt, "history-popover"));
    assert!(!on_screen(&rt, "history-track"), "one dot and the marker read as an unlabelled field");
    rt.update(move |s: &mut State, _| delete(s));
    rt.frame(1.0 / 60.0);
    assert!(on_screen(&rt, "history-track"), "two steps have a timeline to drag through");
}
