use rune::{Color, El, Icon, el, row};

use super::chrome::{action_button, disabled_with, pill, tool_chip, toolbar_button, underlined};
use super::keymap::Action;
use super::palette::{menubar, reason_for_action};
use super::toolbar_config::{self, Slot, ToolbarEditor};
use super::{State, frame};

pub type Group = &'static [Action];

pub fn buttons(s: &State, key: &'static str, editor: ToolbarEditor, glyph: &dyn Fn(Action) -> Option<&'static Icon>, running: &dyn Fn(Action) -> bool, mark: &dyn Fn(Action) -> Option<Color>) -> Vec<El> {
    slot_buttons(s, key, toolbar_config::slots(s, editor), glyph, running, mark)
}

pub(super) fn fit_slots(s: &State, mut slots: Vec<Slot>, room: &mut f32) -> (Vec<Slot>, Vec<Action>) {
    let cut = slots.iter().position(|slot| {
        *room -= match slot {
            Slot::Action(_) => toolbar_button(s) + 2.0,
            Slot::Gap => 9.0,
            Slot::Spacer(w) => (*w).max(0) as f32 + 2.0,
        };
        *room < 0.0
    });
    let Some(cut) = cut else { return (slots, Vec::new()) };
    let hidden = slots.drain(cut..).filter_map(|slot| match slot { Slot::Action(action) => Some(action), _ => None }).collect();
    while matches!(slots.last(), Some(Slot::Gap | Slot::Spacer(_))) {
        slots.pop();
    }
    (slots, hidden)
}

fn slot_buttons(s: &State, key: &'static str, slots: Vec<Slot>, glyph: &dyn Fn(Action) -> Option<&'static Icon>, running: &dyn Fn(Action) -> bool, mark: &dyn Fn(Action) -> Option<Color>) -> Vec<El> {
    let c = &s.theme.c;
    let size = toolbar_button(s);
    let mut items = Vec::new();
    let mut chipped = false;
    for (i, slot) in slots.into_iter().enumerate() {
        match slot {
            Slot::Gap => items.push(el().key(format!("{key}-gap-{i}")).w(1.0).h(16.0).mx(3.0).fill(c.edge)),
            Slot::Spacer(width) => items.push(el().key(format!("{key}-space-{i}")).w(width.max(0) as f32).h(1.0)),
            Slot::Action(action) => {
                if !chipped && running(action) {
                    items.push(tool_chip(c, format!("{key}-chip"), &s.action_name(action)));
                    chipped = true;
                }
                let binding = s.keymap.binding(action);
                let name = binding.name.clone();
                let off = reason_for_action(s, action);
                let mut button = underlined(action_button(c, format!("{key}-{}", binding.id), glyph(action), &name, size, running(action)), mark(action).unwrap_or(Color::TRANSPARENT), running(action) && mark(action).is_some()).label(name.clone());
                button = match off {
                    Some(reason) => disabled_with(button, Some(reason)),
                    None => button.help(name).help_keys(s.keymap.caps(action)).on_press(move |s: &mut State| s.run(action)),
                };
                items.push(button);
            }
        }
    }
    items
}

fn strip(s: &State, width: f32, key: &'static str, editor: ToolbarEditor, glyph: fn(Action) -> Option<&'static Icon>) -> El {
    let size = toolbar_button(s);
    let slots = toolbar_config::slots(s, editor);
    let running = |action| menubar::checked(s, action) == Some(true);
    let mut room = width - 16.0 - size;
    if slots.iter().any(|slot| matches!(slot, Slot::Action(action) if running(*action))) {
        room -= super::chrome::TOOL_CHIP_MAX + 2.0;
    }
    let (slots, hidden) = fit_slots(s, slots, &mut room);
    let mut items = slot_buttons(s, key, slots, &glyph, &running, &|_| None);
    if !hidden.is_empty() {
        const MORE: &str = "viewer-tools-more";
        let open = s.palette.menu.as_ref().is_some_and(|menu| menu.anchor == Some(MORE));
        items.push(super::chrome::tool_button(&s.theme.c, MORE.into(), &super::icons::MORE, size, open)
            .label("More tools").help("More tools")
            .on_press(move |s: &mut State| super::palette::menu::toggle_flyout_after(s, MORE, &hidden, &[])));
    }
    pill(&s.theme.c).key(key).px(4.0).gap(2.0).children(items)
}

pub fn row_of(s: &State, frame: &frame::Frame, key: &'static str, editor: ToolbarEditor, glyph: fn(Action) -> Option<&'static Icon>) -> El {
    frame.pin_in_focus(s, row().key(format!("{key}-row")).justify_center().child(strip(s, frame.focus_rect(s)[2], key, editor, glyph)), Some(12.0), Some(0.0), None, Some(0.0))
}
