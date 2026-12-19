use std::collections::HashSet;

use kelvin_engine::core::Call;
use serde_json::json;

use super::super::workspace::{self, split};
use super::super::{State, View, dock};

pub(in crate::shell) fn drawing(s: &mut State) {
    s.begin_tour().expect("the practice board opens");
}

pub(in crate::shell) fn board(s: &mut State) {
    drawing(s);
    s.tour_show_board(true);
}

pub(in crate::shell) fn from_tabs(s: &mut State) {
    super::super::workspace::scenes::tabs(s);
    drawing(s);
}

pub(in crate::shell) fn origin(s: &mut State) {
    workspace::scenes::tabs(s);
    workspace::activate(s, 2);
    s.set_view(View::Board);
    split::toggle(s);
    let footprints: Vec<_> = s.engine.as_ref().and_then(|engine| engine.design().board.as_ref()).map(|(_, board)| board.footprints.iter().map(|footprint| footprint.uuid).collect()).unwrap_or_default();
    if let [first, second, ..] = footprints[..] {
        s.set_selection(HashSet::from([first]));
        s.engine_call(Call { command: "item.delete".into(), args: json!({ "ids": [second.to_string()] }) });
    }
    dock::toggle_checks(s);
}

pub(in crate::shell) fn invite(s: &mut State) {
    workspace::scenes::tabs(s);
    workspace::activate(s, 2);
    s.ui.toasts.clear();
    let revision = s.engine.as_ref().map_or(0, |engine| engine.revision());
    s.tour_entry = Some(super::Entry::Invite(super::entry::Invite::Waiting(revision)));
}

pub(in crate::shell) fn prepare(s: &mut State) {
    workspace::scenes::tabs(s);
    workspace::activate(s, 2);
    s.tour_entry = Some(super::entry::stalled(s.ui.now));
}

pub(in crate::shell) fn restore(s: &mut State) {
    origin(s);
    s.tour_entry = Some(super::Entry::At(6.0));
}
