use std::io::{BufRead, Write};
use std::path::PathBuf;
use std::thread::JoinHandle;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use kelvin_ax::access::Level;
use kelvin_ax::claim;
use kelvin_engine::core::{DocId, Engine};
use kelvin_engine::vcs::{AUTOSAVE_BASELINE, HistoryConfig, HistoryManager, LocalHistory, RecoveryOffer, autosave_snapshot, autosave_write, format_commit_date, project_file_names, relative_to_project, restore_autosave_files};
use serde_json::{Value, json};

use crate::mcp::{self, Tool, ToolOutput};
use crate::session::Session;

const SPACING: Duration = Duration::from_secs(10);
const RECOVERED: [&str; 2] = ["kicad_sch", "kicad_pcb"];

enum Offer {
    History(RecoveryOffer, std::collections::BTreeMap<String, Option<String>>),
    Files(Vec<(PathBuf, PathBuf)>),
}

#[derive(Default)]
pub(crate) struct Recovery {
    offer: Option<Offer>,
    said: bool,
    copied: Option<u64>,
    started: Option<Instant>,
    writing: Option<JoinHandle<bool>>,
    marked: bool,
    files_at_open: Vec<String>,
}

impl Drop for Recovery {
    fn drop(&mut self) {
        self.wait();
    }
}

fn history(engine: &Engine) -> (LocalHistory, HistoryConfig) {
    let config = HistoryConfig::load();
    (LocalHistory::with_config(&engine.design().dir, config.clone()), config)
}

fn documents(engine: &Engine) -> Vec<PathBuf> {
    let design = engine.design();
    let screens = design.schematic.iter().flat_map(|schematic| (0..schematic.screens.len()).map(DocId::Screen));
    screens.chain(design.board.iter().map(|_| DocId::Board)).map(|doc| design.file(doc).to_path_buf()).collect()
}

fn stamp(time: SystemTime) -> String {
    format!("{} UTC", format_commit_date(time.duration_since(UNIX_EPOCH).map_or(0, |since| since.as_secs() as i64)))
}

pub(crate) fn converse(session: &mut Session, tools: &[Tool<Session>], instructions: &str, input: impl BufRead + Send, output: impl Write) -> std::io::Result<()> {
    let ended = mcp::serve(session, tools, instructions, input, output);
    session.keep_copy(true);
    ended
}

impl Session {
    pub(crate) fn keep_copy(&mut self, closing: bool) {
        if self.claim.is_none() && self.has_unsaved() {
            self.claim = self.opened.as_deref().and_then(|path| claim::take(path).ok());
        }
        if let Some(engine) = &self.engine
            && self.claim.is_some()
            && self.access.level() >= Level::Design
        {
            self.recovery.keep(engine, closing);
        }
    }

    pub(crate) fn recover(&mut self) -> Result<ToolOutput, String> {
        self.admit("save", &mut json!({}))?;
        if self.claim.is_none() {
            self.claim = self.opened.as_deref().map(claim::take).transpose()?;
        }
        let files = self.recovery.recover(self.engine.as_ref().ok_or("do: no design is open; pass path")?)?;
        self.reload()?;
        Ok(ToolOutput { text: kelvin_engine::ax::toon::to_string(&json!({ "recovered": files })), png_base64: Vec::new() })
    }
}

impl Recovery {
    pub(crate) fn of(engine: &Engine) -> Recovery {
        let (history, config) = history(engine);
        let offer = if config.enabled {
            history.checked_recovery_offer().map(|(offer, disk)| Offer::History(offer, disk))
        } else {
            Some(HistoryManager::new(history).find_stale_autosave_files(&RECOVERED)).filter(|stale| !stale.is_empty()).map(Offer::Files)
        };
        let mut recovery = Recovery::default();
        recovery.offer = offer;
        recovery.files_at_open = project_file_names(&engine.design().dir);
        recovery
    }

    pub(crate) fn note(&mut self, engine: &Engine) -> Option<String> {
        if self.said {
            return None;
        }
        let (autosaved, files) = match self.offer.as_ref()? {
            Offer::History(offer, _) => (Some(offer.autosaved), history(engine).0.files_of_the_offer(offer)),
            Offer::Files(stale) => (
                stale.iter().filter_map(|(copy, _)| std::fs::metadata(copy).and_then(|meta| meta.modified()).ok()).max(),
                stale.iter().filter_map(|(_, source)| relative_to_project(&engine.design().dir, source)).collect(),
            ),
        };
        self.said = true;
        Some(kelvin_engine::ax::toon::to_string(&json!({
            "recovery": { "autosaved": autosaved.map_or(Value::Null, |time| json!(stamp(time))), "files": files },
            "next": "an earlier session left unsaved work; do {recover: true} writes it over these files, open with discard: true drops it",
        })))
    }

    pub(crate) fn recover(&mut self, engine: &Engine) -> Result<Vec<String>, String> {
        let Some(offer) = self.offer.take() else { return Err("do: there is nothing to recover".to_owned()) };
        let restored = match &offer {
            Offer::History(offer, disk) => {
                let history = history(engine).0;
                let files = history.files_of_the_offer(offer);
                history.restore_offer(offer, disk).map(|()| files)
            }
            Offer::Files(stale) => {
                let files = stale.iter().filter_map(|(_, source)| relative_to_project(&engine.design().dir, source)).collect();
                let failures = restore_autosave_files(stale);
                if failures.is_empty() { Ok(files) } else { Err(failures.join(" ")) }
            }
        };
        if restored.is_err() {
            self.offer = Some(offer);
        }
        restored
    }

    pub(crate) fn keep(&mut self, engine: &Engine, closing: bool) {
        if engine.poisoned().is_some() {
            return;
        }
        if !engine.modified().iter().any(|doc| matches!(doc, DocId::Screen(_) | DocId::Board)) {
            return;
        }
        let busy = self.writing.as_ref().is_some_and(|writing| !writing.is_finished());
        let soon = self.started.is_some_and(|started| started.elapsed() < SPACING);
        if self.copied != Some(engine.revision()) && (closing || !(busy || soon)) {
            self.wait();
            let snapshot = autosave_snapshot(engine);
            if !snapshot.files.is_empty() {
                let (config, files_at_open) = (HistoryConfig::load(), self.files_at_open.clone());
                let baseline = (!std::mem::replace(&mut self.marked, true)).then(Vec::new);
                self.copied = Some(engine.revision());
                self.started = Some(Instant::now());
                self.writing = Some(std::thread::spawn(move || autosave_write(snapshot, &config, baseline, &files_at_open)));
            }
        }
        if closing {
            self.wait();
        }
    }

    pub(crate) fn leave(&mut self, engine: &Engine) {
        if self.copied.is_some() {
            self.settle(engine);
        }
    }

    pub(crate) fn keep_current(&mut self, engine: &Engine) {
        if self.offer.take().is_some() {
            self.settle(engine);
        }
    }

    fn settle(&mut self, engine: &Engine) {
        self.wait();
        let (history, config) = history(engine);
        HistoryManager::new(history.clone()).remove_autosave_files_of(&documents(engine));
        if config.enabled && !history.mark_the_files_on_disk_as_saved(AUTOSAVE_BASELINE) {
            eprintln!("kelvin: the local history did not record the saved files");
        }
        self.copied = None;
    }

    fn wait(&mut self) {
        if let Some(writing) = self.writing.take()
            && !writing.join().unwrap_or(false)
        {
            eprintln!("kelvin: the recovery copy was not written");
            self.copied = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use serde_json::{Value, json};

    use super::converse;
    use crate::session::Session;

    fn project(name: &str) -> PathBuf {
        let dir = crate::replay::scratch(name);
        std::fs::write(dir.join("t.kicad_pro"), "{}").unwrap();
        std::fs::write(dir.join("t.kicad_pcb"), "(kicad_pcb (version 20260206) (generator \"pcbnew\") (generator_version \"10.0\") (general (thickness 1.6)) (paper \"A4\") (layers (0 \"F.Cu\" signal) (2 \"B.Cu\" signal) (25 \"Edge.Cuts\" user)))").unwrap();
        dir
    }

    fn call(session: &mut Session, name: &str, arguments: Value) -> String {
        let tools = crate::surface::tools();
        let tool = tools.iter().find(|tool| tool.name == name).unwrap();
        (tool.call)(session, name, arguments).map_or_else(|error| error, |reply| reply.text)
    }

    fn title(session: &mut Session, path: &Path, title: &str, save: bool) -> String {
        let code = format!("kelvin.apply('board.set_page_settings', {{title: '{title}'}}); return 1;");
        call(session, "do", json!({ "path": path.join("t.kicad_pro"), "code": code, "verify": "none", "save": save }))
    }

    fn input_closes(mut session: Session) {
        converse(&mut session, &crate::surface::tools(), "", std::io::empty(), std::io::sink()).unwrap();
    }

    fn board(path: &Path) -> String {
        std::fs::read_to_string(path.join("t.kicad_pcb")).unwrap()
    }

    fn reopened(path: &Path) -> (Session, String) {
        let mut session = Session::new(None);
        let reply = call(&mut session, "open", json!({ "path": path.join("t.kicad_pro") }));
        (session, reply)
    }

    #[test]
    fn a_session_that_ends_with_unsaved_work_leaves_a_recovery_copy_and_the_next_open_offers_it() {
        let dir = project("recovery-unsaved");
        let before = board(&dir);
        let mut session = Session::new(None);
        title(&mut session, &dir, "first", false);
        title(&mut session, &dir, "second", false);
        input_closes(session);
        let (mut next, reply) = reopened(&dir);
        assert!(reply.contains("recovery:") && reply.contains("files[1]: t.kicad_pcb") && reply.contains("do {recover: true}"), "{reply}");
        assert_eq!(board(&dir), before, "an offer writes nothing");
        let restored = call(&mut next, "do", json!({ "recover": true }));
        assert!(restored.contains("recovered") && restored.contains("t.kicad_pcb"), "{restored}");
        assert!(board(&dir).contains("(title \"second\")"), "{}", board(&dir));
        drop(next);
        let (_, after) = reopened(&dir);
        assert!(!after.contains("recovery"), "{after}");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_session_that_saved_offers_nothing() {
        let dir = project("recovery-saved");
        let mut session = Session::new(None);
        title(&mut session, &dir, "first", false);
        let saved = title(&mut session, &dir, "second", true);
        assert!(board(&dir).contains("(title \"second\")"), "{saved}");
        input_closes(session);
        let (_, reply) = reopened(&dir);
        assert!(!reply.contains("recovery"), "{reply}");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_discarding_open_drops_the_offer() {
        let dir = project("recovery-discard");
        let mut session = Session::new(None);
        title(&mut session, &dir, "first", false);
        input_closes(session);
        let mut next = Session::new(None);
        let dropped = call(&mut next, "open", json!({ "path": dir.join("t.kicad_pro"), "discard": true }));
        assert!(!dropped.contains("recovery"), "{dropped}");
        drop(next);
        let (_, reply) = reopened(&dir);
        assert!(!reply.contains("recovery") && !board(&dir).contains("first"), "{reply}");

        let (left, other) = (project("recovery-left"), project("recovery-other"));
        let mut moved = Session::new(None);
        moved.access = kelvin_ax::access::Access::new(kelvin_ax::access::Level::All);
        title(&mut moved, &left, "first", false);
        call(&mut moved, "open", json!({ "path": other.join("t.kicad_pro"), "discard": true }));
        input_closes(moved);
        let (_, reply) = reopened(&left);
        assert!(!reply.contains("recovery"), "changes dropped by opening another design are not offered: {reply}");
        for dir in [dir, left, other] {
            std::fs::remove_dir_all(dir).unwrap();
        }
    }
}
