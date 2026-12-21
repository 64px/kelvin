use super::bound::Design;
use super::level::SessionLevel;
use super::{Agents, Event, State};

pub(crate) struct Departing {
    entry: (u64, String, f64),
    level: Option<SessionLevel>,
    bound: Option<Design>,
}

impl Agents {
    pub(crate) fn arrive(&mut self, departing: Departing) {
        let session = departing.entry.0;
        self.sessions.push(departing.entry);
        self.levels.extend(departing.level.map(|level| (session, level)));
        self.bound.extend(departing.bound.map(|bound| (session, bound)));
    }

    fn works_for(&self, session: u64) -> bool {
        self.pending.as_ref().is_some_and(|pending| pending.session == session)
            || self.proposing.as_ref().is_some_and(|proposing| proposing.session == session)
            || self.running_session == Some(session)
            || self.run_card.as_ref().is_some_and(|card| card.session == session)
            || self.queued.iter().any(|event| matches!(event, Event::Call { session: queued, .. } if *queued == session))
    }
}

impl State {
    pub(crate) fn release_session(&mut self, session: u64) -> Option<Departing> {
        if crate::shell::agentbar::serves_run(self, session) || self.agents.works_for(session) {
            return None;
        }
        let at = self.agents.sessions.iter().position(|known| known.0 == session)?;
        Some(Departing { entry: self.agents.sessions.remove(at), level: self.agents.levels.remove(&session), bound: self.agents.bound.remove(&session) })
    }

    pub(crate) fn hand_sessions_to(&mut self, other: &mut State) {
        crate::shell::agentbar::stop(self);
        other.agents.denied.extend(std::mem::take(&mut self.agents.denied));
        other.agents.stopped_runs.extend(std::mem::take(&mut self.agents.stopped_runs));
        self.agents_forget_project();
        other.agents.sessions.extend(std::mem::take(&mut self.agents.sessions));
        other.agents.named.extend(std::mem::take(&mut self.agents.named));
        other.agents.queued.extend(std::mem::take(&mut self.agents.queued));
        other.agents.levels.extend(std::mem::take(&mut self.agents.levels));
        other.agents.bound.extend(std::mem::take(&mut self.agents.bound));
    }
}
