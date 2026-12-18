use std::cell::Cell;

use kelvin_engine::geom::V2;
use serde_json::json;

use super::super::tools::Active;
use super::super::State;

const NET: &str = "Net-(D1-A)";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Check {
    Never,
    Stale,
    Fresh { errors: usize, warnings: usize },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Facts {
    pub open: bool,
    pub check: Check,
    pub armed: bool,
    pub routing: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Note {
    CheckFirst,
    StartAtR1,
    FinishAtD1,
}

impl Note {
    pub fn words(self) -> &'static str {
        match self {
            Note::CheckFirst => "Check the board first to find the missing connection.",
            Note::StartAtR1 => "Start at R1, pad 2.",
            Note::FinishAtD1 => "Finish at D1, pad 2.",
        }
    }
}

#[derive(Default)]
pub struct Edge {
    seen: Cell<Option<(u64, bool)>>,
}

impl Edge {
    fn open(&self, state: &State) -> bool {
        let Some(engine) = state.engine.as_ref() else { return false };
        let revision = engine.revision();
        if let Some((seen, open)) = self.seen.get()
            && seen == revision
        {
            return open;
        }
        let open = engine
            .query("board.ratsnest", &json!({ "net": NET }))
            .ok()
            .and_then(|answer| answer["edges"].as_array().map(|edges| edges.iter().any(|edge| edge["visible"].as_bool() == Some(true))))
            .unwrap_or(false);
        self.seen.set(Some((revision, open)));
        open
    }
}

impl State {
    pub(super) fn tour_facts(&self) -> Option<Facts> {
        let tour = self.tour.as_ref()?;
        let revision = self.engine.as_ref()?.revision();
        let check = match (*self.checks.ran_at, self.checks.drc.as_ref()) {
            (Some(ran), Some(finished)) if ran == revision && !finished.cancelled => Check::Fresh { errors: finished.markers.errors, warnings: finished.markers.warnings },
            (Some(_), Some(_)) => Check::Stale,
            _ => Check::Never,
        };
        let (armed, routing) = match &self.tools.active {
            Some(Active::Route(route)) => (true, route.routing()),
            _ => (false, false),
        };
        Some(Facts { open: tour.edge.open(self), check, armed, routing })
    }
}

impl State {
    pub(in crate::shell) fn tour_note(&mut self, note: Note) {
        let Some(facts) = self.tour_facts() else { return };
        if let Some(tour) = self.tour.as_mut() {
            tour.note = Some((note, facts));
        }
    }

    pub(super) fn tour_noted(&self) -> Option<Note> {
        let (note, at) = self.tour.as_ref()?.note?;
        (self.tour_facts()? == at).then_some(note)
    }

    pub(in crate::shell) fn tour_may_route(&mut self) -> bool {
        if self.tour.is_none() {
            return true;
        }
        let checked = self.tour_facts().is_some_and(|facts| facts.check != Check::Never);
        if !checked {
            self.tour_note(Note::CheckFirst);
        }
        checked
    }

    pub(in crate::shell) fn tour_route_goal(&mut self) -> Option<(V2, Note)> {
        let facts = self.tour_facts()?;
        let anchors = &self.tour.as_ref()?.anchors;
        let at = |index: usize| V2::new(anchors.board[index][0] as i32, anchors.board[index][1] as i32);
        Some(if facts.routing { (at(1), Note::FinishAtD1) } else { (at(0), Note::StartAtR1) })
    }
}
