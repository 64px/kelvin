use rune::{Color, El, Key, ScrollSpec, Tx, col, el, row, spacer, text};
use rune_kit::{Button, ButtonVariant, glyphs};

use super::{BODY, Item, Notice, ROW, Resolved, close, open_list, resolve, settle};
use crate::shell::chrome::{self, Weight, caps, icon_button, surface};
use crate::shell::feedback::Kind;
use crate::shell::frame::{ABOVE_PALETTE, BAR_H, Frame};
use crate::shell::View;
use crate::shell::keymap::{Action, Scope, command_scope};
use crate::shell::palette::{self, Target};
use crate::shell::State;
use crate::theme::{space, text as ty};

const WIDTH: f32 = 420.0;
const MARGIN_LEFT: f32 = 24.0;
const HEADER_H: f32 = 40.0;
const FADE: f32 = 24.0;
const THUMB_H: f32 = 28.0;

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
    let dismiss = icon_button(c, "whats-new-dismiss".to_owned(), &glyphs::CLOSE, space::ICON_BUTTON, false).label("Dismiss update notice").help("Dismiss").on_press_tx(|s: &mut State, tx: &mut Tx| {
        settle(s, Notice::Idle, Some(tx));
    });
    let strip = row().key("whats-new-row").role("status").h(ROW).px(MARGIN_LEFT).gap(12.0).items_center().fill(canvas_ground(s)).child(sentence).child(see).child(dismiss);
    Some(strip.pin(Some(frame.sidebar), Some(BAR_H), Some(frame.inspector), None))
}

fn canvas_ground(s: &State) -> Color {
    if s.ui.view == View::Board3d {
        return s.theme.c.ground;
    }
    let [r, g, b] = s.canvases[s.ui.view.canvas()].scene.background;
    let decode = rune::color::srgb_decode;
    Color { r: decode(r), g: decode(g), b: decode(b), a: 1.0 }
}

fn scope_words(scope: Scope) -> &'static str {
    match scope {
        Scope::Board | Scope::BoardOrGerber => "The board editor does this.",
        Scope::Schematic | Scope::Sheet | Scope::Symbol => "The schematic editor does this.",
        _ => "This view does not do this.",
    }
}

pub(super) fn unavailable(s: &State, item: &Item) -> Option<String> {
    if item.view.as_deref() == Some("board") && (s.ui.view != View::Board || s.manager.shown || s.ds.is_some()) {
        return Some(scope_words(Scope::Board).to_owned());
    }
    match resolve(&item.action) {
        Resolved::Keymap(action) => {
            if !crate::ai_switch::visible(s, action) {
                return Some("AI is off. Turn it on first.".to_owned());
            }
            if action == Action::AgentMode && let Some(blocked) = crate::shell::agentbar::mode_menu_blocked(s) {
                return Some(blocked.to_owned());
            }
            let scope = s.keymap.binding(action).scope;
            if !scope.applies(s.area()) {
                return Some(scope_words(scope).to_owned());
            }
            palette::disabled(s, &Target::Command(action)).map(str::to_owned)
        }
        Resolved::Engine(name) => {
            let scope = kelvin_engine::core::find_command(name).map(command_scope).filter(|scope| *scope != Scope::Everywhere).or_else(|| name.starts_with("board.").then_some(Scope::Board));
            if let Some(scope) = scope.filter(|scope| !scope.applies(s.area())) {
                return Some(scope_words(scope).to_owned());
            }
            palette::disabled(s, &Target::Engine(name)).map(str::to_owned)
        }
        Resolved::Plugin(id) => {
            if !matches!(s.ui.view, crate::shell::View::Board | crate::shell::View::Schematic) {
                return Some("The board and schematic editors do this.".to_owned());
            }
            palette::disabled(s, &Target::Native(id)).map(str::to_owned)
        }
    }
}

fn try_it(s: &mut State, item: &'static Item, tx: &mut Tx) {
    if let Some(reason) = unavailable(s, item) {
        s.say(Kind::Refusal { near: None }, reason, "");
        return;
    }
    close(s);
    match resolve(&item.action) {
        Resolved::Keymap(action) => s.run(action),
        Resolved::Engine(name) => {
            s.ui.palette_open = true;
            palette::open_form(s, name);
            if let Some(key) = s.palette.form.as_ref().and_then(palette::form::Form::first_focus) {
                tx.focus_when_shown(key, false);
            }
        }
        Resolved::Plugin(id) => s.open_plugin(&id, tx),
    }
    if let Some(key) = &item.focus {
        let by_keys = tx.by_keys();
        tx.focus_when_shown(key.clone(), by_keys);
    }
}

fn item_row(s: &State, item: &'static Item, last: bool) -> El {
    let c = &s.theme.c;
    let reason = unavailable(s, item);
    let keys = match resolve(&item.action) {
        Resolved::Keymap(found) => Some(s.keymap.caps(found)).filter(|keys| !keys.is_empty()),
        _ => None,
    };
    let words = col()
        .gap(2.0)
        .grow(1.0)
        .min_w(0.0)
        .child(text(item.title.clone()).font(ty::BODY_STRONG).color(c.ink))
        .child(text(item.sentence.clone()).font(ty::LABEL).color(c.ink_muted).wrap())
        .children(reason.as_ref().map(|reason| text(reason.clone()).font(ty::LABEL_STRONG).color(c.ink).wrap()));
    let label = match &reason {
        Some(reason) => format!("Try it: {}. Unavailable: {reason}", item.title),
        None => format!("Try it: {}", item.title),
    };
    let go = Button::new("Try it")
        .variant(ButtonVariant::Ghost)
        .disabled(reason.is_some())
        .build(&s.theme.kit)
        .key(format!("whats-new-try-{}", item.id))
        .label(label)
        .on_press_tx(move |s: &mut State, tx: &mut Tx| try_it(s, item, tx));
    row().key(format!("whats-new-item-{}", item.id))
        .gap(12.0)
        .py(10.0)
        .items_center()
        .border_sides([0.0, 0.0, if last { 0.0 } else { 0.5 }, 0.0], c.rule)
        .child(words)
        .child(row().gap(8.0).items_center().children(keys.map(|keys| caps(c, &keys))).child(go))
}

pub(in crate::shell) fn list(s: &State, free: [f32; 4]) -> Option<El> {
    let Notice::Listed { version, release } = &s.whats_new else { return None };
    let (version, release) = (*version, *release);
    let c = &s.theme.c;
    let [free_x, free_y, free_w, free_h] = free;
    let left = free_x + MARGIN_LEFT;
    let top = free_y + 8.0;
    let room = (free_y + free_h - top - ABOVE_PALETTE - 8.0).max(160.0);
    let count = release.map_or(0, |release| release.items.len());
    let heading = row()
        .h(HEADER_H)
        .px(16.0)
        .gap(8.0)
        .items_center()
        .child(text(format!("What's new in {version}")).font(ty::BODY_STRONG).color(c.ink))
        .children(release.map(|_| text(format!("{count} new {}", if count == 1 { "thing" } else { "things" })).font(ty::LABEL).color(c.ink_muted)))
        .child(spacer())
        .child(icon_button(c, "whats-new-close".to_owned(), &glyphs::CLOSE, space::ICON_BUTTON, false).label("Close What's new").help("Close").on_press(|s: &mut State| close(s)));
    let rows = match release {
        Some(release) => col().px(16.0).pb(6.0).children(release.items.iter().enumerate().map(|(at, item)| item_row(s, item, at + 1 == release.items.len()))),
        None => col().px(16.0).pb(14.0).child(text(format!("Kelvin {version} has no list of changes.")).font(ty::LABEL).color(c.ink_muted).wrap()),
    };
    let held = &s.whats_new_held;
    let (offset, thumb, shown) = (held.offset.clone(), held.thumb.clone(), held.shown.clone());
    let body = col()
        .key(BODY)
        .w_full()
        .max_h(room - HEADER_H)
        .scroll(ScrollSpec { stick_bottom: false })
        .scroll_edge_fade(FADE)
        .scroll_margin(FADE)
        .on_scroll_offset(move |at| {
            offset.set(at.offset[1]);
            let more = at.max[1] > 0.5;
            shown.set(if more { 1.0 } else { 0.0 });
            let travel = (at.viewport[1] - THUMB_H).max(0.0);
            thumb.set([0.0, if at.max[1] > 0.0 { at.offset[1] / at.max[1] * travel } else { 0.0 }]);
        })
        .child(rows);
    let indicator = el()
        .key("whats-new-more")
        .pin(None, Some(0.0), Some(3.0), None)
        .size(3.0, THUMB_H)
        .radius(1.5)
        .fill(c.ink_muted.alpha(0.55))
        .live_offset(&held.thumb)
        .live_opacity(&held.shown);
    let card = surface(c)
        .key("whats-new-card")
        .w(WIDTH)
        .max_w((free_w - MARGIN_LEFT * 2.0).max(240.0))
        .role("dialog")
        .label(format!("What's new in {version}"))
        .focusable(true)
        .autofocus()
        .on_key(|s: &mut State, ev, _| {
            let escape = ev.key == Key::Escape;
            if escape {
                close(s);
            }
            escape
        })
        .child(heading)
        .child(el().child(body).child(indicator));
    Some(card.pin(Some(left), Some(top), None, None))
}
