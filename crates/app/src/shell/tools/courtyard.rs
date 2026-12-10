// Port of KiCad 10.0.8 pcbnew/drc/drc_interactive_courtyard_clearance.cpp (UpdateConflicts: the courtyards in conflict are
// shaded while footprints move) and of the LAYER_CONFLICTS_SHADOW part of pcbnew/pcb_painter.cpp, over the engine query
// pcb.courtyard_conflicts.

use std::cell::Cell;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use kelvin_engine::core::Conflict;
use kelvin_engine::geom::V2;
use kelvin_engine::kiid::Kiid;
use kelvin_engine::settings::layer_ids::LAYER_CONFLICTS_SHADOW;
use rune::{El, LineCap, Shape, Tx, canvas};

use super::super::{BOARD, State, View};
use super::measure::{dimension_label, units};
use super::{editor, screen};

#[derive(Default)]
pub struct Build {
    wanted: Cell<bool>,
    landed: Arc<AtomicBool>,
}

fn conflicts_of(s: &State, ids: &[Kiid], offset: (i64, i64), highlight_moved: bool) -> Vec<Conflict> {
    if s.ui.view != View::Board || !s.ui.pcbnew.editing_show_courtyard_collisions {
        return Vec::new();
    }
    let Some(engine) = s.engine.as_ref() else { return Vec::new() };
    let Some((_, board)) = engine.design().board.as_ref() else { return Vec::new() };
    let footprints: Vec<Kiid> = ids.iter().filter(|id| board.footprints.iter().any(|footprint| footprint.uuid == **id)).copied().collect();
    if footprints.is_empty() {
        return Vec::new();
    }
    let (landed, waker) = (s.tools.courtyards.landed.clone(), s.waker.clone());
    let built = move || {
        landed.store(true, Ordering::Release);
        if let Some(waker) = waker {
            waker();
        }
    };
    let found = engine.courtyard_conflicts_without_waiting(&footprints, V2::new(offset.0 as i32, offset.1 as i32), highlight_moved, built);
    s.tools.courtyards.wanted.set(found.is_none());
    let Some(Ok(conflicts)) = found else { return Vec::new() };
    conflicts
}

pub fn shades(s: &State, ids: &[Kiid], offset: (i64, i64), highlight_moved: bool) -> Vec<Vec<V2>> {
    conflicts_of(s, ids, offset, highlight_moved).into_iter().flat_map(|conflict| conflict.outlines).collect()
}

pub fn conflict_label(s: &State, ids: &[Kiid], offset: (i64, i64)) -> Option<String> {
    let conflicts = conflicts_of(s, ids, offset, true);
    let conflict = conflicts.first()?;
    let board = s.engine.as_ref()?.design().board.as_ref().map(|(_, board)| &**board)?;
    let other = board.footprints.iter().find(|footprint| footprint.uuid == conflict.item)?;
    let moving = board.footprints.iter().find(|footprint| ids.contains(&footprint.uuid))?;
    let (mut lo, mut hi) = (V2::new(i32::MAX, i32::MAX), V2::new(i32::MIN, i32::MIN));
    for outline in &conflict.outlines {
        for point in outline {
            lo.x = lo.x.min(point.x);
            lo.y = lo.y.min(point.y);
            hi.x = hi.x.max(point.x);
            hi.y = hi.y.max(point.y);
        }
    }
    if hi.x < lo.x || hi.y < lo.y {
        return None;
    }
    let moving_at = V2::new(moving.pos.x + offset.0 as i32, moving.pos.y + offset.1 as i32);
    let (distance, dir) = if hi.x - lo.x <= hi.y - lo.y {
        (hi.x - lo.x, if moving_at.x >= other.pos.x { "right" } else { "left" })
    } else {
        (hi.y - lo.y, if moving_at.y >= other.pos.y { "down" } else { "up" })
    };
    let reference = other.reference();
    let name = if reference.is_empty() { "another footprint".to_owned() } else { reference.to_owned() };
    let shown = dimension_label("", f64::from(distance) * editor(s).nm_per_iu(), units(s), true);
    Some(format!("Overlapping {name} courtyard by {shown} \u{2014} move {dir} to clear"))
}

pub fn warm(s: &State) {
    if s.ui.view == View::Board && s.ui.pcbnew.editing_show_courtyard_collisions
        && let Some(engine) = s.engine.as_ref()
    {
        engine.warm_courtyards();
    }
}

pub fn landed(s: &State) -> bool {
    s.tools.courtyards.landed.swap(false, Ordering::AcqRel) && s.tools.courtyards.wanted.get()
}

fn inside(pts: &[[f32; 2]], p: [f32; 2]) -> bool {
    let mut inside = false;
    let mut j = pts.len() - 1;
    for i in 0..pts.len() {
        let (xi, yi) = (pts[i][0], pts[i][1]);
        let (xj, yj) = (pts[j][0], pts[j][1]);
        if (yi > p[1]) != (yj > p[1]) && p[0] < (xj - xi) * (p[1] - yi) / (yj - yi) + xi {
            inside = !inside;
        }
        j = i;
    }
    inside
}

fn hatch(mut shape: Shape, pts: &[[f32; 2]], color: rune::Color) -> Shape {
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for p in pts {
        min_x = min_x.min(p[0]);
        min_y = min_y.min(p[1]);
        max_x = max_x.max(p[0]);
        max_y = max_y.max(p[1]);
    }
    let mut y = min_y + 4.0;
    while y < max_y {
        let mut x = min_x;
        let mut run: Option<[f32; 2]> = None;
        while x <= max_x {
            if inside(pts, [x, y]) {
                if run.is_none() {
                    run = Some([x, y]);
                }
            } else if let Some(a) = run.take() {
                shape = shape.line(a, [x - 4.0, y], 1.0, LineCap::Round, color);
            }
            x += 4.0;
        }
        if let Some(a) = run {
            shape = shape.line(a, [max_x, y], 1.0, LineCap::Round, color);
        }
        y += 8.0;
    }
    shape
}

pub fn overlay(s: &State, shades: &[Vec<V2>]) -> Vec<El> {
    let Some(color) = s.element_color(LAYER_CONFLICTS_SHADOW).filter(|_| !shades.is_empty()) else { return Vec::new() };
    let fill = rune::Color { a: 0.18, ..color };
    let ink = rune::Color { a: 0.95, ..color };
    let mut shape = Shape::new();
    for outline in shades {
        if outline.len() < 3 {
            continue;
        }
        let pts: Vec<[f32; 2]> = outline.iter().map(|&point| screen(s, editor(s).mirror(s, point))).collect();
        shape = shape.fill(pts.clone(), fill);
        shape = hatch(shape, &pts, ink);
        shape = super::draw_marks::dashed(shape, &pts, true, 1.5, ink);
    }
    vec![canvas(shape).key("courtyard-conflicts").pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))]
}

pub fn conflicting_pair(s: &State) -> Option<(Kiid, V2, V2)> {
    let engine = s.engine.as_ref()?;
    let footprints = &engine.design().pcb().footprints;
    let conflicts = |moving: Kiid, offset: V2| engine.courtyard_conflicts(&[moving], offset, false).is_ok_and(|found| !found.is_empty());
    let candidates: Vec<_> = footprints.iter().take(12).collect();
    candidates.iter().find_map(|a| candidates.iter().find(|b| a.uuid != b.uuid && conflicts(a.uuid, b.pos - a.pos)).map(|b| (a.uuid, a.pos, b.pos)))
}

pub fn scene(s: &mut State) {
    s.ui.view = View::Board;
    let Some((moving, from, onto)) = conflicting_pair(s) else { return };
    s.set_selection(std::iter::once(moving).collect());
    let reach = f64::from((onto.x - from.x).abs().max((onto.y - from.y).abs()).max(6_000_000));
    s.canvases[BOARD].jump_to(([f64::from(from.x + onto.x) / 2.0, f64::from(from.y + onto.y) / 2.0], 300.0 / reach));
    s.ui.pointer = Some(screen(s, from));
    super::start_move(s);
    let target = screen(s, onto);
    super::moved(s, target, &mut Tx::default());
}
