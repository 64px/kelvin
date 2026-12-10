// Port of KiCad 10.0.8 pcbnew/tools/board_editor_control.cpp BOARD_EDITOR_CONTROL::PlaceFootprint (a click opens the footprint chooser, the chosen footprint follows the cursor on the front side at orientation 0 with no nets, a click places it as one "Place Footprint" step and the tool waits for the next click, Esc puts a footprint back and a second Esc ends the tool).

use kelvin_engine::geom::V2;
use kelvin_engine::pcb::trigo::{EdaAngle, rotate_point_about};
use rune::{Drag, Mods, Phase, Shape, TextEdit, canvas};
use serde_json::Value;

use super::super::keymap::Action;
use super::super::{State, View};
use super::grid::{self, Snapper};
use super::select::DRAG_SLOP;
use super::{Active, editor, screen, world};

pub struct PlaceFootprint;

pub fn action(s: &mut State, a: Action) -> bool {
    if a != Action::PlaceFootprint {
        return false;
    }
    start(s);
    true
}

pub fn start(s: &mut State) {
    if s.ui.view != View::Board || s.engine.is_none() {
        return;
    }
    super::selection_tool(s);
    s.set_selection(Default::default());
    wait(s);
    super::super::chooser::open_footprints(s);
}

pub fn wait(s: &mut State) {
    s.tools.active = Some(Active::PlaceFootprint(PlaceFootprint));
}

pub fn primary(s: &mut State, d: &Drag) {
    if matches!(d.phase, Phase::Up) && !d.cancelled() && d.dx.hypot(d.dy) <= DRAG_SLOP {
        s.ui.pointer = Some([d.x, d.y]);
        super::super::chooser::open_footprints(s);
    }
}

pub fn chosen(s: &mut State, lib_id: String) {
    let at = match s.ui.pointer.or(s.ui.pointer_held) {
        Some(point) => world(s, point),
        None => {
            let [x, y] = s.canvases[super::super::BOARD].center;
            V2::new(x as i32, y as i32)
        }
    };
    let (at, _) = grid::best_snap(s, at, Mods::default(), &mut Snapper::default(), &|_| true);
    if !super::edit::start_placing(s, lib_id, at) {
        wait(s);
    }
}

pub fn placing_status(s: &State) -> String {
    let name = s.keymap.binding(Action::PlaceFootprint).name.trim_end_matches("...").to_owned();
    format!("{name} · click to place · Esc puts it back")
}

pub fn status(s: &State) -> String {
    let name = s.keymap.binding(Action::PlaceFootprint).name.trim_end_matches("...").to_owned();
    format!("{name} · click to choose a footprint · Esc ends")
}

pub fn scene(s: &mut State, state: &str) {
    s.ui.view = View::Board;
    if state == "recent" {
        s.tools.footprint_history = ["Resistor_SMD:R_0603_1608Metric", "Capacitor_SMD:C_0805_2012Metric"].map(str::to_owned).to_vec();
    }
    start(s);
    if state == "recent" || state == "unselected" {
        return;
    }
    if state == "browse" {
        super::super::chooser::browse_scene(s, "Resistor_SMD");
        return;
    }
    if let Some(chooser) = s.chooser.as_mut() {
        chooser.filter = TextEdit::new(if state == "chooser3d" { "TO-92_Inline" } else { "r_0603" });
    }
    super::super::chooser::search_again(s);
    if state == "chooser3d" {
        super::super::chooser::show_3d(s, true);
    }
    if state == "follow" {
        let [x, y] = s.canvases[super::super::BOARD].center;
        s.ui.pointer = Some(screen(s, V2::new(x as i32, y as i32)));
        super::super::chooser::pick(s, None);
    }
}

const ARRAY_GHOST_MAX: usize = 1000;

fn array_offsets(s: &State, lo: V2, hi: V2) -> Vec<V2> {
    let Some(form) = s.palette.form.as_ref() else { return Vec::new() };
    let values = form.values();
    let text = |name: &str| values.get(name).and_then(Value::as_str).unwrap_or_default().to_owned();
    let int = |name: &str| values.get(name).and_then(Value::as_i64);
    let number = |name: &str| values.get(name).and_then(Value::as_f64).unwrap_or(0.0);
    if text("kind") == "circular" {
        let (Some(count), Some(centre_x), Some(centre_y)) = (int("count"), int("centre_x"), int("centre_y")) else { return Vec::new() };
        if count < 1 {
            return Vec::new();
        }
        let full = values.get("full_circle") == Some(&Value::Bool(true));
        let centre = V2::new(centre_x as i32, centre_y as i32);
        let pos = V2::new(((i64::from(lo.x) + i64::from(hi.x)) / 2) as i32, ((i64::from(lo.y) + i64::from(hi.y)) / 2) as i32);
        let mut offsets = Vec::new();
        for n in 0..count.min(ARRAY_GHOST_MAX as i64) {
            let mut step = if full { 360.0 * n as f64 / count as f64 } else { number("angle") * n as f64 };
            step += number("angle_offset");
            if text("direction") != "clockwise" {
                step = -step;
            }
            let moved = rotate_point_about(pos, centre, EdaAngle(step));
            let off = moved - pos;
            if off != V2::ZERO {
                offsets.push(off);
            }
        }
        return offsets;
    }
    let (Some(nx), Some(ny)) = (int("nx"), int("ny")) else { return Vec::new() };
    if nx < 1 || ny < 1 || nx > 1000 || ny > 1000 {
        return Vec::new();
    }
    let value = |name: &str| int(name).unwrap_or(0);
    let (dx, dy, ox, oy) = (value("dx"), value("dy"), value("offset_x"), value("offset_y"));
    let stagger = value("stagger");
    let stagger_rows = text("stagger_along") != "columns";
    let centred = text("position") != "in_place";
    let half = if centred {
        (((nx - 1) * dx + (ny - 1) * ox) as f64 / 2.0).round() as i64,
        (((ny - 1) * dy + (nx - 1) * oy) as f64 / 2.0).round() as i64,
    } else {
        (0, 0)
    };
    let mut offsets = Vec::new();
    for n in 0..nx * ny {
        if offsets.len() >= ARRAY_GHOST_MAX {
            break;
        }
        let (x, y) = (n % nx, n / nx);
        let mut point = (x * dx + y * ox, y * dy + x * oy);
        if stagger.abs() > 1 {
            let period = stagger.abs();
            let index = (if stagger_rows { y } else { x }) % period;
            let delta = if stagger_rows { (dx, oy) } else { (ox, dy) };
            let factor = index as f64 * stagger.signum() as f64 / period as f64;
            point.0 += (delta.0 as f64 * factor) as i64;
            point.1 += (delta.1 as f64 * factor) as i64;
        }
        let off = V2::new((point.0 - half.0) as i32, (point.1 - half.1) as i32);
        if off != V2::ZERO {
            offsets.push(off);
        }
    }
    offsets
}

pub fn array_overlay(s: &State) -> Vec<rune::El> {
    if s.ui.view != View::Board {
        return Vec::new();
    }
    let Some((lo, hi)) = s.selection_bounds() else { return Vec::new() };
    let offsets = array_offsets(s, lo, hi);
    if offsets.is_empty() {
        return Vec::new();
    }
    let c = &s.theme.c;
    let to_screen = |p: V2| screen(s, editor(s).mirror(s, p));
    let ink = rune::Color { a: 0.9, ..c.accent };
    let mut shape = Shape::new();
    for off in offsets {
        let corners = [lo + off, V2::new(hi.x + off.x, lo.y + off.y), hi + off, V2::new(lo.x + off.x, hi.y + off.y)].map(to_screen).to_vec();
        shape = shape.fill(corners.clone(), rune::Color { a: 0.1, ..c.accent });
        shape = super::draw_marks::dashed(shape, &corners, true, 1.5, ink);
    }
    vec![canvas(shape).key("array-ghost").pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))]
}

#[cfg(test)]
mod tests {
    use super::*;
    use kelvin_engine::pcb::footprint::Footprint;

    fn footprints(s: &State) -> Vec<Footprint> {
        s.engine.as_ref().unwrap().design().pcb().footprints.iter().map(|footprint| Footprint::clone(footprint)).collect()
    }

    #[test]
    fn a_click_places_the_chosen_footprint_in_one_undo_step_and_escape_puts_one_back() {
        let path = std::path::Path::new(crate::test_ref::demo("pic_programmer/pic_programmer.kicad_pro"));
        let mut s = State::blank();
        s.install(crate::shell::open::open(path, s.look(), None).unwrap());
        s.ui.view = View::Board;
        let before = footprints(&s).len();
        s.run(Action::PlaceFootprint);
        assert!(s.chooser.as_ref().is_some_and(|chooser| chooser.footprints), "the tool opens the footprint chooser");
        s.chooser.as_mut().unwrap().filter = TextEdit::new("r_0603");
        super::super::super::chooser::search_again(&mut s);
        let hit = s.chooser.as_ref().unwrap().hit().map(|hit| hit.lib_id.clone()).expect("the stock libraries hold R_0603");
        super::super::super::chooser::pick(&mut s, None);
        assert!(s.chooser.is_none() && super::super::moving(&s), "the chosen footprint follows the cursor");
        assert_eq!(footprints(&s).len(), before + 1);
        s.tools.active = None;
        s.history_apply(false).unwrap();
        s.run(Action::PlaceFootprint);
        s.chooser = None;
        s.ui.pointer = Some([700.0, 400.0]);
        chosen(&mut s, hit);
        let placed = footprints(&s).len();
        super::super::cancel(&mut s);
        assert_eq!(footprints(&s).len(), placed - 1, "Esc puts the footprint back");
        assert!(matches!(s.tools.active, Some(Active::PlaceFootprint(_))), "the tool waits for a click");
        let hit = "Resistor_SMD:R_0603_1608Metric".to_owned();
        chosen(&mut s, hit);
        let before = footprints(&s).len();
        let point = s.ui.pointer.unwrap();
        super::super::edit::moved(&mut s, [point[0] + 60.0, point[1] + 30.0], Mods::default());
        super::super::edit::commit(&mut s);
        assert_eq!(footprints(&s).len(), before, "the click places the footprint once");
        assert!(matches!(s.tools.active, Some(Active::PlaceFootprint(_))), "the tool waits for the next click");
        s.history_apply(false).unwrap();
        assert_eq!(footprints(&s).len(), before - 1, "one undo step");
    }
}
