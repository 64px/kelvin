// Port of KiCad 10.0.8 pcbnew/tools/drawing_tool.cpp (DrawTable: the first corner and the cell grid that follows the
// cursor). The preview is the table that the engine commits: `Engine::table_preview` runs the builder of the command.

use kelvin_render::pcb::paint::{table_borders, textbox_polylines};
use rune::{El, LineCap, Shape, canvas};
use serde_json::{Value, json};

use super::draw::{Draw, halo_stroke, layer};
use super::draw_marks;
use super::measure::{dimension_label, units};
use super::{editor, screen};
use crate::shell::State;

pub fn args(grid: i64, d: &Draw) -> Option<Value> {
    let &start = d.points.first()?;
    Some(json!({ "start": [start.x, start.y], "end": [d.end.x, d.end.y], "grid": [grid, grid] }))
}

pub fn board_overlay(s: &State, d: &Draw, mut out: Vec<El>) -> Vec<El> {
    if d.cursor.is_none() {
        return out;
    }
    let Some((name, _)) = layer(s, d) else { return out };
    let Some(engine) = s.engine.as_ref() else { return out };
    let mut cache = d.table.borrow_mut();
    if cache.as_ref().is_none_or(|(cached, _)| *cached != name) {
        let args = json!({ "layer": name, "at": [0, 0] });
        *cache = engine.board_table_preview(d.kind().command(), &args).ok().map(|table| (name, table));
    }
    let Some((_, table)) = cache.as_ref() else { return out };
    let Some(first) = table.cells.first().map(|cell| cell.textbox.shape.start) else { return out };
    let shift = d.end - first;
    let scale = super::canvas(s).points_per_nm as f32;
    let to_screen = |p: kelvin_engine::geom::V2| screen(s, editor(s).mirror(s, p + shift));
    let ink = rune::Color { a: 0.9, ..s.layer_color(s.doc.active_layer) };
    let mut shape = Shape::new();
    for (a, b, stroke) in table_borders(table) {
        shape = shape.line(to_screen(a), to_screen(b), draw_marks::stroke(stroke.width as f32, scale), LineCap::Butt, ink);
    }
    for cell in &table.cells {
        let (lines, pen) = textbox_polylines(&cell.textbox);
        let pen = draw_marks::stroke(pen as f32, scale);
        for line in lines {
            shape = shape.stroke_with(line.into_iter().map(to_screen).collect::<Vec<_>>(), false, pen, LineCap::Round, ink);
        }
    }
    out.push(canvas(shape).key("draw").pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)));
    if let Some(start) = d.points.first() {
        let cursor_start = to_screen(*start);
        let table_origin = to_screen(d.end);
        out.push(draw_marks::start_mark(s, table_origin));
        out.push(draw_marks::value_pill(s, "Cursor start".to_owned(), [cursor_start[0] + 10.0, cursor_start[1] - 26.0]));
        out.push(draw_marks::value_pill(s, "Table origin".to_owned(), [table_origin[0] + 10.0, table_origin[1] - 26.0]));
    }
    out
}

pub fn overlay(s: &State, d: &Draw, mut out: Vec<El>) -> Vec<El> {
    let Some((name, width)) = layer(s, d) else { return out };
    let Some(mut args) = args(s.grid(), d) else { return out };
    args["layer"] = json!(name);
    let Some(engine) = s.engine.as_ref() else { return out };
    let Ok(table) = engine.table_preview(&args) else { return out };
    let c = &s.theme.c;
    let scale = super::canvas(s).points_per_nm as f32;
    let to_screen = |p: kelvin_engine::geom::V2| screen(s, editor(s).mirror(s, p));
    let halo = rune::Color { a: 0.7, ..c.ground };
    let ink = rune::Color { a: 0.8, ..s.layer_color(s.doc.active_layer) };
    let stroke = draw_marks::stroke(width as f32, scale);
    let mut shape = Shape::new();
    for cell in &table.cells {
        let (start, end) = (cell.textbox.shape.start, cell.textbox.shape.end);
        let corners = [start, kelvin_engine::geom::V2::new(end.x, start.y), end, kelvin_engine::geom::V2::new(start.x, end.y)].map(to_screen).to_vec();
        shape = shape.fill(corners.clone(), rune::Color { a: draw_marks::PREVIEW_FILL * 0.5, ..ink });
        shape = halo_stroke(shape, corners, true, stroke, ink, halo);
    }
    out.push(canvas(shape).key("draw").pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)));
    if let Some(first) = d.points.first() {
        let wide = dimension_label("", f64::from((d.end.x - first.x).abs()), units(s), true);
        let tall = dimension_label("", f64::from((d.end.y - first.y).abs()), units(s), true);
        let at = to_screen(d.end);
        let origin = to_screen(*first);
        out.push(draw_marks::start_mark(s, origin));
        out.push(draw_marks::value_pill(s, "Table origin".to_owned(), [origin[0] + 10.0, origin[1] - 26.0]));
        out.push(draw_marks::value_pill(s, "Cursor start".to_owned(), [at[0] + 10.0, at[1] - 26.0]));
        out.push(draw_marks::value_pill(s, format!("{wide} \u{d7} {tall} \u{b7} {name}"), [at[0] + 10.0, at[1] + 10.0]));
    }
    out
}
