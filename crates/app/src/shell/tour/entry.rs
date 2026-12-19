use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::Duration;

use rune::{El, row, spacer, text};

use super::super::chrome::{self, Weight};
use super::super::feedback::Kind;
use super::super::frame::Frame;
use super::super::open::{self, Opened};
use super::super::State;
use super::lamp;
use crate::ledger::{self, Event, Hint, HintCounts};
use crate::theme::{radius, text as ty};

const SHOW_AFTER: f64 = 0.1;
const SHOWN_LIMIT: u64 = 3;
const WIDE: f32 = 1100.0;
pub(super) const HINT: &str = "tour";
pub(super) const SKIPPED: &str = "tour-skipped";
pub(super) const COMPLETED: &str = "tour-completed";

type Made = Result<(lamp::Scratch, Opened), String>;

#[derive(Clone, PartialEq)]
pub struct Origin {
    project: Option<PathBuf>,
    tab: usize,
    revision: u64,
}

pub struct Prep {
    result: Receiver<Made>,
    started: f64,
    shown: bool,
    held: bool,
    origin: Origin,
}

pub enum Invite {
    Waiting(Origin),
    Shown(Origin),
}

pub enum Entry {
    At(f64),
    Preparing(Prep),
    Invite(Invite),
    Failed(String, Origin),
    Withdrawn,
}

pub(super) fn stalled(s: &State) -> Entry {
    let (send, result) = channel::<Made>();
    std::mem::forget(send);
    Entry::Preparing(Prep { result, started: s.ui.now, shown: false, held: true, origin: s.tour_origin() })
}

fn failed(error: impl std::fmt::Display) -> String {
    format!("Couldn't open the practice board. {error}")
}

pub(super) fn invitation_wanted(hints: &BTreeMap<String, HintCounts>) -> bool {
    let acted = |id: &str| hints.get(id).is_some_and(|counts| counts.acted > 0);
    !(acted(HINT) || acted(SKIPPED) || acted(COMPLETED)) && hints.get(HINT).map_or(0, |counts| counts.shown) < SHOWN_LIMIT
}

fn record(id: &str, what: Hint) {
    ledger::record(Event::Hint { id: id.to_owned(), shown_or_acted: what });
}

impl State {
    pub(super) fn tour_origin(&self) -> Origin {
        let document = self.engine.as_ref().and_then(|engine| engine.design().board.as_ref().map(|(path, _)| path.clone()));
        Origin { project: document.or_else(|| self.manager.project().map(std::path::Path::to_path_buf)), tab: self.workspace.active(), revision: self.engine.as_ref().map_or(0, |engine| engine.revision()) }
    }

    pub(in crate::shell) fn tour_holds(&self) -> bool {
        self.tour.is_some() || matches!(self.tour_entry, Some(Entry::Preparing(_)))
    }

    pub(in crate::shell) fn tour_cancel_prep(&mut self) -> bool {
        if matches!(self.tour_entry, Some(Entry::Preparing(_))) {
            self.tour_entry = Some(Entry::Withdrawn);
            return true;
        }
        false
    }

    pub(in crate::shell) fn tour_give_up(&mut self) {
        self.tour_cancel_prep();
        self.leave_tour();
    }

    pub(in crate::shell) fn start_tour(&mut self) {
        self.tour_start(false);
    }

    fn tour_start(&mut self, from_strip: bool) {
        if self.tour_holds() {
            return;
        }
        if let Some(reason) = self.tour_entry_refusal() {
            self.say(Kind::Info, "Tour", reason);
            return;
        }
        let Some(waker) = self.waker.clone() else {
            self.tour_entry = Some(Entry::Withdrawn);
            if let Err(reason) = self.begin_tour() {
                self.say(Kind::Info, "Tour", reason);
            }
            return;
        };
        let look = self.look();
        let origin = self.tour_origin();
        let (send, result) = channel();
        let done = waker.clone();
        let spawned = std::thread::Builder::new().name("kelvin-tour-open".into()).spawn(move || {
            let made = lamp::extract().map_err(failed).and_then(|scratch| open::open(&scratch.project(), look, None).map(|opened| (scratch, opened)).map_err(failed));
            let _ = send.send(made);
            done();
        });
        if spawned.is_err() {
            self.tour_entry = Some(Entry::Failed(failed("The loader did not start."), origin));
            return;
        }
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(100));
            waker();
        });
        self.tour_entry = Some(Entry::Preparing(Prep { result, started: self.ui.now, shown: from_strip, held: false, origin }));
    }

    fn tour_skip_invitation(&mut self) {
        record(SKIPPED, Hint::Acted);
        self.tour_entry = Some(Entry::Withdrawn);
    }

    pub(super) fn tour_entered(&mut self) {
        record(HINT, Hint::Acted);
    }

    pub(super) fn tour_completed(&mut self) {
        record(COMPLETED, Hint::Acted);
    }

    pub(super) fn tour_left(&mut self, completed: bool) {
        if !completed {
            record(SKIPPED, Hint::Acted);
        }
    }

    pub(super) fn tour_entry_poll(&mut self, now: f64) -> bool {
        match self.tour_entry.take() {
            Some(Entry::At(at)) if now < at => {
                self.tour_entry = Some(Entry::At(at));
                false
            }
            Some(Entry::At(_)) => {
                self.tour_entry = Some(Entry::Withdrawn);
                if let Err(reason) = self.begin_tour() {
                    self.say(Kind::Info, "Tour", reason);
                }
                true
            }
            Some(Entry::Preparing(prep)) => self.tour_prepared(prep, now),
            Some(Entry::Invite(invite)) => self.tour_invite_poll(invite),
            Some(Entry::Failed(message, origin)) => {
                let moved = origin != self.tour_origin();
                self.tour_entry = Some(if moved { Entry::Withdrawn } else { Entry::Failed(message, origin) });
                moved
            }
            other => {
                self.tour_entry = other;
                false
            }
        }
    }

    fn tour_prepared(&mut self, mut prep: Prep, now: f64) -> bool {
        if prep.origin != self.tour_origin() {
            self.tour_entry = Some(Entry::Withdrawn);
            return prep.shown;
        }
        let received = if self.loads_wait && !prep.held { prep.result.recv().map_err(|_| TryRecvError::Disconnected) } else { prep.result.try_recv() };
        match received {
            Err(TryRecvError::Empty) => {
                let reveal = !prep.shown && now - prep.started >= SHOW_AFTER;
                prep.shown |= reveal;
                self.tour_entry = Some(Entry::Preparing(prep));
                reveal
            }
            Err(TryRecvError::Disconnected) => self.tour_prep_failed(failed("The loader stopped before it finished."), prep.origin),
            Ok(Err(message)) => self.tour_prep_failed(message, prep.origin),
            Ok(Ok((scratch, opened))) => {
                self.tour_entry = Some(Entry::Withdrawn);
                if let Some(reason) = self.tour_entry_refusal() {
                    self.say(Kind::Info, "Tour", format!("{reason} Take the tour again afterwards."));
                } else if let Err(reason) = self.enter_tour(scratch, opened) {
                    self.say(Kind::Info, "Tour", reason);
                }
                true
            }
        }
    }

    fn tour_prep_failed(&mut self, message: String, origin: Origin) -> bool {
        self.tour_entry = Some(Entry::Failed(message, origin));
        true
    }
}

pub(super) fn line(s: &State, frame: &Frame) -> Option<El> {
    if s.ui.palette_open || s.manager.shown && !matches!(s.tour_entry, Some(Entry::Preparing(_) | Entry::Failed(..))) {
        return None;
    }
    let c = &s.theme.c;
    let go = |key: &str, label: &str| chrome::button(&s.theme.kit, key, label, Weight::Primary).h(32.0);
    let later = |key: &str, label: &str| chrome::button(&s.theme.kit, key, label, Weight::Secondary).h(32.0);
    let wide = s.ui.window_size[0] >= WIDE;
    let (key, lead, detail, buttons): (&str, &str, Option<&str>, Vec<El>) = match s.tour_entry.as_ref()? {
        Entry::Preparing(prep) if prep.shown => (
            "tour-preparing",
            "Opening the practice board\u{2026}",
            None,
            vec![later("tour-cancel-prep", "Cancel").on_press_tx(|s: &mut State, tx| {
                tx.instant();
                s.tour_cancel_prep();
            })],
        ),
        Entry::Invite(Invite::Shown(_)) => (
            "tour-invite",
            "Try Kelvin on a practice board",
            Some("Route one track on a temporary copy. Your project stays open."),
            vec![
                go("tour-invite-go", "Finish a circuit").on_press_tx(|s: &mut State, tx| {
                    tx.instant();
                    s.tour_start(true);
                }),
                later("tour-invite-skip", "Not now").on_press_tx(|s: &mut State, tx| {
                    tx.instant();
                    s.tour_skip_invitation();
                }),
            ],
        ),
        Entry::Failed(message, _) => (
            "tour-failed",
            message.as_str(),
            None,
            vec![
                go("tour-entry-retry", "Try again").on_press_tx(|s: &mut State, tx| {
                    tx.instant();
                    s.tour_entry = None;
                    s.tour_start(true);
                }),
                later("tour-failed-skip", "Not now").on_press_tx(|s: &mut State, tx| {
                    tx.instant();
                    s.tour_entry = Some(Entry::Withdrawn);
                }),
            ],
        ),
        _ => return None,
    };
    let words = row().gap(8.0).items_center().child(text(lead.to_owned()).font(ty::BODY_MEDIUM).color(c.ink)).children(detail.filter(|_| wide).map(|detail| text(detail.to_owned()).font(ty::BODY).color(c.ink_muted)));
    let strip = row().key(key).gap(16.0).items_center().px(14.0).py(8.0).fill(c.panel).border(0.5, c.edge).radius(radius::CONTROL).child(words).child(spacer()).children(buttons);
    Some(frame.pin_in_focus(s, strip, Some(super::view::MARGIN_TOP), None, None, Some(super::view::MARGIN_LEFT)))
}

pub(crate) fn arm_invitation(s: &mut State) {
    if s.tour.is_some() || s.tour_entry.is_some() || crate::dialogs::session_only() || !invitation_wanted(&ledger::read().hints) {
        return;
    }
    let origin = s.tour_origin();
    if s.engine.is_some() {
        s.tour_entry = Some(Entry::Invite(Invite::Waiting(origin)));
    }
}

impl State {
    fn work_began(&self, origin: &Origin) -> bool {
        self.tour_origin() != *origin || self.tools.active.is_some() || self.checks.running.is_some() || (*self.checks.ran_at).is_some()
    }

    fn safe_for_invitation(&self) -> bool {
        self.ui.toasts.is_empty()
            && matches!(self.opening, open::Opening::Ready)
            && !self.manager.shown
            && matches!(self.ui.view, super::super::View::Board | super::super::View::Schematic)
            && self.first_run.is_none()
            && !self.ui.palette_open
            && !super::super::modal_open(self)
            && !self.confirm.is_open()
            && crate::receipt::settled(self)
    }

    fn tour_invite_poll(&mut self, invite: Invite) -> bool {
        match invite {
            Invite::Waiting(origin) if self.work_began(&origin) => {
                self.tour_entry = Some(Entry::Withdrawn);
                false
            }
            Invite::Waiting(origin) if self.safe_for_invitation() => {
                record(HINT, Hint::Shown);
                self.tour_entry = Some(Entry::Invite(Invite::Shown(origin)));
                true
            }
            Invite::Shown(origin) if self.work_began(&origin) => {
                self.tour_entry = Some(Entry::Withdrawn);
                true
            }
            invite => {
                self.tour_entry = Some(Entry::Invite(invite));
                false
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::Arc;
    use std::time::Instant;

    use super::*;
    use crate::test_ref::pic_project;

    fn open_board() -> State {
        let mut s = State::blank();
        s.ui.window_size = [1440.0, 900.0];
        s.install(open::open(Path::new(pic_project()), s.look(), None).unwrap());
        s.waker = Some(Arc::new(|| {}));
        s
    }

    fn pump(s: &mut State, done: impl Fn(&State) -> bool) {
        let deadline = Instant::now() + std::time::Duration::from_secs(60);
        while !done(s) {
            let now = s.ui.now + 1.0;
            if !s.tour_entry_poll(now) {
                std::thread::sleep(Duration::from_millis(2));
            }
            assert!(Instant::now() < deadline, "the practice board opens");
        }
    }

    fn recorded() -> Vec<String> {
        crate::ledger::RECORDED.with(|log| log.borrow().clone())
    }

    fn counts(shown: u64, acted: u64) -> HintCounts {
        HintCounts { shown, acted }
    }

    #[test]
    fn preparing_holds_the_window_and_a_cancelled_preparation_drops_its_late_result() {
        let mut s = open_board();
        let name = s.doc.project.clone();
        s.start_tour();
        assert!(s.tour_holds() && s.tour.is_none() && s.doc.project == name, "the original project stays open and holds the close while the practice board loads");
        assert!(s.tour_cancel_prep());
        assert!(!s.tour_holds());
        std::thread::sleep(Duration::from_millis(2500));
        for _ in 0..3 {
            s.tour_entry_poll(s.ui.now + 1.0);
        }
        assert!(s.tour.is_none() && s.doc.project == name, "the result that arrived after Cancel did not enter the tour");
        assert!(!recorded().iter().any(|event| event == "tour:Acted"), "a cancelled preparation is not an outcome");
    }

    #[test]
    fn a_preparation_is_withdrawn_when_the_person_switches_tabs_replaces_the_project_or_edits_before_it_finishes() {
        let other = crate::test_ref::demo_for("prep-origin", "ecc83/ecc83-pp.kicad_pro");
        for what in ["switch", "replace", "edit"] {
            let mut s = open_board();
            crate::shell::workspace::park_and_add(&mut s);
            s.install(open::open(Path::new(other), s.look(), None).unwrap());
            crate::shell::workspace::activate(&mut s, 0);
            s.start_tour();
            assert!(matches!(s.tour_entry, Some(Entry::Preparing(_))), "{what}");
            match what {
                "switch" => assert!(crate::shell::workspace::activate(&mut s, 1)),
                "replace" => s.switch_project(Some(other.into())),
                _ => s.engine_call(kelvin_engine::core::Call { command: "item.delete".into(), args: serde_json::json!({ "ids": [s.engine.as_ref().unwrap().design().pcb().footprints[0].uuid.to_string()] }) }),
            }
            let here = s.doc.project.clone();
            std::thread::sleep(Duration::from_millis(2500));
            for _ in 0..3 {
                s.tour_entry_poll(s.ui.now + 1.0);
            }
            assert!(s.tour.is_none() && matches!(s.tour_entry, Some(Entry::Withdrawn)), "the board that arrived late did not enter the tour after a {what}");
            assert_eq!(s.doc.project, here, "{what}");
        }
    }

    #[test]
    fn a_prepared_practice_board_enters_the_tour_and_leaving_gives_the_project_back() {
        let mut s = open_board();
        let name = s.doc.project.clone();
        s.start_tour();
        pump(&mut s, |s| s.tour.is_some());
        assert!(s.tour_holds() && s.doc.project != name);
        assert!(recorded().iter().any(|event| event == "tour:Acted"), "entering the tour is the first outcome");
        s.tour_give_up();
        assert!(s.tour.is_none() && s.doc.project == name && !s.tour_holds());
        assert!(recorded().iter().any(|event| event == "tour-skipped:Acted"), "leaving before the end is a skip");
    }

    #[test]
    fn a_failed_preparation_says_so_in_place_with_try_again_and_not_now_and_leaves_the_project_open() {
        let mut s = open_board();
        let name = s.doc.project.clone();
        let (send, result) = channel();
        send.send(Err("Couldn't open the practice board. The folder is read-only.".to_owned())).unwrap();
        s.tour_entry = Some(Entry::Preparing(Prep { result, started: 0.0, shown: true, held: false, origin: s.tour_origin() }));
        assert!(s.tour_entry_poll(1.0));
        assert!(s.tour.is_none() && s.doc.project == name && !s.tour_holds());
        let Some(Entry::Failed(message, _)) = &s.tour_entry else { panic!("the failure stays in the strip") };
        assert!(message.contains("read-only"), "{message}");
        assert!(line(&s, &Frame::of(&s, s.ui.window_size)).is_some() && s.ui.toasts.is_empty(), "the strip says it, not a toast");
        let (send, result) = channel::<Made>();
        drop(send);
        s.tour_entry = Some(Entry::Preparing(Prep { result, started: 0.0, shown: true, held: false, origin: s.tour_origin() }));
        assert!(s.tour_entry_poll(1.0) && matches!(s.tour_entry, Some(Entry::Failed(..))), "a loader that stopped is a failure, not a wait");
        s.tour_start(true);
        assert!(matches!(&s.tour_entry, Some(Entry::Preparing(prep)) if prep.shown), "Try again starts the same preparation in the same place");
    }

    #[test]
    fn the_preparation_line_with_its_cancel_button_shows_after_a_tenth_of_a_second_and_not_before() {
        let mut s = open_board();
        let (_send, result) = channel::<Made>();
        s.tour_entry = Some(Entry::Preparing(Prep { result, started: 5.0, shown: false, held: false, origin: s.tour_origin() }));
        let frame = Frame::of(&s, s.ui.window_size);
        assert!(!s.tour_entry_poll(5.05) && line(&s, &frame).is_none(), "a fast open shows nothing");
        assert!(s.tour_entry_poll(5.11) && line(&s, &frame).is_some(), "a slow open shows the line and Cancel");
        assert!(!s.tour_entry_poll(5.5), "the line is shown once");
    }

    #[test]
    fn the_invitation_is_a_line_in_the_editor_that_waits_for_a_quiet_moment_and_is_withdrawn_once_work_begins() {
        let mut s = open_board();
        s.tour_entry = Some(Entry::Invite(Invite::Waiting(s.tour_origin())));
        s.toast_for("Opened", "detail", None, 8.0);
        assert!(!s.tour_entry_poll(1.0) && s.ui.toasts.len() == 1, "the receipt is not talked over");
        s.ui.toasts.clear();
        assert!(s.tour_entry_poll(2.0));
        assert!(matches!(s.tour_entry, Some(Entry::Invite(Invite::Shown(_)))) && s.ui.toasts.is_empty(), "the invitation is a line, not a toast");
        assert!(line(&s, &Frame::of(&s, s.ui.window_size)).is_some());
        assert!(recorded().iter().any(|event| event == "tour:Shown"));
        s.engine_call(kelvin_engine::core::Call { command: "item.delete".into(), args: serde_json::json!({ "ids": [s.engine.as_ref().unwrap().design().pcb().footprints[0].uuid.to_string()] }) });
        assert!(s.tour_entry_poll(3.0));
        assert!(matches!(s.tour_entry, Some(Entry::Withdrawn)), "an edit withdraws the invitation");
        let mut quiet = open_board();
        quiet.tour_entry = Some(Entry::Invite(Invite::Waiting(quiet.tour_origin())));
        quiet.run_drc();
        quiet.tour_entry_poll(1.0);
        assert!(matches!(quiet.tour_entry, Some(Entry::Withdrawn)), "a check that was started withdraws it before it shows");
    }

    #[test]
    fn not_now_is_a_skip_and_finish_a_circuit_is_an_outcome_only_once_the_practice_board_is_open() {
        let mut s = open_board();
        s.tour_entry = Some(Entry::Invite(Invite::Shown(s.tour_origin())));
        s.tour_skip_invitation();
        assert!(matches!(s.tour_entry, Some(Entry::Withdrawn)) && recorded().iter().any(|event| event == "tour-skipped:Acted"));
        let mut s = open_board();
        s.tour_entry = Some(Entry::Invite(Invite::Shown(s.tour_origin())));
        s.tour_start(true);
        assert!(matches!(&s.tour_entry, Some(Entry::Preparing(prep)) if prep.shown), "the same place now says that the board is opening");
        assert!(s.tour_cancel_prep());
        assert!(!recorded().iter().any(|event| event == "tour:Acted"), "cancelling the preparation spends nothing");
    }

    #[test]
    fn the_invitation_comes_back_until_the_person_enters_skips_or_finishes_and_never_more_than_three_times() {
        let hints = |entries: &[(&str, HintCounts)]| entries.iter().map(|(id, counts)| ((*id).to_owned(), HintCounts { shown: counts.shown, acted: counts.acted })).collect::<BTreeMap<_, _>>();
        assert!(invitation_wanted(&hints(&[])));
        assert!(invitation_wanted(&hints(&[("tour", counts(2, 0))])), "shown twice and never answered");
        assert!(!invitation_wanted(&hints(&[("tour", counts(3, 0))])), "three sightings are enough");
        assert!(!invitation_wanted(&hints(&[("tour", counts(1, 1))])), "the person entered the tour");
        assert!(!invitation_wanted(&hints(&[("tour-skipped", counts(0, 1))])), "the person said not now");
        assert!(!invitation_wanted(&hints(&[("tour-completed", counts(0, 1))])), "the person finished");
    }

    #[test]
    fn taking_the_tour_with_no_project_open_returns_to_the_project_manager() {
        let mut s = State::blank();
        s.ui.window_size = [1440.0, 900.0];
        s.manager.shown = true;
        s.start_tour();
        assert!(s.tour.is_some() && !s.manager.shown, "the practice board stands where the manager was");
        s.tour_give_up();
        assert!(s.tour.is_none() && s.manager.shown && s.engine.is_none());
    }
}
