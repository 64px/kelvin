use rune::{El, TextEdit, el, row, text};

use kelvin_engine::kiid::Kiid;

use super::super::chrome::{self, Weight};
use super::super::keymap::Action;
use super::super::palette::menu::{Pick, Row};
use super::super::palette::Target;
use super::super::State;
use crate::theme::{radius, step, stroke, text as ty};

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

pub(in crate::shell) fn highlight(s: &State, target: &Target) -> bool {
    if s.tour.is_none() { return false; }
    match target {
        Target::Engine("board.optimize_tracks") => true,
        Target::Command(Action::RunDrc) => super::view::phase(s) == super::view::Phase::Search,
        Target::Part(i) => s.doc.components[*i].reference == "R1" && super::view::phase(s) == super::view::Phase::Drawing,
        _ => false,
    }
}

pub(in crate::shell) fn outline(s: &State) -> El {
    let c = &s.theme.c;
    el().key("tour-result").pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .radius(radius::SHEET_ROW).border(stroke::RING, c.accent)
        .fill(c.accent.alpha(0.07)).inert().a11y_hidden()
}

pub fn help(s: &State) -> Option<El> {
    s.tour.as_ref()?;
    let c = &s.theme.c;
    let filter = |key, label, prefix: &'static str| {
        let active = s.ui.query.text.starts_with(prefix);
        row().key(key).gap(step::S1H).items_center().px(step::S2).h(28.0)
            .radius(radius::ROW)
            .fill(if active { c.accent_wash } else { rune::Color::TRANSPARENT })
            .cursor(rune::Cursor::Pointer).hover(c.hover).press(c.pressed)
            .focusable(true).role("button").label(format!("Search {label} with {prefix}"))
            .child(chrome::caps(c, &[prefix.into()]))
            .child(text(label).font(ty::LABEL_STRONG).color(if active { c.ink } else { c.ink_muted }))
            .on_press_tx(move |s: &mut State, tx| {
                let query = s.ui.query.text.trim_start_matches(['>', '@', '#']).trim_start();
                search_for(s, tx, &format!("{}{query}", if active { "" } else { prefix }));
            })
    };
    Some(row().key("tour-search-help").px(step::S1).gap(step::S2).h(44.0).items_center()
        .child(filter("tour-commands", "Commands", ">"))
        .child(filter("tour-parts", "Parts", "@"))
        .child(filter("tour-nets", "Nets", "#")))
}

fn search_for(s: &mut State, tx: &mut rune::Tx, query: &str) {
    tx.instant();
    s.ui.query = TextEdit::new(query);
    s.ui.palette_index = 0;
    tx.focus_when_shown("query", false);
    tx.scroll_into_view_in("palette-tree", "hit0");
}

pub fn empty(s: &State) -> Option<El> {
    use super::view::{Phase, phase};
    s.tour.as_ref()?;
    let c = &s.theme.c;
    let (key, query, hint) = match phase(s) {
        Phase::Drawing => ("tour-try-part", "@R1", "Find R1 on this sheet"),
        Phase::Search => ("tour-try-drc", "drc", "Find Design Rules Checker"),
        Phase::Cleanup => ("tour-try-optimize", ">optimize", "Find Optimize tracks"),
        _ => ("tour-try-part", "@R1", "Find R1 in this project"),
    };
    Some(row().px(step::S3).gap(step::S2).h(44.0).items_center()
        .child(text(if s.ui.query.text.is_empty() { hint } else { "No matches" }).font(ty::BODY).color(c.ink_muted))
        .child(chrome::button(&s.theme.kit, key, query, Weight::Secondary).h(28.0)
            .label(format!("Search for {query}")).on_press_tx(move |s: &mut State, tx| search_for(s, tx, query))))
}

pub fn pad_menu(s: &State, pad: Option<Kiid>) -> Vec<Row> {
    let Some(pad) = pad.filter(|pad| s.tour.as_ref().is_some_and(|tour| *pad == tour.anchors.pads[0])) else { return Vec::new() };
    vec![Row::Item { label: s.tr("Route").to_owned(), keys: s.keymap.caps(Action::RouteSingleTrack), pick: Pick::RoutePad(pad), disabled: None, checked: None }]
}
