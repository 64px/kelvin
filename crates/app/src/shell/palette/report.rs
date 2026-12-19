use std::sync::mpsc::{Receiver, TryRecvError, channel};

use rune::{TextEdit, Tx};

use super::super::State;
use super::super::agentbar::Home;
use super::super::web_help::TRACKER;
use agent::Done;
use draft::Link;
use facts::{Facts, Gathered, Identity};
use gh::Gh;

mod agent;
mod draft;
mod facts;
mod gh;
pub mod scenes;
#[cfg(test)]
mod tests;
mod view;

pub use view::view;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stage {
    Ask,
    Drafting,
    Draft,
    Confirm,
    Filing,
    Filed(String),
    Failed(String),
}

enum Check {
    Pending(Receiver<Gh>),
    Done(Gh),
}

pub struct Report {
    stage: Stage,
    line: TextEdit,
    title: TextEdit,
    body: TextEdit,
    board: bool,
    facts: Facts,
    identity: Identity,
    check: Check,
    offer: Option<String>,
    run: Option<agent::Run>,
    filing: Option<Receiver<Result<String, String>>>,
    notice: Option<String>,
}

pub struct Setup {
    facts: Facts,
    identity: Identity,
    offer: Option<String>,
    check: Check,
}

impl Report {
    fn gh(&self) -> Option<&Gh> {
        match &self.check {
            Check::Done(found) => Some(found),
            Check::Pending(_) => None,
        }
    }

    fn can_file(&self) -> bool {
        matches!(self.gh(), Some(Gh::Ready(_)))
    }

    fn outgoing(&self) -> (String, String) {
        let title = self.identity.redact(self.title.text.trim());
        let body = draft::full_body(&self.identity.redact(&self.body.text), &self.facts.text(self.board));
        (title, body)
    }

    fn link(&self) -> Option<Link> {
        let (title, body) = self.outgoing();
        draft::issue_link(TRACKER, &title, &body)
    }
}

fn gather(s: &State, identity: &Identity) -> Facts {
    let version = format!("Kelvin {} ({} build)", kelvin_engine::pcb::export::BUILD_VERSION, if cfg!(debug_assertions) { "debug" } else { "release" });
    let board = s.engine.as_ref().and_then(|engine| engine.design().board.as_ref()).map(|(path, board)| (path.as_path(), board.as_ref()));
    Facts::gather(identity, Gathered { version: &version, graphics: s.ui.feedback.graphics.as_deref(), problems: &s.ui.feedback.problems, board })
}

fn start_check(s: &State) -> Check {
    let (send, receive) = channel();
    let dirs = Home::of_this_computer().dirs;
    let waker = s.waker.clone();
    let started = std::thread::Builder::new().name("kelvin-report-gh".into()).spawn(move || {
        if send.send(gh::status(&dirs)).is_ok()
            && let Some(wake) = &waker
        {
            wake();
        }
    });
    match started {
        Ok(_) => Check::Pending(receive),
        Err(_) => Check::Done(Gh::Missing),
    }
}

pub fn open(s: &mut State) {
    let real = !rune::is_headless() && !cfg!(test);
    let identity = Identity::of_this_computer();
    let setup = Setup { facts: gather(s, &identity), offer: agent::offered(s, real), check: if real { start_check(s) } else { Check::Done(Gh::Missing) }, identity };
    begin(s, setup);
}

fn begin(s: &mut State, setup: Setup) {
    s.ui.palette_open = true;
    s.palette.form = None;
    s.palette.hotkeys = None;
    s.palette.about = None;
    let stage = if setup.offer.is_some() { Stage::Ask } else { Stage::Draft };
    s.palette.report = Some(Box::new(Report { stage, line: TextEdit::new(""), title: TextEdit::new(""), body: TextEdit::new(""), board: false, facts: setup.facts, identity: setup.identity, check: setup.check, offer: setup.offer, run: None, filing: None, notice: None }));
}

fn with(s: &mut State, change: impl FnOnce(&mut Report)) {
    if let Some(report) = s.palette.report.as_mut() {
        change(report);
    }
}

pub fn close(s: &mut State) -> bool {
    if s.palette.report.as_ref().is_some_and(|report| report.stage == Stage::Filing) {
        return false;
    }
    if let Some(mut report) = s.palette.report.take() {
        if let Some(run) = report.run.as_mut() {
            run.stop();
        }
        s.ui.palette_open = false;
    }
    true
}

fn drafted(report: &mut Report, done: Done) {
    let name = report.run.take().map(|run| run.name).or_else(|| report.offer.clone()).unwrap_or_default();
    let unusable = match done {
        Done::Answer(text) => match draft::parse_reply(&text) {
            Some(reply) => {
                report.title = TextEdit::new(&report.identity.redact(&reply.title));
                report.body = TextEdit::new(&report.identity.redact(&reply.body));
                report.notice = None;
                None
            }
            None => Some(format!("{name}'s answer was not in the report format. Write the report here.")),
        },
        Done::Failed(cause) => Some(format!("{name} could not write it: {cause}. Write the report here.")),
    };
    if let Some(notice) = unusable {
        report.title = TextEdit::new(&report.identity.redact(report.line.text.trim()));
        report.body = TextEdit::new("");
        report.notice = Some(report.identity.redact(&notice));
    }
    report.stage = Stage::Draft;
}

pub fn poll(s: &mut State) -> bool {
    let now = s.ui.now;
    let Some(report) = s.palette.report.as_mut() else { return false };
    let mut changed = false;
    let checked = match &report.check {
        Check::Pending(receive) => Some(receive.try_recv()),
        Check::Done(_) => None,
    };
    match checked {
        Some(Ok(found)) => {
            report.check = Check::Done(found);
            changed = true;
        }
        Some(Err(TryRecvError::Disconnected)) => {
            report.check = Check::Done(Gh::Missing);
            changed = true;
        }
        Some(Err(TryRecvError::Empty)) | None => {}
    }
    if let Some(done) = report.run.as_mut().and_then(|run| run.poll(now)) {
        drafted(report, done);
        changed = true;
    }
    let filed = report.filing.as_ref().map(Receiver::try_recv);
    match filed {
        Some(Ok(result)) => {
            report.filing = None;
            report.stage = match result {
                Ok(url) => Stage::Filed(url),
                Err(error) => Stage::Failed(report.identity.redact(&error)),
            };
            changed = true;
        }
        Some(Err(TryRecvError::Disconnected)) => {
            report.filing = None;
            report.stage = Stage::Failed("gh stopped before it answered".to_owned());
            changed = true;
        }
        Some(Err(TryRecvError::Empty)) | None => {}
    }
    changed
}

fn draft_with_agent(s: &mut State) {
    let Some(report) = s.palette.report.as_ref() else { return };
    let line = report.identity.redact(report.line.text.trim());
    if line.is_empty() || report.stage != Stage::Ask {
        return;
    }
    let (board, prompt) = (report.board, draft::prompt(&line, &report.facts.text(report.board), report.board));
    match agent::start(s, &prompt, board) {
        Ok(run) => with(s, |report| {
            report.run = Some(run);
            report.stage = Stage::Drafting;
            report.notice = None;
        }),
        Err(cause) => with(s, |report| {
            report.title = TextEdit::new(&line);
            report.notice = Some(report.identity.redact(&format!("{cause} Write the report here.")));
            report.stage = Stage::Draft;
        }),
    }
}

fn write_myself(s: &mut State) {
    with(s, |report| {
        report.title = TextEdit::new(report.identity.redact(report.line.text.trim()).as_str());
        report.stage = Stage::Draft;
    });
}

fn stop_drafting(s: &mut State) {
    with(s, |report| {
        if let Some(mut run) = report.run.take() {
            run.stop();
        }
        report.stage = Stage::Ask;
    });
}

fn toggle_board(s: &mut State) {
    with(s, |report| report.board = !report.board);
}

fn open_on_github(s: &mut State, tx: &mut Tx) {
    let Some(link) = s.palette.report.as_ref().and_then(|report| report.link()) else {
        s.say(super::super::feedback::Kind::Refusal { near: None }, "Report a problem", "No tracker address.");
        return;
    };
    let copied = link.clipboard.is_some();
    if let Some(full) = link.clipboard {
        tx.copy(full);
    }
    if !rune::is_headless() && !cfg!(test) {
        crate::project_manager::files::open_in_system(link.url.as_ref());
    }
    with(s, |report| report.notice = Some(if copied { "Opened GitHub. The full report is on your clipboard.".to_owned() } else { "Opened GitHub. Nothing is posted until you submit it there.".to_owned() }));
}

fn confirm(s: &mut State) {
    with(s, |report| {
        if report.can_file() && !report.title.text.trim().is_empty() {
            report.stage = Stage::Confirm;
        }
    });
}

fn back_to_draft(s: &mut State) {
    with(s, |report| report.stage = Stage::Draft);
}

fn file_now(s: &mut State) {
    let waker = s.waker.clone();
    let Some(report) = s.palette.report.as_mut() else { return };
    let (Some(Gh::Ready(program)), Some(repo)) = (report.gh().cloned(), draft::repo_of(TRACKER)) else { return };
    if report.stage != Stage::Confirm {
        return;
    }
    let (title, body) = report.outgoing();
    let repo = repo.to_owned();
    let (send, receive) = channel();
    let started = std::thread::Builder::new().name("kelvin-report-file".into()).spawn(move || {
        if send.send(gh::create_issue(&program, &repo, &title, &body, gh::CREATE_WAIT)).is_ok()
            && let Some(wake) = &waker
        {
            wake();
        }
    });
    match started {
        Ok(_) => {
            report.filing = Some(receive);
            report.stage = Stage::Filing;
        }
        Err(error) => report.stage = Stage::Failed(format!("gh could not be started: {error}")),
    }
}

fn open_issue(s: &mut State) {
    if let Some(Stage::Filed(url)) = s.palette.report.as_ref().map(|report| report.stage.clone())
        && !rune::is_headless()
        && !cfg!(test)
    {
        crate::project_manager::files::open_in_system(url.as_ref());
    }
}

fn copy_link(s: &mut State, tx: &mut Tx) {
    if let Some(Stage::Filed(url)) = s.palette.report.as_ref().map(|report| report.stage.clone()) {
        tx.copy(url);
    }
}
