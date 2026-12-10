// Port of KiCad 10.0.8 eeschema/tools/sch_tool_base.h and pcbnew/tools/pcb_control.cpp (SCH_TOOL_BASE::InteractiveDelete and PCB_CONTROL::InteractiveDelete: a picker that deletes the one item under each click, until Escape).

use rune::{Drag, Phase};

use super::select::{self, ACCURACY_PIXELS, Modifiers};
use super::{Active, clarify, editor, per_point, world};
use crate::shell::keymap::Action;
use crate::shell::State;

pub fn start(s: &mut State) {
    if super::refused_while_autorouting(s) {
        return;
    }
    if super::editing(s) {
        super::end_active(s);
        s.tools.select.cancel();
        s.set_selection(Default::default());
        s.tools.active = Some(Active::Delete);
    }
}

pub fn primary(s: &mut State, d: &Drag) {
    if matches!(d.phase, Phase::Up) && !d.cancelled() && d.dx.hypot(d.dy) <= select::DRAG_SLOP {
        if s.tools.select.clarify.take().is_some() {
            s.emphasize();
        } else {
            delete_at(s, [d.x, d.y]);
        }
    }
}

pub fn delete_at(s: &mut State, point: [f32; 2]) -> bool {
    let at = world(s, point);
    let picked = editor(s).point(s, at, ACCURACY_PIXELS * per_point(s), Modifiers::default());
    match picked.kept.len() {
        0 => false,
        1 => {
            s.set_selection([picked.kept[0].id].into_iter().collect());
            s.run(Action::Delete);
            true
        }
        _ => {
            s.tools.select.clarify = Some(clarify::Menu::deleting(point, picked, Modifiers::default()));
            true
        }
    }
}
