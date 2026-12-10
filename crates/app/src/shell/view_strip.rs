use rune::{Color, El, Icon, el, row};

use super::chrome::{action_button, disabled_with, pill, tool_chip, toolbar_button, underlined};
use super::keymap::Action;
use super::palette::{menubar, reason_for_action};
use super::toolbar_config::{self, Slot, ToolbarEditor};
use super::{State, frame};

pub type Group = &'static [Action];

pub fn buttons(s: &State, key: &'static str, editor: ToolbarEditor, glyph: &dyn Fn(Action) -> Option<&'static Icon>, running: &dyn Fn(Action) -> bool, mark: &dyn Fn(Action) -> Option<Color>) -> Vec<El> {
    let c = &s.theme.c;
    let size = toolbar_button(s);
    let mut items = Vec::new();
    let mut chipped = false;
    for (i, slot) in toolbar_config::slots(s, editor).into_iter().enumerate() {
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

pub fn strip(s: &State, key: &'static str, editor: ToolbarEditor, glyph: fn(Action) -> Option<&'static Icon>) -> El {
    let items = buttons(s, key, editor, &glyph, &|action| menubar::checked(s, action) == Some(true), &|_| None);
    pill(&s.theme.c).key(key).px(4.0).gap(2.0).children(items)
}

pub fn row_of(s: &State, frame: &frame::Frame, key: &'static str, editor: ToolbarEditor, glyph: fn(Action) -> Option<&'static Icon>) -> El {
    frame.pin_in_free(row().key(format!("{key}-row")).justify_center().child(strip(s, key, editor, glyph)), Some(12.0), Some(0.0), None, Some(0.0))
}
