// Port of KiCad 10.0.8 the selection filters: PCB_SELECTION_TOOL::itemPassesFilter, SCH_SELECTION_TOOL::itemPassesFilter,
// PCB_SELECTION_FILTER_OPTIONS and SCH_SELECTION_FILTER_OPTIONS, and the check boxes of
// pcbnew/widgets/panel_selection_filter.cpp and eeschema/widgets/panel_sch_selection_filter.cpp, with
// HighlightSelectionFilter.

use std::collections::{HashMap, HashSet};

use kelvin_engine::pcb::board::Board;
use kelvin_engine::pcb::expr::item::ItemId;
use rune::{Color, Cursor, El, col, el, icon, row, spacer, text};
use rune_kit::glyphs;

use super::super::dock::{self as dock, Side};
use super::super::keymap::Action;
use super::super::{FOOTPRINT, State, View};
use super::board;
use crate::theme::{motion, radius, space, text as ty};

const FLASH: f64 = 1.5;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Row {
    Locked,
    Footprints,
    Symbols,
    Text,
    Tracks,
    Vias,
    Pads,
    Pins,
    Wires,
    Labels,
    Graphics,
    Images,
    Zones,
    RuleAreas,
    Dimensions,
    Points,
    Other,
}

pub const BOARD_ROWS: &[Row] = &[Row::Locked, Row::Footprints, Row::Text, Row::Tracks, Row::Vias, Row::Pads, Row::Graphics, Row::Zones, Row::RuleAreas, Row::Dimensions, Row::Points, Row::Other];
pub const SHEET_ROWS: &[Row] = &[Row::Locked, Row::Symbols, Row::Pins, Row::Wires, Row::Labels, Row::Graphics, Row::Images, Row::Text, Row::RuleAreas, Row::Other];

impl Row {
    pub fn label(self) -> &'static str {
        match self {
            Row::Locked => "Locked items",
            Row::Footprints => "Footprints",
            Row::Symbols => "Symbols",
            Row::Text => "Text",
            Row::Tracks => "Tracks",
            Row::Vias => "Vias",
            Row::Pads => "Pads",
            Row::Pins => "Pins",
            Row::Wires => "Wires",
            Row::Labels => "Labels",
            Row::Graphics => "Graphics",
            Row::Images => "Images",
            Row::Zones => "Zones",
            Row::RuleAreas => "Rule Areas",
            Row::Dimensions => "Dimensions",
            Row::Points => "Points",
            Row::Other => "Other items",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoardKind {
    Footprint,
    Pad,
    Track,
    Via,
    Zone,
    Keepout,
    Graphics,
    TextOfFootprintImage,
    Text,
    Dimension,
    Point,
    Other,
}

#[derive(Default)]
pub struct Filters {
    off: HashMap<usize, HashSet<Row>>,
    flashed: Option<(usize, Vec<Row>, f64)>,
}

impl Filters {
    pub fn is_off(&self, canvas: usize, row: Row) -> bool {
        self.off.get(&canvas).is_some_and(|off| off.contains(&row))
    }

    pub fn flash(&mut self, canvas: usize, rows: Vec<Row>, now: f64) {
        self.flashed = Some((canvas, rows, now + FLASH));
    }

    pub fn board_rejects(&self, canvas: usize, b: &Board, item: ItemId, multi_select: bool) -> Option<Row> {
        let off = |row: Row| self.is_off(canvas, row);
        if off(Row::Locked) && canvas != FOOTPRINT && board::locked(b, item) && (multi_select || !matches!(item, ItemId::Pad { .. })) {
            return Some(Row::Locked);
        }
        let row = match board::kind(b, item) {
            BoardKind::Footprint => Row::Footprints,
            BoardKind::Pad => Row::Pads,
            BoardKind::Track => Row::Tracks,
            BoardKind::Via => Row::Vias,
            BoardKind::Zone => Row::Zones,
            BoardKind::Keepout => Row::RuleAreas,
            BoardKind::Graphics => Row::Graphics,
            BoardKind::TextOfFootprintImage => return Some(Row::Text),
            BoardKind::Text => Row::Text,
            BoardKind::Dimension => Row::Dimensions,
            BoardKind::Point => Row::Points,
            BoardKind::Other => Row::Other,
        };
        off(row).then_some(row)
    }

    pub fn board_passes(&self, canvas: usize, b: &Board, item: ItemId, multi_select: bool) -> bool {
        self.board_rejects(canvas, b, item, multi_select).is_none()
    }
}

pub fn turn_off(s: &mut State, rows: &[Row]) {
    let canvas = super::editor(s).canvas();
    s.tools.select.filter.off.entry(canvas).or_default().extend(rows.iter().copied());
}

fn toggle(s: &mut State, row: Option<Row>) {
    let editor = super::editor(s);
    let rows = editor.filter_rows();
    let off = s.tools.select.filter.off.entry(editor.canvas()).or_default();
    match row {
        None if off.is_empty() => off.extend(rows.iter().copied()),
        None => off.clear(),
        Some(row) if !off.remove(&row) => {
            off.insert(row);
        }
        Some(_) => {}
    }
}

fn check_row(s: &State, key: String, label: &str, on: bool, marked: bool, target: Option<Row>) -> El {
    let c = &s.theme.c;
    let mark = el().size(14.0, 14.0)
        .center()
        .radius(radius::TIP)
        .fill(if on { c.accent } else { Color::TRANSPARENT })
        .border(if on { 0.0 } else { 1.0 }, c.edge)
        .motion(motion::FAST)
        .child(icon(&glyphs::CHECK, 12.0).color(c.panel).opacity(if on { 1.0 } else { 0.0 }).opacity_motion(motion::FAST));
    row()
        .key(key)
        .h(space::ROW_H)
        .px(space::ROW_PAD)
        .gap(8.0)
        .items_center()
        .radius(radius::ROW)
        .fill(if marked { c.warning.alpha(0.16) } else { Color::TRANSPARENT })
        .hover(c.hover).press(c.pressed)
        .motion(motion::FAST)
        .cursor(Cursor::Pointer)
        .role("checkbox")
        .checked(on)
        .on_press(move |s: &mut State| toggle(s, target))
        .child(mark)
        .child(text(label.to_owned()).font(ty::LABEL).color(c.ink))
}

fn has_panel(s: &State) -> bool {
    matches!(s.ui.view, View::Board | View::Schematic | View::Footprint) && !super::editor(s).filter_rows().is_empty()
}

pub fn panel(s: &State, now: f64) -> Option<El> {
    if !has_panel(s) {
        return None;
    }
    let editor = super::editor(s);
    let rows = editor.filter_rows();
    let c = &s.theme.c;
    let canvas = editor.canvas();
    let filter = &s.tools.select.filter;
    let flashed: Vec<Row> = match &filter.flashed {
        Some((on, rows, until)) if *on == canvas && now < *until => rows.clone(),
        _ => Vec::new(),
    };
    let stored = s.ui.docks[dock::kind_of(s.ui.view)].filter_open;
    let expanded = stored || (!flashed.is_empty() && s.ui.panels && dock::stored_open(s, Side::Right));
    let all = rows.iter().all(|&r| r == Row::Locked || !filter.is_off(canvas, r));
    let mut header = row()
        .h(space::ROW_H)
        .px(space::ROW_PAD)
        .gap(8.0)
        .items_center()
        .cursor(Cursor::Pointer)
        .hover(c.hover).press(c.pressed)
        .role("button")
        .label("Selection filter")
        .help(s.action_name(Action::SelectionFilter))
        .help_keys(s.keymap.caps(Action::SelectionFilter))
        .on_press(|s: &mut State| s.run(Action::SelectionFilter))
        .child(text("Selection Filter".to_owned()).font(ty::LABEL_STRONG).color(c.ink));
    if !expanded {
        let on = rows.iter().filter(|&&r| !filter.is_off(canvas, r)).count();
        let line = if all { "All items".to_owned() } else { format!("{on} of {} kinds", rows.len()) };
        header = header.child(text(line).font(ty::LABEL).color(c.ink_muted));
    }
    header = header.child(spacer()).child(super::super::chrome::disclosure(c, expanded));
    let mut root = super::super::chrome::panel(c)
        .key("selection-filter")
        .w_full()
        .border_sides([0.5, 0.0, 0.0, 0.0], c.rule)
        .child(header);
    if expanded {
        root = root.child(
            col().px(4.0).pb(4.0)
                .child(check_row(s, "filter-all".into(), "All items", all, false, None))
                .child(col().children(rows.iter().map(|&r| check_row(s, format!("filter-{r:?}"), r.label(), !filter.is_off(canvas, r), flashed.contains(&r), Some(r))))),
        );
    }
    Some(root)
}

pub fn toggle_filter(s: &mut State) {
    if !has_panel(s) {
        return;
    }
    let kind = dock::kind_of(s.ui.view);
    let hidden = !s.ui.panels || !dock::stored_open(s, Side::Right);
    if hidden {
        dock::set_open(s, Side::Right, true, dock::via_of(s));
    }
    s.ui.docks[kind].filter_open = hidden || !s.ui.docks[kind].filter_open;
    dock::save(s);
}

fn show(s: &mut State, view: View, open: bool) {
    s.set_view(view);
    let kind = dock::kind_of(view);
    s.ui.docks[kind].inspector = true;
    s.ui.docks[kind].filter_open = open;
    dock::reflect(s);
}

pub fn docked_scene(s: &mut State) {
    show(s, View::Board, true);
    turn_off(s, &[Row::Vias, Row::Zones]);
}

pub fn collapsed_scene(s: &mut State) {
    show(s, View::Board, false);
    turn_off(s, &[Row::Tracks, Row::Vias]);
}

pub fn schematic_scene(s: &mut State) {
    show(s, View::Schematic, true);
    turn_off(s, &[Row::Symbols, Row::Text]);
}

pub fn flashing(s: &State, now: f64) -> Option<f64> {
    s.tools.select.filter.flashed.as_ref().map(|f| f.2).filter(|&until| now < until)
}

#[cfg(test)]
#[path = "filter_dock_tests.rs"]
mod dock_tests;
