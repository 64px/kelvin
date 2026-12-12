use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use kelvin_engine::core::{Author, Diff, DraftMark, Engine, Parked};
use kelvin_engine::progress_reporter::ProgressReporter;
use kelvin_engine::pcb::board::Board;
use serde::Deserialize;
use serde_json::{Map, Value, json};

use crate::clock::{Clock, Limits, Over};
use crate::error::Failure;
use crate::guest::{Event, Guest};
use crate::heap::Heap;
use crate::host::{Host, HostState};
use crate::invoke;
use crate::logs::{LogSink, Logs};
use crate::manifest::Runtime;
use crate::outputs::Outputs;
use crate::policy::{Level, Permissions};
use crate::registry::Plugin;
use crate::sandbox;

const GRACE: Duration = Duration::from_millis(500);
const NESTING: u32 = 3;
const BLOCKING: Duration = Duration::from_secs(3600);
const BATCH: Duration = Duration::from_millis(50);

pub struct Script {
    pub source: String,
    pub file: String,
    pub params: Value,
    pub label: String,
    pub author: Author,
    pub permissions: Permissions,
    pub selection: Vec<String>,
    pub limits: Limits,
    pub callable: Vec<Plugin>,
    pub external: bool,
    pub reads: Vec<std::path::PathBuf>,
}

impl Script {
    pub fn agent(source: impl Into<String>, permissions: Permissions) -> Script {
        Script {
            source: source.into(),
            file: "script.js".to_string(),
            params: json!({}),
            label: "Agent script".to_string(),
            author: Author::Agent { name: "Agent".to_string() },
            permissions,
            selection: Vec::new(),
            limits: Limits::default(),
            callable: Vec::new(),
            external: false,
            reads: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Apply,
    Preview,
    Park,
}

pub struct Report {
    pub command: String,
    pub digest: Value,
    pub output: Value,
}

pub struct Outcome {
    pub result: Result<Option<Value>, Failure>,
    pub logs: Logs,
    pub diff: Diff,
    pub revision: u64,
    pub parked: Option<Parked>,
    pub timing: Timing,
    pub outputs: Outputs,
    pub reports: Vec<Report>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Timing {
    pub script: Duration,
    pub engine: Duration,
    pub total: Duration,
}

pub fn run(engine: &mut Engine, script: Script, mode: Mode) -> Outcome {
    match Session::start(engine, script, mode) {
        Ok(session) => session.drive(engine),
        Err(failure) => Outcome::refused(engine, failure),
    }
}

impl Outcome {
    pub fn refused(engine: &Engine, failure: Failure) -> Outcome {
        Outcome { result: Err(failure), logs: Logs::default(), diff: Diff::default(), revision: engine.revision(), parked: None, timing: Timing::default(), outputs: Outputs::default(), reports: Vec::new() }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Progress {
    Waiting,
    Heavy,
    Done,
}

struct Frame {
    guest: Box<dyn Guest>,
    clock: Arc<Clock>,
    file: String,
    outer: Option<Outer>,
}

struct Outer {
    permissions: Permissions,
    marks: Vec<DraftMark>,
    mark_reports: Vec<usize>,
    reports: Vec<Report>,
    mark: DraftMark,
    asked: Instant,
}

pub struct Session {
    state: HostState,
    frames: Vec<Frame>,
    clock: Arc<Clock>,
    heap: Arc<Heap>,
    held: Option<(String, String, Instant)>,
    review_writes: bool,
    approved: bool,
    result: Option<Result<String, Failure>>,
    mode: Mode,
    label: String,
    author: Author,
    file: String,
    before: Option<Arc<Board>>,
}

impl Session {
    pub fn start(engine: &mut Engine, script: Script, mode: Mode) -> Result<Session, Failure> {
        let logs = LogSink::new(script.limits.log_bytes);
        let clock = Arc::new(Clock::start(script.limits));
        let state = HostState::new(engine, &script, mode, logs.clone(), clock.clone())?;
        let heap = Heap::new(script.limits.memory);
        let request = sandbox::JsRequest { source: script.source.clone(), file: script.file.clone(), params: script.params.clone(), heap: heap.clone() };
        let guest = sandbox::spawn(request, clock.clone(), logs).map(|guest| Box::new(guest) as Box<dyn Guest>);
        let mut session = Session::over(state, script, mode, clock, heap, guest);
        session.before = engine.design().board.as_ref().map(|(_, board)| board.clone());
        Ok(session)
    }

    pub(crate) fn over(mut state: HostState, script: Script, mode: Mode, clock: Arc<Clock>, heap: Arc<Heap>, guest: Result<Box<dyn Guest>, Failure>) -> Session {
        state.clock = clock.clone();
        let (frames, result) = match guest {
            Ok(guest) => (vec![Frame { guest, clock: clock.clone(), file: script.file.clone(), outer: None }], None),
            Err(failure) => (Vec::new(), Some(Err(failure))),
        };
        Session { state, frames, clock, heap, held: None, review_writes: false, approved: false, result, mode, label: script.label, author: script.author, file: script.file, before: None }
    }

    pub fn review_file_writes(&mut self) {
        self.review_writes = self.mode == Mode::Park;
    }

    pub fn waiting_write(&self) -> Option<(&'static str, &str)> {
        let (op, args, _) = self.held.as_ref()?;
        if !self.review_writes || self.approved || !self.state.permissions.has(crate::Permission::FilesWrite) {
            return None;
        }
        Some((crate::host::writes_or_starts(op)?, args))
    }

    pub fn accept_write(&mut self) {
        self.approved = self.waiting_write().is_some();
    }

    pub fn started_by_user(&mut self) {
        self.state.by_user = true;
    }

    pub(crate) fn attached(&mut self) {
        self.state.attached = true;
    }

    pub fn elapsed(&self) -> Duration {
        self.clock.total()
    }

    pub fn stop_handle(&self) -> Arc<Clock> {
        self.clock.clone()
    }

    pub fn step(&mut self, engine: &mut Engine, patience: Duration, heavy: bool) -> Progress {
        let started = Instant::now();
        let mut deadline = started + patience;
        while self.result.is_none() {
            let frame = self.frames.last_mut().expect("a running session has a script");
            let event = match self.held.take() {
                Some((op, args, sent)) => Event::Call { op, args, sent },
                None => frame.guest.wait(deadline.saturating_duration_since(Instant::now()).min(frame.clock.remaining() + GRACE)),
            };
            match event {
                Event::Call { op, args, sent } => {
                    if self.review_writes && !self.approved && crate::host::writes_or_starts(&op).is_some() && self.state.permissions.has(crate::Permission::FilesWrite) {
                        self.held = Some((op, args, sent));
                        return Progress::Waiting;
                    }
                    if !heavy && !engine_free(&op) {
                        self.held = Some((op, args, sent));
                        return Progress::Heavy;
                    }
                    self.approved = false;
                    self.answer(engine, op, args, sent);
                    if heavy {
                        deadline = (Instant::now() + patience).min(started + BATCH);
                    }
                }
                Event::Quiet => {
                    if frame.clock.over().is_some() {
                        frame.guest.abandon();
                        let failure = sandbox::timed_out(&frame.clock, &frame.file);
                        self.end(engine, Err(failure));
                    }
                }
                Event::Done(result) => self.end(engine, result),
                Event::Lost(cause) => {
                    let failure = Failure::new("the script stopped", &frame.file, cause, "run the script again");
                    self.end(engine, Err(failure));
                }
            }
            if self.result.is_none() && Instant::now() >= deadline {
                return Progress::Waiting;
            }
        }
        Progress::Done
    }

    pub fn drive(mut self, engine: &mut Engine) -> Outcome {
        while self.step(engine, BLOCKING, true) != Progress::Done {}
        self.finish(engine)
    }

    pub fn cancel(mut self, engine: &mut Engine) -> Outcome {
        if self.result.is_none() {
            self.abandon(Failure::new("cancelled", &self.file.clone(), "the run was stopped before it finished", "run it again"));
        }
        self.finish(engine)
    }

    pub fn finish(mut self, engine: &mut Engine) -> Outcome {
        let result = match self.result.take() {
            Some(result) => result,
            None => return self.cancel(engine),
        };
        let result = result.and_then(|text| match text.as_str() {
            "" => Ok(None),
            text => serde_json::from_str(text).map(Some).map_err(|error| Failure::new("unreadable result", &self.file, error.to_string(), "return plain data")),
        });
        let result = result.and_then(|value| {
            if self.mode != Mode::Preview && self.state.for_agent() {
                crate::outside::staged_inside(engine, &self.label, &engine.draft_targets(&self.state.draft))?;
            }
            Ok(value)
        });
        let result = result.map_err(|mut failure| {
            if let Some(withdrawn) = self.state.outputs.withdraw() {
                failure.cause = format!("{}\n{withdrawn}", failure.cause);
            }
            if !self.state.outputs.files.is_empty() {
                let kept: Vec<String> = self.state.outputs.files.iter().map(|file| file.path.display().to_string()).collect();
                failure.cause = format!("{}\nThe run failed, but these files it wrote stay: {}", failure.cause, kept.join(", "));
            }
            failure
        });
        let draft = self.state.draft;
        let mut diff = Diff::default();
        let mut parked = None;
        if result.is_ok() {
            diff = engine.draft_diff(&draft);
        }
        if !diff.modified.is_empty()
            && let (Some(was), Some((_, now))) = (&self.before, &engine.design().board)
        {
            self.state.outputs.changed = crate::changed::properties(was, now);
        }
        let marked = result.is_ok() && diff.is_empty() && draft.has_checkpoints();
        match self.mode {
            Mode::Apply | Mode::Park if marked => {
                engine.commit_draft(draft, &self.label, self.author);
            }
            Mode::Apply if !diff.is_empty() => {
                engine.commit_draft(draft, &self.label, self.author);
            }
            Mode::Park if !diff.is_empty() => parked = Some(engine.park_draft(draft)),
            Mode::Apply | Mode::Park | Mode::Preview => engine.abort_draft(draft),
        }
        let timing = Timing { script: self.clock.script(), engine: self.clock.host(), total: self.clock.total() };
        let reports = if result.is_ok() { std::mem::take(&mut self.state.reports) } else { Vec::new() };
        Outcome { result, logs: self.state.logs.take(), diff, revision: engine.revision(), parked, timing, outputs: std::mem::take(&mut self.state.outputs), reports }
    }

    fn answer(&mut self, engine: &mut Engine, op: String, args: String, sent: Instant) {
        self.state.calls += 1;
        if self.state.calls > self.state.limits.calls {
            let limit = self.state.limits.calls;
            return self.abandon(Failure::new(
                "too many engine calls",
                format!("kelvin.{op}"),
                format!("the run made more than {limit} kelvin calls"),
                "read in bulk, such as kelvin.find({kind: \"pad\", net: \"GND\"}), and pass many calls to one kelvin.apply",
            ));
        }
        let heap = self.heap.clone();
        let frame = self.frames.last_mut().expect("a call comes from a script");
        frame.clock.add_host(sent.elapsed());
        if frame.clock.must_stop() || self.clock.must_interrupt() {
            if frame.clock.over().is_some() || self.clock.over() == Some(Over::Total) {
                frame.guest.abandon();
                let failure = sandbox::timed_out(&frame.clock, &frame.file);
                return self.end(engine, Err(failure));
            }
            let file = frame.file.clone();
            return self.abandon(Failure::new("cancelled", file, "the run was stopped before it finished", "run the plugin again to start over"));
        }
        let frame_clock = frame.clock.clone();
        self.state.clock = frame_clock.clone();
        let (watched, root) = (frame_clock, self.clock.clone());
        let interrupted = Arc::new(AtomicBool::new(false));
        let told = interrupted.clone();
        let reporter = Arc::new(ProgressReporter::watching(move || {
            let stop = watched.must_interrupt() || root.must_interrupt();
            told.fetch_or(stop, Ordering::Relaxed);
            stop
        }));
        self.state.interrupt = Some(reporter.clone());
        engine.set_interrupt(Some(reporter.clone()));
        let started = Instant::now();
        let state = &mut self.state;
        let reply = catch_unwind(AssertUnwindSafe(|| {
            let args = serde_json::from_str(&args).map_err(|error| crate::host::bad_arguments(&op, &error))?;
            match op.as_str() {
                "plugin" => nested(engine, state, args, &frame.clock, heap).map(Err),
                _ => Host { engine, state }.call(&op, args).map(Ok),
            }
        }));
        let cancelled = interrupted.load(Ordering::Relaxed);
        engine.set_interrupt(None);
        self.state.interrupt = None;
        frame.clock.add_host(started.elapsed());
        if !cancelled {
            frame.clock.allow_to_report();
            self.clock.allow_to_report();
        }
        let stopped = cancelled || frame.clock.must_stop() || self.clock.must_interrupt();
        let timed = frame.clock.over().is_some() || self.clock.over() == Some(Over::Total);
        match reply {
            Ok(Ok(Ok(_))) | Ok(Err(_)) if stopped && op != "plugin" => {
                if timed {
                    frame.guest.abandon();
                    let failure = sandbox::timed_out(&frame.clock, &frame.file);
                    self.end(engine, Err(failure));
                } else {
                    let file = frame.file.clone();
                    self.abandon(Failure::new("cancelled", file, "the run was stopped before it finished", "run the plugin again to start over"));
                }
            }
            Ok(Ok(Ok(value))) => frame.guest.reply(json!({ "ok": value }).to_string()),
            Ok(Ok(Err(child))) => self.frames.push(child),
            Ok(Err(failure)) => frame.guest.reply(json!({ "err": failure }).to_string()),
            Err(panic) => {
                let cause = panic.downcast_ref::<String>().cloned().or_else(|| panic.downcast_ref::<&str>().map(|text| text.to_string()));
                self.abandon(Failure::new(
                    "engine fault",
                    format!("kelvin.{op}"),
                    cause.unwrap_or_else(|| "the engine panicked".to_string()),
                    "the changes of this run were taken back; avoid this call and report it as a Kelvin bug",
                ));
            }
        }
    }

    fn abandon(&mut self, failure: Failure) {
        self.frames.iter_mut().for_each(|frame| frame.guest.abandon());
        self.frames.clear();
        self.held = None;
        self.result = Some(Err(failure));
    }

    fn end(&mut self, engine: &mut Engine, result: Result<String, Failure>) {
        let frame = self.frames.pop().expect("a script ends once");
        let Some(outer) = frame.outer else {
            self.result = Some(result);
            return;
        };
        self.state.depth -= 1;
        self.state.permissions = outer.permissions;
        self.state.marks = outer.marks;
        self.state.mark_reports = outer.mark_reports;
        let inner_reports = std::mem::take(&mut self.state.reports);
        self.state.reports = outer.reports;
        let value = result.and_then(|text| match text.as_str() {
            "" => Ok(Value::Null),
            text => serde_json::from_str(text).map_err(|error| Failure::new("unreadable result", &frame.file, error.to_string(), "return plain data")),
        });
        if value.is_ok() {
            self.state.reports.extend(inner_reports);
        }
        let reply = match value {
            Ok(value) => json!({ "ok": value }),
            Err(failure) => {
                engine.rewind_draft(&mut self.state.draft, outer.mark);
                json!({ "err": failure })
            }
        };
        let parent = self.frames.last_mut().expect("a nested script has a caller");
        parent.clock.add_host(outer.asked.elapsed().saturating_sub(frame.clock.script()));
        parent.guest.reply(reply.to_string());
    }
}

fn engine_free(op: &str) -> bool {
    matches!(op, "selection" | "plugins" | "commands" | "help" | "mark" | "release")
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Nested {
    id: String,
    #[serde(default)]
    params: Option<Map<String, Value>>,
}

fn nested(engine: &mut Engine, state: &mut HostState, args: Value, clock: &Clock, heap: Arc<Heap>) -> Result<Frame, Failure> {
    let asked = Instant::now();
    let call: Nested = serde_json::from_value(args).map_err(|error| Failure::new("bad arguments", "kelvin.plugin", error.to_string(), "kelvin.plugin(id, {name: value})"))?;
    let Some(plugin) = state.callable.iter().find(|plugin| plugin.manifest.id == call.id).cloned() else {
        let known: Vec<&str> = state.callable.iter().map(|plugin| plugin.manifest.id.as_str()).collect();
        return Err(Failure::new("no plugin has this id", call.id, "scripts call plugins that mount mcp", format!("callable: {}", known.join(", "))));
    };
    if plugin.manifest.runtime != Runtime::Js {
        return Err(Failure::new("a Python plugin cannot run inside a script", call.id, "only JavaScript plugins nest", "run it with the plugin tool"));
    }
    if state.depth == NESTING {
        return Err(Failure::new("plugins nest too deep", call.id, format!("the limit is {NESTING}"), "call plugins one level deep; run the inner plugin with the plugin tool instead"));
    }
    let plugin = invoke::checked(&plugin)?;
    invoke::sandboxed(state.permissions.level().unwrap_or(Level::All), &plugin)?;
    let params = invoke::params(engine, &plugin.manifest, &call.params.unwrap_or_default(), &state.selection)?;
    let limits = Limits { cpu: clock.limits.cpu.saturating_sub(clock.script()), wall: clock.limits.wall.saturating_sub(clock.total()), ..clock.limits };
    let inner = Arc::new(Clock::start(limits));
    let request = sandbox::JsRequest { source: plugin.source.clone(), file: format!("{}/{}", plugin.manifest.id, plugin.manifest.entry), params, heap };
    let file = request.file.clone();
    let guest = Box::new(sandbox::spawn(request, inner.clone(), state.logs.clone())?);
    let narrowed = Permissions::of(&plugin.manifest.permissions).within(&state.permissions);
    let outer = Outer {
        permissions: std::mem::replace(&mut state.permissions, narrowed),
        marks: std::mem::take(&mut state.marks),
        mark_reports: std::mem::take(&mut state.mark_reports),
        reports: std::mem::take(&mut state.reports),
        mark: state.draft.mark(),
        asked,
    };
    state.depth += 1;
    Ok(Frame { guest, clock: inner, file, outer: Some(outer) })
}
