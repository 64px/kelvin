use kelvin_engine::geom::V2;
use serde_json::json;

use super::{Active, State, at, editor, route, step, world};

pub fn tour_head_at(s: &State, target: V2) -> bool {
    let Some(Active::Route(r)) = &s.tools.active else { return false };
    r.routing && r.hud.meter().is_some_and(|meter| (i64::from(meter.head_end.x) - i64::from(target.x)).abs().max((i64::from(meter.head_end.y) - i64::from(target.y)).abs()) < 50_000)
}

pub fn tour_move_to(s: &mut State, target: V2) -> bool {
    let cursor = editor(s).mirror(s, target);
    let Some(r) = route(s).filter(|r| r.routing) else { return false };
    r.cursor = Some((cursor, None));
    step(s, "route.move", json!({ "at": at(s, cursor) }))
}

pub fn tour_fix_at(s: &mut State, target: V2) -> bool {
    let cursor = editor(s).mirror(s, target);
    route(s).is_some_and(|r| r.routing) && step(s, "route.fix", json!({ "at": at(s, cursor) }))
}

const TOUR_PAD_REACH: i64 = 800_000;

pub(super) fn off_tour_pad(s: &mut State, point: [f32; 2]) -> bool {
    let Some((pad, note)) = s.tour_route_goal() else { return false };
    let at = editor(s).mirror(s, world(s, point));
    let (dx, dy) = (i64::from(at.x) - i64::from(pad.x), i64::from(at.y) - i64::from(pad.y));
    let off = dx * dx + dy * dy > TOUR_PAD_REACH * TOUR_PAD_REACH;
    if off {
        s.tour_slip(note, at);
    }
    off
}
