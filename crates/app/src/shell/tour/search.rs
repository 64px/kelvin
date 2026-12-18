use rune::{El, TextEdit, row, text};

use super::super::chrome::{self, Weight};
use super::super::keymap::Action;
use super::super::palette::Target;
use super::super::State;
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
            .pb(8.0)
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
