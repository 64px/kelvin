use std::path::Path;

use super::super::frame::Frame;
use super::super::{BOARD, SHEET, State, View, dock, open};
use super::align::{screen_of, union_extent};
use super::facts::{Link, NET, link_of};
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
        settle(&mut s);
        assert_eq!(witness(&s), before, "window {window:?}");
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
    s.tour_show_board(false);
    assert!(s.tour.as_ref().unwrap().reveal.is_some());
    s.tour.as_mut().unwrap().reveal = None;
    s.set_view(View::Schematic);
    crate::theme::motion::set_reduced(true);
    s.tour_show_board(false);
    crate::theme::motion::set_reduced(false);
    assert!(s.tour.as_ref().unwrap().reveal.is_none());
    s.set_view(View::Schematic);
    s.tour_show_board(true);
    assert!(s.tour.as_ref().unwrap().reveal.is_none());
}
