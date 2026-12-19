mod view;
#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use kelvin_engine::core::find_command;
use kelvin_engine::update_check::is_later;
use serde::Deserialize;
use serde_json::{Value, json};

use super::keymap::{Action, action_named};
use super::{State, View, open};

pub(super) use view::{line, list};

pub(crate) const RUNNING: &str = env!("CARGO_PKG_VERSION");
pub(super) const ROW: f32 = 36.0;
const SECTION: &str = "whats_new";
const SEEN: &str = "seen";

const RELEASES: &[&str] = &[include_str!("../../../../../docs/release/whats-new/0.2.1.toml")];

#[derive(Debug, Deserialize)]
pub struct Item {
    pub id: String,
    pub title: String,
    pub sentence: String,
    pub action: String,
}

#[derive(Debug, Deserialize)]
pub struct Release {
    pub version: String,
    #[serde(rename = "item")]
    pub items: Vec<Item>,
}

pub(super) enum Resolved {
    Keymap(Action),
    Engine(&'static str),
    Plugin(String),
}

pub(super) fn resolve(action: &str) -> Resolved {
    if let Some(found) = action_named(action) {
        return Resolved::Keymap(found);
    }
    match find_command(action) {
        Some(command) => Resolved::Engine(command.name),
        None => Resolved::Plugin(action.to_owned()),
    }
}

fn releases() -> &'static [Release] {
    static PARSED: OnceLock<Vec<Release>> = OnceLock::new();
    PARSED.get_or_init(|| RELEASES.iter().map(|text| toml::from_str(text).expect("an embedded What's new file parses; the whats_new tests parse each one")).collect())
}

fn release_for(version: &str) -> Option<&'static Release> {
    releases().iter().find(|release| release.version == version)
}

pub(super) fn shown_release() -> &'static Release {
    release_for(RUNNING).unwrap_or_else(|| releases().last().expect("at least one What's new file is embedded"))
}

#[derive(PartialEq, Eq, Debug)]
enum Verdict {
    Show,
    Record,
    Nothing,
}

fn decide(seen: Option<&str>, running: &str, sessions: u64, listed: bool) -> Verdict {
    let updated = seen.is_none_or(|seen| is_later(running, seen));
    let fresh_install = seen.is_none() && sessions <= 1;
    match (updated, listed && !fresh_install) {
        (false, _) => Verdict::Nothing,
        (true, true) => Verdict::Show,
        (true, false) => Verdict::Record,
    }
}

#[derive(PartialEq, Eq)]
pub(super) struct Origin {
    view: View,
    tab: usize,
    revision: u64,
    nonce: u64,
}

#[derive(Default)]
pub(crate) enum Notice {
    #[default]
    Idle,
    Pending {
        release: &'static Release,
        dir: PathBuf,
    },
    Shown {
        release: &'static Release,
        origin: Origin,
    },
}

fn remember(dir: &Path, version: &str) {
    crate::update_notice::remember_in(dir, SECTION, SEEN, json!(version));
}

fn begin(dir: &Path, running: &str, sessions: u64) -> Notice {
    let settings = crate::kelvin_json::read(dir);
    let seen = settings.pointer(&format!("/{SECTION}/{SEEN}")).and_then(Value::as_str);
    let release = release_for(running);
    match decide(seen, running, sessions, release.is_some()) {
        Verdict::Show => release.map_or(Notice::Idle, |release| Notice::Pending { release, dir: dir.to_path_buf() }),
        Verdict::Record => {
            remember(dir, running);
            Notice::Idle
        }
        Verdict::Nothing => Notice::Idle,
    }
}

impl State {
    pub(crate) fn start_whats_new(&mut self) {
        if crate::dialogs::session_only() {
            return;
        }
        let Some(dir) = kelvin_engine::project::user_settings_dir() else { return };
        self.whats_new = begin(&dir, RUNNING, crate::ledger::read_in(&dir).sessions);
    }

    fn whats_new_origin(&self) -> Origin {
        Origin { view: self.ui.view, tab: self.workspace.active(), revision: self.engine.as_ref().map_or(0, |engine| engine.revision()), nonce: self.engine_nonce }
    }

    fn whats_new_quiet(&self) -> bool {
        self.ui.toasts.is_empty()
            && matches!(self.opening, open::Opening::Ready)
            && !self.manager.shown
            && matches!(self.ui.view, View::Board | View::Schematic)
            && self.first_run.is_none()
            && self.intro.is_none()
            && !self.ui.palette_open
            && !super::modal_open(self)
            && !self.confirm.is_open()
    }

    fn whats_new_work_began(&self, origin: &Origin) -> bool {
        self.whats_new_origin() != *origin || self.tools.active.is_some() || self.checks.running.is_some() || (*self.checks.ran_at).is_some()
    }

    pub(super) fn whats_new_row(&self) -> f32 {
        if matches!(self.whats_new, Notice::Shown { .. }) && !self.manager.shown { ROW } else { 0.0 }
    }
}

pub(super) fn poll(s: &mut State) -> bool {
    match std::mem::take(&mut s.whats_new) {
        Notice::Pending { release, dir } if s.whats_new_quiet() => {
            remember(&dir, &release.version);
            s.whats_new = Notice::Shown { release, origin: s.whats_new_origin() };
            true
        }
        Notice::Shown { origin, .. } if s.whats_new_work_began(&origin) => true,
        other => {
            s.whats_new = other;
            false
        }
    }
}

pub(super) fn open_list(s: &mut State) {
    s.whats_new = Notice::Idle;
    s.ui.palette_open = true;
    s.palette.form = None;
    s.palette.hotkeys = None;
    s.palette.about = None;
    s.palette.whats_new = Some(shown_release());
}

pub(super) fn dismiss_notice(s: &mut State) {
    s.whats_new = Notice::Idle;
}

pub fn scene(s: &mut State) {
    s.whats_new = Notice::Shown { release: shown_release(), origin: s.whats_new_origin() };
}

pub fn scene_list(s: &mut State) {
    open_list(s);
}

pub fn scene_help(s: &mut State) {
    s.ui.palette_open = true;
    s.ui.query = rune::TextEdit::new("/what's new");
}

pub fn scene_search(s: &mut State) {
    s.ui.palette_open = true;
    s.ui.query = rune::TextEdit::new("whats new");
}
