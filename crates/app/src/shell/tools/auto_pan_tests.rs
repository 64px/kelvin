use kelvin_engine::core::Call;
use rune::Tx;
use serde_json::json;

use super::super::keymap::Action;
use super::super::{BOARD, State, stage};
use super::lifecycle_tests::{board, long_track};
use super::{Active, cancel, moved, route, screen, world};

fn arrive(s: &mut State, point: [f32; 2]) {
    moved(s, point, &mut Tx::default());
    stage::auto_pan(s, BOARD, point);
}

#[test]
fn edge_auto_pan_waits_for_a_started_route_and_the_head_stays_under_the_pointer_while_the_view_pans() {
    let mut s = board();
    s.ui.common.input_auto_pan = true;
    let (id, start, _) = long_track(&s);
    s.engine_apply(Call { command: "board_item.delete".into(), args: json!({ "ids": [id.to_string()] }) }).unwrap();
    let canvas = &mut s.canvases[BOARD];
    (canvas.points_per_nm, canvas.center) = (1e-5, [f64::from(start.x), f64::from(start.y)]);
    canvas.set_viewport([1000.0, 800.0]);
    let tx = &mut Tx::default();

    s.tools.active = Some(Active::Route(route::Route::default()));
    assert!(!super::routing(&s) && super::any_active(&s), "the route tool is armed with nothing placed");
    assert!(!stage::auto_pan_wanted(&s), "an armed tool does not pan");

    s.ui.pointer = Some(screen(&s, start));
    s.run(Action::RouteSingleTrack);
    assert!(super::routing(&s) && stage::auto_pan_wanted(&s), "a started route pans");
    (s.canvases[BOARD].points_per_nm, s.canvases[BOARD].center) = (1e-5, [f64::from(start.x), f64::from(start.y)]);

    arrive(&mut s, [980.0, 400.0]);
    let (before, head_before) = (s.canvases[BOARD].center[0], route::head_end(&s).unwrap());
    assert!(stage::step_auto_pan(&mut s, 10.0, tx), "the first step only starts the clock");
    assert_eq!(s.canvases[BOARD].center[0], before);
    stage::step_auto_pan(&mut s, 10.05, tx);
    stage::step_auto_pan(&mut s, 10.10, tx);
    let moved_nm = s.canvases[BOARD].center[0] - before;
    assert!((moved_nm - 2.0 * 20.416_666_7 / 1e-5).abs() < 1.0, "two steps of 408.33 points per second for 0.05 s: {moved_nm}");
    let head = route::head_end(&s).unwrap();
    assert!(head.x - head_before.x >= 3_000_000, "the head moved with the view: {} to {}", head_before.x, head.x);
    assert!((head.x - world(&s, [980.0, 400.0]).x).abs() <= 1_000_000, "and sits under the pointer");

    s.canvases[BOARD].center[0] = before;
    s.ui.pan_pointer = Some([980.0, 400.0]);
    assert!(stage::hold_at_edge(&mut s, BOARD), "the pointer left from the edge zone");
    assert_eq!(s.ui.pan_pointer, Some([1000.0, 400.0]));
    stage::step_auto_pan(&mut s, 10.15, tx);
    assert!((s.canvases[BOARD].center[0] - before - 60.0 / 1e-5).abs() < 1.0, "the clamped pointer pans at full speed, 1200 points per second");
    arrive(&mut s, [500.0, 400.0]);
    assert!(!stage::hold_at_edge(&mut s, BOARD), "a pointer that left from the middle does not hold");

    s.ui.focused = false;
    assert!(!stage::auto_pan_wanted(&s), "a window without focus does not pan");
    s.ui.focused = true;
    cancel(&mut s);
    let ended = s.canvases[BOARD].center;
    assert!(!stage::step_auto_pan(&mut s, 10.20, tx) && s.canvases[BOARD].center == ended, "Esc ends the pan with the route");
}
