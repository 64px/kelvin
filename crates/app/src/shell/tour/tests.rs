use std::path::Path;

use super::super::frame::Frame;
use super::super::{BOARD, SHEET, State, View, dock, open};
use super::align::{screen_of, union_extent};
use super::facts::{Link, NET, link_of};
use kelvin_engine::geom::V2;
use serde_json::json;
use crate::test_ref::pic_project;

fn touring(window: [f32; 2]) -> State {
    let mut s = State::blank();
    s.ui.window_size = window;
    s.install(open::open(Path::new(pic_project()), s.look(), None).unwrap());
    s.begin_tour().expect("the practice board opens");
    s
}

fn seat(s: &mut State, scale: f64, docked: bool) {
    let (closed, open) = s.tour_slots();
    let [width, height] = if docked { open } else { closed };
    for index in [BOARD, SHEET] {
        s.canvases[index].pixels_per_point = scale;
        s.canvases[index].set_viewport([width, height]);
    }
}

#[test]
fn the_wire_ends_and_the_pads_share_one_screen_position_within_a_physical_pixel_at_every_scale() {
    for window in [[1440.0, 900.0], [960.0, 640.0]] {
        let mut s = touring(window);
        for scale in [1.0, 1.5, 2.0] {
            for docked in [false, true] {
                seat(&mut s, scale, docked);
                let [r1, d1] = s.tour_drift().unwrap();
                assert!(r1 <= 1.0 && d1 <= 1.0, "window {window:?} scale {scale} docked {docked}: drift {r1} and {d1} physical pixels");
            }
        }
    }
}

fn settle(s: &mut State) {
    if s.split.on {
        crate::shell::workspace::split::pane_viewports(s);
        return;
    }
    let [_, _, width, height] = Frame::of(s, s.ui.window_size).free();
    for index in [BOARD, SHEET] {
        s.canvases[index].set_viewport([f64::from(width), f64::from(height)]);
    }
}

fn on_window(s: &State, at: [f64; 2]) -> [f64; 2] {
    let [x, y, ..] = Frame::of(s, s.ui.window_size).free();
    let on_board = screen_of(&s.canvases[BOARD], at);
    [on_board[0] + f64::from(x), on_board[1] + f64::from(y)]
}

#[test]
fn opening_checks_through_the_dock_keeps_the_extent_in_the_free_slot_and_at_1440_the_pads_in_place() {
    for window in [[1440.0, 900.0], [960.0, 640.0]] {
        let mut s = touring(window);
        settle(&mut s);
        s.set_view(View::Board);
        settle(&mut s);
        let anchors = s.tour.as_ref().unwrap().anchors.clone();
        let before = [on_window(&s, anchors.board[0]), on_window(&s, anchors.board[1])];
        let free_x = Frame::of(&s, window).free()[0];
        dock::toggle_checks(&mut s);
        let [x, y, width, height] = Frame::of(&s, window).free();
        assert_eq!(x, free_x, "window {window:?}: the free slot's left edge moved when Checks opened");
        let (board, sheet) = s.tour_extents().unwrap();
        let extent = union_extent(&anchors, board, sheet);
        let from = on_window(&s, [extent[0], extent[1]]);
        let to = on_window(&s, [extent[2], extent[3]]);
        assert!(
            from[0] >= f64::from(x) && from[1] >= f64::from(y) && to[0] <= f64::from(x + width) && to[1] <= f64::from(y + height),
            "window {window:?}: extent {from:?} {to:?} leaves the free slot {:?}",
            [x, y, width, height]
        );
        let after = [on_window(&s, anchors.board[0]), on_window(&s, anchors.board[1])];
        {
            for (a, b) in before.iter().zip(after.iter()) {
                assert!((a[0] - b[0]).abs() < 0.01 && (a[1] - b[1]).abs() < 0.01, "a pad moved from {a:?} to {b:?} at {window:?}");
            }
        }
    }
}

#[test]
fn leaving_the_tour_gives_back_the_board_the_view_and_the_docks_that_were_open() {
    let mut s = State::blank();
    s.ui.window_size = [1440.0, 900.0];
    s.install(open::open(Path::new(pic_project()), s.look(), None).unwrap());
    s.set_view(View::Schematic);
    let project = s.doc.project.clone();
    assert!(!dock::checks_open(&s));
    s.begin_tour().expect("the practice board opens");
    assert_ne!(s.doc.project, project);
    dock::toggle_checks(&mut s);
    s.set_view(View::Board);
    s.leave_tour();
    assert!(s.tour.is_none());
    assert_eq!(s.doc.project, project);
    assert_eq!(s.ui.view, View::Schematic);
    assert!(!dock::checks_open(&s));
}

fn witness(s: &State) -> String {
    let canvases: Vec<String> = [BOARD, SHEET]
        .iter()
        .map(|&index| {
            let canvas = &s.canvases[index];
            format!("{:?} {} {} {:?} {} {}", canvas.center, canvas.points_per_nm, canvas.pixels_per_point, canvas.viewport(), canvas.fitted, canvas.pinned())
        })
        .collect();
    let mut selected: Vec<String> = s.selected.iter().map(|id| format!("{id:?}")).collect();
    selected.sort();
    format!(
        "{:?}|{:?}|{:?}|{canvases:?}|{selected:?}|{:?}|{}|{}|{}|{}|{}",
        s.ui.view,
        *s.ui.docks,
        s.ui.dock_offsets,
        s.ui.hover,
        s.manager.shown,
        s.ui.panels,
        s.workspace.active(),
        s.workspace.count(),
        s.split.on
    )
}

#[test]
fn leaving_the_tour_after_practice_restores_the_camera_docks_offsets_and_selection_exactly() {
    for window in [[1440.0, 900.0], [960.0, 640.0]] {
        let mut s = State::blank();
        s.ui.window_size = window;
        s.install(open::open(Path::new(pic_project()), s.look(), None).unwrap());
        s.set_view(View::Board);
        settle(&mut s);
        crate::shell::workspace::split::toggle(&mut s);
        assert!(s.split.on);
        dock::toggle_checks(&mut s);
        settle(&mut s);
        let center = s.canvases[BOARD].center;
        s.canvases[BOARD].center = [center[0] + 3_100_000.0, center[1] - 1_700_000.0];
        s.canvases[BOARD].pixels_per_point = 2.0;
        let before = witness(&s);
        s.begin_tour().expect("the practice board opens");
        settle(&mut s);
        dock::toggle_checks(&mut s);
        s.set_view(View::Board);
        settle(&mut s);
        s.leave_tour();
        assert_eq!(witness(&s), before, "window {window:?}");
        let [_, _, width, _] = Frame::of(&s, window).free();
        assert!(!crate::shell::workspace::split::showing_both(&s) || s.canvases[BOARD].viewport()[0] < f64::from(width) * 0.75, "window {window:?}: the board pane is a half of the free slot, not the whole slot of the practice board");
    }
}

#[test]
fn the_link_is_open_only_for_an_edge_between_both_practice_pads_and_joined_only_when_the_net_reports_it_whole() {
    let ids = ["pad-r1".to_owned(), "pad-d1".to_owned()];
    let edge = |a: &str, b: &str| json!({ "edges": [{ "source": { "id": a }, "target": { "id": b } }] });
    let net = |pads: u64, unconnected: u64| Some(json!({ "nets": [{ "name": NET, "pads": pads, "unconnected": unconnected }] }));
    assert_eq!(link_of(&ids, Some(&edge("pad-d1", "pad-r1")), || None), Link::Open);
    assert_eq!(link_of(&ids, Some(&edge("pad-r1", "pad-j1")), || net(2, 0)), Link::Unknown);
    assert_eq!(link_of(&ids, Some(&json!({ "edges": [] })), || net(2, 0)), Link::Joined);
    assert_eq!(link_of(&ids, Some(&json!({ "edges": [] })), || net(2, 1)), Link::Unknown);
    assert_eq!(link_of(&ids, Some(&json!({ "edges": [] })), || net(1, 0)), Link::Unknown);
    assert_eq!(link_of(&ids, Some(&json!({ "edges": [] })), || None), Link::Unknown);
    assert_eq!(link_of(&ids, None, || net(2, 0)), Link::Unknown);
}

#[test]
fn starting_the_tour_is_refused_while_a_tool_runs_and_leaves_the_board_untouched() {
    let mut s = State::blank();
    s.ui.window_size = [1440.0, 900.0];
    s.install(open::open(Path::new(pic_project()), s.look(), None).unwrap());
    let project = s.doc.project.clone();
    s.tools.active = Some(crate::shell::tools::Active::Delete);
    let refused = s.begin_tour().expect_err("a running tool refuses the tour");
    assert!(refused.contains("tool"), "{refused}");
    assert!(s.tour.is_none());
    assert_eq!(s.doc.project, project);
    assert!(s.tools.active.is_some());
}

#[test]
fn the_reveal_plays_for_a_pointer_start_and_is_cut_for_reduced_motion_and_for_a_keyboard_start() {
    let mut s = touring([1440.0, 900.0]);
    let shown = |s: &mut State, by_keys: bool| {
        s.set_view(View::Schematic);
        s.tour_show_board(by_keys);
        s.tour.as_mut().unwrap().reveal.take().is_some()
    };
    s.canvases[BOARD].drawn_whole = false;
    assert!(!shown(&mut s, false), "a surface that is not warm cuts");
    s.canvases[BOARD].drawn_whole = true;
    s.ui.habits.smooth_motion = false;
    assert!(!shown(&mut s, false), "disabled smooth navigation cuts");
    s.ui.habits.smooth_motion = true;
    crate::theme::motion::set_reduced(true);
    assert!(!shown(&mut s, false), "reduced motion cuts");
    crate::theme::motion::set_reduced(false);
    assert!(!shown(&mut s, true), "a keyboard start cuts");
    assert!(shown(&mut s, false), "a pointer start on a warm surface plays");
    assert!(!shown(&mut s, false), "the reveal plays once per run");
}

fn checked(s: &mut State) {
    s.run_drc();
    s.wait_for_check();
    s.tour_observe();
}

fn repaired(s: &mut State) {
    s.tour_route_from_r1(true);
    s.tour_preview_to_d1();
    assert!(s.tour_preview_ready(), "the head reached D1, pad 2");
    s.tour_connect_to_d1();
    super::poll(s, 2.0);
}

fn lamp_board(window: [f32; 2]) -> State {
    let mut s = touring(window);
    s.set_view(View::Board);
    s
}

#[test]
fn the_tour_is_done_only_after_the_expected_finding_a_repair_at_a_newer_revision_joined_copper_and_a_fresh_zero_check() {
    use super::facts::{Check, Note};
    use super::view::{Phase, phase};
    let mut s = lamp_board([1440.0, 900.0]);
    assert_eq!(s.tour_route_refusal(), Some(Note::CheckFirst));
    let pads = s.tour.as_ref().unwrap().anchors.pads;
    assert!(!super::facts::copper_joins(s.engine.as_ref().unwrap(), &pads), "no copper joins the pads before the repair");
    checked(&mut s);
    let facts = s.tour_facts().unwrap();
    assert!(facts.expected && matches!(facts.check, Check::Fresh { errors: 1, .. }), "the finding between R1 pad 2 and D1 pad 2 is the one that was expected: {facts:?}");
    assert_eq!(phase(&s), Phase::Locate);
    assert_eq!(s.tour_route_refusal(), None);
    repaired(&mut s);
    let facts = s.tour_facts().unwrap();
    assert_eq!((facts.link, facts.seen), (Link::Joined, true), "the repair is at a newer revision than the finding");
    assert!(super::facts::copper_joins(s.engine.as_ref().unwrap(), &pads));
    assert_eq!(phase(&s), Phase::Prove, "the old result is stale");
    checked(&mut s);
    assert_eq!(phase(&s), Phase::Done);
    s.tour.as_mut().unwrap().found = None;
    assert_eq!(phase(&s), Phase::Unexpected, "a joined net whose gap was never seen is not done");
}

#[test]
fn a_net_the_engine_calls_joined_is_not_the_repair_unless_the_copper_ends_on_the_two_expected_pad_centres() {
    use super::view::{Phase, phase};
    let mut s = lamp_board([1440.0, 900.0]);
    checked(&mut s);
    let pads = s.tour.as_ref().unwrap().anchors.pads;
    let (from, to) = {
        let design = s.engine.as_ref().unwrap().design();
        let pad = |id| design.pcb().footprints.iter().flat_map(|footprint| footprint.pads.iter()).find(|pad| pad.uuid == id).unwrap().pos;
        (pad(pads[0]), pad(pads[1]))
    };
    s.engine_call(kelvin_engine::core::Call { command: "board.add_track".into(), args: json!({ "layer": "F.Cu", "start": [from.x, from.y], "end": [to.x + 100_000, to.y] }) });
    let engine = s.engine.as_ref().unwrap();
    let nets = engine.query("board.nets", &json!({})).unwrap();
    let net = nets["nets"].as_array().unwrap().iter().find(|net| net["name"] == NET).unwrap();
    assert_eq!(net["unconnected"].as_u64(), Some(0), "the engine counts a track that ends inside D1 pad 2 as joined: {net}");
    assert!(!super::facts::copper_joins(engine, &pads));
    assert_eq!(s.tour_facts().unwrap().link, Link::Unknown);
    assert_ne!(phase(&s), Phase::Prove);
}

#[test]
fn the_practice_board_has_its_own_display_preferences_and_writes_none_of_them_back() {
    let folder = crate::test_ref::scratch("tour-prefs");
    let mut s = State::blank();
    s.ui.window_size = [1440.0, 900.0];
    s.ui.pcbnew.pcb_display_ratsnest_global = false;
    s.ui.pcbnew.pcb_display_pad_numbers = false;
    s.install(open::open(Path::new(pic_project()), s.look(), None).unwrap());
    s.begin_tour().expect("the practice board opens");
    assert!(s.ui.pcbnew.pcb_display_ratsnest_global, "the thin line the lesson is about is shown whatever the person chose");
    assert!(crate::dialogs::practice());
    s.toggle_ratsnest();
    assert!(s.ui.pcbnew.pcb_display_ratsnest_global, "the sidebar cannot hide the teaching geometry");
    crate::kelvin_json::update(&folder, |settings| settings["practice"] = json!(true)).unwrap();
    assert!(!folder.join("kelvin.json").exists(), "nothing is saved while the practice board is open");
    s.leave_tour();
    assert!(!crate::dialogs::practice());
    assert!(!s.ui.pcbnew.pcb_display_ratsnest_global && !s.ui.pcbnew.pcb_display_pad_numbers, "the person's own preferences are back");
    crate::kelvin_json::update(&folder, |settings| settings["practice"] = json!(true)).unwrap();
    assert!(folder.join("kelvin.json").exists(), "saving works again after the tour");
    let _ = std::fs::remove_dir_all(&folder);
}

fn files_below(folder: &Path) -> usize {
    std::fs::read_dir(folder).map_or(0, |entries| entries.flatten().map(|entry| if entry.path().is_dir() { files_below(&entry.path()) } else { 1 }).sum())
}

#[test]
fn the_sidebar_cannot_write_a_colour_theme_while_the_practice_board_is_open() {
    const CHILD: &str = "KELVIN_TOUR_THEME_FOLDER";
    if let Some(config) = std::env::var_os(CHILD).map(std::path::PathBuf::from) {
        let mut s = touring([1440.0, 900.0]);
        s.new_color_theme();
        assert_eq!(files_below(&config), 0, "no theme file is written in the practice");
        s.leave_tour();
        s.new_color_theme();
        assert!(files_below(&config) > 0, "the same call writes the theme after the tour");
        return;
    }
    let config = crate::test_ref::scratch("tour-theme");
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "shell::tour::tests::the_sidebar_cannot_write_a_colour_theme_while_the_practice_board_is_open"])
        .env(CHILD, &config)
        .env("KICAD_CONFIG_HOME", &config)
        .output()
        .expect("the child test run starts");
    let report = String::from_utf8_lossy(&output.stdout).into_owned() + &String::from_utf8_lossy(&output.stderr);
    let _ = std::fs::remove_dir_all(&config);
    assert!(output.status.success() && report.contains("1 passed"), "the child run proves it: {report}");
}

#[test]
fn hiding_errors_in_the_checks_list_does_not_hide_the_finding_from_the_lesson() {
    use super::view::{Phase, phase};
    let mut s = lamp_board([1440.0, 900.0]);
    s.toggle_severity(kelvin_engine::jobs::RPT_SEVERITY_ERROR);
    checked(&mut s);
    assert!(s.doc.violations.is_empty(), "the list shows no error");
    assert!(s.tour_facts().unwrap().expected, "the finding comes from the whole result of the check");
    assert_eq!(phase(&s), Phase::Locate);
    assert_eq!(s.tour_route_refusal(), None);
}

#[test]
fn a_check_that_ends_after_leave_changes_nothing_and_a_replayed_tour_starts_unchecked() {
    use super::facts::Check;
    let mut s = lamp_board([1440.0, 900.0]);
    s.waker = Some(std::sync::Arc::new(|| {}));
    s.run_drc();
    assert!(s.checks.running.is_some());
    s.leave_tour();
    let origin_ran = *s.checks.ran_at;
    std::thread::sleep(std::time::Duration::from_millis(1500));
    s.take_check(&mut rune::Tx::default());
    assert!(s.checks.running.is_none() && s.checks.drc.is_none() && *s.checks.ran_at == origin_ran, "the late result of the practice board did not reach the original project");
    s.begin_tour().expect("the tour replays");
    assert_eq!(s.tour_facts().unwrap().check, Check::Never);
}

#[test]
fn a_keyboard_start_keeps_the_routing_head_on_r1_until_a_real_pointer_movement() {
    use crate::shell::tools::route;
    let mut s = lamp_board([1440.0, 900.0]);
    s.ui.pointer = Some([10.0, 10.0]);
    s.tour_route_from_r1(true);
    let [r1, _] = s.tour_pads().unwrap();
    assert!(!route::moved(&mut s, [10.0, 10.0], rune::Mods::default()) && !route::moved(&mut s, [12.0, 11.0], rune::Mods::default()), "an idle cursor does not move the head");
    assert!(route::tour_head_at(&s, r1), "the head stays on R1, pad 2");
    s.tour_preview_to_d1();
    assert!(s.tour_preview_ready());
    route::moved(&mut s, [11.0, 10.0], rune::Mods::default());
    assert!(s.tour_preview_ready(), "the idle cursor does not take the preview away from D1");
    assert!(route::moved(&mut s, [300.0, 300.0], rune::Mods::default()), "a real pointer movement takes the head");
    assert!(s.tour.as_ref().unwrap().keys.is_none());
}

#[test]
fn the_practice_board_takes_no_grid_change_and_no_edit_from_outside() {
    use crate::shell::palette::menu::{Pick, pick};
    let mut s = lamp_board([1440.0, 900.0]);
    let slot = crate::shell::grid_slot(View::Board);
    let (before, count) = (s.ui.grid[slot], s.ui.grids[slot].len());
    assert!(count > 1);
    pick(&mut s, &Pick::Grid((before + 1) % count), &mut rune::Tx::default());
    assert_eq!(s.ui.grid[slot], before, "the grid is the person's, not the practice board's");
    let revision = s.engine.as_ref().unwrap().revision();
    let id = s.engine.as_ref().unwrap().design().pcb().footprints[0].uuid;
    s.stage_api_call(1, "plugin", kelvin_engine::core::Call { command: "item.delete".into(), args: json!({ "ids": [id.to_string()] }) });
    assert_eq!(s.engine.as_ref().unwrap().revision(), revision, "an outside client cannot edit the practice board");
    let selected = s.selected.clone();
    s.run_app_request(kelvin_engine::core::AppRequest::MoveItems { ids: vec![id], client: "plugin".to_owned(), connection: 1 });
    assert_eq!(s.selected, selected, "an outside client cannot select on the practice board");
}

#[test]
fn an_ordinary_project_is_never_highlighted_or_touched_by_the_tour_poll_and_new_tabs_still_settle() {
    let scratch = super::lamp::extract().unwrap();
    let mut s = State::blank();
    s.install(open::open(&scratch.project(), s.look(), None).unwrap());
    assert!(s.tour.is_none());
    super::poll(&mut s, 1.0);
    assert!(s.net.is_none(), "the idle poll highlighted a net of an ordinary project");
    s.ui.pointer = Some([5.0, 5.0]);
    crate::shell::workspace::new_tab(&mut s);
    assert!(s.ui.pointer.is_none(), "a new tab settles the tab that it leaves");
}

#[test]
fn both_route_entrances_keep_their_start_while_the_router_loads_and_the_route_begins_when_it_answers() {
    use crate::shell::palette::menu::{Pick, pick};
    use crate::shell::tools::route;
    for by_menu in [false, true] {
        let mut s = lamp_board([1440.0, 900.0]);
        checked(&mut s);
        s.waker = Some(std::sync::Arc::new(|| {}));
        let [r1, _] = s.tour_pads().unwrap();
        if by_menu {
            let pad = s.tour.as_ref().unwrap().anchors.pads[0];
            pick(&mut s, &Pick::RoutePad(pad), &mut rune::Tx::default());
        } else {
            s.tour_route_from_r1(false);
        }
        assert!(s.tools.active.is_some(), "the start was kept while the router thread loads, menu: {by_menu}");
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
        while !route::tour_head_at(&s, r1) {
            if !route::take_moved(&mut s) {
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
            assert!(std::time::Instant::now() < deadline && s.tools.active.is_some(), "the route begins on R1 when the router answers, menu: {by_menu}");
        }
    }
}

#[test]
fn the_two_reference_designators_keep_full_emphasis_beside_the_highlighted_net() {
    let mut s = lamp_board([1440.0, 900.0]);
    s.emphasize();
    let count = |s: &State| s.pcb.as_ref().unwrap().highlighted_count();
    let with = count(&s);
    let net = s.net.expect("the practice net is highlighted");
    let scene = &mut s.canvases[BOARD].scene;
    let pcb = s.pcb.as_mut().unwrap();
    pcb.keep_references_of(&[]);
    pcb.emphasize(scene, &std::collections::HashSet::new(), &[net], true);
    let without = pcb.highlighted_count();
    assert_eq!(with - without, 2, "R1 and D1 keep their silkscreen reference at full strength");
}

#[test]
fn choosing_take_the_tour_in_search_enters_the_tour_with_a_project_and_with_none() {
    for with_project in [true, false] {
        let mut s = State::blank();
        s.ui.window_size = [1440.0, 900.0];
        if with_project {
            s.install(open::open(Path::new(pic_project()), s.look(), None).unwrap());
        }
        s.ui.palette_open = true;
        s.ui.query.text = "take the tour".into();
        s.ui.palette_index = 0;
        crate::shell::palette::activate(&mut s, &mut rune::Tx::default());
        assert!(s.tour.is_some(), "with_project: {with_project}");
        assert_eq!(s.ui.view, View::Schematic);
        assert!(!s.ui.palette_open);
    }
}

#[test]
fn the_frame_that_enters_the_tour_asks_for_a_rebuild() {
    let mut s = State::blank();
    s.ui.window_size = [1440.0, 900.0];
    s.install(open::open(Path::new(pic_project()), s.look(), None).unwrap());
    s.tour_entry = Some(super::Entry::At(0.0));
    assert!(super::poll(&mut s, 1.0) && s.tour.is_some(), "the chrome of the tour is built in the frame that enters it");
}

#[test]
fn a_preview_track_stops_at_the_rim_of_the_pads_it_joins_and_nothing_is_drawn_inside_a_pad() {
    use super::pad::trim_into;
    let discs = [(V2::new(0, 0), 1_000_000), (V2::new(10_000_000, 0), 1_000_000)];
    assert_eq!(trim_into(&[V2::new(0, 0), V2::new(10_000_000, 0)], &discs), vec![V2::new(1_000_000, 0), V2::new(9_000_000, 0)], "both ends stop at the rim");
    assert_eq!(
        trim_into(&[V2::new(0, 0), V2::new(5_000_000, 0), V2::new(5_000_000, 3_000_000), V2::new(10_000_000, 0)], &discs[..1]),
        vec![V2::new(1_000_000, 0), V2::new(5_000_000, 0), V2::new(5_000_000, 3_000_000), V2::new(10_000_000, 0)],
        "a bend keeps its corner"
    );
    assert_eq!(trim_into(&[V2::new(200_000, 0), V2::new(600_000, 100_000)], &discs), Vec::<V2>::new(), "a track that is inside one pad is not drawn");
    assert_eq!(trim_into(&[V2::new(3_000_000, 0), V2::new(6_000_000, 0)], &discs), vec![V2::new(3_000_000, 0), V2::new(6_000_000, 0)], "a track outside the pads is untouched");
}

#[test]
fn the_two_anchor_pads_are_discs_around_their_own_centres_and_the_snapped_pointer_finds_them() {
    let s = lamp_board([1440.0, 900.0]);
    let discs = s.tour_pad_discs();
    let [r1, d1] = s.tour_pads().unwrap();
    assert_eq!(discs.len(), 2);
    assert_eq!((discs[0].0, discs[1].0), (r1, d1));
    let board = &s.engine.as_ref().unwrap().design().board.as_ref().unwrap().1;
    let half_of_the_narrow_side: Vec<i64> = s
        .tour
        .as_ref()
        .unwrap()
        .anchors
        .pads
        .iter()
        .map(|id| {
            let size = board.footprints.iter().flat_map(|footprint| footprint.pads.iter()).find(|pad| pad.uuid == *id).unwrap().size(kelvin_engine::pcb::layer::F_CU);
            i64::from(size.x.min(size.y)) / 2
        })
        .collect();
    assert_eq!(discs.iter().map(|disc| disc.1).collect::<Vec<_>>(), half_of_the_narrow_side, "a pad disc is as wide as the pad is on its narrow side");
    assert_eq!(s.tour_disc_at(d1).map(|disc| disc.0), Some(d1));
    assert_eq!(s.tour_disc_at(V2::new(d1.x + 3_000_000, d1.y + 3_000_000)), None);
}

#[test]
fn searching_for_a_part_or_a_net_in_the_practice_board_selects_it_without_moving_the_camera_or_changing_the_task() {
    use super::view::{Phase, phase};
    let mut s = lamp_board([1440.0, 900.0]);
    let camera = (s.canvases[BOARD].center, s.canvases[BOARD].points_per_nm);
    s.ui.palette_open = true;
    s.ui.query.text = "R1".into();
    let parts = crate::shell::palette::search(&s);
    let hit = parts.iter().find(|group| group.title == "Parts").and_then(|group| group.hits.first()).expect("R1 is found as a part");
    assert!(hit.label.starts_with("R1"), "{}", hit.label);
    s.ui.palette_index = crate::shell::palette::hits(&s).iter().position(|candidate| candidate.label == hit.label).expect("the row is listed");
    crate::shell::palette::activate(&mut s, &mut rune::Tx::default());
    assert!(s.tour.is_some() && !s.selected.is_empty(), "R1 is selected and the tour goes on");
    assert_eq!((s.canvases[BOARD].center, s.canvases[BOARD].points_per_nm), camera, "the practice view did not move");
    assert!(s.cross_flash.is_none() && !s.probe_other, "no cross-probe flash makes the selected part blink in the lesson");
    assert_eq!(phase(&s), Phase::Search, "the task that was outstanding is still outstanding");
    s.tour_highlight();
    let lesson = s.net;
    s.set_selection(Default::default());
    let other = s.doc.nets.iter().find(|net| net.code > 0 && Some(net.code) != lesson).map(|net| net.name.clone()).expect("the board has another net");
    s.ui.palette_open = true;
    s.ui.query.text = format!("#{other}");
    let nets = crate::shell::palette::search(&s);
    let hit = nets.iter().find(|group| group.title == "Nets").and_then(|group| group.hits.first()).expect("the other net is found");
    s.ui.palette_index = crate::shell::palette::hits(&s).iter().position(|candidate| candidate.label == hit.label).expect("the net row is listed");
    crate::shell::palette::activate(&mut s, &mut rune::Tx::default());
    assert!(!s.selected.is_empty() && s.tour.is_some(), "the pads of the net are selected and the tour goes on");
    assert_eq!(s.net, lesson, "the net the lesson highlights stays highlighted");
}

#[test]
fn finishing_is_recorded_as_completed_and_leaving_early_as_skipped_and_never_both() {
    let mut early = lamp_board([1440.0, 900.0]);
    early.leave_tour();
    let log = crate::ledger::RECORDED.with(|log| log.borrow().clone());
    assert!(log.contains(&"tour:Acted".to_owned()) && log.contains(&"tour-skipped:Acted".to_owned()) && !log.contains(&"tour-completed:Acted".to_owned()), "{log:?}");
    let mut s = lamp_board([1440.0, 900.0]);
    crate::ledger::RECORDED.with(|log| log.borrow_mut().clear());
    checked(&mut s);
    repaired(&mut s);
    checked(&mut s);
    super::poll(&mut s, 3.0);
    s.leave_tour();
    let log = crate::ledger::RECORDED.with(|log| log.borrow().clone());
    assert_eq!(log, vec!["tour-completed:Acted".to_owned()], "finishing is an outcome of its own and leaving afterwards adds no skip");
}

fn named_origin_files(s: &State) -> Vec<(std::path::PathBuf, Vec<u8>)> {
    let engines = s.engine.iter().chain(s.workspace.parked().filter_map(|tab| tab.engine.as_ref()));
    let mut files = Vec::new();
    for engine in engines {
        files.extend(engine.design().board.as_ref().map(|(path, _)| path.clone()));
        files.extend(engine.project.as_ref().map(|project| project.path.clone()));
    }
    files.into_iter().map(|path| (path.clone(), std::fs::read(&path).unwrap_or_default())).collect()
}

fn named_origin_witness(s: &State) -> String {
    let engine = s.engine.as_ref().unwrap();
    let mut selected: Vec<String> = s.selected.iter().map(|id| id.to_string()).collect();
    selected.sort();
    let parked: Vec<String> = s.workspace.parked().map(|tab| format!("{}:{}:{}", tab.doc.project, tab.unsaved_work(), tab.engine.as_ref().map_or(0, |engine| engine.undo_depth()))).collect();
    format!(
        "{} {:?} tab {}/{} dirty {} undo {} redo {} revision {} selected {selected:?} pending {} properties {} focus {:?} board {} parked {parked:?}",
        s.doc.project,
        s.manager.project(),
        s.workspace.active(),
        s.workspace.count(),
        s.unsaved_work(),
        engine.undo_depth(),
        engine.can_redo(),
        engine.revision(),
        s.agents.pending.is_some(),
        s.ui.focus_properties,
        s.focus_items,
        s.ui.view == View::Board,
    )
}

#[test]
fn a_finished_circuit_and_a_second_check_give_a_named_dirty_origin_back_exactly_with_its_history_its_files_and_its_other_tabs() {
    use super::view::{Phase, phase};
    let mut s = State::blank();
    s.ui.window_size = [1440.0, 900.0];
    s.install(open::open(Path::new(pic_project()), s.look(), None).unwrap());
    crate::shell::workspace::scenes::tabs(&mut s);
    assert!(crate::shell::workspace::activate(&mut s, 2));
    let footprints: Vec<_> = s.engine.as_ref().unwrap().design().pcb().footprints.iter().map(|footprint| footprint.uuid).collect();
    for id in &footprints[..2] {
        s.engine_call(kelvin_engine::core::Call { command: "item.delete".into(), args: json!({ "ids": [id.to_string()] }) });
    }
    s.engine.as_mut().unwrap().undo().expect("one deletion is undone");
    s.set_selection(std::collections::HashSet::from([footprints[2]]));
    assert!(s.unsaved_work() && s.engine.as_ref().unwrap().can_redo());
    let (before, files) = (named_origin_witness(&s), named_origin_files(&s));
    let name = s.doc.project.clone();
    s.begin_tour().expect("the practice board opens");
    checked(&mut s);
    repaired(&mut s);
    checked(&mut s);
    super::poll(&mut s, 3.0);
    assert_eq!(phase(&s), Phase::Done);
    assert_eq!(s.tour_back_label(), format!("Back to {name}"), "the way back names the project");
    s.leave_tour();
    assert_eq!(named_origin_witness(&s), before, "identity, dirty flags, undo and redo, selection, focus and the other tabs");
    assert_eq!(named_origin_files(&s), files, "no byte of any project file changed");
    s.engine.as_mut().unwrap().redo().expect("the undone deletion can still be redone");
}
