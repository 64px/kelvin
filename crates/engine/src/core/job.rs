use std::sync::atomic::{AtomicU8, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, Weak};
use std::time::{Duration, Instant};

use crate::progress_reporter::ProgressReporter;
use crate::router::pns_kicad_iface::BoardChange;

#[derive(Debug)]
pub struct Checkpoint {
    pub unfilled: bool,
    pub clean_len: usize,
    pub routed: usize,
    pub vias: usize,
    pub length_nm: i64,
    pub elapsed_ms: u64,
    pub changes: Arc<Vec<BoardChange>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stop {
    Run,
    Finish,
    Discard,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Reading,
    Routing,
    Checking,
    RoutingAgain,
    Tuning,
    Finishing,
}

impl Phase {
    const ALL: [Phase; 6] = [Phase::Reading, Phase::Routing, Phase::Checking, Phase::RoutingAgain, Phase::Tuning, Phase::Finishing];

    pub fn name(self) -> &'static str {
        match self {
            Phase::Reading => "reading",
            Phase::Routing => "routing",
            Phase::Checking => "checking",
            Phase::RoutingAgain => "routing_again",
            Phase::Tuning => "tuning",
            Phase::Finishing => "finishing",
        }
    }

    pub fn counts_connections(self) -> bool {
        matches!(self, Phase::Routing | Phase::RoutingAgain)
    }
}

const RUNNING: u8 = 0;
const STOPPED_BY_USER: u8 = 1;
const STOPPED_BY_TIME: u8 = 2;

#[derive(Debug)]
pub struct Job {
    stop: AtomicU8,
    cause: AtomicU8,
    done: AtomicUsize,
    total: AtomicUsize,
    phase: AtomicU8,
    started: Mutex<Instant>,
    held: Mutex<Option<Duration>>,
    deadline: Mutex<Option<Instant>>,
    ceiling: Mutex<Option<Instant>>,
    history: Mutex<Vec<(Phase, Duration)>>,
    reporters: Mutex<Vec<(Weak<ProgressReporter>, Stop)>>,
    checkpoint: Mutex<Option<Arc<Checkpoint>>>,
    #[cfg(test)]
    pub(super) stop_at_checkpoint: Option<usize>,
}

impl Default for Job {
    fn default() -> Job {
        Job::new(None)
    }
}

impl Job {
    pub fn with_limit(limit: Duration) -> Job {
        Job::new(Some(limit))
    }

    pub fn bound(&self, limit: Duration) {
        *self.ceiling.lock().expect("the ceiling lock is not poisoned") = Some(Instant::now() + limit);
    }

    pub fn time_left(&self) -> Option<Duration> {
        self.ceiling.lock().expect("the ceiling lock is not poisoned").map(|ceiling| ceiling.saturating_duration_since(Instant::now()))
    }

    pub fn restart(&self, limit: Option<Duration>) {
        self.clear_checkpoint();
        let now = Instant::now();
        *self.started.lock().expect("the start lock is not poisoned") = now;
        *self.deadline.lock().expect("the deadline lock is not poisoned") = limit.map(|limit| now + limit);
        self.history.lock().expect("the history lock is not poisoned").clear();
        let _ = self.cause.compare_exchange(STOPPED_BY_TIME, RUNNING, Ordering::Relaxed, Ordering::Relaxed);
    }

    fn new(limit: Option<Duration>) -> Job {
        let created = Instant::now();
        Job {
            stop: AtomicU8::new(Stop::Run as u8),
            cause: AtomicU8::new(RUNNING),
            done: AtomicUsize::new(0),
            total: AtomicUsize::new(0),
            phase: AtomicU8::new(Phase::Reading as u8),
            started: Mutex::new(created),
            held: Mutex::new(None),
            deadline: Mutex::new(limit.map(|limit| created + limit)),
            ceiling: Mutex::new(None),
            history: Mutex::new(Vec::new()),
            reporters: Mutex::new(Vec::new()),
            checkpoint: Mutex::new(None),
            #[cfg(test)]
            stop_at_checkpoint: None,
        }
    }

    pub(super) fn clear_checkpoint(&self) {
        self.checkpoint.lock().expect("checkpoint lock").take();
    }

    pub(super) fn publish(&self, checkpoint: Arc<Checkpoint>) -> bool {
        let mut slot = self.checkpoint.lock().expect("checkpoint lock");
        if self.stop() != Stop::Run {
            return false;
        }
        *slot = Some(checkpoint);
        true
    }

    pub fn latest(&self) -> Option<Arc<Checkpoint>> {
        self.checkpoint.lock().expect("checkpoint lock").clone()
    }

    pub fn cancel(&self) {
        self.finish(STOPPED_BY_USER);
    }

    pub fn finish_on_timeout(&self) {
        self.finish(STOPPED_BY_TIME);
    }

    fn finish(&self, cause: u8) {
        self.stop.fetch_max(Stop::Finish as u8, Ordering::Relaxed);
        let _ = self.cause.compare_exchange(RUNNING, cause, Ordering::Relaxed, Ordering::Relaxed);
        self.cancel_reporters();
    }

    pub fn discard(&self) {
        self.stop.store(Stop::Discard as u8, Ordering::Relaxed);
        let _ = self.cause.compare_exchange(RUNNING, STOPPED_BY_USER, Ordering::Relaxed, Ordering::Relaxed);
        self.clear_checkpoint();
        self.cancel_reporters();
    }

    fn cancel_reporters(&self) {
        let reporters = self.reporters.lock().expect("the reporter lock is not poisoned");
        for reporter in reporters.iter().filter(|(_, stop)| self.stop() >= *stop).filter_map(|(weak, _)| weak.upgrade()) {
            reporter.cancel();
        }
    }

    pub fn stop(&self) -> Stop {
        match self.stop.load(Ordering::Relaxed) {
            0 => Stop::Run,
            1 => Stop::Finish,
            _ => Stop::Discard,
        }
    }

    pub fn cancelled(&self) -> bool {
        let past = |limit: &Mutex<Option<Instant>>| limit.lock().expect("the time limit lock is not poisoned").is_some_and(|limit| Instant::now() >= limit);
        if past(&self.deadline) || past(&self.ceiling) {
            let _ = self.cause.compare_exchange(RUNNING, STOPPED_BY_TIME, Ordering::Relaxed, Ordering::Relaxed);
            return true;
        }
        self.stop() != Stop::Run
    }

    pub fn discarded(&self) -> bool {
        self.stop() == Stop::Discard
    }

    pub fn stopped_because(&self) -> Option<&'static str> {
        match (self.stop(), self.cause.load(Ordering::Relaxed)) {
            (Stop::Discard, _) => Some("discarded"),
            (_, STOPPED_BY_TIME) => Some("time_limit"),
            (_, STOPPED_BY_USER) => Some("stopped"),
            _ => None,
        }
    }

    pub fn progress(&self) -> (usize, usize) {
        (self.done.load(Ordering::Relaxed), self.total.load(Ordering::Relaxed))
    }

    pub fn begin_phase(&self, phase: Phase, total: usize) {
        self.set_phase(phase);
        self.done.store(0, Ordering::Relaxed);
        self.total.store(total, Ordering::Relaxed);
    }

    pub fn step(&self) {
        self.done.fetch_add(1, Ordering::Relaxed);
    }

    pub fn set_phase(&self, phase: Phase) {
        self.phase.store(phase as u8, Ordering::Relaxed);
        let at = self.elapsed();
        self.history.lock().expect("the history lock is not poisoned").push((phase, at));
    }

    pub fn phase(&self) -> Phase {
        Phase::ALL[usize::from(self.phase.load(Ordering::Relaxed))]
    }

    pub fn label(&self) -> &'static str {
        match self.phase() {
            Phase::Reading => "Reading the board",
            Phase::Routing => "Routing",
            Phase::Checking if self.stop() != Stop::Run => "Checking what is routed so far",
            Phase::Checking => "Checking the result",
            Phase::RoutingAgain => "Routing again",
            Phase::Tuning => "Tuning lengths",
            Phase::Finishing => "Finishing",
        }
    }

    pub fn history(&self) -> Vec<(Phase, Duration)> {
        self.history.lock().expect("the history lock is not poisoned").clone()
    }

    pub fn elapsed(&self) -> Duration {
        if let Some(held) = *self.held.lock().expect("the held lock is not poisoned") {
            return held;
        }
        self.started.lock().expect("the start lock is not poisoned").elapsed()
    }

    pub fn freeze_elapsed(&self, elapsed: Duration) {
        *self.held.lock().expect("the held lock is not poisoned") = Some(elapsed);
    }

    pub fn reporter(&self) -> Arc<ProgressReporter> {
        self.reporter_until(Stop::Discard)
    }

    pub(super) fn reporter_until(&self, stop: Stop) -> Arc<ProgressReporter> {
        let reporter = Arc::new(ProgressReporter::default());
        let mut reporters = self.reporters.lock().expect("the reporter lock is not poisoned");
        reporters.retain(|(known, _)| known.strong_count() > 0);
        reporters.push((Arc::downgrade(&reporter), stop));
        if self.stop() >= stop {
            reporter.cancel();
        }
        reporter
    }
}
