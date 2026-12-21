use std::path::PathBuf;

use serde_json::{Value, json};

use super::{State, observe, stale};

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Design {
    name: String,
    path: PathBuf,
}

impl Design {
    fn shown(&self) -> Value {
        json!({ "project": self.name, "path": self.path.display().to_string() })
    }

    fn words(&self) -> String {
        format!("`{}` ({})", self.name, self.path.display())
    }
}

fn writes_or_saves(tool: &str, args: &Value) -> bool {
    stale::writes(tool, args) || matches!(tool, "save" | "vcs" | "project") || tool == "render" && args["save"].is_string()
}

fn reads_the_digest(tool: &str, args: &Value) -> bool {
    observe::steps(tool, args).iter().any(|(tool, args)| *tool == "summary" && args["of"].is_null() && args["format"] != "json")
}

impl State {
    fn active_design(&self) -> Option<Design> {
        let engine = self.engine.as_ref()?;
        let design = engine.design();
        let path = engine.project.as_ref().map(|project| project.path.clone()).or_else(|| design.board.as_ref().map(|(path, _)| path.clone())).unwrap_or_else(|| design.dir.clone());
        let name = engine.project.as_ref().map_or_else(|| design.dir.file_name().map_or_else(String::new, |name| name.to_string_lossy().into_owned()), |project| project.name.clone());
        Some(Design { name, path })
    }

    pub(in crate::shell) fn app_facts(&self) -> Value {
        let mut app = json!({ "pid": std::process::id(), "port": self.agents.port });
        if let Some(design) = self.active_design() {
            app["project"] = json!(design.path.display().to_string());
        }
        app
    }

    pub(super) fn no_design_refusal(&self, session: u64) -> String {
        match self.agents.bound.get(&session) {
            Some(bound) => format!("the app has no project open; this session last served {}. Ask the person to open a project: calls follow the design that is open", bound.words()),
            None => "the app has no project open".to_owned(),
        }
    }

    pub(super) fn design_refusal(&mut self, session: u64, tool: &str, args: &Value) -> Option<String> {
        let active = self.active_design()?;
        let bound = self.agents.bound.get(&session).cloned();
        if let Some(bound) = bound.filter(|bound| *bound != active)
            && writes_or_saves(tool, args)
        {
            let next = "open {} reads the design that is open in the app now; then repeat the call. Nothing was changed.";
            return Some(json!({ "error": "design_changed", "applied": false, "bound": bound.shown(), "active": active.shown(), "next": next }).to_string());
        }
        if !self.agents.bound.contains_key(&session) || reads_the_digest(tool, args) {
            self.agents.bound.insert(session, active);
        }
        None
    }
}
