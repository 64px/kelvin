use std::cell::Cell;

use kelvin_engine::geom::V2;
use kelvin_engine::kiid::Kiid;
use kelvin_engine::pcb::drc::code::DrcCode;
use kelvin_engine::pcb::track::BoardTrack;
use serde_json::{Value, json};

use super::super::tools::Active;
use super::super::State;

pub(super) const NET: &str = "Net-(D1-A)";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Check {
    Never,
    Stale,
    Fresh { errors: usize, warnings: usize },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Link {
    Unknown,
    Open,
    Joined,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Facts {
    pub link: Link,
    pub check: Check,
    pub armed: bool,
    pub routing: bool,
    pub expected: bool,
    pub seen: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Note {
    CheckFirst,
    CheckAgain,
    Connected,
    Unreadable,
    StartAtR1,
    RightClickR1,
    FinishAtD1,
    Unexpected,
}

impl Note {
    pub fn words(self) -> &'static str {
        match self {
            Note::CheckFirst => "Check the board first to find the missing connection.",
            Note::CheckAgain => "The board changed. Run DRC again first.",
            Note::Connected => "R1 and D1 are already connected.",
            Note::Unreadable => "Kelvin could not read this connection.",
            Note::StartAtR1 => "Start at R1, pad 2.",
            Note::RightClickR1 => "Right-click pad 2 of R1 and choose Route.",
            Note::FinishAtD1 => "Finish at D1, pad 2.",
            Note::Unexpected => "DRC found something other than the gap. Run DRC again.",
        }
    }
}

#[derive(Default)]
pub struct Edge {
    seen: Cell<Option<(u64, Link)>>,
}

impl Edge {
    fn link(&self, state: &State) -> Link {
        let Some(engine) = state.engine.as_ref() else { return Link::Unknown };
        let revision = engine.revision();
        if let Some((seen, link)) = self.seen.get()
            && seen == revision
        {
            return link;
        }
        let link = Self::read(state, engine);
        self.seen.set(Some((revision, link)));
        link
    }

    pub fn retry(&self) {
        self.seen.set(None);
    }

    fn read(state: &State, engine: &kelvin_engine::core::Engine) -> Link {
        let Some(tour) = state.tour.as_ref() else { return Link::Unknown };
        let ids = tour.anchors.pads.map(|pad| pad.to_string());
        let ratsnest = engine.query("board.ratsnest", &json!({ "net": NET })).ok();
        match link_of(&ids, ratsnest.as_ref(), || engine.query("board.nets", &json!({})).ok()) {
            Link::Joined if !copper_joins(engine, &tour.anchors.pads) => Link::Unknown,
            link => link,
        }
    }
}

pub(super) fn copper_joins(engine: &kelvin_engine::core::Engine, pads: &[Kiid; 2]) -> bool {
    let Some((_, board)) = engine.design().board.as_ref() else { return false };
    let pad = |id: &Kiid| board.footprints.iter().flat_map(|footprint| footprint.pads.iter()).find(|pad| pad.uuid == *id);
    let (Some(from), Some(to)) = (pad(&pads[0]), pad(&pads[1])) else { return false };
    if from.net == 0 || from.net != to.net {
        return false;
    }
    let segments: Vec<(V2, V2)> = board.tracks.iter().filter_map(|item| match item {
        BoardTrack::Track(track) if track.net == from.net => Some((track.start, track.end)),
        _ => None,
    }).collect();
    let mut reached = vec![from.pos];
    let mut grew = true;
    while grew {
        grew = false;
        for &(a, b) in &segments {
            for (near, far) in [(a, b), (b, a)] {
                if reached.contains(&near) && !reached.contains(&far) {
                    reached.push(far);
                    grew = true;
                }
            }
        }
    }
    reached.contains(&to.pos)
}

pub(super) fn link_of(ids: &[String; 2], ratsnest: Option<&Value>, nets: impl FnOnce() -> Option<Value>) -> Link {
    let Some(edges) = ratsnest.and_then(|answer| answer["edges"].as_array()) else { return Link::Unknown };
    let joins = |edge: &Value| {
        let ends = [edge["source"]["id"].as_str(), edge["target"]["id"].as_str()];
        ids.iter().all(|id| ends.contains(&Some(id.as_str())))
    };
    if edges.iter().any(joins) {
        return Link::Open;
    }
    if !edges.is_empty() {
        return Link::Unknown;
    }
    let Some(nets) = nets() else { return Link::Unknown };
    let joined = nets["nets"].as_array().and_then(|list| list.iter().find(|net| net["name"] == NET)).is_some_and(|net| net["pads"].as_u64() >= Some(2) && net["unconnected"].as_u64() == Some(0));
    if joined { Link::Joined } else { Link::Unknown }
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
        let expected = matches!(check, Check::Fresh { errors, .. } if errors > 0) && self.tour_finding();
        let seen = tour.found.is_some_and(|found| found < revision);
        Some(Facts { link: tour.edge.link(self), check, armed, routing, expected, seen })
    }

    fn tour_finding(&self) -> bool {
        let Some(tour) = self.tour.as_ref() else { return false };
        self.checks.drc.iter().flat_map(|finished| finished.markers.markers.iter()).any(|marker| marker.code == DrcCode::UnconnectedItems && tour.anchors.pads.iter().all(|pad| marker.node.items.iter().any(|(id, _)| id == pad)))
    }

    pub(super) fn tour_observe(&mut self) {
        let Some(facts) = self.tour_facts() else { return };
        let Some(revision) = self.engine.as_ref().map(|engine| engine.revision()) else { return };
        if let (true, Link::Open, Some(tour)) = (facts.expected, facts.link, self.tour.as_mut()) {
            tour.found = Some(revision);
        }
    }
}

impl State {
    pub(in crate::shell) fn tour_note(&mut self, note: Note) {
        let Some(facts) = self.tour_facts() else { return };
        if let Some(tour) = self.tour.as_mut() {
            tour.note = Some((note, facts));
            tour.slip = None;
        }
    }

    pub(super) fn tour_noted(&self) -> Option<Note> {
        let (note, at) = self.tour.as_ref()?.note?;
        (self.tour_facts()? == at).then_some(note)
    }

    pub(in crate::shell) fn tour_route_refusal(&self) -> Option<Note> {
        let facts = self.tour_facts()?;
        match (facts.link, facts.check) {
            (Link::Open, Check::Fresh { .. }) if facts.expected => None,
            (Link::Open, Check::Fresh { .. }) => Some(Note::Unexpected),
            (Link::Open, Check::Never) => Some(Note::CheckFirst),
            (Link::Open, _) => Some(Note::CheckAgain),
            (Link::Joined, _) => Some(Note::Connected),
            (Link::Unknown, _) => Some(Note::Unreadable),
        }
    }

    pub(in crate::shell) fn tour_may_route(&mut self) -> bool {
        if self.tour.is_none() {
            return true;
        }
        let refusal = self.tour_route_refusal();
        if let Some(note) = refusal {
            self.tour_note(note);
        }
        refusal.is_none()
    }

    pub(in crate::shell) fn tour_route_goal(&mut self) -> Option<(V2, Note)> {
        let facts = self.tour_facts()?;
        let anchors = &self.tour.as_ref()?.anchors;
        let at = |index: usize| V2::new(anchors.board[index][0] as i32, anchors.board[index][1] as i32);
        Some(if facts.routing { (at(1), Note::FinishAtD1) } else { (at(0), Note::StartAtR1) })
    }
}
