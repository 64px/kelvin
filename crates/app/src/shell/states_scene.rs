use rune::{Color, El, TextEdit, col, el, icon, row, text};
use rune_kit::{Checkbox, Kit, RadioItem, State as Look, Switch, TextInput, glyphs};

use super::State;
use super::chrome::{FieldState, RowState, disabled_with, field_state, row_state};
use crate::theme::{Colors, radius, size, space, step, text as ty};

const COLUMNS: [&str; 8] = ["Rest", "Hover", "Selected", "Pressed", "Disabled", "Read-only", "Edited", "Focused"];
const ROWS: [&str; 10] = ["Button", "Icon button", "List row", "Tab", "Pill", "Field", "Check", "Radio", "Switch", "Menu row"];
const CELL_W: f32 = 144.0;
const CELL_H: f32 = 52.0;
const LABEL_W: f32 = 130.0;
const FIELD_W: f32 = 104.0;

fn look(column: usize) -> Option<Look> {
    match column {
        0 | 2 | 5 | 6 => Some(Look::Rest),
        1 => Some(Look::Hover),
        3 => Some(Look::Pressed),
        4 => Some(Look::Disabled),
        _ => Some(Look::Focus),
    }
}

fn dot(c: &Colors) -> El {
    el().size(size::DOT, size::DOT).radius(radius::FULL).fill(c.edited_dot).a11y_hidden()
}

fn ring(e: El, c: &Colors, corner: f32) -> El {
    el().padding(space::STRIP_GAP).border(2.0, c.focus_ring).radius(corner).child(e)
}

fn caption(words: &str, c: &Colors) -> El {
    text(words).font(ty::MICRO).color(c.ink_muted).truncate()
}

fn button_face(c: &Colors, column: usize) -> Option<El> {
    let ink = if column == 4 { c.disabled_ink } else { c.ink };
    let fill = match column {
        1 => c.hover,
        3 => c.pressed,
        _ => c.raised,
    };
    let mut face = row()
        .h(space::BUTTON_H)
        .px(space::EDGE)
        .gap(space::ROW_PAD)
        .items_center()
        .radius(radius::BUTTON)
        .border(0.5, c.edge)
        .fill(fill)
        .child(text("Label").font(ty::LABEL_STRONG).color(ink))
        .children((column == 6).then(|| dot(c)));
    face = match column {
        2 => row_state(face, c, RowState::Selected),
        4 => disabled_with(face, Some("Open a project first.")),
        5 => return None,
        7 => ring(face, c, radius::BUTTON + 2.0),
        _ => face,
    };
    Some(col().gap(space::STRIP_GAP).items_center().child(face).children((column == 4).then(|| caption("Open a project first.", c))))
}

fn icon_face(c: &Colors, column: usize) -> El {
    let ink = match column {
        4 => c.disabled_ink,
        2 => c.ink,
        _ => c.ink_muted,
    };
    let fill = match column {
        1 => c.hover,
        3 => c.pressed,
        _ => Color::TRANSPARENT,
    };
    let mut face = el()
        .size(space::ICON_BUTTON, space::ICON_BUTTON)
        .center()
        .radius(radius::BUTTON)
        .fill(fill)
        .child(icon(&glyphs::CHEVRON_DOWN, 16.0).color(ink));
    face = match column {
        2 => row_state(face, c, RowState::Selected),
        4 => disabled_with(face, Some("Open a project first.")),
        7 => ring(face, c, radius::BUTTON + 2.0),
        _ => face,
    };
    face
}

fn list_row(c: &Colors, column: usize) -> El {
    let ink = if column == 4 { c.disabled_ink } else { c.ink };
    let name = text("Value").font(if column == 2 { ty::LABEL_STRONG } else { ty::LABEL }).color(ink).grow(1.0).min_w(0.0).truncate();
    let tail = text("12 mm").font(ty::FIGURE).color(if column == 4 { c.disabled_ink } else { c.ink_muted });
    let mut face = row()
        .w_full()
        .h(space::ROW_H)
        .px(space::ROW_PAD)
        .gap(space::ROW_PAD)
        .items_center()
        .radius(radius::ROW)
        .fill(face_fill(c, column))
        .child(name)
        .child(tail)
        .children((column == 6).then(|| dot(c)));
    face = match column {
        2 => row_state(face, c, RowState::Selected),
        4 => disabled_with(face, Some("Select an item first.")),
        7 => ring(face, c, radius::ROW + 2.0),
        _ => face,
    };
    face
}

fn face_fill(c: &Colors, column: usize) -> Color {
    match column {
        1 => c.hover,
        3 => c.pressed,
        _ => Color::TRANSPARENT,
    }
}

fn tab_face(c: &Colors, column: usize) -> Option<El> {
    let on = column == 2;
    let ink = match column {
        4 => c.disabled_ink,
        2 => c.ink,
        _ => c.ink_muted,
    };
    let mut face = el()
        .h(space::ROW_H)
        .px(space::ROW_PAD)
        .center()
        .radius(radius::ROW)
        .fill(face_fill(c, column))
        .child(
            row()
                .gap(step::S1H)
                .items_center()
                .child(text("Tab").font(if on { ty::LABEL_STRONG } else { ty::LABEL }).color(ink))
                .children((column == 6).then(|| dot(c))),
        );
    face = match column {
        2 => row_state(face, c, RowState::SelectedBar),
        4 => disabled_with(face, Some("Open a document first.")),
        5 => return None,
        7 => ring(face, c, radius::ROW + 2.0),
        _ => face,
    };
    Some(face)
}

fn pill_face(c: &Colors, column: usize) -> El {
    let ink = match column {
        4 => c.disabled_ink,
        5 => c.read_only_ink,
        _ => c.ink,
    };
    let fill = match column {
        1 => c.hover,
        3 => c.pressed,
        5 => Color::TRANSPARENT,
        _ => c.raised,
    };
    let mut face = row()
        .h(space::BUTTON_H)
        .px(step::S2H)
        .gap(step::S1H)
        .items_center()
        .radius(radius::FULL)
        .border(0.5, c.edge)
        .fill(fill)
        .child(text("12 mm").font(ty::FIGURE).color(ink))
        .children((column == 6).then(|| dot(c)));
    face = match column {
        2 => row_state(face, c, RowState::Selected),
        4 => disabled_with(face, Some("Select a footprint first.")),
        7 => ring(face, c, radius::FULL),
        _ => face,
    };
    face
}

fn field_face(k: &Kit, c: &Colors, column: usize) -> Option<El> {
    match column {
        2 => None,
        5 => Some(
            row()
                .h(space::FIELD_H)
                .px(space::ROW_PAD)
                .items_center()
                .child(text("1.27").font(ty::FIGURE).color(c.read_only_ink)),
        ),
        6 => {
            let edit = TextEdit::new("1.27");
            let field = TextInput::new(&edit).width(Some(FIELD_W)).state(Look::Rest).build(k);
            Some(field_state(row().items_center().gap(step::S1H).child(field), c, FieldState::Edited))
        }
        _ => {
            let edit = TextEdit::new("1.27");
            Some(TextInput::new(&edit).width(Some(FIELD_W)).state(look(column)?).build(k))
        }
    }
}

fn check_face(k: &Kit, c: &Colors, column: usize) -> Option<El> {
    match column {
        5 => None,
        6 => Some(row().gap(step::S1H).items_center().child(Checkbox::new(true).label("Label").state(Look::Rest).build(k)).child(dot(c))),
        _ => Some(Checkbox::new(column == 2).label("Label").state(look(column)?).build(k)),
    }
}

fn radio_face(k: &Kit, c: &Colors, column: usize) -> Option<El> {
    match column {
        5 => None,
        6 => Some(row().gap(step::S1H).items_center().child(RadioItem::new("Label", true).state(Look::Rest).build(k)).child(dot(c))),
        _ => Some(RadioItem::new("Label", column == 2).state(look(column)?).build(k)),
    }
}

fn switch_face(k: &Kit, c: &Colors, column: usize) -> Option<El> {
    match column {
        5 => None,
        6 => Some(row().gap(step::S1H).items_center().child(Switch::new(true).label("Label").state(Look::Rest).build(k)).child(dot(c))),
        _ => Some(Switch::new(column == 2).label("Label").state(look(column)?).build(k)),
    }
}

fn menu_row(c: &Colors, column: usize) -> El {
    let ink = if column == 4 { c.disabled_ink } else { c.ink };
    let mark = el().w(16.0).center().child(if column == 2 { icon(&glyphs::CHECK, 14.0).color(c.ink) } else { el().size(14.0, 14.0) });
    let keys = text("Ctrl+P").font(ty::LABEL).color(if column == 4 { c.disabled_ink } else { c.ink_muted });
    let mut face = row()
        .w_full()
        .h(space::ROW_H)
        .px(space::ROW_PAD)
        .gap(space::ROW_PAD)
        .items_center()
        .radius(radius::SHEET_ROW)
        .fill(face_fill(c, column))
        .child(mark)
        .child(text("Menu item").font(ty::BODY).color(ink).grow(1.0).min_w(0.0).truncate())
        .child(keys)
        .children((column == 6).then(|| dot(c)));
    face = match column {
        2 => row_state(face, c, RowState::Selected),
        4 => disabled_with(face, Some("Select an item first.")),
        7 => ring(face, c, radius::SHEET_ROW + 2.0),
        _ => face,
    };
    face
}

fn cell(k: &Kit, c: &Colors, r: usize, column: usize) -> Option<El> {
    let content = match r {
        0 => button_face(c, column),
        1 => Some(icon_face(c, column)),
        2 => Some(list_row(c, column)),
        3 => tab_face(c, column),
        4 => Some(pill_face(c, column)),
        5 => field_face(k, c, column),
        6 => check_face(k, c, column),
        7 => radio_face(k, c, column),
        8 => switch_face(k, c, column),
        _ => Some(menu_row(c, column)),
    };
    content.map(|e| el().key(format!("cell-{r}-{column}")).w(CELL_W).px(step::S1H).h(CELL_H).center().child(e))
}

fn header(c: &Colors) -> El {
    row().h(space::ROW_H).items_center().child(el().w(LABEL_W)).children(COLUMNS.iter().enumerate().map(|(i, name)| el().key(format!("col-{i}")).w(CELL_W).px(step::S1H).child(text(*name).font(ty::LABEL_STRONG).color(c.ink_muted))))
}

pub fn view(s: &State) -> El {
    let c = &s.theme.c;
    let k = &s.theme.kit;
    let rows = ROWS.iter().enumerate().map(|(r, name)| {
        row().h(CELL_H).items_center().child(el().w(LABEL_W).child(text(*name).font(ty::LABEL).color(c.ink))).children((0..COLUMNS.len()).map(|column| {
            cell(k, c, r, column).unwrap_or_else(|| el().key(format!("cell-{r}-{column}")).w(CELL_W).px(step::S1H).h(CELL_H).center().child(text("\u{b7}").font(ty::LABEL).color(c.ink_muted).a11y_hidden()))
        }))
    });
    el().key("control-states")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .fill(c.ground)
        .center()
        .child(col().px(step::S6).py(step::S4).fill(c.panel).radius(radius::PANEL).child(header(c)).children(rows))
}
