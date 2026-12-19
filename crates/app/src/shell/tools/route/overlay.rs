use super::*;

fn color(s: &State, item: &PreviewItem, alpha: f32) -> Color {
    if item.collision {
        return s.theme.c.warning;
    }
    let c = match item.shape {
        PreviewShape::Via { .. } => s.theme.c.ink_muted,
        PreviewShape::Chain { .. } | PreviewShape::Solid { .. } => s.layer_color(LayerId(item.layer.0 as u8)),
    };
    Color { a: alpha, ..c }
}

fn circle(center: [f32; 2], radius: f32) -> Vec<[f32; 2]> {
    (0..32)
        .map(|k| {
            let a = k as f32 / 32.0 * std::f32::consts::TAU;
            [center[0] + radius * a.cos(), center[1] + radius * a.sin()]
        })
        .collect()
}

pub fn overlay(s: &State, r: &Route) -> Vec<El> {
    let c = &s.theme.c;
    let scale = super::super::canvas(s).points_per_nm as f32;
    let to_screen = |p: V2| screen(s, editor(s).mirror(s, p));
    let mut out = super::super::courtyard::overlay(s, &r.shades);
    out.extend(super::super::inline_drag::overlay(s, &r.dynamic_ratsnest));
    out.extend(grid::guides(s, &r.snapper));
    let discs = s.tour_pad_discs();
    match (r.cursor, s.tools.snapped.pointer(s).and_then(|at| s.tour_disc_at(at))) {
        (Some(_), Some((centre, radius))) if s.tour.is_some() => {
            let ring = Shape::new().stroke_with(circle(to_screen(centre), radius as f32 * scale + 2.0), true, 2.0, LineCap::Round, c.accent);
            out.push(canvas(ring).key("tour-rim").pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)));
        }
        (Some((_, Some(anchor))), _) => out.push(grid::marker(s, anchor)),
        _ => {}
    }
    if let Some(start) = r.start.filter(|_| r.routing && !r.dragging && s.tour.is_none()) {
        out.push(super::super::draw_marks::start_mark(s, to_screen(start)));
    }
    let routing = r.routing && !r.dragging;
    if routing {
        out.extend(route_hud::halos(s, &r.hud));
    }
    for (k, item) in r.bridge.iter().flat_map(|bridge| &bridge.items).chain(&r.preview.items).enumerate() {
        let shows_clearance = item.clearance > 0;
        match &item.shape {
            PreviewShape::Chain { points, width } => {
                let trimmed = if discs.is_empty() { points.clone() } else { crate::shell::tour::trim_into(points, &discs) };
                let points: Vec<[f32; 2]> = trimmed.iter().map(|&p| to_screen(p)).collect();
                if points.len() < 2 {
                    continue;
                }
                let mut shape = Shape::new();
                if shows_clearance {
                    shape = shape.stroke(points.clone(), (*width + 2 * item.clearance) as f32 * scale, color(s, item, 0.2));
                }
                shape = shape.stroke_with(points, false, (*width as f32 * scale).max(1.0), LineCap::Round, color(s, item, 0.8));
                out.push(canvas(shape).key(format!("route{k}")).pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)));
            }
            PreviewShape::Solid { outlines } => {
                let mut shape = Shape::new();
                for outline in outlines {
                    shape = shape.fill(outline.iter().map(|&p| to_screen(p)).collect::<Vec<_>>(), color(s, item, 0.8));
                }
                out.push(canvas(shape).key(format!("route{k}")).pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)));
            }
            PreviewShape::Via { center, diameter, drill } => {
                let p = to_screen(*center);
                let mut shape = Shape::new();
                if shows_clearance {
                    shape = shape.fill(circle(p, (*diameter / 2 + item.clearance) as f32 * scale), color(s, item, 0.2));
                }
                shape = shape.fill(circle(p, *diameter as f32 / 2.0 * scale), color(s, item, 0.8));
                shape = shape.fill(circle(p, *drill as f32 / 2.0 * scale), c.ground);
                out.push(canvas(shape).key(format!("route{k}")).pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)));
            }
        }
    }
    if let Some((cursor, _)) = r.cursor.filter(|_| routing) {
        out.extend(route_hud::card(s, &r.hud, cursor, &r.preview.items));
    }
    out
}
