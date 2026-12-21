use super::{Event, State};

impl State {
    pub(super) fn hold_for_dialog(&mut self) -> bool {
        let Some(&Event::Call { session, .. }) = self.agents.queued.front() else { return false };
        let asked = self.engine.is_none().then(|| self.confirm.asking()).flatten().map(|title| format!("Kelvin is asking '{title}'; the person must answer it in the app"));
        let held = asked.is_some();
        if let Some(token) = &self.agents.token {
            match asked {
                Some(asked) => token.hold(session, asked),
                None => token.release(session),
            }
        }
        held
    }
}
