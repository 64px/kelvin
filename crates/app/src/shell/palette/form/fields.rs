use rune::{Color, Cursor, El, col, el, icon, row, text};
use rune_kit::glyphs;

use super::{Field, Input, changed, chip, three_state_next};
use crate::shell::State;
use crate::theme::{Colors, motion, radius, space, text as ty};

pub(super) fn choice_field(field: &Field, index: usize, chosen: Option<usize>, inline: Option<(usize, El)>, c: &Colors) -> El {
    let required = field.def.required || !field.choice_labels.is_empty();
    let name = field.def.name;
    let chips = field.choices().iter().enumerate().map(|(i, value)| {
        let label = field.choice_labels.get(i).map_or_else(|| value.as_str().map_or_else(|| value.to_string(), str::to_owned), |l| l.clone());
        let chip = chip(format!("arg-{name}-{i}"), label, chosen == Some(i), c).on_press(move |s: &mut State| {
            if let Some(Input::Choice(chosen)) = s.palette.form.as_mut().map(|f| &mut f.fields[index].input) {
                *chosen = if *chosen == Some(i) && !required { None } else { Some(i) };
            }
            changed(s, name);
        });
        match &inline {
            Some((at, input)) if *at == i => row().gap(crate::theme::step::S1H).items_center().child(chip).child(input.clone()),
            _ => chip,
        }
    });
    row().role("radiogroup").label(field.label.clone()).flex_wrap().gap(crate::theme::step::S1H).children(chips)
}

pub(super) fn paper_list(field: &Field, index: usize, chosen: Option<usize>, c: &Colors) -> El {
    let count = field.choices().len();
    let half = count.div_ceil(2);
    let item = |i: usize| {
        let label = field.choice_labels.get(i).cloned().unwrap_or_default();
        let (name, dims) = label.split_once(" (").map_or((label.as_str(), ""), |(name, dims)| (name, dims.trim_end_matches(')')));
        let on = chosen == Some(i);
        row().key(format!("arg-paper-{i}"))
            .h(space::ROW_H)
            .w(181.0)
            .px(8.0)
            .gap(crate::theme::step::S1H)
            .items_center()
            .radius(radius::ROW)
            .fill(if on { c.active } else { Color::TRANSPARENT })
            .hover(c.hover).press(c.pressed)
            .cursor(Cursor::Pointer)
            .focusable(true)
            .role("radio")
            .checked(on)
            .label(name.to_owned())
            .motion(motion::FAST)
            .on_press(move |s: &mut State| {
                if let Some(Input::Choice(chosen)) = s.palette.form.as_mut().map(|f| &mut f.fields[index].input) {
                    *chosen = Some(i);
                }
                changed(s, "paper");
            })
            .child(el().w(16.0).children(on.then(|| icon(&glyphs::CHECK, 14.0).color(c.ink))))
            .child(text(name.to_owned()).font(if on { ty::LABEL_STRONG } else { ty::LABEL }).color(c.ink).truncate())
            .child(el().grow(1.0))
            .child(text(dims.to_owned()).font(ty::FIGURE).color(c.ink_muted))
    };
    col().key("arg-paper-list")
        .role("radiogroup")
        .label(field.label.clone())
        .gap(crate::theme::step::HALF)
        .children((0..half).map(|r| row().gap(8.0).child(item(r)).children((r + half < count).then(|| item(r + half)))))
}

pub(super) fn toggle_field(field: &Field, index: usize, on: Option<bool>, c: &Colors) -> El {
    let lit = on == Some(true);
    let knob = el().size(12.0, 12.0).radius(radius::FULL).fill(if lit { c.accent_ink } else { c.ink_muted }).pin(Some(if lit { 14.0 } else { 2.0 }), Some(2.0), None, None).motion(motion::FAST);
    let track = el().size(28.0, 16.0).radius(radius::FULL).fill(if lit { c.accent } else { c.well }).border(0.5, c.edge).motion(motion::FAST).child(knob);
    let words = match on {
        Some(true) => "On",
        Some(false) => "Off",
        None => "Default",
    };
    let name = field.def.name;
    row().key(format!("arg-{name}"))
        .h(28.0)
        .gap(8.0)
        .items_center()
        .cursor(Cursor::Pointer)
        .focusable(true)
        .role("switch")
        .label(field.label.clone())
        .checked(lit)
        .on_press(move |s: &mut State| {
            if let Some(Input::Toggle(on)) = s.palette.form.as_mut().map(|f| &mut f.fields[index].input) {
                *on = Some(!on.unwrap_or(false));
            }
            changed(s, name);
        })
        .child(track)
        .child(text(words).font(ty::LABEL).color(c.ink_muted))
}

pub(super) fn three_state_field(field: &Field, index: usize, chosen: Option<usize>, c: &Colors) -> El {
    let name = field.def.name;
    let state = chosen.unwrap_or(0);
    let words = field.choice_labels.get(state).cloned().unwrap_or_default();
    let mark = (state == 1).then(|| icon(&glyphs::CHECK_SMALL, 16.0).color(c.accent_ink));
    let dash = (state == 0).then(|| el().size(8.0, 2.0).radius(radius::FULL).fill(c.ink_muted));
    let boxed = el().size(16.0, 16.0).radius(radius::KEYCAP).border(0.5, if state == 1 { c.accent } else { c.edge }).fill(if state == 1 { c.accent } else { c.well }).center().children(mark).children(dash);
    row().key(format!("arg-{name}"))
        .h(28.0)
        .gap(8.0)
        .items_center()
        .cursor(Cursor::Pointer)
        .focusable(true)
        .role("checkbox")
        .label(format!("{}: {words}", field.label))
        .checked(state == 1)
        .on_press(move |s: &mut State| {
            if let Some(Input::Choice(chosen)) = s.palette.form.as_mut().map(|f| &mut f.fields[index].input) {
                *chosen = Some(three_state_next(*chosen));
            }
            changed(s, name);
        })
        .child(boxed)
        .child(text(words).font(ty::LABEL).color(c.ink_muted))
}
