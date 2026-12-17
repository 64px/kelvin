// Port of KiCad 10.0.8 common/view/wx_view_controls.cpp (WX_VIEW_CONTROLS::onWheel) and common/view/zoom_controller.cpp: the wheel gestures of the canvas as the scroll settings of the preferences choose them.

use rune::WheelEvent;

pub const SHIFT: i32 = 306;
pub const ALT: i32 = 307;
pub const CONTROL: i32 = 308;

const ACCELERATION_TIMEOUT_MS: i64 = 500;
const MINIMUM_STEP: f64 = 1.05;
const DEFAULT_ACCELERATION_SCALE: f64 = 5.0;
const MANUAL_SCALE_FACTOR: f64 = 0.001;
const ROTATION_PER_POINT: f64 = if cfg!(target_os = "linux") { 1.0 } else { 3.0 };

const STEP: f64 = 1.2;
pub const NEUTRAL_ZOOM_SPEED: f64 = 5.0;
pub const STEP_POINTS: f64 = if cfg!(target_os = "linux") {
    120.0
} else if cfg!(target_os = "windows") {
    100.0
} else {
    40.0
};

pub fn steady_factor(steps: f64) -> f64 {
    (STEP.ln() * steps).exp()
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DragAction {
    Pan,
    Zoom,
    Nothing,
}

impl DragAction {
    pub fn from_setting(value: i32) -> DragAction {
        match value {
            2 => DragAction::Pan,
            1 => DragAction::Zoom,
            _ => DragAction::Nothing,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ZoomController {
    Constant(f64),
    Accelerating(f64),
}

impl ZoomController {
    pub fn from_settings(speed_auto: bool, acceleration: bool, speed: i32) -> ZoomController {
        if speed_auto {
            if cfg!(target_os = "macos") {
                ZoomController::Constant(0.01)
            } else if cfg!(target_os = "linux") {
                ZoomController::Constant(0.002)
            } else if acceleration {
                ZoomController::Accelerating(DEFAULT_ACCELERATION_SCALE)
            } else {
                ZoomController::Constant(0.005)
            }
        } else if acceleration {
            ZoomController::Accelerating(f64::from(speed))
        } else {
            ZoomController::Constant(MANUAL_SCALE_FACTOR * f64::from(speed))
        }
    }

    pub fn scale_for_rotation(&self, rotation: i32, previous: Option<(i64, bool)>) -> f64 {
        match *self {
            ZoomController::Constant(scale) => {
                let rotation = rotation.clamp(-100, 100);
                let step = f64::from(rotation) * scale;
                if rotation > 0 { 1.0 + step } else { 1.0 / (1.0 - step) }
            }
            ZoomController::Accelerating(scale) => match previous {
                Some((elapsed_ms, was_positive)) if elapsed_ms < ACCELERATION_TIMEOUT_MS && (rotation > 0) == was_positive => {
                    let step = (2.05 * scale / 5.0 - (elapsed_ms / ACCELERATION_TIMEOUT_MS) as f64).max(MINIMUM_STEP);
                    if rotation < 0 { 1.0 / step } else { step }
                }
                _ => {
                    if rotation > 0 { MINIMUM_STEP } else { 1.0 / MINIMUM_STEP }
                }
            },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scroll {
    pub zoom: ZoomController,
    pub zoom_speed: f64,
    pub middle_drag: DragAction,
    pub right_drag: DragAction,
    pub zoom_modifier: i32,
    pub pan_horizontal_modifier: i32,
    pub reverse_zoom: bool,
    pub reverse_pan_horizontal: bool,
    pub horizontal_pan: bool,
    pub touchpad_pans: bool,
    pub steady: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Gesture {
    Zoom(i32),
    ZoomSteps(f64),
    Pan(f64, f64),
}

impl Gesture {
    pub fn zooms(&self) -> bool {
        matches!(self, Gesture::Zoom(_) | Gesture::ZoomSteps(_))
    }
}

pub fn modifier_held(modifier: i32, mods: &rune::Mods) -> bool {
    match modifier {
        SHIFT => mods.shift,
        ALT => mods.alt,
        CONTROL => mods.ctrl || mods.cmd,
        _ => false,
    }
}

impl Scroll {
    pub const MOUSE: Scroll = Scroll { zoom: ZoomController::Constant(0.005), zoom_speed: 1.0, middle_drag: DragAction::Pan, right_drag: DragAction::Pan, zoom_modifier: 0, pan_horizontal_modifier: CONTROL, reverse_zoom: false, reverse_pan_horizontal: false, horizontal_pan: false, touchpad_pans: false, steady: None };

    pub fn gestures(&self, e: &WheelEvent) -> Vec<Gesture> {
        let mut gestures = Vec::new();
        let held = [(e.mods.shift, SHIFT), (e.mods.ctrl || e.mods.cmd, CONTROL), (e.mods.alt, ALT)];
        let modifiers = held.iter().filter(|(down, _)| *down).count();
        let modifier = held.iter().find(|(down, _)| *down).map_or(0, |(_, code)| *code);
        let dy = f64::from(e.dy);
        let touchpad = cfg!(target_os = "macos") && e.precise && self.touchpad_pans && self.zoom_modifier == 0;
        if touchpad && modifiers == 0 {
            if e.dx != 0.0 || e.dy != 0.0 {
                gestures.push(Gesture::Pan(f64::from(e.dx), dy));
            }
            return gestures;
        }
        let zoom_key = if touchpad { CONTROL } else { self.zoom_modifier };
        let zooms = e.dy != 0.0 && modifiers <= 1 && modifier == zoom_key;
        if e.dx != 0.0 && self.horizontal_pan && !(zooms && self.steady.is_some()) {
            gestures.push(Gesture::Pan(f64::from(e.dx), 0.0));
        }
        if e.dy == 0.0 || modifiers > 1 {
            return gestures;
        }
        gestures.push(if zooms {
            if let Some(gain) = self.steady {
                let steps = dy / STEP_POINTS * gain;
                Gesture::ZoomSteps(if self.reverse_zoom { -steps } else { steps })
            } else {
                let rotation = (dy * ROTATION_PER_POINT).round() as i32;
                Gesture::Zoom(if self.reverse_zoom { -rotation } else { rotation })
            }
        } else if modifier == self.pan_horizontal_modifier {
            Gesture::Pan(if self.reverse_pan_horizontal { -dy } else { dy }, 0.0)
        } else {
            Gesture::Pan(0.0, dy)
        });
        gestures
    }
}

#[cfg(test)]
mod tests {
    use rune::Mods;

    use super::*;

    fn wheel(dy: f32, mods: Mods) -> WheelEvent {
        WheelEvent::new(0.0, dy).mods(mods)
    }

    #[test]
    fn wheel_gestures_cases() {
        let cases: &[(&str, fn())] = &[
            ("the_modifiers_of_the_scroll_settings_pick_zoom_horizontal_pan_or_vertical_pan", || {
        let mouse = Scroll { horizontal_pan: true, ..Scroll::MOUSE };
        assert_eq!(mouse.gestures(&wheel(10.0, Mods::default())), [Gesture::Zoom(30)]);
        assert_eq!(mouse.gestures(&wheel(10.0, Mods { ctrl: true, ..Mods::default() })), [Gesture::Pan(10.0, 0.0)]);
        assert_eq!(mouse.gestures(&wheel(10.0, Mods { shift: true, ..Mods::default() })), [Gesture::Pan(0.0, 10.0)]);
        assert!(mouse.gestures(&wheel(10.0, Mods { shift: true, ctrl: true, ..Mods::default() })).is_empty(), "two modifiers belong to the tools");
        let trackpad = Scroll { zoom: ZoomController::Constant(0.005), zoom_speed: 1.0, middle_drag: DragAction::Pan, right_drag: DragAction::Pan, zoom_modifier: CONTROL, pan_horizontal_modifier: SHIFT, reverse_zoom: true, reverse_pan_horizontal: true, horizontal_pan: true, touchpad_pans: false, steady: None };
        assert_eq!(trackpad.gestures(&wheel(10.0, Mods::default())), [Gesture::Pan(0.0, 10.0)]);
        assert_eq!(trackpad.gestures(&wheel(10.0, Mods { ctrl: true, ..Mods::default() })), [Gesture::Zoom(-30)]);
        assert_eq!(trackpad.gestures(&wheel(10.0, Mods { shift: true, ..Mods::default() })), [Gesture::Pan(-10.0, 0.0)]);
        assert_eq!(trackpad.gestures(&WheelEvent::new(7.0, 0.0)), [Gesture::Pan(7.0, 0.0)]);
        assert!(Scroll::MOUSE.gestures(&WheelEvent::new(7.0, 0.0)).is_empty(), "horizontal movement is ignored unless the setting is on");
    }),
            ("the_motion_pan_modifier_is_held_when_its_key_is_down_and_none_is_never_held", || {
        let ctrl = Mods { ctrl: true, ..Mods::default() };
        assert!(modifier_held(CONTROL, &ctrl));
        assert!(!modifier_held(SHIFT, &ctrl));
        assert!(!modifier_held(0, &ctrl), "WXK_NONE pans nothing");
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
    #[cfg(target_os = "macos")]
    #[test]
    fn a_precise_scroll_pans_and_command_scroll_zooms_on_macos_while_a_notched_wheel_keeps_the_scroll_settings() {
        let precise = |dx: f32, dy: f32, mods: Mods| WheelEvent::new(dx, dy).mods(mods).precise(true);
        let command = Mods { cmd: true, ..Mods::default() };
        assert_eq!(Scroll { touchpad_pans: true, ..Scroll::MOUSE }.gestures(&precise(3.0, 10.0, Mods::default())), [Gesture::Pan(3.0, 10.0)]);
        assert_eq!(Scroll { touchpad_pans: true, ..Scroll::MOUSE }.gestures(&precise(0.0, 10.0, command)), [Gesture::Zoom(30)]);
        assert_eq!(Scroll::MOUSE.gestures(&precise(0.0, 10.0, command)), [Gesture::Pan(10.0, 0.0)]);
        assert_eq!(Scroll::MOUSE.gestures(&wheel(10.0, Mods::default())), [Gesture::Zoom(30)]);
    }

    #[test]
    fn a_precise_scroll_zooms_when_the_pan_switch_is_off() {
        let precise = WheelEvent::new(0.0, 10.0).precise(true);
        assert_eq!(Scroll { touchpad_pans: false, ..Scroll::MOUSE }.gestures(&precise), [Gesture::Zoom(30)], "10 points at 3 rotation per point, the hand value");
        #[cfg(target_os = "macos")]
        assert_eq!(Scroll { touchpad_pans: true, ..Scroll::MOUSE }.gestures(&precise), [Gesture::Pan(0.0, 10.0)]);
    }


    #[test]
    fn the_zoom_speed_settings_pick_the_constant_or_the_accelerating_controller() {
        assert_eq!(ZoomController::from_settings(false, false, 4), ZoomController::Constant(0.004));
        assert_eq!(ZoomController::from_settings(false, true, 3), ZoomController::Accelerating(3.0));
        let slow = ZoomController::Constant(0.001);
        let fast = ZoomController::Constant(0.01);
        assert!((slow.scale_for_rotation(120, None) - 1.1).abs() < 1e-12, "a notch is 120 and the rotation is clamped to 100");
        assert!((fast.scale_for_rotation(50, None) - 1.5).abs() < 1e-12);
        assert!((fast.scale_for_rotation(-50, None) - 1.0 / 1.5).abs() < 1e-12, "zooming out by the same rotation is the exact reciprocal");
        let accelerating = ZoomController::Accelerating(5.0);
        assert_eq!(accelerating.scale_for_rotation(120, None), 1.05);
        assert_eq!(accelerating.scale_for_rotation(-120, Some((100, false))), 1.0 / 2.05);
        assert_eq!(accelerating.scale_for_rotation(120, Some((100, false))), 1.05, "a reversal restarts the acceleration");
        assert_eq!(accelerating.scale_for_rotation(120, Some((600, true))), 1.05, "a pause restarts the acceleration");
        assert_eq!(ZoomController::Accelerating(1.0).scale_for_rotation(120, Some((100, true))), 1.05, "the step never falls under the minimum");
    }

    fn steady(gain: f64) -> Scroll {
        Scroll { steady: Some(gain), ..Scroll::MOUSE }
    }

    #[test]
    fn a_steady_wheel_zooms_in_proportion_to_the_points_and_the_zoom_speed_gain() {
        let line = STEP_POINTS as f32;
        assert_eq!(steady(1.0).gestures(&wheel(-line, Mods::default())), [Gesture::ZoomSteps(-1.0)]);
        assert_eq!(steady(1.0).gestures(&wheel(line / 4.0, Mods::default())), [Gesture::ZoomSteps(0.25)], "no clamp and no rounding");
        assert_eq!(steady(2.0).gestures(&wheel(-line, Mods::default())), [Gesture::ZoomSteps(-2.0)]);
        assert_eq!(Scroll { reverse_zoom: true, ..steady(1.0) }.gestures(&wheel(line, Mods::default())), [Gesture::ZoomSteps(-1.0)]);
        assert_eq!(Scroll { zoom_modifier: CONTROL, ..steady(1.0) }.gestures(&wheel(line, Mods { ctrl: true, ..Mods::default() })), [Gesture::ZoomSteps(1.0)]);
    }

    #[test]
    fn a_steady_zoom_drops_the_horizontal_drift_but_the_pan_gestures_keep_it() {
        let drifting = |dx: f32, dy: f32, mods: Mods| WheelEvent::new(dx, dy).mods(mods);
        let scroll = Scroll { horizontal_pan: true, ..steady(1.0) };
        assert_eq!(scroll.gestures(&drifting(7.0, 40.0, Mods::default())).len(), 1, "a zoom has no pan beside it");
        let panning = Scroll { zoom_modifier: CONTROL, ..scroll };
        assert_eq!(panning.gestures(&drifting(7.0, 40.0, Mods::default())), [Gesture::Pan(7.0, 0.0), Gesture::Pan(0.0, 40.0)]);
        assert_eq!(scroll.gestures(&drifting(7.0, 40.0, Mods { shift: true, ctrl: true, ..Mods::default() })), [Gesture::Pan(7.0, 0.0)], "two modifiers belong to the tools, and no zoom is made");
    }

    #[test]
    fn a_step_is_one_point_two_and_a_reverse_step_undoes_it() {
        assert!((steady_factor(1.0) - 1.2).abs() < 1e-15);
        assert!((steady_factor(-1.0) - 1.0 / 1.2).abs() < 1e-15);
        assert!((steady_factor(0.5) * steady_factor(0.5) - 1.2).abs() < 1e-15);
        assert!((steady_factor(2.7) * steady_factor(-2.7) - 1.0).abs() < 1e-15);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn a_steady_precise_scroll_pans_and_command_scroll_zooms_in_steps_on_macos() {
        let precise = |dx: f32, dy: f32, mods: Mods| WheelEvent::new(dx, dy).mods(mods).precise(true);
        let scroll = Scroll { touchpad_pans: true, horizontal_pan: true, ..steady(1.0) };
        assert_eq!(scroll.gestures(&precise(3.0, 10.0, Mods::default())), [Gesture::Pan(3.0, 10.0)]);
        assert_eq!(scroll.gestures(&precise(3.0, -40.0, Mods { cmd: true, ..Mods::default() })), [Gesture::ZoomSteps(-1.0)], "the sideways drift of the fingers is not a pan");
    }
}
