use rune::{El, col, el, row, text};

use crate::shell::State;
use crate::shell::chrome::{Cut, Weight, button_caps};
use crate::shell::home::shown;
use crate::shell::keymap::Action;
use crate::theme::{radius, size, space, text as ty};

const HEIGHT: f32 = 58.0;
const HEIGHT_EDITED: f32 = HEIGHT + 4.0 + space::PRIMARY_H;

pub(super) fn height(s: &State) -> f32 {
    if is_edited(s) { HEIGHT_EDITED } else { HEIGHT }
}

fn is_edited(s: &State) -> bool {
    let (Some(engine), Some(open)) = (s.engine.as_ref(), s.footprint_editor.open.as_deref()) else { return false };
    s.footprint_document(open).is_some_and(|doc| engine.modified().contains(&doc))
}

pub(super) fn open_card(s: &State) -> Option<El> {
    let c = &s.theme.c;
    let open = s.footprint_editor.open.as_deref()?;
    let doc = s.footprint_document(open)?;
    let engine = s.engine.as_ref()?;
    let held = engine.design().library_footprint(doc);
    let edited = engine.modified().contains(&doc);
    let from_board = held.board_origin.is_some();
    let (library, name) = open.split_once(':').unwrap_or(("", open));
    let place = if from_board {
        "Copy of a footprint on the board".to_owned()
    } else if held.on_disk.is_none() {
        format!("{library} \u{b7} new file {}", shown(&held.file()))
    } else {
        format!("{library} \u{b7} {}", shown(&held.file()))
    };
    let title = row()
        .gap(crate::theme::step::S1H)
        .items_center()
        .child(el().grow(1.0).min_w(0.0).child(Cut::Middle.text(name).font(ty::BODY_STRONG).color(c.ink)))
        .children(edited.then(|| row().key("fp-edited").gap(crate::theme::step::S1).items_center().child(el().size(size::DOT, size::DOT).radius(radius::FULL).fill(c.warning).a11y_hidden()).child(text("Unsaved").font(ty::LABEL).color(c.ink))));
    let save = edited.then(|| {
        let label = if from_board { "Update on board".to_owned() } else { format!("Save to {library}") };
        button_caps(&s.theme.kit, c, "fp-save", &label, s.keymap.caps(Action::Save), Weight::Primary).on_press(|s: &mut State| s.run(Action::Save))
    });
    Some(col().key("fp-open-card").px(12.0).py(8.0).gap(4.0).border_sides([0.5, 0.0, 0.0, 0.0], c.rule).child(title).child(Cut::Middle.text(place).font(ty::LABEL).color(c.ink_muted)).children(save))
}
