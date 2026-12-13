use rune::{Cursor, El, LiveText, Shadow, el, icon, row, text};
use rune_kit::glyphs;

use super::chrome::caps;
use super::keymap::Action;
use super::workspace::split;
use kelvin_engine::geom::V2;
use super::{State, View, icons};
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

pub(super) const ICON_SWITCH_W: f32 = 6.0 * space::ICON_BUTTON + 4.0;

pub(super) fn switch(s: &State, width: f32) -> El {
    let c = &s.theme.c;
    let other_half = split::showing_both(s).then(|| {
        let pair = *s.split;
        if pair.left == s.ui.view { pair.right } else { pair.left }
    });
    let mut x = 0.0;
    let mut indicator = None;
    let mut segments = Vec::new();
    for (view, name, help, w, action) in SEGMENTS {
        let on = !s.manager.shown && s.ui.view == view;
        let ink = if on { c.ink } else { c.ink_muted };
        let (w, face) = if width == ICON_SWITCH_W {
            let glyph = match view {
                View::Board => &icons::ROUTE, View::Schematic => &icons::SHEET, View::Gerber => &icons::LAYERS,
                View::Board3d => &icons::PACKAGE, View::Footprint => &icons::PAD, View::Symbol => &icons::SYMBOL,
            };
            (space::ICON_BUTTON, icon(glyph, 14.0).color(ink))
        } else {
            (w, text(name).font(ty::BODY_MEDIUM).color(ink).motion(motion::AT_ONCE))
        };
        let dotted = other_half == Some(view);
        if on {
            indicator = Some((x, w));
        }
        x += w;
        let dot = dotted.then(|| el().key(format!("view-{name}-dot")).absolute((w - 4.0) / 2.0, SEGMENT_H - 6.0).size(4.0, 4.0).radius(radius::FULL).fill(c.ink.alpha(0.5)).a11y_hidden());
        segments.push(
            el().key(format!("view-{name}"))
                .size(w, SEGMENT_H)
                .center()
                .role("tab")
                .label(if dotted { format!("{name}, other half") } else { name.to_owned() })
                .focus_selected(on)
                .cursor(Cursor::Pointer)
                .help(help)
                .help_keys(s.keymap.caps(action))
                .on_press_tx(move |s: &mut State, tx| {
                    tx.instant();
                    s.manager.shown = false;
                    s.run(action);
                })
                .child(face)
                .children(dot),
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
        .w(width)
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
    let compact = compact() || (s.doc.agent.session.is_some() && rune::memo::layout_size("shell").is_some_and(|[w, _]| w <= COMPACT_WITH_AGENT_BELOW));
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

pub(super) fn field(label: &str, value: String, c: &Colors) -> El {
    row().gap(crate::theme::step::S1H).items_center().child(text(label.to_owned()).font(ty::LABEL).color(c.ink_muted)).child(text(value).font(ty::FIGURE).color(c.ink))
}

pub(super) fn live(label: &str, sizing: &str, value: &LiveText, c: &Colors) -> El {
    row().gap(crate::theme::step::S1H)
        .items_center()
        .child(text(label.to_owned()).font(ty::LABEL).color(c.ink_muted))
        .child(text(sizing.to_owned()).live_text(value).font(ty::FIGURE).color(c.ink))
}

pub(super) fn cursor_sizing(s: &State) -> String {
    let unit = s.doc.cursor.units.short_name();
    let polar = match s.ui.view {
        View::Board => s.ui.pcbnew.editing_polar_coords,
        View::Footprint => s.ui.footprint_editor.editing_polar_coords,
        _ => false,
    };
    if polar {
        format!("X 00000.0000  Y 00000.0000  {unit}  r 00000.0000  theta -000.000°")
    } else if s.local_origin() != V2::ZERO {
        format!("X 00000.0000  Y 00000.0000  {unit}  dx 00000.0000  dy 00000.0000")
    } else {
        format!("X 00000.0000  Y 00000.0000  {unit}")
    }
}

pub(super) fn unsaved(s: &State) -> bool {
    s.doc.dirty || s.symbol_editor.edited || s.unsaved_work()
}
