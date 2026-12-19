use super::super::State;
use super::super::open::Opening;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Line {
    Off,
    Ask,
    Working,
    Review,
    NoProject,
    Opening,
    NoAgent,
}

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Facts {
    pub ai: bool,
    pub first_run: bool,
    pub proposal: bool,
    pub open: bool,
    pub project: bool,
    pub loading: bool,
    pub agents: bool,
    pub running: bool,
}

fn facts(s: &State) -> Facts {
    Facts {
        ai: crate::ai_switch::on(s),
        first_run: s.first_run.is_some(),
        proposal: s.doc.agent.proposal.is_some(),
        open: s.agent_bar.open,
        project: s.engine.is_some() || s.first_run.is_some(),
        loading: matches!(s.opening, Opening::Loading { .. }),
        agents: !s.agent_bar.agents.is_empty(),
        running: s.agent_bar.running.is_some(),
    }
}

pub(super) fn line_of(f: Facts) -> Line {
    if f.ai && f.proposal {
        return Line::Review;
    }
    if !f.open || (!f.ai && !f.first_run) {
        return Line::Off;
    }
    match (f.project, f.loading, f.agents, f.running) {
        (false, true, _, _) => Line::Opening,
        (false, false, _, _) => Line::NoProject,
        (true, _, false, _) => Line::NoAgent,
        (true, _, true, true) => Line::Working,
        (true, _, true, false) => Line::Ask,
    }
}

pub(super) fn of(s: &State) -> Line {
    line_of(facts(s))
}
