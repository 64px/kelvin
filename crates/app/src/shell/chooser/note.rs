use rune::{El, TextEdit, col, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize};

use super::super::State;
use super::{Chooser, FILTER, LIMIT, loading, search_again};
use crate::theme::text as ty;

pub(super) fn connections(chooser: &Chooser, count: usize) -> String {
    let noun = match (chooser.footprints, count) {
        (true, 1) => "pad",
        (true, _) => "pads",
        (false, 1) => "pin",
        (false, _) => "pins",
    };
    format!("{count} {noun}")
}

pub(super) fn detail(s: &State, chooser: &Chooser) -> Option<El> {
    let c = &s.theme.c;
    let filter = chooser.filter.text.trim();
    let line = match (chooser.hit(), filter.is_empty()) {
        (Some(hit), _) if chooser.unfold.is_some() => format!("{} · a wire and a label of this name, from the bus", hit.lib_id),
        (None, _) if chooser.unfold.is_some() => "No matching bus member.".to_owned(),
        (Some(_), _) if chooser.tree() => return None,
        (_, false) if loading(s) => "Loading libraries…".to_owned(),
        (Some(_), _) if chooser.total > LIMIT => format!("Showing the first {LIMIT} of {} matches. Refine your search to see more.", chooser.total),
        (Some(_), _) => return None,
        (None, true) if chooser.blocks.is_some() => return None,
        (None, true) if chooser.footprints => "Type a name, a package such as 0603, or a keyword.".to_owned(),
        (None, true) => "Type a name, a value such as 10k, or a keyword.".to_owned(),
        (None, false) if chooser.online.rows() > 0 && chooser.hits.is_empty() => format!("\u{201c}{filter}\u{201d} is not in your libraries."),
        (None, false) if chooser.online.rows() > 0 => return None,
        (None, false) if chooser.footprints => format!("No footprint matches \u{201c}{filter}\u{201d}."),
        (None, false) => format!("No symbol matches \u{201c}{filter}\u{201d}."),
    };
    let recover = (chooser.hit().is_none() && !filter.is_empty() && chooser.hits.is_empty() && !loading(s)).then(|| {
        Button::new("Clear filter").variant(ButtonVariant::Ghost).control_size(ControlSize::Regular)
            .on_press_tx(|s: &mut State, tx: &mut rune::Tx| {
                if let Some(chooser) = s.chooser.as_mut() {
                    chooser.filter = TextEdit::new("");
                }
                search_again(s);
                tx.focus_when_shown(FILTER, false);
            })
            .build(&s.theme.kit).key("chooser-clear-filter")
    });
    Some(col().key("chooser-note").px(8.0).pt(8.0).gap(4.0).child(text(line).font(ty::LABEL).color(c.ink_muted).wrap()).children(recover.map(|button| row().child(button))))
}
