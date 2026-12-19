use rune::{El, Tx, col, row, text};
use rune_kit::glyphs;

use super::{Item, Notice, ROW, Release, Resolved, dismiss_notice, open_list, resolve};
use crate::shell::chrome::{self, Weight, caps, icon_button};
use crate::shell::dialog_shell::{Body, Footer, Primary, Spec, Width, dialog};
use crate::shell::feedback::Kind;
use crate::shell::frame::{BAR_H, Frame};
use crate::shell::palette::{self, Target};
use crate::shell::State;
use crate::theme::{space, text as ty};

const WIDTH: f32 = 560.0;
const MARGIN_LEFT: f32 = 24.0;

pub(in crate::shell) fn line(s: &State, frame: &Frame) -> Option<El> {
    let Notice::Shown { release, .. } = &s.whats_new else { return None };
    if s.whats_new_row() == 0.0 {
        return None;
    }
    let c = &s.theme.c;
    let count = release.items.len();
    let words = format!("Updated to {} \u{b7} {count} new {}", release.version, if count == 1 { "thing" } else { "things" });
    let sentence = text(words.clone()).font(ty::BODY).color(c.ink).min_w(0.0).shrink().truncate().help_when_truncated(words);
    let see = chrome::button(&s.theme.kit, "whats-new-open", "See what's new", Weight::Secondary).h(28.0).on_press_tx(|s: &mut State, tx: &mut Tx| {
        tx.instant();
        open_list(s);
    });
    let dismiss = icon_button(c, "whats-new-dismiss".to_owned(), &glyphs::CLOSE, space::ICON_BUTTON, false).label("Dismiss").help("Dismiss").on_press_tx(|s: &mut State, tx: &mut Tx| {
        tx.instant();
        dismiss_notice(s);
    });
    let strip = row().key("whats-new-row").role("status").h(ROW).gap(12.0).items_center().child(sentence).child(see).child(dismiss);
    Some(strip.pin(Some(frame.sidebar + MARGIN_LEFT), Some(BAR_H), Some(frame.inspector + MARGIN_LEFT), None))
}

fn try_it(s: &mut State, action: &str, tx: &mut Tx) {
    palette::dismiss(s);
    let target = match resolve(action) {
        Resolved::Keymap(found) => return s.run(found),
        Resolved::Engine(name) => Target::Engine(name),
        Resolved::Plugin(id) => Target::Native(id),
    };
    if let Some(reason) = palette::disabled(s, &target) {
        s.say(Kind::Refusal { near: None }, reason, "");
        return;
    }
    match target {
        Target::Engine(name) => {
            s.ui.palette_open = true;
            palette::open_form(s, name);
            s.palette.form_from_list = true;
            if let Some(key) = s.palette.form.as_ref().and_then(palette::form::Form::first_focus) {
                tx.focus_when_shown(key, false);
            }
        }
        Target::Native(id) => s.open_plugin(&id, tx),
        _ => {}
    }
}

fn item_row(s: &State, item: &Item, last: bool) -> El {
    let c = &s.theme.c;
    let keys = match resolve(&item.action) {
        Resolved::Keymap(found) => Some(s.keymap.caps(found)).filter(|keys| !keys.is_empty()),
        _ => None,
    };
    let words = col().gap(2.0).grow(1.0).min_w(0.0).child(text(item.title.clone()).font(ty::BODY_STRONG).color(c.ink)).child(text(item.sentence.clone()).font(ty::LABEL).color(c.ink_muted).wrap());
    let action = item.action.clone();
    let go = chrome::button(&s.theme.kit, format!("whats-new-try-{}", item.id), "Try it", Weight::Secondary)
        .label(format!("Try it: {}", item.title))
        .on_press_tx(move |s: &mut State, tx: &mut Tx| try_it(s, &action, tx));
    row().key(format!("whats-new-item-{}", item.id))
        .gap(16.0)
        .py(12.0)
        .items_center()
        .border_sides([0.0, 0.0, if last { 0.0 } else { 0.5 }, 0.0], c.rule)
        .child(words)
        .child(row().gap(8.0).items_center().children(keys.map(|keys| caps(c, &keys))).child(go))
}

pub(in crate::shell) fn list(s: &State, release: &Release, window: [f32; 2]) -> El {
    let count = release.items.len();
    let content = col().key("whats-new").w_full().px(space::DIALOG_PAD).pb(8.0).children(release.items.iter().enumerate().map(|(at, item)| item_row(s, item, at + 1 == count)));
    let spec = Spec {
        key: "palette",
        scrim: "palette-scrim",
        content: "whats-new-dialog",
        role: "dialog",
        title: format!("What's new in Kelvin {}", release.version),
        subject: None,
        width: Width::Fixed(WIDTH),
        height_hint: None,
        top: None,
        click_outside: true,
        close: Some(palette::dismiss),
    };
    let footer = Footer::Actions { summary: None, error: false, extra: Vec::new(), cancel: None, primary: Primary::Ready { key: "whats-new-close".to_owned(), label: "Close".to_owned(), press: palette::dismiss } };
    dialog(s, window, spec, Body::Scroll(content), footer)
}
