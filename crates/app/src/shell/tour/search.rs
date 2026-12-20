use rune::{El, TextEdit, el, row, text};

use kelvin_engine::kiid::Kiid;

use super::super::chrome::{self, Weight};
use super::super::keymap::Action;
use super::super::palette::menu::{Pick, Row};
use super::super::palette::Target;
use super::super::State;
use crate::theme::text as ty;

const ALLOWED: [Action; 7] = [Action::RunDrc, Action::ViewBoard, Action::ViewSchematic, Action::ToggleChecks, Action::RouteSingleTrack, Action::Undo, Action::Redo];

fn cleanup(s: &State) -> bool {
    s.ui.view == super::super::View::Board && super::view::phase(s) == super::view::Phase::Cleanup
}

pub fn optimize(s: &mut State, tx: &mut rune::Tx) {
    if !cleanup(s) {
        return;
    }
    tx.instant();
    s.ui.palette_open = false;
    s.review_sample(super::review::Review::Optimize);
    tx.focus_when_shown("agent-summary", tx.by_keys());
}

pub fn allows(s: &State, target: &Target) -> bool {
    matches!(target, Target::Part(_) | Target::Net(_))
        || matches!(target, Target::Command(action) if ALLOWED.contains(action))
        || (matches!(target, Target::Engine("board.optimize_tracks")) && cleanup(s))
}

pub fn allows_pick(pick: &Pick) -> bool {
    matches!(pick, Pick::Run(Target::Command(_)) | Pick::RoutePad(_) | Pick::CancelTool | Pick::ZoomPreset(_) | Pick::View(_) | Pick::Layer(_) | Pick::Net(_))
}

pub fn help(s: &State) -> Option<El> {
    s.tour.as_ref()?;
    let c = &s.theme.c;
    if cleanup(s) {
        return Some(text("Optimize tracks will preview changes on R1 → D1 only.").font(ty::LABEL).color(c.ink_muted).px(12.0).py(8.0));
    }
    let empty = s.ui.query.text.is_empty();
    Some(
        row()
            .key("tour-search-help")
            .px(12.0)
            .h(36.0)
            .gap(12.0)
            .items_center()
            .child(text("Search for a command, a reference like R1 or a net.").font(ty::LABEL).color(c.ink_muted))
            .children(empty.then(|| try_drc(s))),
    )
}

pub fn empty(s: &State) -> Option<El> {
    s.tour.as_ref()?;
    if s.ui.query.text.is_empty() {
        return Some(el().h(0.0));
    }
    let c = &s.theme.c;
    if cleanup(s) {
        return Some(text("No match. Search for “Optimize tracks”.").font(ty::BODY).color(c.ink_muted).px(12.0).py(8.0));
    }
    Some(row().h(56.0).px(12.0).gap(12.0).items_center().child(text("No match. Try a command, a part such as R1, or a net.").font(ty::BODY).color(c.ink_muted)).child(try_drc(s)))
}

fn try_drc(s: &State) -> El {
    chrome::button(&s.theme.kit, "tour-try-drc", "Search for “drc”", Weight::Secondary).h(28.0).on_press_tx(|s: &mut State, tx| {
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
