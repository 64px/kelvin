// Port of KiCad 10.0.8 common/html_message_box.cpp (HTML_MESSAGE_BOX: the text of the messages and the Close button) in Kelvin's look.

use rune::{El, ScrollSpec, col, row, text};

use super::{NO_ISSUES, SymbolChecker, WARNINGS};
use crate::shell::State;
use crate::shell::dialog_shell::{Body, Footer, Primary, Spec, Width, dialog};
use crate::theme::{radius, space, text as ty};

const WIDTH: f32 = 640.0;
const HEIGHT: f32 = 420.0;
const LINE_H: f32 = 20.0;

pub fn view(s: &State, p: &SymbolChecker, window: [f32; 2]) -> El {
    let c = &s.theme.c;
    let clean = p.plain() == [NO_ISSUES];
    let title_text = if clean { "Symbol Checker" } else { WARNINGS };
    let lines = p.lines.iter().enumerate().map(|(at, line)| {
        let mut words: Vec<(String, bool, bool)> = Vec::new();
        let mut spaced = false;
        for (run, bold) in line {
            for (index, word) in run.split(' ').enumerate() {
                spaced |= index > 0;
                if word.is_empty() {
                    continue;
                }
                words.push((word.to_owned(), *bold, spaced && !words.is_empty()));
                spaced = false;
            }
            spaced |= run.ends_with(' ');
        }
        let followed: Vec<bool> = words.iter().skip(1).map(|word| word.2).chain([false]).collect();
        let words = words.into_iter().zip(followed).map(|((word, bold, _), space_after)| {
            let label = text(word).font(if bold { ty::BODY_STRONG } else { ty::BODY }).color(c.ink);
            if space_after { label.mr(4.0) } else { label }
        });
        row().key(format!("symbol-checker-line-{at}")).min_h(LINE_H).px(12.0).flex_wrap().items_center().children(words)
    });
    let body = col().grow(1.0).min_h(0.0).mx(12.0).my(12.0).radius(radius::ROW).fill(c.well).border(0.5, c.edge).py(6.0).role("log").label(title_text).child(col().grow(1.0).min_h(0.0).scroll(ScrollSpec { stick_bottom: false }).children(lines));
    let spec = Spec {
        key: "symbol-checker",
        scrim: "symbol-checker-scrim",
        content: "symbol-checker-content",
        role: "dialog",
        title: title_text.to_owned(),
        subject: None,
        width: Width::Fixed(WIDTH),
        height_hint: Some((if clean { 180.0 } else { HEIGHT }) - space::HEADER_H - space::DIALOG_FOOTER_H),
        top: None,
        side: false,
        click_outside: false,
        close: Some(State::close_symbol_checker),
    };
    let footer = Footer::Actions {
        summary: None,
        error: false,
        extra: Vec::new(),
        cancel: None,
        primary: Primary::Ready { key: "symbol-checker-close".to_owned(), label: "Close".to_owned(), press: State::close_symbol_checker },
    };
    dialog(s, window, spec, Body::Fill(body), footer)
}
