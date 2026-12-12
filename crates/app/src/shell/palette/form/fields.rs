use rune::{Color, Cursor, El, col, el, icon, row, text};
use rune_kit::{Checkbox, Switch, glyphs};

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

fn toggle_flip(s: &mut State, index: usize, name: &'static str) {
    if let Some(Input::Toggle(on)) = s.palette.form.as_mut().map(|f| &mut f.fields[index].input) {
        *on = Some(!on.unwrap_or(false));
    }
    changed(s, name);
}

pub(super) fn toggle_field(field: &Field, index: usize, on: Option<bool>, kit: &rune_kit::Kit, c: &Colors) -> El {
    let lit = on == Some(true);
    let name = field.def.name;
    let control = row().key(format!("arg-{name}"))
        .h(28.0)
        .gap(8.0)
        .items_center()
        .cursor(Cursor::Pointer)
        .on_press(move |s: &mut State| toggle_flip(s, index, name))
        .child(Switch::new(lit).standard().label(field.label.clone()).hide_label().on_toggle(move |s: &mut State| toggle_flip(s, index, name)).build(kit).key(format!("arg-{name}-switch")));
    match on {
        None => control.child(text("Default").font(ty::LABEL).color(c.ink_muted)),
        _ => control,
    }
}

fn three_state_cycle(s: &mut State, index: usize, name: &'static str) {
    if let Some(Input::Choice(chosen)) = s.palette.form.as_mut().map(|f| &mut f.fields[index].input) {
        *chosen = Some(three_state_next(*chosen));
    }
    changed(s, name);
}

pub(super) fn three_state_field(field: &Field, index: usize, chosen: Option<usize>, kit: &rune_kit::Kit, c: &Colors) -> El {
    let name = field.def.name;
    let state = chosen.unwrap_or(0);
    let words = field.choice_labels.get(state).cloned().unwrap_or_default();
    let boxed = match state {
        0 => Checkbox::new(false).indeterminate(true).icon(&glyphs::DASH),
        1 => Checkbox::new(true),
        _ => Checkbox::new(false),
    }
    .label(format!("{}: {words}", field.label))
    .hide_label()
    .on_toggle(move |s: &mut State| three_state_cycle(s, index, name))
    .build(kit)
    .key(format!("arg-{name}-box"));
    row().key(format!("arg-{name}"))
        .h(28.0)
        .gap(8.0)
        .items_center()
        .cursor(Cursor::Pointer)
        .on_press(move |s: &mut State| three_state_cycle(s, index, name))
        .child(boxed)
        .child(text(words).font(ty::LABEL).color(c.ink_muted))
}
