use rune::{El, row, spacer};

use crate::theme::{Colors, space};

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

pub fn field_row(label: El, control: El, tall: bool) -> El {
    let line = row().gap(16.0);
    if tall { line.items_start() } else { line.items_center() }.child(label).child(control)
}
