use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::Duration;

use kelvin_engine::core::Stamp;
use kelvin_engine::kiid::Kiid;
use kelvin_engine::libeval::units::EdaUnits;
use kelvin_engine::pcb::board::Board;
use kelvin_engine::progress_reporter::ProgressReporter;
use rune::{Phase, Tx};

use super::Checker;
use super::run::{DrcJob, Outcome};
use super::super::tools::ToolEvent;
use super::super::{State, View};

const QUIET: f64 = 0.35;
const KEEP: f64 = 120.0;

#[derive(Clone, Copy, PartialEq)]
struct Options {
    refill: bool,
    units: EdaUnits,
    report_all_track_errors: bool,
    test_footprints: bool,
}

impl Options {
    fn of(job: &DrcJob) -> Options {
        Options { refill: job.refill, units: job.options.units, report_all_track_errors: job.options.report_all_track_errors, test_footprints: job.options.test_footprints }
    }
}

struct Job {
    of: Stamp,
    options: Options,
    progress: Arc<ProgressReporter>,
    result: Receiver<Result<Outcome, String>>,
}

struct Done {
    of: Stamp,
    options: Options,
    outcome: Outcome,
    at: f64,
}

#[derive(Default)]
pub(in crate::shell) struct Warm {
    seen: Option<Stamp>,
    warmed: Option<Stamp>,
    quiet_since: f64,
    pressed: bool,
    waiting: bool,
    interested: bool,
    job: Option<Job>,
    done: Option<Done>,
}

impl Drop for Warm {
    fn drop(&mut self) {
        self.stop();
    }
}

impl Warm {
    fn stop(&mut self) {
        if let Some(job) = self.job.take() {
            job.progress.cancel();
        }
    }

    fn hold(&mut self, now: f64) {
        self.stop();
        self.quiet_since = now;
    }

    #[cfg(test)]
    fn running(&self) -> bool {
        self.job.is_some()
    }

    #[cfg(test)]
    fn job_progress(&self) -> Option<Arc<ProgressReporter>> {
        self.job.as_ref().map(|job| job.progress.clone())
    }

    #[cfg(test)]
    fn ready(&self, of: &Stamp) -> bool {
        self.done.as_ref().is_some_and(|done| &done.of == of)
    }

    fn collect(&mut self, now: f64) {
        let Some(job) = &self.job else { return };
        let received = match job.result.try_recv() {
            Err(TryRecvError::Empty) => return,
            Ok(Ok(outcome)) => Some(outcome),
            Ok(Err(_)) | Err(TryRecvError::Disconnected) => None,
        };
        let Some(Job { of, options, .. }) = self.job.take() else { return };
        self.done = received
            .filter(|outcome| matches!(outcome, Outcome::Design(finished, ..) if !finished.cancelled))
            .map(|outcome| Done { of: of.clone(), options, outcome, at: now });
        self.warmed = Some(of);
    }

    fn take_done(&mut self, of: &Stamp, options: Options) -> Option<Outcome> {
        self.done.take_if(|done| &done.of == of && done.options == options).map(|done| done.outcome)
    }

    fn take_fill(&mut self, of: &Stamp) -> Option<(Board, Vec<Kiid>)> {
        let done = self.done.take_if(|done| &done.of == of && done.options.refill)?;
        match done.outcome {
            Outcome::Design(_, filled, ..) => filled,
            _ => None,
        }
    }

    fn forget_stale(&mut self, stamp: Stamp) {
        self.stop();
        self.done = None;
        self.warmed = None;
        self.seen = Some(stamp);
    }
}

impl State {
    fn warm_allowed(&self) -> bool {
        let engine_ready = self.engine.as_ref().is_some_and(|engine| engine.design().board.is_some() && !engine.drafting());
        engine_ready
            && self.ui.view == View::Board
            && self.tour.is_none()
            && self.away.is_none()
            && !self.autoroute_locks_board()
            && !self.checks.test_footprints
            && self.checks.running.is_none()
            && self.checks.fill.is_none()
            && !self.checks.warm.pressed
            && !self.tools.select.panning
            && (self.checks.warm.interested || self.ui.checks_open)
    }

    pub(in crate::shell) fn cancel_warm(&mut self) {
        self.checks.warm.hold(self.ui.now);
    }

    fn warm_pointer(&mut self, phase: Phase) {
        self.checks.warm.pressed = !matches!(phase, Phase::Up);
        self.cancel_warm();
    }

    pub(in crate::shell) fn warm_tool_event(&mut self, event: &ToolEvent) {
        match event {
            ToolEvent::Primary(drag) => self.warm_pointer(drag.phase),
            _ => self.cancel_warm(),
        }
    }

    pub(in crate::shell) fn poll_warm(&mut self, tx: &mut Tx) -> bool {
        let now = self.ui.now;
        let Some(stamp) = self.engine.as_ref().map(|engine| engine.stamp()) else {
            self.checks.warm.hold(now);
            return false;
        };
        if self.checks.warm.seen.as_ref() != Some(&stamp) {
            self.checks.warm.forget_stale(stamp.clone());
            self.checks.warm.quiet_since = now;
        }
        if !self.warm_allowed() {
            self.checks.warm.hold(now);
            self.checks.warm.waiting = false;
            return false;
        }
        if !self.checks.warm.waiting {
            self.checks.warm.waiting = true;
            self.checks.warm.quiet_since = now;
        }
        self.checks.warm.collect(now);
        if let Some(done) = &self.checks.warm.done {
            let left = done.at + KEEP - now;
            if left > 0.0 {
                tx.wake_after(Duration::from_secs_f64(left));
            } else {
                self.checks.warm.done = None;
            }
            return false;
        }
        if self.checks.warm.job.is_some() || self.checks.warm.warmed.as_ref() == Some(&stamp) {
            return false;
        }
        let left = self.checks.warm.quiet_since + QUIET - now;
        if left > 0.0 {
            tx.wake_after(Duration::from_secs_f64(left));
        } else {
            self.start_warm();
        }
        false
    }

    fn start_warm(&mut self) {
        let Some(job) = self.drc_job() else { return };
        let of = job.of.clone();
        let options = Options::of(&job);
        let progress = Arc::new(ProgressReporter::new(job.phases()));
        let reporter = progress.clone();
        let waker = self.waker.clone();
        let (send, result) = channel();
        let started = kelvin_engine::threads::spawn_or_give_back("kelvin-warm-checks", move || {
            kelvin_engine::threads::lower_priority();
            let outcome = kelvin_engine::threads::background_pool().install(|| job.run(&reporter));
            if send.send(outcome).is_ok()
                && let Some(waker) = waker
            {
                waker();
            }
        });
        if started.is_ok() {
            self.checks.warm.job = Some(Job { of, options, progress, result });
        }
    }

    pub(super) fn adopt_warm_drc(&mut self, job: &DrcJob) -> bool {
        self.checks.warm.interested = true;
        let Some(outcome) = self.checks.warm.take_done(&job.of, Options::of(job)) else {
            self.cancel_warm();
            return false;
        };
        let (_hold, result) = channel();
        self.start_check(Checker::Design, Arc::new(ProgressReporter::new(0)), result, 0);
        self.finish_check(Ok(outcome));
        true
    }

    pub(in crate::shell) fn adopt_warm_fill(&mut self) -> Option<((Board, Vec<Kiid>), Stamp)> {
        self.checks.warm.interested = true;
        let engine = self.engine.as_ref()?;
        let of = engine.stamp();
        let filled = if engine.design().keep_nets_on_commit { None } else { self.checks.warm.take_fill(&of) };
        if filled.is_none() {
            self.cancel_warm();
        }
        filled.map(|filled| (filled, of))
    }
}

#[cfg(test)]
#[path = "warm_tests.rs"]
mod tests;
