use std::path::Path;

use super::super::frame::Frame;
use super::super::{BOARD, SHEET, State, View, open};
use super::align::screen_of;
use super::CHECKS_W;
use crate::test_ref::pic_project;

fn touring(window: [f32; 2]) -> State {
    let mut s = State::blank();
    s.ui.window_size = window;
    s.install(open::open(Path::new(pic_project()), s.look(), None).unwrap());
    s.begin_tour().expect("the practice board opens");
    s
}

fn seat(s: &mut State, scale: f64, docked: bool) {
    let [_, _, width, height] = Frame::of(s, s.ui.window_size).free();
    let width = f64::from(width) - if docked { f64::from(CHECKS_W) } else { 0.0 };
    for index in [BOARD, SHEET] {
        s.canvases[index].pixels_per_point = scale;
        s.canvases[index].set_viewport([width, f64::from(height)]);
    }
}

fn pads_on_board(s: &State) -> [[f64; 2]; 2] {
    let anchors = &s.tour.as_ref().unwrap().anchors;
    [screen_of(&s.canvases[BOARD], anchors.board[0]), screen_of(&s.canvases[BOARD], anchors.board[1])]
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

#[test]
fn opening_checks_does_not_move_the_pads_on_the_board() {
    let mut s = touring([1440.0, 900.0]);
    seat(&mut s, 2.0, false);
    let closed = pads_on_board(&s);
    seat(&mut s, 2.0, true);
    let open = pads_on_board(&s);
    for (before, after) in closed.iter().zip(open.iter()) {
        assert!((before[0] - after[0]).abs() < 0.01 && (before[1] - after[1]).abs() < 0.01, "a pad moved from {before:?} to {after:?}");
    }
}

#[test]
fn leaving_the_tour_gives_back_the_board_that_was_open() {
    let mut s = State::blank();
    s.ui.window_size = [1440.0, 900.0];
    s.install(open::open(Path::new(pic_project()), s.look(), None).unwrap());
    s.set_view(View::Board);
    let project = s.doc.project.clone();
    s.begin_tour().expect("the practice board opens");
    assert_ne!(s.doc.project, project);
    s.leave_tour();
    assert!(s.tour.is_none());
    assert_eq!(s.doc.project, project);
    assert_eq!(s.ui.view, View::Board);
}
