use kelvin_render::Scene;

use super::{Canvas, auto_pan_vector, edge_hold};

const VIEWPORT: [f64; 2] = [1000.0, 800.0];

#[test]
fn the_edge_zone_is_six_percent_of_the_short_side_between_32_and_72_points_and_speed_rises_with_depth_squared() {
    let near = |got: [f64; 2], want: [f64; 2]| got.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-9);
    assert!(near(auto_pan_vector([24.0, 400.0], VIEWPORT), [-0.25, 0.0]), "24 of 48 points deep: half depth, a quarter of the speed");
    assert!(near(auto_pan_vector([48.0, 400.0], VIEWPORT), [0.0, 0.0]) && near(auto_pan_vector([952.0, 400.0], VIEWPORT), [0.0, 0.0]), "the inner edge of the zone is still");
    assert!(near(auto_pan_vector([1000.0, 760.0], VIEWPORT), [1.0, 1.0 / 36.0]), "the border is full speed, 8 of 48 points up from the bottom is a sixth deep");
    assert!(near(auto_pan_vector([-300.0, 2000.0], VIEWPORT), [-1.0, 1.0]), "beyond the border stays at full speed");
    assert!(near(auto_pan_vector([16.0, 100.0], [400.0, 300.0]), [-0.25, 0.0]), "a small view gets the 32 point zone");
    assert!(near(auto_pan_vector([36.0, 100.0], [4000.0, 3000.0]), [-0.25, 0.0]), "a large view stops at 72 points");
}

#[test]
fn a_pointer_that_left_within_two_zones_of_an_edge_is_held_on_that_edge() {
    assert_eq!(edge_hold([90.0, 400.0], VIEWPORT), Some([0.0, 400.0]));
    assert_eq!(edge_hold([100.0, 400.0], VIEWPORT), None);
    assert_eq!(edge_hold([-50.0, 200.0], VIEWPORT), Some([0.0, 200.0]));
    assert_eq!(edge_hold([990.0, 790.0], VIEWPORT), Some([1000.0, 790.0]));
}

#[test]
fn auto_pan_moves_the_view_by_speed_times_the_time_since_the_last_step_capped_at_a_twentieth_of_a_second() {
    let mut canvas = Canvas::new(Scene::new([0.0; 3]), [0.0, 0.0], 1e-4);
    canvas.set_viewport(VIEWPORT);
    canvas.set_auto_pan([-0.25, 1.0], 5);
    assert!(canvas.auto_pan_step(2.0) && canvas.center == [0.0, 0.0]);
    canvas.auto_pan_step(2.01);
    assert!((canvas.center[0] + 300.0 * 0.01 / 1e-4).abs() < 1e-6 && (canvas.center[1] - 1200.0 * 0.01 / 1e-4).abs() < 1e-6);
    canvas.auto_pan_step(9.0);
    assert!((canvas.center[1] - 1200.0 * 0.06 / 1e-4).abs() < 1e-6, "a stalled frame travels one capped step, not seven seconds");
}
