use rune::{El, Icon, col, row, text};

use super::super::tools::{self, SymbolDrawKind as DrawKind};
use crate::shell::chrome::{disabled_with, icon_button, pill};
use crate::shell::icons;
use crate::shell::keymap::Action;
use crate::shell::toolbar_config::ToolbarEditor;
use crate::shell::view_strip;
use crate::shell::{State, View};
use crate::theme::{space, text as ty};

const BUTTON: f32 = space::ICON_BUTTON;

pub(crate) const KINDS: [DrawKind; 10] = [DrawKind::Pin, DrawKind::Rectangle, DrawKind::Circle, DrawKind::Arc, DrawKind::Bezier, DrawKind::Polyline, DrawKind::Polygon, DrawKind::Text, DrawKind::TextBox, DrawKind::Anchor];

fn glyph(kind: DrawKind) -> &'static Icon {
    match kind {
        DrawKind::Pin => &icons::PIN,
        DrawKind::Rectangle => &icons::RECTANGLE,
        DrawKind::Circle => &icons::CIRCLE,
        DrawKind::Arc => &icons::ARC,
        DrawKind::Bezier => &icons::BEZIER,
        DrawKind::Polyline => &icons::POLYLINE,
        DrawKind::Polygon => &icons::POLYGON,
        DrawKind::Text => &icons::TEXT,
        DrawKind::TextBox => &icons::TEXT_BOX,
        DrawKind::Anchor => &icons::ANCHOR,
    }
}

const FLYOUT_GAP: f32 = 6.0;
const MORE_TOOLS: &str = "sym-tools-more";

pub fn strip(s: &State, room: f32) -> Option<El> {
    if s.ui.view != View::Symbol || s.symbol_editor.open.is_none() {
        return None;
    }
    let c = &s.theme.c;
    let running = tools::drawing(s);
    let locked = s.symbol_drawing_locked();
    let select = icon_button(c, "sym-tool-select".into(), &icons::POINTER, BUTTON, running.is_none())
        .label("Select")
        .help("Select")
        .help_keys(s.keymap.caps(Action::ClearSelection))
        .on_press(|s: &mut State| tools::selection_tool(s));
    let glyph_of = |action: Action| Some(KINDS.iter().find(|kind| kind.action() == action).map_or(&icons::LAYERS, |&kind| glyph(kind)));
    let running_of = |action: Action| running.is_some_and(|kind| kind.action() == action);
    let fixed = 3.0 * (BUTTON + 2.0) + 2.0 * space::STRIP_PAD;
    let (drawn, hidden) = view_strip::buttons(s, "sym-tool", ToolbarEditor::SymbolEditor, room - fixed, &glyph_of, &running_of, &|action| KINDS.iter().any(|kind| kind.action() == action).then_some(c.ink));
    let buttons: Vec<El> = drawn.into_iter().map(|button| match &locked {
        Some(reason) => disabled_with(button, Some(reason.as_str())),
        None => button,
    }).collect();
    let overflow = (!hidden.is_empty()).then(|| {
        let open = s.palette.menu.as_ref().is_some_and(|menu| menu.anchor == Some(MORE_TOOLS));
        let button = icon_button(c, MORE_TOOLS.into(), &rune_kit::glyphs::CHEVRON_UP, BUTTON, open).label("More tools").help("More tools");
        match &locked {
            Some(reason) => disabled_with(button, Some(reason.as_str())),
            None => button.on_press(move |s: &mut State| crate::shell::palette::menu::toggle_flyout_after(s, MORE_TOOLS, &hidden, &[])),
        }
    });
    let delete = icon_button(c, "sym-tool-delete".into(), &icons::REMOVE, BUTTON, matches!(s.tools.active, Some(tools::Active::Delete)))
        .label("Delete")
        .help("Delete")
        .help_keys(s.keymap.caps(Action::DeleteTool))
        .on_press(|s: &mut State| s.run(Action::DeleteTool));
    let more = icon_button(c, "sym-tool-actions".into(), &icons::MORE, BUTTON, s.symbol_editor.actions_open)
        .label("More")
        .help("All symbol tools and commands")
        .on_press(|s: &mut State| s.symbol_editor.actions_open = !s.symbol_editor.actions_open);
    let flyout = s.symbol_editor.actions_open.then(|| crate::shell::palette::menu::toolbar_panel(s));
    let hint = locked.map(|_| text(format!("Derived from {}. Its drawing is the parent's.", s.symbol_editor.parent)).font(ty::LABEL).color(c.ink));
    let pill = pill(c).key("sym-tools").px(space::STRIP_PAD).gap(crate::theme::step::HALF).child(select).children(buttons).children(overflow).child(delete).child(more);
    Some(col().key("sym-strip").gap(FLYOUT_GAP).items_center().children(flyout).children(hint).child(pill))
}

pub fn row_of(s: &State, frame: &crate::shell::frame::Frame) -> Option<El> {
    let room = frame.focus_rect(s)[2] - 2.0 * space::EDGE;
    strip(s, room).map(|strip| frame.pin_in_focus(s, row().key("sym-tools-row").justify_center().child(strip), None, Some(0.0), Some(crate::shell::frame::PALETTE_BOTTOM), Some(0.0)))
}
