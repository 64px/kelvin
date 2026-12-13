use rune::{Cursor, El, col, el, icon, row, text};
use rune_kit::glyphs;

use crate::theme::{Colors, motion, radius, step, stroke, text as ty};

const CONTROL_H: f32 = 36.0;
const TICK: f32 = 16.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Weight {
    Primary,
    Secondary,
    Quiet,
}

pub fn button(c: &Colors, key: &str, label: impl Into<String>, weight: Weight, enabled: bool) -> El {
    let label = label.into();
    let (fill, ink, over, down) = match weight {
        Weight::Primary => (c.primary_fill, c.primary_ink, c.ground.alpha(0.1), c.ground.alpha(0.18)),
        Weight::Secondary => (c.raised, c.ink, c.hover, c.pressed),
        Weight::Quiet => (rune::Color::TRANSPARENT, c.ink_muted, c.hover, c.pressed),
    };
    let face = row()
        .key(key.to_owned())
        .h(CONTROL_H)
        .px(step::S4)
        .gap(step::S2)
        .items_center()
        .justify_center()
        .radius(radius::CONTROL)
        .fill(fill)
        .role("button")
        .label(label.clone())
        .focus_ring(2.0, 2.0, c.accent)
        .child(text(label).font(ty::BODY_MEDIUM).color(ink));
    let face = if weight == Weight::Secondary { face.border(0.5, c.edge).shadow(1.0, 2.0, c.shadow.alpha(0.07)) } else { face };
    if enabled {
        face.hover(over).press(down).press_scale(motion::PRESS_SCALE).motion(motion::FAST).cursor(Cursor::Pointer)
    } else {
        face.group_opacity(motion::DISABLED_OPACITY, motion::DISABLED_OPACITY).disabled(true)
    }
}

pub fn panel(c: &Colors) -> El {
    col().radius(radius::PANEL).fill(c.raised).border(0.5, c.edge).clip_rounded(radius::PANEL)
}

pub fn section(c: &Colors, label: impl Into<String>) -> El {
    text(label.into()).font(ty::LABEL_STRONG).color(c.ink_muted)
}

pub fn note(c: &Colors, words: impl Into<String>) -> El {
    text(words.into()).font(ty::LABEL).color(c.ink_muted).wrap().min_w(0.0)
}

pub fn tick(c: &Colors, key: String, label: String, on: bool) -> El {
    let mark = el().size(TICK, TICK).radius(radius::CHECK).center();
    let mark = if on { mark.fill(c.primary_fill).child(icon(&glyphs::CHECK_SMALL, step::S3).color(c.primary_ink)) } else { mark.border(stroke::RING, c.ink.alpha(0.28)) };
    el().key(key)
        .size(step::S6, step::S6)
        .center()
        .radius(radius::KEYCAP)
        .role("checkbox")
        .label(label)
        .checked(on)
        .press_scale(motion::PRESS_SCALE)
        .motion(motion::FAST)
        .cursor(Cursor::Pointer)
        .focus_ring(2.0, 0.0, c.accent)
        .child(mark)
}
