use rune::{Color, El, TextEdit, col, el, icon, row, text};
use rune_kit::{Button, ButtonVariant, Checkbox, Kit, RadioItem, State as Look, Switch, TextInput, glyphs};

use super::State;
use super::chrome::{Cut, FieldState, RowState, Weight, button, button_if, caps, disabled_with, field_state, icon_button, pill, row_state, weighted};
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

fn forced(c: &Colors, column: usize) -> Color {
    match column {
        1 => c.hover,
        3 => c.pressed,
        _ => Color::TRANSPARENT,
    }
}

fn button_cell(k: &Kit, c: &Colors, column: usize) -> Option<El> {
    let face = match column {
        0 => button(k, "states-button", "Label", Weight::Secondary),
        1 | 3 | 7 => Button::new("Label").variant(ButtonVariant::Neutral).state(look(column)?).build(k),
        2 => row_state(button(k, "states-button", "Label", Weight::Secondary), c, RowState::Selected),
        4 => button_if(k, "states-button", "Label", Weight::Secondary, false).help("Open a project first."),
        5 => return None,
        _ => button(k, "states-button", "Label", Weight::Secondary).child(dot(c)),
    };
    if column == 4 {
        Some(col().gap(space::STRIP_GAP).items_center().child(face).child(Cut::Tail.text("Open a project first.").font(ty::MICRO).color(c.ink_muted)))
    } else {
        Some(face)
    }
}

fn icon_cell(c: &Colors, column: usize) -> Option<El> {
    let face = icon_button(c, "states-icon".to_owned(), &glyphs::CHEVRON_DOWN, space::ICON_BUTTON, column == 2);
    let face = match column {
        1 | 3 => face.fill(forced(c, column)),
        4 => disabled_with(face, Some("Open a project first.")),
        5 => return None,
        6 => return Some(row().gap(step::S1H).items_center().child(face).child(dot(c))),
        7 => ring(face, c, radius::BUTTON + 2.0),
        _ => face,
    };
    Some(face)
}

fn list_cell(c: &Colors, column: usize) -> El {
    let ink = if column == 4 { c.disabled_ink } else if column == 5 { c.read_only_ink } else { c.ink };
    let name = weighted("Value", ty::LABEL, ty::LABEL_STRONG, column == 2, ink);
    let tail = text("12 mm").font(ty::FIGURE).color(if column == 4 || column == 5 { ink } else { c.ink_muted });
    let mut face = row()
        .w_full()
        .h(space::ROW_H)
        .px(space::ROW_PAD)
        .gap(space::ROW_PAD)
        .items_center()
        .radius(radius::ROW)
        .fill(forced(c, column))
        .child(el().grow(1.0).min_w(0.0).child(name))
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

fn tab_cell(c: &Colors, column: usize) -> Option<El> {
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
        .fill(forced(c, column))
        .child(
            row()
                .gap(step::S1H)
                .items_center()
                .child(weighted("Tab", ty::LABEL, ty::LABEL_STRONG, on, ink))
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

fn pill_cell(c: &Colors, column: usize) -> Option<El> {
    if column == 5 {
        return None;
    }
    let ink = if column == 4 { c.disabled_ink } else { c.ink };
    let mut face = pill(c)
        .px(step::S2H)
        .gap(step::S1H)
        .child(text("12 mm").font(ty::FIGURE).color(ink))
        .children((column == 6).then(|| dot(c)));
    face = match column {
        1 | 3 => face.fill(forced(c, column)),
        2 => row_state(face, c, RowState::Selected),
        4 => disabled_with(face, Some("Select a footprint first.")),
        7 => ring(face, c, radius::FULL),
        _ => face,
    };
    Some(face)
}

fn field_cell(k: &Kit, c: &Colors, column: usize) -> Option<El> {
    match column {
        2 => None,
        4 => {
            let edit = TextEdit::new("1.27");
            Some(TextInput::new(&edit).width(Some(FIELD_W)).state(Look::Disabled).build(k).help("Open a document first."))
        }
        5 => Some(
            row()
                .h(24.0)
                .px(space::ROW_PAD)
                .items_center()
                .child(text("1.27").font(ty::FIGURE).color(c.read_only_ink)),
        ),
        6 => {
            let value = el().grow(1.0).child(text("1.27").font(ty::FIGURE).color(c.ink));
            let field = row().w(FIELD_W).h(space::CONTROL).px(space::ROW_PAD).items_center().radius(radius::ROW).border(0.5, c.edge).child(value);
            Some(field_state(field, c, FieldState::Edited))
        }
        _ => {
            let edit = TextEdit::new("1.27");
            Some(TextInput::new(&edit).width(Some(FIELD_W)).state(look(column)?).build(k))
        }
    }
}

fn check_cell(k: &Kit, c: &Colors, column: usize) -> Option<El> {
    match column {
        5 => None,
        6 => Some(row().gap(step::S1H).items_center().child(Checkbox::new(true).label("Label").state(Look::Rest).build(k)).child(dot(c))),
        _ => Some(Checkbox::new(column == 2).label("Label").state(look(column)?).build(k)),
    }
}

fn radio_cell(k: &Kit, c: &Colors, column: usize) -> Option<El> {
    match column {
        5 => None,
        6 => Some(row().gap(step::S1H).items_center().child(RadioItem::new("Label", true).state(Look::Rest).build(k)).child(dot(c))),
        _ => Some(RadioItem::new("Label", column == 2).state(look(column)?).build(k)),
    }
}

fn switch_cell(k: &Kit, c: &Colors, column: usize) -> Option<El> {
    match column {
        5 => None,
        6 => Some(row().gap(step::S1H).items_center().child(Switch::new(true).label("Label").state(Look::Rest).build(k)).child(dot(c))),
        _ => Some(Switch::new(column == 2).label("Label").state(look(column)?).build(k)),
    }
}

fn menu_cell(c: &Colors, column: usize) -> Option<El> {
    if column == 5 {
        return None;
    }
    let ink = if column == 4 { c.disabled_ink } else { c.ink };
    let mark = el().w(16.0).center().child(if column == 2 { icon(&glyphs::CHECK, 14.0).color(c.ink) } else { el().size(14.0, 14.0) });
    let mut face = row()
        .w_full()
        .h(space::ROW_H)
        .px(space::ROW_PAD)
        .gap(space::ROW_PAD)
        .items_center()
        .radius(radius::SHEET_ROW)
        .fill(forced(c, column))
        .child(mark)
        .child(Cut::Tail.text("Item").font(ty::BODY).color(ink).grow(1.0).min_w(0.0))
        .child(caps(c, &super::keymap::kicad_caps("common.Control.print")))
        .children((column == 6).then(|| dot(c)));
    face = match column {
        2 => row_state(face, c, RowState::Selected),
        4 => disabled_with(face, Some("Select an item first.")),
        7 => ring(face, c, radius::SHEET_ROW + 2.0),
        _ => face,
    };
    Some(face)
}

fn cell(k: &Kit, c: &Colors, r: usize, column: usize) -> Option<El> {
    let content = match r {
        0 => button_cell(k, c, column),
        1 => icon_cell(c, column),
        2 => Some(list_cell(c, column)),
        3 => tab_cell(c, column),
        4 => pill_cell(c, column),
        5 => field_cell(k, c, column),
        6 => check_cell(k, c, column),
        7 => radio_cell(k, c, column),
        8 => switch_cell(k, c, column),
        _ => menu_cell(c, column),
    };
    content.map(|e| el().key(format!("cell-{r}-{column}")).w(CELL_W).px(step::S1H).h(CELL_H).center().child(e))
}

fn header(c: &Colors) -> El {
    row().h(space::ROW_H).items_center().child(el().w(LABEL_W)).children(COLUMNS.iter().enumerate().map(|(i, name)| el().key(format!("col-{i}")).w(CELL_W).px(step::S1H).child(text(*name).font(ty::LABEL_STRONG).color(c.ink_muted))))
}

pub fn view(s: &State) -> El {
    let c = &s.theme.c;
    let k = &s.theme.kit;
    let width = LABEL_W + COLUMNS.len() as f32 * CELL_W + 2.0 * step::S6;
    let height = space::ROW_H + ROWS.len() as f32 * CELL_H + 2.0 * step::S4;
    let [w, h] = s.ui.window_size;
    let scale = (w / width).min(h / height).min(1.0);
    let rows = ROWS.iter().enumerate().map(|(r, name)| {
        row().h(CELL_H).items_center().child(el().w(LABEL_W).child(text(*name).font(ty::LABEL).color(c.ink))).children((0..COLUMNS.len()).map(|column| {
            cell(k, c, r, column).unwrap_or_else(|| el().key(format!("cell-{r}-{column}")).w(CELL_W).px(step::S1H).h(CELL_H).center().child(text("\u{b7}").font(ty::LABEL).color(c.ink_muted).a11y_hidden()))
        }))
    });
    el().key("control-states")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .fill(c.ground)
        .center()
        .child(col().w(width).scale(scale).px(step::S6).py(step::S4).fill(c.panel).radius(radius::PANEL).child(header(c)).children(rows))
}
