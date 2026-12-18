use std::cell::Cell;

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
