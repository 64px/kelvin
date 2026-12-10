use rune::{Cursor, El, LiveText, Shadow, el, icon, row, spacer, text};
use rune_kit::glyphs;

use super::chrome::caps;
use super::keymap::Action;
use kelvin_engine::geom::V2;
use super::model::length;
use super::status_flash::{Field, lit, mark, transient};
use super::{State, View, viewer3d};
use crate::theme::{Colors, motion, radius, space, step, text as ty};

const SEGMENTS: [(View, &str, &str, f32, Action); 6] = [
    (View::Board, "Board", "Show the board in the PCB Editor", 64.0, Action::ViewBoard),
    (View::Schematic, "Schematic", "Show the schematic in the Schematic Editor", 88.0, Action::ViewSchematic),
    (View::Gerber, "Gerber", "Show the Gerber Viewer", 68.0, Action::ViewGerber),
    (View::Board3d, "3D", "Show the board in 3D", 44.0, Action::View3d),
    (View::Footprint, "Footprint", "Edit library footprints", 84.0, Action::FootprintEditor),
    (View::Symbol, "Symbol", "Edit library symbols", 68.0, Action::SymbolEditor),
];

const SEGMENT_H: f32 = space::ROW_H - 4.0;
pub(super) const SWITCH_W: f32 = 420.0;

pub(super) fn switch(s: &State) -> El {
    let c = &s.theme.c;
    let mut x = 0.0;
    let mut indicator = None;
    let mut segments = Vec::new();
    for (view, name, help, w, action) in SEGMENTS {
        let on = !s.manager.shown && s.ui.view == view;
        if on {
            indicator = Some((x, w));
        }
        x += w;
        segments.push(
            el().key(format!("view-{name}"))
                .size(w, SEGMENT_H)
                .center()
                .role("tab")
                .label(name)
                .focus_selected(on)
                .cursor(Cursor::Pointer)
                .help(help)
                .help_keys(s.keymap.caps(action))
                .on_press_tx(move |s: &mut State, tx| {
                    tx.instant();
                    s.manager.shown = false;
                    s.run(action);
                })
                .child(text(name).font(ty::BODY_MEDIUM).color(if on { c.ink } else { c.ink_muted }).motion(motion::AT_ONCE)),
        );
    }
    let thumb = indicator.map(|(x, w)| {
        el().key("view-indicator")
            .pin(Some(x + 2.0), Some(2.0), None, None)
            .size(w, SEGMENT_H)
            .radius(radius::SEGMENT)
            .fill(c.overlay)
            .border(0.5, c.edge)
            .box_shadow(Shadow { y: 1.0, blur: 2.0, color: c.shadow.alpha(0.5), ..Shadow::default() })
            .motion(motion::AT_ONCE)
    });
    el().key("view-switch")
        .w(SWITCH_W)
        .padding(step::HALF)
        .radius(radius::SEGMENTED)
        .fill(c.active)
        .children(thumb)
        .child(row().role("tablist").label("Views").focus_group().children(segments))
}

const COMPACT_BELOW: f32 = 1280.0;
const COMPACT_WITH_AGENT_BELOW: f32 = 1440.0;

pub(super) fn compact() -> bool {
    rune::memo::layout_size("shell").is_some_and(|[w, _]| w < COMPACT_BELOW)
}

pub fn search_trigger(s: &State) -> El {
    let c = &s.theme.c;
    let compact = compact() || (s.doc.agent.session.is_some() && rune::memo::layout_size("shell").is_some_and(|[w, _]| w < COMPACT_WITH_AGENT_BELOW));
    let trigger = row()
        .key("search")
        .h(space::ROW_H)
        .items_center()
        .radius(radius::CHIP)
        .role("button")
        .label("Search or run a command")
        .help_keys(s.keymap.caps(Action::Palette))
        .cursor(Cursor::Pointer)
        .hover(c.active)
        .press(c.pressed)
        .motion(motion::FAST)
        .on_press_tx(|s: &mut State, tx| {
            tx.instant();
            s.run(Action::Palette);
        })
        .child(icon(&glyphs::SEARCH, 16.0).color(c.ink_muted));
    if compact {
        return trigger.w(space::ROW_H).center();
    }
    trigger
        .min_w(236.0)
        .pl(step::S2)
        .pr(4.0)
        .gap(step::S2)
        .fill(c.hover)
        .border(1.0, c.rule)
        .child(text("Search or run a command").font(ty::BODY).color(c.ink_muted).grow(1.0))
        .child(caps(c, &s.keymap.caps(Action::Palette)))
}

fn field(label: &str, value: String, c: &Colors) -> El {
    row().gap(crate::theme::step::S1H).items_center().child(text(label.to_owned()).font(ty::LABEL).color(c.ink_muted)).child(text(value).font(ty::FIGURE).color(c.ink))
}

fn live(label: &str, sizing: &str, value: &LiveText, c: &Colors) -> El {
    row().gap(crate::theme::step::S1H)
        .items_center()
        .child(text(label.to_owned()).font(ty::LABEL).color(c.ink_muted))
        .child(text(sizing.to_owned()).live_text(value).font(ty::FIGURE).color(c.ink))
}

fn cursor_sizing(s: &State) -> &'static str {
    let polar = match s.ui.view {
        View::Board => s.ui.pcbnew.editing_polar_coords,
        View::Footprint => s.ui.footprint_editor.editing_polar_coords,
        _ => false,
    };
    if polar {
        "X 00000.0000  Y 00000.0000  mil  r 00000.0000  theta -000.000"
    } else if s.local_origin() != V2::ZERO {
        "X 00000.0000  Y 00000.0000  mil  dx 00000.0000  dy 00000.0000"
    } else {
        "X 00000.0000  Y 00000.0000  mil"
    }
}

pub fn status(s: &State) -> El {
    let c = &s.theme.c;
    let (grid, unit) = length(s.grid(), s.doc.cursor.units);
    let canvas = !s.manager.shown;
    let board = canvas && s.ui.view == View::Board && !s.doc.layers.is_empty();
    let active = s.doc.layer(s.doc.active_layer).map(|l| l.name.clone()).unwrap_or_default();
    let drawn = canvas && match s.ui.view {
        View::Board => s.board_drawn(),
        View::Schematic => s.sheets.is_some(),
        View::Gerber => s.gerbview.loaded() > 0,
        View::Board3d => s.viewer3d.built.is_some(),
        View::Footprint => s.footprint_editor.pcb.is_some(),
        View::Symbol => s.symbol_editor.drawn,
    };
    let left = row()
        .gap(20.0)
        .items_center()
        .children((canvas && s.ui.view != View::Board3d).then(|| mark(field(s.tr("Grid"), format!("{grid} {unit}"), c), lit(s, Field::Grid), c).key("status-grid").on_secondary_press(|s: &mut State, at, _| super::palette::menu::open_grid_menu(s, [at.x, at.y]))))
        .children(drawn.then(|| live(s.tr("Zoom"), "00000%", &s.zoom, c)))
        .children(board.then(|| {
            let layer = row().gap(8.0)
                .items_center()
                .child(el().size(10.0, 10.0).radius(radius::MARK).fill(s.layer_color(s.doc.active_layer)).motion(motion::AT_ONCE))
                .child(text(active).font(ty::LABEL).color(c.ink));
            mark(layer, lit(s, Field::Layer), c).key("status-layer")
        }))
        .children((drawn && s.ui.view != View::Board3d).then(|| text(cursor_sizing(s)).live_text(&s.cursor).font(ty::FIGURE).color(c.ink)))
        .children(transient(s));
    let sheet = match (s.ui.view, &s.sheets) {
        (View::Schematic, Some(sheets)) if canvas => Some(format!("Page {} of {}", sheets.entries[sheets.current].page, sheets.entries.len())),
        _ => None,
    };
    let right = row()
        .gap(20.0)
        .items_center()
        .children((!s.manager.shown).then(|| super::mode_chip::chips(s)).unwrap_or_default())
        .children(super::background_jobs::status_item(s))
        .children((s.ui.view == View::Schematic).then(|| s.sheets.as_ref().and_then(|sheets| sheets.status_text.clone())).flatten().map(|t| text(t).font(ty::LABEL).color(c.ink_muted)))
        .children(super::tools::status(s).map(|t| text(t).font(ty::LABEL).color(c.ink)))
        .children(sheet.map(|t| text(t).font(ty::LABEL).color(c.ink_muted)))
        .children(viewer3d::status(s))
        .children((s.keymap.preset != super::keymap::Preset::Kelvin).then(|| {
            row().key("status-keymap")
                .px(crate::theme::step::S1H)
                .h(space::STATUS_H - 4.0)
                .items_center()
                .radius(radius::ROW)
                .hover(c.hover).press(c.pressed)
                .cursor(Cursor::Pointer)
                .role("button")
                .label(s.keymap.preset.name())
                .help(s.action_name(Action::SwitchKeymap))
                .help_keys(s.keymap.caps(Action::SwitchKeymap))
                .on_press(|s: &mut State| s.run(Action::SwitchKeymap))
                .child(text(s.keymap.preset.name()).font(ty::LABEL).color(c.ink_muted))
        }))
        .children(crate::update_notice::notice(s))
        .children(s.engine.is_some().then(|| text(if unsaved(s) { "Edited" } else { "Saved" }).font(ty::LABEL).color(c.ink_muted)));
    row().key("status")
        .h(space::STATUS_H)
        .px(space::EDGE)
        .items_center()
        .fill(c.substrate)
        .border_sides([0.5, 0.0, 0.0, 0.0], c.rule)
        .child(left)
        .child(spacer())
        .child(right)
}



pub(super) fn unsaved(s: &State) -> bool {
    s.doc.dirty || s.symbol_editor.edited || s.unsaved_work()
}
