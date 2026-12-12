use rune::{El, row, spacer, text};

use crate::theme::{Colors, space, text as ty};

pub fn header_bar(c: &Colors, title: El, trailing: El) -> El {
    row().h(space::HEADER_H)
        .pl(space::DIALOG_PAD)
        .pr(space::ROW_PAD)
        .gap(space::ROW_PAD)
        .items_center()
        .border_sides([0.0, 0.0, 0.5, 0.0], c.rule)
        .child(title)
        .child(spacer())
        .child(trailing)
}

pub fn section_heading(c: &Colors, words: impl Into<String>) -> El {
    text(words).font(ty::LABEL_STRONG).color(c.ink_muted)
}

pub fn headed(fields: El, next: &'static str, section: &mut &'static str, c: &Colors) -> El {
    if next == *section {
        return fields;
    }
    *section = next;
    if next.is_empty() { fields } else { fields.child(section_heading(c, next).pt(crate::theme::step::S1H)) }
}

pub fn field_row(label: El, control: El, tall: bool) -> El {
    let line = row().gap(12.0);
    if tall { line.items_start() } else { line.items_center() }.child(label).child(control)
}
