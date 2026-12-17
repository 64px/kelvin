use rune::{El, Icon, row};

use crate::shell::frame;
use crate::shell::icons;
use crate::shell::keymap::Action;
use crate::shell::view_strip::Group;
use crate::shell::{State, View};
use crate::theme::space;

pub const GROUPS: [Group; 9] = [
    &[Action::V3dReload, Action::V3dCopyToClipboard, Action::V3dToggleRaytracing],
    &[Action::ZoomRedraw, Action::V3dZoomInCenter, Action::V3dZoomOutCenter, Action::ZoomFit],
    &[Action::V3dRotateXcw, Action::V3dRotateXccw],
    &[Action::V3dRotateYcw, Action::V3dRotateYccw],
    &[Action::V3dRotateZcw, Action::V3dRotateZccw],
    &[Action::V3dFlip],
    &[Action::V3dMoveLeft, Action::V3dMoveRight, Action::V3dMoveUp, Action::V3dMoveDown],
    &[Action::V3dToggleOrtho],
    &[Action::V3dShowLayersManager],
];

pub(super) fn glyph(action: Action) -> Option<&'static Icon> {
    match action {
        Action::V3dReload => Some(&icons::REFRESH),
        Action::V3dCopyToClipboard => Some(&icons::COPY),
        Action::V3dToggleRaytracing => Some(&icons::RAYS),
        Action::ZoomRedraw => Some(&icons::REDRAW),
        Action::V3dZoomInCenter => Some(&icons::PLUS),
        Action::V3dZoomOutCenter => Some(&icons::MIXED),
        Action::ZoomFit => Some(&icons::ZOOM_FIT),
        Action::V3dRotateXcw => Some(&icons::ROTATE_X_CW),
        Action::V3dRotateXccw => Some(&icons::ROTATE_X_CCW),
        Action::V3dRotateYcw => Some(&icons::ROTATE_Y_CW),
        Action::V3dRotateYccw => Some(&icons::ROTATE_Y_CCW),
        Action::V3dRotateZcw => Some(&icons::ROTATE_Z_CW),
        Action::V3dRotateZccw => Some(&icons::ROTATE_Z_CCW),
        Action::V3dFlip => Some(&icons::FLIP),
        Action::V3dMoveLeft => Some(&icons::MOVE_LEFT),
        Action::V3dMoveRight => Some(&icons::MOVE_RIGHT),
        Action::V3dMoveUp => Some(&icons::MOVE_UP),
        Action::V3dMoveDown => Some(&icons::MOVE_DOWN),
        Action::V3dToggleOrtho => Some(&icons::PACKAGE),
        _ => Some(&icons::LAYERS),
    }
}

pub fn row_of(s: &State, frame: &frame::Frame) -> Option<El> {
    if s.ui.view != View::Board3d || s.engine.as_ref()?.design().board.is_none() {
        return None;
    }
    let [_, _, width, height] = frame.focus_rect(s);
    let clearance = super::studio::navigator_clearance(&s.viewer3d, (height * s.viewer3d.scale).round() as i32);
    let centered = width - 2.0 * clearance;
    let narrow = centered < 120.0;
    let (left, right) = if narrow { (clearance, space::EDGE) } else { (0.0, 0.0) };
    let room = if narrow { width - left - right } else { centered };
    let strip = super::look_bar::look_bar(s, room);
    let place = row().key("viewer3d-tools-row").justify_center().child(strip);
    Some(frame.pin_in_focus(s, place, None, Some(right), Some(frame::PALETTE_BOTTOM), Some(left)))
}
