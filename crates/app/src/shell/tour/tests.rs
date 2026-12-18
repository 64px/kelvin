use std::path::Path;

use super::super::frame::Frame;
use super::super::{BOARD, SHEET, State, View, dock, open};
use super::align::{screen_of, union_extent};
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
        dock::toggle_checks(&mut s);
        let [x, y, width, height] = Frame::of(&s, window).free();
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
        if window[0] >= 1100.0 {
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
