use rune::{Cursor, Drag, El, Key, LineCap, Phase, Shape, canvas, el, row, text};

use crate::shell::State;
use crate::theme::{radius, space, step, text as ty};

pub(super) fn preview(s: &State) -> El {
    let c = &s.theme.c;
    let degrees = f32::from(s.whats_new_held.angle);
    let polar = |r: f32, a: f32| {
        let (sin, cos) = a.to_radians().sin_cos();
        [96.0 + r * cos, 80.0 - r * sin]
    };
    let mut shape = Shape::new();
    for tick in 0..120 {
        let a = tick as f32 * 3.0;
        let major = tick % 10 == 0;
        let length = if major { 9.0 } else if tick % 5 == 0 { 6.0 } else { 3.0 };
        shape = shape.line(polar(74.0 - length, a), polar(74.0, a), 1.0, LineCap::Butt, if major { c.ink_muted } else { c.ink.alpha(0.28) });
    }
    let arc: Vec<_> = (0..=48).map(|i| polar(68.0, degrees * i as f32 / 48.0)).collect();
    shape = shape
        .stroke(arc, 3.0, c.accent)
        .stroke([polar(57.0, degrees), polar(81.0, degrees)], 1.5, c.accent)
        .stroke([polar(77.0, degrees), polar(78.0, degrees)], 6.0, c.accent);
    let (sin, cos) = degrees.to_radians().sin_cos();
    let xy = |x: f32, y: f32| [96.0 + x * cos + y * sin, 80.0 + y * cos - x * sin];
    let rect = |x: f32, y: f32| [xy(-x, -y), xy(x, -y), xy(x, y), xy(-x, y)];
    for side in [-1.0, 1.0] {
        for pin in 0..8 {
            let y = (pin as f32 - 3.5) * 8.0;
            shape = shape
                .line(xy(side * 23.0, y), xy(side * 40.0, y), 5.0, LineCap::Butt, c.accent)
                .line(xy(side * 21.0, y), xy(side * 34.0, y), 3.0, LineCap::Butt, c.ink)
                .line(xy(side * 25.0, y), xy(side * 30.0, y), 3.0, LineCap::Butt, c.ink_muted);
        }
    }
    shape = shape.fill(rect(24.0, 35.0), c.ink)
        .stroke_with(rect(21.5, 32.5), true, 0.75, LineCap::Round, c.panel.alpha(0.35))
        .stroke([xy(-15.0, -26.0), xy(-14.9, -26.0)], 5.0, c.panel);
    canvas(shape).key("preview-dial").size(192.0, 160.0).center()
        .role("slider").label("Rotation preview in degrees").range_value(f64::from(degrees), -180.0, 180.0)
        .focusable(true).cursor(Cursor::Grab).help("Drag to rotate or use the arrow keys")
        .on_drag(|s: &mut State, d: &mut Drag, tx| {
            tx.instant();
            if d.phase == Phase::Down {
                d.data = f32::from(s.whats_new_held.angle);
            }
            let (x, y) = (d.x - d.w / 2.0, d.h / 2.0 - d.y);
            if d.cancelled() {
                s.whats_new_held.angle = d.data as i16;
            } else if x.hypot(y) >= step::S3 {
                s.whats_new_held.angle = y.atan2(x).to_degrees().round() as i16;
            }
        })
        .on_key(|s: &mut State, event, tx| {
            let angle = &mut s.whats_new_held.angle;
            *angle = match event.key {
                Key::Left | Key::Down => (*angle - 1).max(-180),
                Key::Right | Key::Up => (*angle + 1).min(180),
                Key::Home => -180,
                Key::End => 180,
                _ => return false,
            };
            tx.instant();
            true
        })
        .child(text(format!("{degrees}°")).font(ty::MONO).color(c.panel).inert())
}

pub(super) fn presets(s: &State) -> El {
    let c = &s.theme.c;
    row().role("tablist").label("Preview angle").focus_group().padding(step::HALF).radius(radius::SEGMENTED).fill(c.active)
        .children([0, 15, 30, 45, 90].map(|angle| {
            let selected = s.whats_new_held.angle == angle;
            el().key(format!("preview-angle-{angle}")).size(40.0, space::FIELD_H)
                .role("tab").label(format!("Preview {angle} degrees")).focus_selected(selected)
                .radius(radius::SEGMENT).cursor(Cursor::Pointer)
                .fill(if selected { c.overlay } else { rune::Color::TRANSPARENT }).border(0.5, if selected { c.edge } else { rune::Color::TRANSPARENT }).hover(c.hover).press(c.pressed)
                .center().child(text(format!("{angle}°")).font(ty::LABEL_STRONG).color(c.ink))
                .on_press_tx(move |s: &mut State, tx| {
                    tx.instant();
                    s.whats_new_held.angle = angle;
                })
        }))
}
