use crate::shell::feedback::Kind;
mod boards;
mod rows;
pub mod scenes;
#[cfg(test)]
mod tests;
mod view;

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use kelvin_ax::ax::Client;
use kelvin_engine::project::carry_over::{self, Found, Part, Parts, Report};
use kelvin_engine::project::env_vars::Environment;
use kelvin_engine::project::library_table::LibraryTableType;
use kelvin_engine::project::start_wizard::{apply_library_defaults, apply_settings_defaults, invalid_global_tables, settings_need_user_input};
use kelvin_engine::project::user_settings_dir;
use kelvin_engine::settings::settings_manager::Platform;
use rune::{El, FileDialogOptions, Key, KeyEvent, Tx, col};

use crate::dialogs::session_only;
use crate::preferences::appearance::{Choice, save_choice};
use crate::shell::keymap::{Action, Preset};
use crate::shell::open::Opening;
use crate::shell::{BOARD, State, View, confirm, toasts};
use crate::theme::space;
use crate::start_wizard::Agents;

pub use boards::Board;

const SLOW_BRING: f64 = 0.3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Step {
    Kicad,
    Ai,
    Boards,
    Failed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure {
    pub what: String,
    pub file: String,
    pub cause: String,
    part: Option<Part>,
    agent: Option<Client>,
}

struct Brought {
    report: Report,
    agents: Vec<(Client, String, Result<(), String>)>,
}

enum Phase {
    Choosing,
    Bringing { since: f64, done: Option<Receiver<Brought>>, animate: bool },
    Opening { animate: bool },
}

pub struct FirstRun {
    pub dir: PathBuf,
    environment: Environment,
    needs_settings: bool,
    missing: Vec<LibraryTableType>,
    scanning: Option<Receiver<Vec<Found>>>,
    pub found: Vec<Found>,
    pub source: usize,
    pub parts: Parts,
    pub choosing: bool,
    pub see_missing: bool,
    pub folder_error: bool,
    pub ai: bool,
    pub agents: Agents,
    pub step: Step,
    pub boards: Vec<Board>,
    pub chosen: usize,
    pub failures: Vec<Failure>,
    pub everything_failed: bool,
    added: usize,
    keys_came: bool,
    phase: Phase,
    preview: boards::Preview,
    thumbs: boards::Thumbs,
}

impl FirstRun {
    pub fn new(dir: PathBuf, environment: Environment, agents: Agents) -> Option<FirstRun> {
        let missing = invalid_global_tables(&dir);
        let needs_settings = settings_need_user_input(&dir);
        if !needs_settings && missing.is_empty() {
            return None;
        }
        Some(FirstRun {
            dir,
            environment,
            needs_settings,
            missing,
            scanning: None,
            found: Vec::new(),
            source: 0,
            parts: Parts::default(),
            choosing: false,
            see_missing: false,
            folder_error: false,
            ai: true,
            agents,
            step: Step::Kicad,
            boards: Vec::new(),
            chosen: 0,
            failures: Vec::new(),
            everything_failed: false,
            added: 0,
            keys_came: false,
            phase: Phase::Choosing,
            preview: boards::Preview::default(),
            thumbs: boards::Thumbs::default(),
        })
    }

    pub fn source(&self) -> Option<&Found> {
        self.found.get(self.source)
    }

    pub fn board(&self) -> Option<&Board> {
        self.boards.get(self.chosen)
    }

    pub fn busy(&self) -> bool {
        !matches!(self.phase, Phase::Choosing)
    }

    pub fn bringing_slowly(&self, now: f64) -> bool {
        matches!(self.phase, Phase::Bringing { since, .. } if now - since >= SLOW_BRING) || matches!(self.phase, Phase::Opening { .. })
    }

    pub fn first_step(&self) -> Step {
        if self.found.is_empty() { Step::Ai } else { Step::Kicad }
    }

    pub fn take_found(&mut self, found: Vec<Found>) {
        self.found = found;
        self.source = 0;
        self.step = self.first_step();
        self.take_source();
    }

    fn take_source(&mut self) {
        let libraries = !self.missing.is_empty();
        self.parts = match (self.source(), self.needs_settings) {
            (Some(_), true) => Parts { settings: true, keys: true, colours: true, libraries },
            (Some(_), false) => Parts { libraries, ..Parts::default() },
            (None, _) => Parts::default(),
        };
        self.see_missing = false;
        self.boards = self.source().map_or_else(Vec::new, boards::of);
        self.chosen = 0;
        self.thumbs = boards::Thumbs::default();
    }
}

fn run(s: &mut State) -> &mut FirstRun {
    s.first_run.as_mut().expect("the first run is open")
}

impl State {
    pub fn check_first_run(&mut self) {
        if session_only() {
            return;
        }
        let Some(dir) = user_settings_dir() else { return };
        let Some(mut open) = FirstRun::new(dir, Environment::from_process(), Agents::default()) else { return };
        open.agents = Agents::of_this_computer();
        let first = open.needs_settings;
        let (send, receive) = channel();
        let waker = self.waker.clone();
        let scan = move || carry_over::scan(Platform::current(), &|name| std::env::var(name).ok()).found;
        let spawned = rune::task::spawn("kelvin-first-run-scan", move || {
            let _ = send.send(scan());
            if let Some(waker) = waker {
                waker();
            }
        });
        match spawned {
            Ok(()) => open.scanning = Some(receive),
            Err(_) => open.take_found(carry_over::scan(Platform::current(), &|name| std::env::var(name).ok()).found),
        }
        self.open_first_run(open);
        if first {
            self.start_intro();
        }
    }

    pub fn open_first_run(&mut self, open: FirstRun) {
        self.set_view(View::Board);
        self.first_run = Some(Box::new(open));
    }

    pub fn first_run_primary(&mut self, animate: bool) {
        let open = run(self);
        if open.busy() || open.scanning.is_some() {
            return;
        }
        match open.step {
            Step::Kicad => open.step = Step::Ai,
            Step::Ai => open.step = Step::Boards,
            Step::Boards => self.first_run_bring(animate),
            Step::Failed if open.everything_failed => self.first_run_retry(animate),
            Step::Failed => self.first_run_open(animate),
        }
        sample_agents(self);
    }

    pub fn first_run_back(&mut self) {
        let open = run(self);
        if open.busy() || open.step == Step::Failed {
            return;
        }
        let first = open.first_step();
        open.step = match open.step {
            Step::Boards => Step::Ai,
            Step::Ai => first,
            step => step,
        };
        sample_agents(self);
    }

    pub fn first_run_choose_parts(&mut self) {
        run(self).choosing = true;
    }

    pub fn first_run_toggle(&mut self, part: Part) {
        let parts = &mut run(self).parts;
        match part {
            Part::Settings => parts.settings = !parts.settings,
            Part::Keys => parts.keys = !parts.keys,
            Part::Colours => parts.colours = !parts.colours,
            Part::Libraries => parts.libraries = !parts.libraries,
        }
    }

    pub fn first_run_see_missing(&mut self) {
        let open = run(self);
        open.see_missing = !open.see_missing;
    }

    pub fn first_run_pick_source(&mut self, at: usize) {
        let open = run(self);
        if at < open.found.len() && at != open.source {
            open.source = at;
            open.take_source();
        }
    }

    pub fn first_run_use_folder(&mut self, folder: &Path) {
        let open = run(self);
        match carry_over::look(folder) {
            Some(found) => {
                open.folder_error = false;
                let at = open.found.iter().position(|held| held.path == found.path).unwrap_or_else(|| {
                    open.found.push(found);
                    open.found.len() - 1
                });
                open.source = at;
                open.take_source();
            }
            None => open.folder_error = true,
        }
    }

    pub fn first_run_browse_folder(&mut self, tx: &mut Tx) {
        let options = FileDialogOptions { title: "Choose a KiCad settings folder".into(), ..FileDialogOptions::default() };
        tx.open_folder(options, |s: &mut State, result, _| {
            if let Ok(Some(folder)) = result
                && s.first_run.is_some()
            {
                s.first_run_use_folder(&folder);
            }
        });
    }

    pub fn first_run_ai(&mut self, on: bool) {
        run(self).ai = on;
        sample_agents(self);
    }

    pub fn first_run_pick_board(&mut self, at: usize) {
        let open = run(self);
        if at < open.boards.len() {
            open.chosen = at;
        }
    }

    pub fn first_run_browse_project(&mut self, tx: &mut Tx) {
        let options = FileDialogOptions { title: "Open another project".into(), ..FileDialogOptions::default() }.filter("KiCad project", &["kicad_pro"]);
        tx.open_file(options, |s: &mut State, result, _| {
            if let Ok(Some(project)) = result
                && s.first_run.is_some()
            {
                s.first_run_add_project(project);
            }
        });
    }

    fn first_run_add_project(&mut self, project: PathBuf) {
        let open = run(self);
        open.chosen = open.boards.iter().position(|board| board.project == project).unwrap_or_else(|| {
            open.boards.insert(0, Board::new(project));
            0
        });
        open.thumbs = boards::Thumbs::default();
    }

    pub fn first_run_start_fresh(&mut self) {
        let open = run(self);
        if open.busy() {
            return;
        }
        let (dir, environment, tables) = (open.dir.clone(), open.environment.clone(), !open.missing.is_empty());
        apply_settings_defaults(&dir);
        let failures = if tables { apply_library_defaults(&dir, &environment) } else { Vec::new() };
        if !failures.is_empty() {
            self.say(Kind::Refusal { near: None }, "Some files were not written", failures.join("\n"));
        }
        self.use_keymap(Preset::Kelvin);
        follow_system_by_default(self, &dir);
        self.load_app_settings();
        self.close_first_run(false);
    }

    fn first_run_bring(&mut self, animate: bool) {
        let open = run(self);
        let source = open.source().map(|found| found.path.clone());
        let parts = open.parts;
        let clients = if open.ai { open.agents.to_connect() } else { None };
        let (dir, environment, tables, now, waker) = (open.dir.clone(), open.environment.clone(), !open.missing.is_empty(), self.ui.now, self.waker.clone());
        let job = move || {
            let report = match source {
                Some(source) => carry_over::bring_over(&dir, &source, parts),
                None => Report { library_failures: if tables { apply_library_defaults(&dir, &environment) } else { Vec::new() }, ..Report::default() },
            };
            apply_settings_defaults(&dir);
            let skill = kelvin_ax::ax::shell::skill();
            let agents = clients.into_iter().flat_map(|(machine, exe, clients)| {
                clients.into_iter().map(|(client, config)| {
                    let result = kelvin_ax::ax::connect(&machine, client, &exe, &skill, false).map(|_| ()).map_err(|error| error.cause.to_string());
                    (client, config, result)
                }).collect::<Vec<_>>()
            }).collect();
            Brought { report, agents }
        };
        match waker {
            Some(waker) => {
                let (send, done) = channel();
                let spawned = rune::task::spawn("kelvin-first-run-bring", move || {
                    let _ = send.send(job());
                    waker();
                });
                if spawned.is_err() {
                    self.say(Kind::Refusal { near: None }, "Nothing was copied", "No thread was free. Try again.");
                    return;
                }
                run(self).phase = Phase::Bringing { since: now, done: Some(done), animate };
            }
            None => {
                run(self).phase = Phase::Bringing { since: now, done: None, animate };
                let brought = job();
                self.first_run_settle(brought, animate);
            }
        }
    }

    fn first_run_settle(&mut self, brought: Brought, animate: bool) {
        let open = run(self);
        open.phase = Phase::Choosing;
        let Brought { report, agents } = brought;
        open.keys_came |= open.parts.keys && report.brought.iter().any(|(part, _)| *part == Part::Keys) && !report.failed.iter().any(|failed| failed.part == Part::Keys);
        open.added += agents.iter().filter(|(_, _, result)| result.is_ok()).count();
        let mut failures: Vec<Failure> = report.failed.iter().map(|failed| Failure { what: rows::part_name(failed.part).to_owned(), file: failed.path.display().to_string(), cause: failed.error.clone(), part: Some(failed.part), agent: None }).collect();
        failures.extend(report.library_failures.iter().map(|cause| Failure { what: rows::part_name(Part::Libraries).to_owned(), file: String::new(), cause: cause.clone(), part: Some(Part::Libraries), agent: None }));
        failures.extend(agents.iter().filter_map(|(client, config, result)| result.as_ref().err().map(|cause| Failure { what: client.name().to_owned(), file: config.clone(), cause: cause.clone(), part: None, agent: Some(*client) })));
        open.everything_failed = report.brought.is_empty() && !report.failed.is_empty();
        open.failures = failures;
        if open.failures.is_empty() {
            self.first_run_open(animate);
        } else {
            open.step = Step::Failed;
        }
    }

    pub fn first_run_retry(&mut self, animate: bool) {
        let open = run(self);
        if open.busy() || open.failures.is_empty() {
            return;
        }
        let failed = |part| open.failures.iter().any(|failure| failure.part == Some(part));
        open.parts = Parts { settings: failed(Part::Settings), keys: failed(Part::Keys), colours: failed(Part::Colours), libraries: failed(Part::Libraries) };
        let again: Vec<Client> = open.failures.iter().filter_map(|failure| failure.agent).collect();
        open.agents.keep_only(&again);
        open.failures.clear();
        self.first_run_bring(animate);
    }

    pub fn first_run_open(&mut self, animate: bool) {
        let open = run(self);
        if open.busy() {
            return;
        }
        let (dir, project, keys) = (open.dir.clone(), open.board().map(|board| board.project.clone()), open.keys_came);
        if !keys && open.needs_settings {
            self.use_keymap(Preset::Kelvin);
        }
        follow_system_by_default(self, &dir);
        self.load_app_settings();
        if keys {
            self.work_like(true, true);
        }
        match project {
            Some(project) => {
                run(self).phase = Phase::Opening { animate };
                self.agent_bar = Default::default();
                crate::project_manager::open(self, &project, false);
            }
            None => self.close_first_run(animate),
        }
    }

    fn close_first_run(&mut self, animate: bool) {
        let Some(open) = self.first_run.take() else { return };
        self.agent_bar = Default::default();
        if crate::project_manager::welcome_shown(self) {
            crate::project_manager::welcome::open(self);
        }
        if let Some(waker) = self.waker.clone() {
            crate::update_notice::start(&mut self.updates, waker);
        }
        let (title, agents) = if matches!(self.opening, Opening::Ready) && self.board_drawn() {
            let [_, _, width, height] = crate::shell::frame::Frame::of(self, self.ui.window_size).free();
            self.canvases[BOARD].set_viewport([f64::from(width), f64::from(height)]);
            self.fit(View::Board, animate);
            let name = open.board().map(|board| board.name.clone()).unwrap_or_default();
            let agents = match (open.ai, open.added) {
                (false, _) => "AI is off".to_owned(),
                (true, 0) => String::new(),
                (true, 1) => "Kelvin added to 1 agent".to_owned(),
                (true, added) => format!("Kelvin added to {added} agents"),
            };
            (format!("{name} opened"), agents)
        } else if open.keys_came && open.board().is_none() {
            ("Brought over from KiCad".to_owned(), String::new())
        } else {
            return;
        };
        if open.keys_came {
            self.say_with_action(title, format!("Keys, scroll and motion now follow KiCad. {agents}").trim_end(), ("See what differs", Action::ComingFromKicad));
        } else {
            self.say(Kind::Info, title, agents);
        }
    }
}

fn follow_system_by_default(s: &mut State, dir: &Path) {
    if crate::update_notice::section(dir, "appearance").contains_key("theme") {
        return;
    }
    match save_choice(dir, Choice::System) {
        Ok(()) => s.follow_system = true,
        Err(error) => eprintln!("kelvin: the appearance setting could not be saved: {error}"),
    }
}

fn sample_agents(s: &mut State) {
    let shown = s.first_run.as_ref().is_some_and(|open| open.step == Step::Ai && open.ai);
    if shown && !s.agent_bar.open {
        crate::shell::agentbar::scenes::sample(s);
    }
}

pub fn root(s: &State, window: [f32; 2], reduced_motion: bool) -> El {
    let Some(open) = &s.first_run else { return col() };
    view::view(s, open)
        .child(col().key("notices").pin(None, None, Some(space::EDGE), Some(space::EDGE)).gap(8.0).items_end().child(toasts::view(s)))
        .children(confirm::view(s, window))
        .children(crate::intro::view(s, reduced_motion))
}

pub fn on_key(s: &mut State, ev: &KeyEvent, tx: &mut Tx) -> bool {
    let Some(open) = s.first_run.as_ref() else { return false };
    let (step, chosen, boards, ai) = (open.step, open.chosen, open.boards.len(), open.ai);
    match ev.key {
        Key::Enter => {
            tx.instant();
            s.first_run_primary(false);
        }
        Key::Escape => {
            tx.instant();
            s.first_run_back();
        }
        Key::Up | Key::Down if step == Step::Ai => {
            tx.instant();
            s.first_run_ai(!ai);
        }
        Key::Up | Key::Down if step == Step::Boards && boards > 0 => {
            tx.instant();
            let next = if ev.key == Key::Down { (chosen + 1) % boards } else { (chosen + boards - 1) % boards };
            s.first_run_pick_board(next);
        }
        _ => return false,
    }
    true
}

pub fn poll(s: &mut State, now: f64, tx: &mut Tx) -> bool {
    let waker = s.waker.clone();
    let Some(open) = s.first_run.as_mut() else { return false };
    let mut changed = false;
    if let Some(scanning) = &open.scanning {
        match scanning.try_recv() {
            Ok(found) => {
                open.scanning = None;
                open.take_found(found);
                tx.animated();
                changed = true;
            }
            Err(TryRecvError::Disconnected) => {
                open.scanning = None;
                open.take_found(Vec::new());
                changed = true;
            }
            Err(TryRecvError::Empty) => {}
        }
    }
    changed |= open.thumbs.poll(&mut open.boards, waker.clone());
    changed |= boards::poll_preview(s, waker);
    let Some(open) = s.first_run.as_mut() else { return changed };
    match &open.phase {
        Phase::Choosing => {}
        Phase::Bringing { since, done, animate } => {
            let (since, animate) = (*since, *animate);
            match done.as_ref().map(Receiver::try_recv) {
                Some(Ok(brought)) => {
                    s.first_run_settle(brought, animate);
                    changed = true;
                }
                Some(Err(TryRecvError::Disconnected)) => {
                    open.phase = Phase::Choosing;
                    s.say(Kind::Refusal { near: None }, "Nothing was copied", "The copy stopped before it finished. Try again.");
                    changed = true;
                }
                _ => {
                    if now - since < SLOW_BRING {
                        tx.wake_at(since + SLOW_BRING);
                    }
                }
            }
        }
        Phase::Opening { animate } => {
            let animate = *animate;
            if !matches!(s.opening, Opening::Loading { .. }) {
                if animate {
                    tx.animated();
                }
                s.close_first_run(animate);
                changed = true;
            }
        }
    }
    changed
}
