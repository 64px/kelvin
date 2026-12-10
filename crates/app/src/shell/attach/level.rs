use std::path::PathBuf;

use kelvin_ax::access::{Access, Level};
use kelvin_ax::attach::tool_name;
use kelvin_ax::ax::TOOLS;
use kelvin_engine::core::QUERIES;
use serde_json::{Value, json};

use super::{State, calls_of};

#[derive(Default)]
pub(super) struct SessionLevel {
    asked: Option<Level>,
    entered: Option<(PathBuf, Access)>,
}

impl SessionLevel {
    pub(super) fn asked(level: Option<Level>) -> SessionLevel {
        SessionLevel { asked: level, entered: None }
    }
}

impl State {
    pub(in crate::shell) fn level_of(&mut self, session: u64) -> Level {
        self.access_of(session).map_or(Level::Read, |access| access.level())
    }

    fn access_of(&mut self, session: u64) -> Result<Access, String> {
        let dir = self.engine.as_ref().ok_or("the app has no project open")?.design().dir.clone();
        let held = self.agents.levels.entry(session).or_default();
        if let Some((root, access)) = &held.entered
            && *root == dir
        {
            return Ok(access.clone());
        }
        let configured = self.agent_bar.home.as_ref().map(|home| crate::shell::agentbar::agents::level(&home.config)).transpose().map_err(|error| error.to_string())?.unwrap_or_default();
        let level = held.asked.map_or(configured, |asked| asked.min(configured));
        let access = Access::new(level).entering(&dir).map_err(|failure| failure.to_string())?;
        held.entered = Some((dir, access.clone()));
        Ok(access)
    }

    pub(super) fn admit_agent(&mut self, session: u64, tool: &str, args: &mut Value) -> Result<(), String> {
        let access = self.access_of(session)?;
        let engine = self.engine.as_mut().ok_or("the app has no project open")?;
        let said = |failure: kelvin_plugins::Failure| failure.to_string();
        if let Some(def) = QUERIES.iter().find(|def| tool_name(def.name) == tool) {
            return access.admit(Some(engine), "query", &mut json!({ "name": def.name, "args": args })).map_err(said);
        }
        if !TOOLS.iter().any(|def| def.name == tool)
            && let Ok(Some(mut calls)) = calls_of(tool, args)
        {
            return access.calls(engine, &mut calls, tool == "preview_batch").map_err(said);
        }
        access.admit(Some(engine), tool, args).map_err(said)
    }
}

#[cfg(test)]
pub(in crate::shell) fn allow_every_level(s: &mut State) {
    let folder = crate::test_ref::scratch("agents-level-all");
    std::fs::write(folder.join("agents.json"), r#"{"level": "all"}"#).unwrap();
    s.agent_bar.home = Some(crate::shell::agentbar::Home::in_folder(&folder, Vec::new(), None));
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{Level, SessionLevel, State};
    use crate::shell::attach::tests::{ask, pic_programmer};
    use crate::shell::open;

    #[test]
    fn an_attached_session_at_level_read_changes_nothing() {
        let project = pic_programmer("level-read");
        let mut s = State::blank();
        s.install(open::open(&project, s.look(), None).unwrap());
        s.agents.sessions.push((1, "Probe".into(), 0.0));
        s.agents.levels.insert(1, SessionLevel::asked(Some(Level::Read)));
        let revision = s.engine.as_ref().unwrap().revision();
        let moved = json!({ "ids": ["pcb:U1"], "dx": "1mm" });
        for (tool, args) in [("edit", json!({ "calls": [{ "command": "item.move", "args": moved }] })), ("item_move", moved.clone()), ("save", json!({})), ("undo", json!({}))] {
            let answer = ask(&mut s, tool, args).try_recv().unwrap_or_else(|_| panic!("{tool}: no refusal, the call went on"));
            let refused = answer.expect_err(tool);
            assert!(refused.contains("needs level design"), "{tool}: {refused}");
        }
        assert!(s.agents.pending.is_none() && s.doc.agent.proposal.is_none());
        assert_eq!(s.engine.as_ref().unwrap().revision(), revision);
        std::fs::remove_dir_all(project.parent().unwrap()).unwrap();
    }
}
