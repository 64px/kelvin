use rune::{El, TextEdit, row, text};

use kelvin_engine::kiid::Kiid;

use super::super::chrome::{self, Weight};
use super::super::keymap::Action;
use super::super::palette::menu::{Pick, Row};
use super::super::palette::Target;
use super::super::State;
use super::facts::{Check, Note};
use crate::theme::text as ty;

const ALLOWED: [Action; 7] = [Action::RunDrc, Action::ViewBoard, Action::ViewSchematic, Action::ToggleChecks, Action::RouteSingleTrack, Action::Undo, Action::Redo];
const LISTED: [Action; 3] = [Action::RunDrc, Action::ViewBoard, Action::ViewSchematic];

pub fn allows(target: &Target) -> bool {
    matches!(target, Target::Command(action) if ALLOWED.contains(action))
}

pub fn listed() -> Vec<Target> {
    LISTED.into_iter().map(Target::Command).collect()
}

pub const GROUP: &str = "Tour commands";

pub fn help(s: &State) -> Option<El> {
    s.tour.as_ref()?;
    let c = &s.theme.c;
    let empty = s.ui.query.text.is_empty();
    Some(
        row()
            .key("tour-search-help")
            .px(12.0)
            .h(36.0)
            .gap(12.0)
            .items_center()
            .child(text("Search finds commands, parts and nets.").font(ty::LABEL).color(c.ink_muted))
            .children(empty.then(|| {
                chrome::button(&s.theme.kit, "tour-try-drc", "Try \u{201c}drc\u{201d}", Weight::Secondary).on_press_tx(|s: &mut State, tx| {
                    tx.instant();
                    s.ui.query = TextEdit::new("drc");
                    s.ui.palette_index = 0;
                    tx.focus_when_shown("query", false);
                })
            })),
    )
}

pub fn pad_menu(s: &State, pad: Option<Kiid>) -> Vec<Row> {
    let (Some(pad), Some(tour)) = (pad, s.tour.as_ref()) else { return Vec::new() };
    let checked = s.tour_facts().is_some_and(|facts| facts.check != Check::Never);
    let refused = if pad != tour.anchors.pads[0] {
        Some(Note::StartAtR1)
    } else if !checked {
        Some(Note::CheckFirst)
    } else {
        None
    };
    vec![Row::Item { label: s.tr("Route").to_owned(), keys: s.keymap.caps(Action::RouteSingleTrack), pick: Pick::RoutePad(pad), disabled: refused.map(Note::words), checked: None }]
}
