use super::super::feedback::Kind;
use super::super::keymap::Action;
use rune::{Key, KeyEvent, Tx};

use super::super::{State, modal_open};

fn permits(a: Action) -> bool {
    matches!(
        a,
        Action::Palette
            | Action::ToggleChecks
            | Action::RunDrc
            | Action::CancelCheck
            | Action::PrevMarker
            | Action::NextMarker
            | Action::ViewBoard
            | Action::ViewSchematic
            | Action::ClearSelection
            | Action::UnselectAll
            | Action::SelectionTool
            | Action::Undo
            | Action::Redo
            | Action::ZoomSelection
            | Action::ZoomIn
            | Action::ZoomOut
            | Action::ZoomRedraw
            | Action::PanUp
            | Action::PanDown
            | Action::PanLeft
            | Action::PanRight
            | Action::CursorStep(..)
            | Action::CursorClick
            | Action::RouteSingleTrack
            | Action::RouteCancelItem
            | Action::RouteUndoSegment
            | Action::RouteSwitchPosture
            | Action::RouteCornerNext
            | Action::RouteCorner45
            | Action::RouteCorner90
            | Action::RouteCornerArc45
            | Action::RouteCornerArc90
            | Action::RouteModeShove
            | Action::RouteModeWalkaround
            | Action::RouteModeHighlight
            | Action::RouteModeCycle
    )
}

impl State {
    pub(in crate::shell) fn tour_refuses(&mut self, a: Action) -> bool {
        if self.tour.is_none() {
            return false;
        }
        if matches!(a, Action::ZoomFit | Action::ZoomFitObjects) {
            self.tour_refit();
            return true;
        }
        if permits(a) {
            return false;
        }
        let words = match self.keymap.binds.iter().find(|bind| bind.action == a) {
            Some(bind) => format!("Leave the tour to {}.", self.tr(&bind.name)),
            None => "Leave the tour to do that.".to_owned(),
        };
        self.say(Kind::Info, "Practice board", words);
        true
    }
}

impl State {
    pub(in crate::shell) fn tour_escapes(&mut self, ev: &KeyEvent, tx: &Tx) -> bool {
        let at_root = ev.key == Key::Escape
            && self.tour.is_some()
            && !modal_open(self)
            && !self.confirm.is_open()
            && !self.ui.palette_open
            && !self.ui.feedback.history_open
            && self.tools.active.is_none()
            && self.selected.is_empty()
            && tx.focused().is_none_or(|key| key.starts_with("canvas") || key.starts_with("tour-"));
        if at_root {
            self.leave_tour();
        }
        at_root
    }
}
