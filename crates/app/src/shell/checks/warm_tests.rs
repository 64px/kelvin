use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use kelvin_engine::core::Call;
use kelvin_engine::pcb::zone::Zone;
use rune::{Phase, Tx};
use serde_json::json;

use super::super::super::plot_board_tests::board_copy;
use super::super::super::State;
use super::Warm;

fn awake(tag: &str) -> (PathBuf, State) {
    let (directory, mut s) = board_copy(tag);
    s.waker = Some(Arc::new(|| {}));
    s.checks.refill_zones = true;
    s.checks.warm.interested = true;
    (directory, s)
}

fn stamp(s: &State) -> kelvin_engine::core::Stamp {
    s.engine.as_ref().unwrap().stamp()
}

fn poll_until(s: &mut State, done: impl Fn(&State) -> bool) {
    let started = Instant::now();
    let base = s.ui.now;
    let mut tx = Tx::default();
    while !done(s) {
        assert!(started.elapsed() < Duration::from_secs(600), "the warm-up did not get there");
        s.ui.now = base + started.elapsed().as_secs_f64();
        s.poll_warm(&mut tx);
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn move_first_footprint(s: &mut State) {
    let footprint = s.engine.as_ref().unwrap().design().pcb().footprints[0].uuid.to_string();
    s.engine.as_mut().unwrap().apply_batch(&[Call { command: "item.move".into(), args: json!({ "ids": [footprint], "dx": 1_270_000 }) }]).unwrap();
}

fn marker_keys(s: &State) -> Vec<String> {
    s.checks.drc.as_ref().unwrap().markers.markers.iter().map(|marker| marker.node.key.clone()).collect()
}

fn zones(s: &State) -> Vec<Zone> {
    s.engine.as_ref().unwrap().design().pcb().zones.iter().map(|zone| Zone::clone(zone)).collect()
}

fn settle(s: &mut State) {
    s.finish_zone_fill_for_test();
    s.finish_edit();
    s.finish_board_rebuild();
}

#[test]
fn a_check_after_the_quiet_time_takes_the_warm_result_at_once_and_it_equals_a_fresh_run() {
    let (directory, mut s) = awake("warm-adopt");
    let of = stamp(&s);
    poll_until(&mut s, |s| s.checks.warm.ready(&of));
    s.run_drc();
    assert!(s.checks.running.is_none() && s.checks.drc.is_some(), "the click shows the result without a wait");
    settle(&mut s);
    let adopted = marker_keys(&s);
    s.checks.warm = Warm::default();
    s.run_drc();
    assert!(s.checks.running.is_some(), "a run without a warm result computes");
    s.wait_for_check();
    assert_eq!(marker_keys(&s), adopted, "the warm result lists what a fresh run lists");
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn an_edit_between_the_warm_up_and_the_click_makes_the_click_compute_and_the_warm_fill_unusable() {
    let (directory, mut s) = awake("warm-stale");
    let before = stamp(&s);
    poll_until(&mut s, |s| s.checks.warm.ready(&before));
    move_first_footprint(&mut s);
    assert_ne!(stamp(&s), before, "the edit makes a new revision");
    assert!(s.adopt_warm_fill().is_none(), "the fills of the old revision are not offered to a refill");
    s.run_drc();
    assert!(s.checks.drc.is_none() && s.checks.running.is_some(), "the old result is not shown: the click computes");
    s.wait_for_check();
    assert!(s.checks.drc.is_some(), "the fresh run lists its own result");
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn a_click_while_the_warm_up_still_runs_cancels_it_and_computes_on_its_own() {
    let (directory, mut s) = awake("warm-running");
    poll_until(&mut s, |s| s.checks.warm.running());
    let progress = s.checks.warm.job_progress().expect("the warm-up runs");
    s.run_drc();
    assert!(progress.is_cancelled(), "the click does not wait for a run of low priority");
    assert!(s.checks.drc.is_none() && s.checks.running.as_ref().is_some_and(|running| !Arc::ptr_eq(&running.progress, &progress)), "the click starts its own run");
    s.wait_for_check();
    assert!(s.checks.drc.is_some());
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn hovering_the_canvas_zooming_and_panning_hold_the_warm_up_back() {
    use super::super::super::tools::{ToolEvent, dispatch, touched};
    let (directory, mut s) = awake("warm-activity");
    let mut tx = Tx::default();
    let mut start = |s: &mut State, at: f64| {
        s.ui.now = at;
        s.poll_warm(&mut tx);
        s.ui.now = at + 0.4;
        s.poll_warm(&mut tx);
        assert!(s.checks.warm.running(), "the warm-up starts after a quiet time");
    };
    start(&mut s, 10.0);
    dispatch(&mut s, ToolEvent::Moved([5.0, 5.0]), &mut Tx::default());
    assert!(!s.checks.warm.running(), "a pointer move over the canvas cancels it");
    start(&mut s, 20.0);
    touched(&mut s, kelvin_app::canvas::Touch::Zoom);
    assert!(!s.checks.warm.running(), "a zoom of the wheel cancels it");
    s.tools.select.panning = true;
    s.ui.now = 30.0;
    s.poll_warm(&mut Tx::default());
    s.ui.now = 31.0;
    s.poll_warm(&mut Tx::default());
    assert!(!s.checks.warm.running(), "nothing starts while the canvas pans");
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn a_press_stops_the_warm_up_and_nothing_starts_until_the_pointer_has_been_up_for_the_quiet_time() {
    let (directory, mut s) = awake("warm-press");
    let mut tx = Tx::default();
    let quiet = 0.35;
    s.checks.warm.interested = false;
    s.ui.now = 5.0;
    s.poll_warm(&mut tx);
    s.ui.now = 5.0 + 10.0 * quiet;
    s.poll_warm(&mut tx);
    assert!(!s.checks.warm.running(), "nothing runs before the user has used Checks or Refill");
    s.checks.warm.interested = true;
    s.ui.now = 10.0;
    s.poll_warm(&mut tx);
    s.ui.now = 10.0 + quiet - 0.05;
    s.poll_warm(&mut tx);
    assert!(!s.checks.warm.running(), "nothing starts before the quiet time has passed");
    s.ui.now = 10.0 + quiet + 0.01;
    s.poll_warm(&mut tx);
    assert!(s.checks.warm.running(), "the warm-up starts after the quiet time");
    let progress = s.checks.warm.job_progress().unwrap();
    s.warm_pointer(Phase::Down);
    assert!(progress.is_cancelled() && !s.checks.warm.running(), "the press cancels the warm-up at once");
    for step in 1..=10 {
        s.ui.now = 11.0 + f64::from(step);
        s.poll_warm(&mut tx);
    }
    assert!(!s.checks.warm.running(), "nothing starts while the pointer is down");
    s.warm_pointer(Phase::Up);
    s.ui.now = 30.0;
    s.poll_warm(&mut tx);
    s.ui.now = 30.0 + quiet - 0.05;
    s.poll_warm(&mut tx);
    assert!(!s.checks.warm.running(), "after the release the quiet time starts again");
    s.ui.now = 30.0 + quiet + 0.01;
    s.poll_warm(&mut tx);
    assert!(s.checks.warm.running(), "and the warm-up starts after it");
    s.cancel_warm();
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn a_refill_after_the_quiet_time_takes_the_warm_fills_and_they_equal_the_fills_of_the_blocking_command() {
    let (blocking_directory, mut blocking) = board_copy("warm-fill-blocking");
    blocking.engine.as_mut().unwrap().apply_batch(&[Call { command: "zone.unfill".into(), args: json!({}) }]).unwrap();
    blocking.engine.as_mut().unwrap().apply_batch(&[Call { command: "zone.fill".into(), args: json!({}) }]).unwrap();
    let wanted = zones(&blocking);
    let (directory, mut s) = awake("warm-fill");
    s.engine.as_mut().unwrap().apply_batch(&[Call { command: "zone.unfill".into(), args: json!({}) }]).unwrap();
    assert_ne!(zones(&s), wanted, "the zones start unfilled");
    let of = stamp(&s);
    poll_until(&mut s, |s| s.checks.warm.ready(&of));
    s.fill_all_zones();
    assert!(s.checks.fill.is_none(), "the key does not start a fill: the warm fills are taken");
    settle(&mut s);
    assert_eq!(zones(&s), wanted, "zone for zone, the warm fills equal those of the blocking command");
    let _ = std::fs::remove_dir_all(&directory);
    let _ = std::fs::remove_dir_all(&blocking_directory);
}
