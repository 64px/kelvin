use std::sync::atomic::{AtomicBool, Ordering};

use rune::{Anim, Curve, Easing, Edge, LoopSpec, Spring, SpringPair, Transition};

pub const AT_ONCE: Spring = Spring::NONE;
pub const FAST: Spring = Spring::new(0.08, 0.0);
pub const MODERATE: Spring = Spring::new(0.16, 0.0);
pub const SLOW: Spring = Spring::new(0.17, 0.0);
pub const PANEL_SECS: f32 = 0.24;
pub const DRAWER: Spring = Spring::new(PANEL_SECS, 0.0);
pub const PANEL: Curve = Curve::tween(PANEL_SECS, Easing::cubic(0.32, 0.72, 0.0, 1.0));
pub const TIP_DELAY: f64 = 0.45;
pub const RING_SECS: f32 = 0.26;
pub const RING: Curve = Curve::tween(RING_SECS, Easing::EASE_OUT);

pub const BUSY_AFTER: f64 = 0.1;
pub const PRESS_SCALE: f32 = 0.97;
pub const CARD_PRESS_SCALE: f32 = 0.985;
pub const TIP_ENTER: f64 = 0.08;
pub const TIP_SCALE: f32 = 0.97;
const BREATH: f64 = 1.6;
pub const DISABLED_OPACITY: f32 = 0.45;
pub const FAST_EXIT: f32 = 0.06;
pub const MODERATE_EXIT: f32 = 0.12;
pub const HAND_OVER: f32 = 0.32;

static REDUCED: AtomicBool = AtomicBool::new(false);

pub fn set_reduced(on: bool) {
    REDUCED.store(on, Ordering::Relaxed);
}

pub fn reduced() -> bool {
    REDUCED.load(Ordering::Relaxed)
}

pub fn panel_progress(t: f32) -> f32 {
    match PANEL {
        Curve::Tween { easing, .. } => easing.eval(t.clamp(0.0, 1.0)),
        _ => t.clamp(0.0, 1.0),
    }
}

pub fn panel_curve() -> Curve {
    if reduced() { Curve::Instant } else { PANEL }
}

pub fn ring_pose(t: f32) -> (f32, f32) {
    let e = match RING {
        Curve::Tween { easing, .. } => easing.eval(t.clamp(0.0, 1.0)),
        _ => t.clamp(0.0, 1.0),
    };
    if reduced() { (1.0, e) } else { (1.7 - 0.7 * e, e) }
}

pub fn breathe(rest: f32, dim: f32) -> LoopSpec {
    LoopSpec::opacity(BREATH, 0.0, rest, dim)
}

pub fn exit_tween(duration: f32) -> Curve {
    Curve::tween(duration, Easing::EASE_IN)
}

pub fn flip(shown: bool) -> Anim {
    if shown { FAST.into() } else { exit_tween(FAST_EXIT).into() }
}

fn pair(enter: Spring, exit: f32) -> SpringPair {
    SpringPair::new(enter, Spring::new(exit, 0.0))
}

pub fn at_once() -> Transition {
    Transition::none()
}

pub fn hand_over() -> Transition {
    Transition::opacity().springs(SpringPair::new(Spring::NONE, Spring::new(HAND_OVER, 0.0)))
}

fn fade_r(reduced: bool, enter: Spring, exit: f32) -> Transition {
    let _ = reduced;
    Transition::opacity().springs(pair(enter, exit))
}

pub fn fade(enter: Spring, exit: f32) -> Transition {
    fade_r(reduced(), enter, exit)
}

fn enter_only_r(reduced: bool, enter: Spring) -> Transition {
    let _ = reduced;
    Transition::opacity().springs(SpringPair::new(enter, Spring::NONE))
}

pub fn enter_only(enter: Spring) -> Transition {
    enter_only_r(reduced(), enter)
}

fn rise_r(reduced: bool, enter: Spring, exit: f32, dy: f32) -> Transition {
    if reduced {
        Transition::opacity().springs(pair(enter, exit))
    } else {
        Transition::offset(0.0, dy).combined(Transition::opacity()).springs(pair(enter, exit))
    }
}

pub fn drawer_aside() -> Transition {
    let travel = if reduced() { Transition::opacity() } else { Transition::move_edge(Edge::Leading) };
    travel.springs(SpringPair::new(DRAWER, DRAWER))
}

pub fn rise(enter: Spring, exit: f32, dy: f32) -> Transition {
    rise_r(reduced(), enter, exit, dy)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reduced_motion_keeps_opacity_and_drops_travel() {
        let calm = rise_r(true, MODERATE, FAST_EXIT, 8.0);
        assert_eq!(calm.insertion.offset.y, 0.0, "reduced rise has no travel");
        assert_eq!(calm.insertion.opacity, 0.0, "reduced rise keeps its fade");
        let moving = rise_r(false, MODERATE, FAST_EXIT, 8.0);
        assert_eq!(moving.insertion.offset.y, 8.0, "a rise at rest keeps its travel");
        assert_eq!(moving.insertion.opacity, 0.0);
        let faded = fade_r(true, FAST, FAST_EXIT);
        assert_eq!(faded.insertion.opacity, 0.0);
        assert_eq!(faded.insertion.offset.y, 0.0);
        let entered = enter_only_r(true, FAST);
        assert_eq!(entered.insertion.opacity, 0.0);
        assert_eq!(entered.insertion.offset.y, 0.0);
        set_reduced(true);
        assert_eq!(panel_curve(), Curve::Instant, "reduced panel jumps at once");
        set_reduced(false);
        assert_eq!(panel_curve(), PANEL);
        assert_eq!(panel_progress(0.0), 0.0);
        assert_eq!(panel_progress(1.0), 1.0);
        let mid = panel_progress(0.5);
        assert!(mid > 0.0 && mid < 1.0, "halfway through the drawer curve: {mid}");
    }
}
