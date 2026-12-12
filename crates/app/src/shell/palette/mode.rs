use rune::{Cursor, El, TextEdit, el, text};

use super::super::State;
use super::{nets_reachable, scope_of};
use crate::theme::{Colors, motion, radius, text as ty};

fn cycle_mode(s: &mut State) {
    let (current, text) = scope_of(&s.ui.query.text);
    let body = text.to_owned();
    let mut modes: Vec<Option<char>> = vec![None, Some('>'), Some('/'), Some('@')];
    if nets_reachable(s) {
        modes.push(Some('#'));
    }
    if !s.doc.violations.is_empty() {
        modes.push(Some('!'));
    }
    let next = match modes.iter().position(|mode| *mode == current) {
        Some(at) => modes[(at + 1) % modes.len()],
        None => modes[1],
    };
    s.ui.query = TextEdit::new(match next {
        Some(prefix) => format!("{prefix}{body}"),
        None => body,
    });
    s.ui.palette_index = 0;
}

pub(super) fn mode_pill(s: &State, c: &Colors) -> El {
    let (prefix, word) = match scope_of(&s.ui.query.text).0 {
        Some('>') => (Some('>'), "> commands"),
        Some('/') => (Some('/'), "/ menus"),
        Some('@') => (Some('@'), "@ parts"),
        Some('#') => (Some('#'), "# nets"),
        Some('!') => (Some('!'), "! checks"),
        _ => (None, "Search"),
    };
    el().key("palette-mode")
        .h(28.0)
        .px(crate::theme::step::S2H)
        .center()
        .radius(radius::ROW)
        .fill(if prefix.is_some() { c.active } else { rune::Color::TRANSPARENT })
        .hover(c.hover)
        .press(c.pressed)
        .cursor(Cursor::Pointer)
        .motion(motion::FAST)
        .role("button")
        .label(format!("Search mode: {word}"))
        .help("Search mode")
        .on_press(|s: &mut State| cycle_mode(s))
        .child(text(word).font(ty::LABEL_STRONG).color(if prefix.is_some() { c.ink } else { c.ink_muted }))
}
