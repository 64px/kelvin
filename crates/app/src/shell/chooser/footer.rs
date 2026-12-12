use rune::{El, col, el, row, spacer, text};
use rune_kit::{Button, ButtonVariant, Checkbox};

use crate::theme::{kit, space, text as ty};

use super::super::{State, View};
use super::{Chooser, close, flip, pick};

pub(super) fn block_footer(s: &State, chooser: &Chooser) -> El {
    let c = &s.theme.c;
    let k = kit(c);
    let cancel = Button::new("Cancel").variant(ButtonVariant::Neutral).on_press(|s: &mut State| close(s)).build(&k).key("chooser-cancel");
    let empty = chooser.blocks.is_some() && chooser.hits.is_empty() && chooser.filter.text.trim().is_empty();
    if !empty {
        return row().key("chooser-block-buttons").h(space::CONTROL).px(8.0).items_center().child(spacer()).child(cancel);
    }
    let held = if s.ui.view == View::Board { "a layout" } else { "a schematic" };
    let create = Button::new("Create library\u{2026}").variant(ButtonVariant::Submit).on_press(|s: &mut State| {
        s.chooser = None;
        super::super::design_blocks::create_library(s);
    }).build(&k).key("chooser-create-library");
    col().key("chooser-block-buttons").px(8.0).gap(8.0)
        .child(text(format!("No design block with {held} exists yet.")).font(ty::LABEL).color(c.ink))
        .child(row().h(space::CONTROL).items_center().child(spacer()).child(cancel).child(el().w(8.0)).child(create))
}

pub(super) fn buttons(s: &State, chooser: &Chooser) -> El {
    let k = kit(&s.theme.c);
    let keep = Checkbox::new(chooser.keep).label("Place repeated copies").on_toggle(|s: &mut State| flip(s, true)).build(&k).key("chooser-keep").help("Keep the symbol selected for subsequent clicks.");
    let units = Checkbox::new(chooser.all_units).label("Place all units").on_toggle(|s: &mut State| flip(s, false)).build(&k).key("chooser-all-units").help("Sequentially place all units of the symbol.");
    let cancel = Button::new("Cancel").variant(ButtonVariant::Neutral).on_press(|s: &mut State| close(s)).build(&k).key("chooser-cancel");
    let online = super::super::chooser_online::action(chooser);
    let (label, enabled) = online.unwrap_or(("OK", chooser.hit().is_some_and(|hit| !hit.lib_id.is_empty())));
    let help = if online.is_some() { "Wait for LCSC, or press Esc to cancel." } else { "Choose a symbol in the list first." };
    let ok = Button::new(label).variant(ButtonVariant::Submit).disabled(!enabled).help(help).on_press(|s: &mut State| pick(s, None)).build(&k).key("chooser-ok");
    row().key("chooser-buttons").h(space::CONTROL).px(8.0).gap(24.0).items_center().child(keep).child(units).child(spacer()).child(cancel).child(ok)
}
