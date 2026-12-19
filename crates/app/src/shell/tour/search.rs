use rune::{El, TextEdit, row, text};

use kelvin_engine::kiid::Kiid;

use super::super::chrome::{self, Weight};
use super::super::keymap::Action;
use super::super::palette::menu::{Pick, Row};
use super::super::palette::Target;
use super::super::State;
use crate::theme::text as ty;

const ALLOWED: [Action; 7] = [Action::RunDrc, Action::ViewBoard, Action::ViewSchematic, Action::ToggleChecks, Action::RouteSingleTrack, Action::Undo, Action::Redo];
const LISTED: [Action; 3] = [Action::RunDrc, Action::ViewBoard, Action::ViewSchematic];

pub fn allows(target: &Target) -> bool {
    matches!(target, Target::Part(_) | Target::Net(_)) || matches!(target, Target::Command(action) if ALLOWED.contains(action))
}

pub fn allows_pick(pick: &Pick) -> bool {
    matches!(pick, Pick::Run(Target::Command(_)) | Pick::RoutePad(_) | Pick::CancelTool | Pick::ZoomPreset(_) | Pick::View(_) | Pick::Layer(_) | Pick::Net(_))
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
            .child(text("Search runs a few commands on this practice board.").font(ty::LABEL).color(c.ink_muted))
            .children(empty.then(|| try_drc(s))),
    )
}

pub fn empty(s: &State) -> Option<El> {
    s.tour.as_ref()?;
    let c = &s.theme.c;
    Some(row().h(56.0).px(12.0).gap(12.0).items_center().child(text("No match. Practice search runs a few commands.").font(ty::BODY).color(c.ink_muted)).child(try_drc(s)))
}

fn try_drc(s: &State) -> El {
    chrome::button(&s.theme.kit, "tour-try-drc", "Try \u{201c}drc\u{201d}", Weight::Secondary).h(28.0).on_press_tx(|s: &mut State, tx| {
        tx.instant();
        s.ui.query = TextEdit::new("drc");
        s.ui.palette_index = 0;
        tx.focus_when_shown("query", false);
    })
}

pub fn pad_menu(s: &State, pad: Option<Kiid>) -> Vec<Row> {
    let Some(pad) = pad.filter(|pad| s.tour.as_ref().is_some_and(|tour| *pad == tour.anchors.pads[0])) else { return Vec::new() };
    vec![Row::Item { label: s.tr("Route").to_owned(), keys: s.keymap.caps(Action::RouteSingleTrack), pick: Pick::RoutePad(pad), disabled: None, checked: None }]
}
