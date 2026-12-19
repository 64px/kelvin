use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::Duration;

use rune::{El, row, text};

use super::super::chrome::{self, Weight};
use super::super::feedback::Kind;
use super::super::frame::Frame;
use super::super::keymap::Action;
use super::super::open::{self, Opened};
use super::super::State;
use super::lamp;
use crate::ledger::{self, Event, Hint};
use crate::theme::text as ty;

const SHOW_AFTER: f64 = 0.1;
pub(super) const HINT: &str = "tour";

type Made = Result<(lamp::Scratch, Opened), String>;

pub struct Prep {
    result: Receiver<Made>,
    started: f64,
    shown: bool,
    held: bool,
}

pub enum Invite {
    Waiting(u64),
    Shown(u64, u64),
}

pub enum Entry {
    At(f64),
    Preparing(Prep),
    Invite(Invite),
    Withdrawn,
}

pub(super) fn stalled(started: f64) -> Entry {
    let (send, result) = channel::<Made>();
    std::mem::forget(send);
    Entry::Preparing(Prep { result, started, shown: false, held: true })
}

fn failed(error: impl std::fmt::Display) -> String {
    format!("Couldn't open the practice board. {error}")
}

impl State {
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
        if self.tour_holds() {
            return;
        }
        if let Some(reason) = self.tour_entry_refusal() {
            self.say(Kind::Info, "Tour", reason);
            return;
        }
        ledger::record(Event::Hint { id: HINT.to_owned(), shown_or_acted: Hint::Acted });
        self.tour_dismiss_invitation();
        let Some(waker) = self.waker.clone() else {
            self.tour_entry = Some(Entry::Withdrawn);
            if let Err(reason) = self.begin_tour() {
                self.say(Kind::Info, "Tour", reason);
            }
            return;
        };
        let look = self.look();
        let (send, result) = channel();
        let done = waker.clone();
        let spawned = std::thread::Builder::new().name("kelvin-tour-open".into()).spawn(move || {
            let made = lamp::extract().map_err(failed).and_then(|scratch| open::open(&scratch.project(), look, None).map(|opened| (scratch, opened)).map_err(failed));
            let _ = send.send(made);
            done();
        });
        if spawned.is_err() {
            self.say(Kind::Info, "Tour", failed("The loader did not start."));
            return;
        }
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(100));
            waker();
        });
        self.tour_entry = Some(Entry::Preparing(Prep { result, started: self.ui.now, shown: false, held: false }));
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
            other => {
                self.tour_entry = other;
                false
            }
        }
    }

    fn tour_prepared(&mut self, mut prep: Prep, now: f64) -> bool {
        let received = if self.loads_wait && !prep.held { prep.result.recv().map_err(|_| TryRecvError::Disconnected) } else { prep.result.try_recv() };
        match received {
            Err(TryRecvError::Empty) => {
                let reveal = !prep.shown && now - prep.started >= SHOW_AFTER;
                prep.shown |= reveal;
                self.tour_entry = Some(Entry::Preparing(prep));
                reveal
            }
            Err(TryRecvError::Disconnected) => self.tour_prep_failed(failed("The loader stopped before it finished.")),
            Ok(Err(message)) => self.tour_prep_failed(message),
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

    fn tour_prep_failed(&mut self, message: String) -> bool {
        self.tour_entry = Some(Entry::Withdrawn);
        self.say(Kind::Refusal { near: None }, "Tour", format!("{message} Take the tour again to retry."));
        true
    }
}

pub(super) fn line(s: &State, frame: &Frame) -> Option<El> {
    let Some(Entry::Preparing(prep)) = &s.tour_entry else { return None };
    if !prep.shown {
        return None;
    }
    let c = &s.theme.c;
    let cancel = chrome::button(&s.theme.kit, "tour-cancel-prep", "Cancel", Weight::Secondary).h(32.0).on_press_tx(|s: &mut State, tx| {
        tx.instant();
        s.tour_cancel_prep();
    });
    let line = row().key("tour-preparing").gap(12.0).items_center().child(text("Opening the practice board\u{2026}").font(ty::ONBOARD_LEAD).color(c.ink)).child(cancel);
    Some(frame.pin_in_focus(s, line, Some(super::view::MARGIN_TOP), None, None, Some(super::view::MARGIN_LEFT)))
}

pub(crate) fn arm_invitation(s: &mut State) {
    if s.tour.is_some() || s.tour_entry.is_some() || crate::dialogs::session_only() {
        return;
    }
    let seen = ledger::read().hints.get(HINT).is_some_and(|counts| counts.shown > 0 || counts.acted > 0);
    let Some(engine) = s.engine.as_ref().filter(|_| !seen) else { return };
    s.tour_entry = Some(Entry::Invite(Invite::Waiting(engine.revision())));
}

impl State {
    fn work_began(&self, revision: u64) -> bool {
        self.engine.as_ref().is_none_or(|engine| engine.revision() != revision) || self.tools.active.is_some() || self.checks.running.is_some() || (*self.checks.ran_at).is_some()
    }

    fn safe_for_invitation(&self) -> bool {
        self.ui.toasts.is_empty()
            && matches!(self.opening, open::Opening::Ready)
            && !self.manager.shown
            && self.first_run.is_none()
            && !self.ui.palette_open
            && !super::super::modal_open(self)
            && !self.confirm.is_open()
            && crate::receipt::settled(self)
    }

    fn tour_invite_poll(&mut self, invite: Invite) -> bool {
        match invite {
            Invite::Waiting(revision) if self.work_began(revision) => {
                self.tour_entry = Some(Entry::Withdrawn);
                false
            }
            Invite::Waiting(revision) if self.safe_for_invitation() => {
                let id = self.ui.next_toast;
                self.say_kept("Try Kelvin on a practice board", "Route one track on a temporary copy. Your project stays open.", ("Finish a circuit", Action::TakeTour));
                ledger::record(Event::Hint { id: HINT.to_owned(), shown_or_acted: Hint::Shown });
                self.tour_entry = Some(Entry::Invite(Invite::Shown(id, revision)));
                true
            }
            Invite::Shown(id, revision) if self.work_began(revision) => {
                super::super::toasts::dismiss(&mut self.ui.toasts, id, self.ui.now);
                self.tour_entry = Some(Entry::Withdrawn);
                true
            }
            Invite::Shown(id, _) if !self.ui.toasts.iter().any(|toast| toast.id == id) => {
                self.tour_entry = Some(Entry::Withdrawn);
                false
            }
            invite => {
                self.tour_entry = Some(Entry::Invite(invite));
                false
            }
        }
    }

    pub(super) fn tour_dismiss_invitation(&mut self) {
        if let Some(Entry::Invite(Invite::Shown(id, _))) = self.tour_entry {
            super::super::toasts::dismiss(&mut self.ui.toasts, id, self.ui.now);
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
    }

    #[test]
    fn a_prepared_practice_board_enters_the_tour_and_leaving_gives_the_project_back() {
        let mut s = open_board();
        let name = s.doc.project.clone();
        s.start_tour();
        pump(&mut s, |s| s.tour.is_some());
        assert!(s.tour_holds() && s.doc.project != name);
        s.tour_give_up();
        assert!(s.tour.is_none() && s.doc.project == name && !s.tour_holds());
    }

    #[test]
    fn a_failed_preparation_says_so_with_a_way_to_retry_and_leaves_the_project_open() {
        let mut s = open_board();
        let name = s.doc.project.clone();
        let (send, result) = channel();
        send.send(Err("Couldn't open the practice board. The folder is read-only.".to_owned())).unwrap();
        s.tour_entry = Some(Entry::Preparing(Prep { result, started: 0.0, shown: true, held: false }));
        assert!(s.tour_entry_poll(1.0));
        assert!(s.tour.is_none() && s.doc.project == name && !s.tour_holds());
        let toast = s.ui.toasts.last().expect("the failure is said");
        assert!(toast.detail.contains("read-only") && toast.detail.contains("Take the tour again to retry"), "{}", toast.detail);
        let (send, result) = channel::<Made>();
        drop(send);
        s.tour_entry = Some(Entry::Preparing(Prep { result, started: 0.0, shown: true, held: false }));
        assert!(s.tour_entry_poll(1.0) && s.tour.is_none(), "a loader that stopped is a failure, not a wait");
    }

    #[test]
    fn the_preparation_line_with_its_cancel_button_shows_after_a_tenth_of_a_second_and_not_before() {
        let mut s = open_board();
        let (_send, result) = channel::<Made>();
        s.tour_entry = Some(Entry::Preparing(Prep { result, started: 5.0, shown: false, held: false }));
        let frame = Frame::of(&s, s.ui.window_size);
        assert!(!s.tour_entry_poll(5.05) && line(&s, &frame).is_none(), "a fast open shows nothing");
        assert!(s.tour_entry_poll(5.11) && line(&s, &frame).is_some(), "a slow open shows the line and Cancel");
        assert!(!s.tour_entry_poll(5.5), "the line is shown once");
    }

    #[test]
    fn the_invitation_waits_for_a_quiet_moment_and_is_withdrawn_once_work_begins() {
        let mut s = open_board();
        let revision = s.engine.as_ref().unwrap().revision();
        s.tour_entry = Some(Entry::Invite(Invite::Waiting(revision)));
        s.toast_for("Opened", "detail", None, 8.0);
        assert!(!s.tour_entry_poll(1.0) && s.ui.toasts.len() == 1, "the receipt is not talked over");
        s.ui.toasts.clear();
        assert!(s.tour_entry_poll(2.0));
        let toast = s.ui.toasts.last().expect("the invitation is shown");
        assert!(matches!(toast.action, Some((_, Action::TakeTour))) && toast.sticky);
        s.engine_call(kelvin_engine::core::Call { command: "item.delete".into(), args: serde_json::json!({ "ids": [s.engine.as_ref().unwrap().design().pcb().footprints[0].uuid.to_string()] }) });
        assert!(s.tour_entry_poll(3.0));
        assert!(matches!(s.tour_entry, Some(Entry::Withdrawn)), "an edit withdraws the invitation");
        let mut quiet = open_board();
        let revision = quiet.engine.as_ref().unwrap().revision();
        quiet.tour_entry = Some(Entry::Invite(Invite::Waiting(revision)));
        quiet.run_drc();
        quiet.tour_entry_poll(1.0);
        assert!(matches!(quiet.tour_entry, Some(Entry::Withdrawn)) && quiet.ui.toasts.is_empty(), "a check that was started withdraws it before it shows");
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
