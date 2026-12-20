use rune::{El, TextEdit, el, row, text};

use kelvin_engine::kiid::Kiid;

use super::super::chrome::{self, Weight};
use super::super::keymap::Action;
use super::super::palette::menu::{Pick, Row};
use super::super::palette::Target;
use super::super::State;
use crate::theme::{radius, step, text as ty};

const ALLOWED: [Action; 7] = [Action::RunDrc, Action::ViewBoard, Action::ViewSchematic, Action::ToggleChecks, Action::RouteSingleTrack, Action::Undo, Action::Redo];

pub(in crate::shell) fn cleanup(s: &State) -> bool {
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
    let c = &s.theme.c;
    if s.tour.as_ref()?.review.is_some() {
        let filter = |key, label, prefix: &'static str| {
            let active = s.ui.query.text.starts_with(prefix);
            row().key(key).gap(step::S1H).items_center().px(8.0).h(28.0)
                .radius(radius::ROW)
                .fill(if active { c.accent_wash } else { rune::Color::TRANSPARENT })
                .cursor(rune::Cursor::Pointer).hover(c.hover).press(c.pressed)
                .focusable(true).role("button").label(format!("Search {label} with {prefix}"))
                .child(chrome::caps(c, &[prefix.into()]))
                .child(text(label).font(ty::LABEL_STRONG).color(c.ink))
                .on_press_tx(move |s: &mut State, tx| {
                    tx.instant();
                    let query = s.ui.query.text.trim_start_matches(['>', '@', '#']).trim_start();
                    s.ui.query = TextEdit::new(&format!("{}{query}", if active { "" } else { prefix }));
                    s.ui.palette_index = 0;
                    tx.focus_when_shown("query", false);
                    tx.scroll_into_view_in("palette-tree", "hit0");
                })
        };
        return Some(row().key("tour-search-help").px(8.0).gap(4.0).h(36.0).items_center()
            .child(filter("tour-commands", "Commands", ">"))
            .child(filter("tour-parts", "Parts", "@"))
            .child(filter("tour-nets", "Nets", "#")));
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
    let tour = s.tour.as_ref()?;
    let c = &s.theme.c;
    if tour.review.is_some() {
        let hint = match s.ui.query.text.chars().next() {
            None => "Try @R1 to select the footprint, or # to browse nets.",
            Some('@') => "No matching part. Try @R1.",
            Some('#') => "No matching net. Type # to browse all nets.",
            _ if cleanup(s) => "No match. Try >optimize.",
            _ => "No match. Try @R1 or # to explore the board.",
        };
        return Some(text(hint).font(ty::BODY).color(c.ink_muted).px(12.0).py(8.0));
    }
    if s.ui.query.text.is_empty() {
        return Some(el().h(0.0));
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
