use kelvin_engine::core::CommandError;
use rune::{LiveRegion, Tx};

use super::State;
use super::history;
use super::keymap::Action;
use super::status_flash::Field;
use super::toasts::{self, Toast};
use super::words;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    CanvasEdit,
    HiddenEdit { undo: bool },
    Undo,
    Redo,
    Refusal { near: Option<String> },
    DialogResult,
    CheckResult,
    Progress,
    Saved,
    SaveFailed,
    LoadFailed,
    Mode,
    ToolInstruction,
    Info,
    Agent,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface {
    Nowhere,
    ToastOnce,
    ToastSticky,
    StatusCaption,
    Inline,
    DialogReport,
    StatusChip,
    StatusJob,
    StatusWord,
    StatusFlash,
    Hint,
}

pub(crate) const ROUTES: &[(&str, Surface)] = &[
    ("CanvasEdit", Surface::Nowhere),
    ("HiddenEdit", Surface::ToastOnce),
    ("Undo", Surface::StatusCaption),
    ("Redo", Surface::StatusCaption),
    ("Refusal", Surface::ToastSticky),
    ("DialogResult", Surface::DialogReport),
    ("CheckResult", Surface::StatusChip),
    ("Progress", Surface::StatusJob),
    ("Saved", Surface::StatusWord),
    ("SaveFailed", Surface::ToastSticky),
    ("LoadFailed", Surface::ToastSticky),
    ("Mode", Surface::StatusFlash),
    ("ToolInstruction", Surface::Hint),
    ("Info", Surface::ToastOnce),
    ("Agent", Surface::StatusChip),
];

pub(crate) fn surface(kind: &Kind) -> Surface {
    match kind {
        Kind::CanvasEdit => Surface::Nowhere,
        Kind::HiddenEdit { .. } => Surface::ToastOnce,
        Kind::Undo | Kind::Redo => Surface::StatusCaption,
        Kind::Refusal { near: Some(_) } => Surface::Inline,
        Kind::Refusal { near: None } => Surface::ToastSticky,
        Kind::DialogResult => Surface::DialogReport,
        Kind::CheckResult => Surface::StatusChip,
        Kind::Progress => Surface::StatusJob,
        Kind::Saved => Surface::StatusWord,
        Kind::SaveFailed | Kind::LoadFailed => Surface::ToastSticky,
        Kind::Mode => Surface::StatusFlash,
        Kind::ToolInstruction => Surface::Hint,
        Kind::Info => Surface::ToastOnce,
        Kind::Agent => Surface::StatusChip,
    }
}

pub(crate) const CAPTION_HOLD: f64 = 1.2;
pub(crate) const UNDO_HOLD: f64 = 2.0;
pub(crate) const SAVED_HOLD: f64 = 1.2;

#[derive(Default)]
pub struct Feedback {
    pub history_open: bool,
    pub caption_flash: Option<(String, f64)>,
    pub caption_seen: Option<(String, String)>,
    pub caption_at: Option<f64>,
    pub saved_at: Option<f64>,
    pub inline: Option<(String, String)>,
    pub last_poll: f64,
}

fn joined(title: &str, detail: &str) -> String {
    if detail.is_empty() {
        title.to_owned()
    } else if title.is_empty() {
        detail.to_owned()
    } else {
        format!("{title}: {detail}")
    }
}

fn mode_field(title: &str, detail: &str) -> Option<Field> {
    let words = format!("{title} {detail}").to_lowercase();
    if words.contains("contrast") || words.contains("other layers") {
        Some(Field::Contrast)
    } else if words.contains("grid") {
        Some(Field::Grid)
    } else if words.contains("snap") {
        Some(Field::Snap)
    } else if words.contains("line") {
        Some(Field::Lines)
    } else if words.contains("layer") {
        Some(Field::Layer)
    } else {
        None
    }
}

impl State {
    pub(crate) fn say(&mut self, kind: Kind, title: impl Into<String>, detail: impl Into<String>) {
        let title = title.into();
        let detail = detail.into();
        let now = self.ui.now;
        match surface(&kind) {
            Surface::Nowhere | Surface::DialogReport | Surface::StatusChip | Surface::StatusJob | Surface::Hint => {}
            Surface::ToastOnce => {
                let undo = matches!(kind, Kind::HiddenEdit { undo: true });
                self.push_toast_kind(title, detail, undo, None, false);
            }
            Surface::ToastSticky => {
                self.push_toast_kind(title, detail, false, None, true);
            }
            Surface::StatusCaption => {
                let text = if detail.is_empty() { title } else { format!("{title} {detail}") };
                self.ui.feedback.caption_flash = Some((text, now));
            }
            Surface::Inline => {
                let near = match &kind {
                    Kind::Refusal { near } => near.clone().unwrap_or_default(),
                    _ => String::new(),
                };
                self.ui.feedback.inline = Some((near, joined(&title, &detail)));
            }
            Surface::StatusWord => {
                self.ui.feedback.saved_at = Some(now);
            }
            Surface::StatusFlash => {
                if let Some(field) = mode_field(&title, &detail) {
                    self.ui.status_flash = Some((field, now));
                }
            }
        }
    }

    pub(crate) fn say_history(&mut self, redo: bool, applied: Result<String, &'static str>) {
        match applied {
            Ok(description) => self.say(if redo { Kind::Redo } else { Kind::Undo }, format!("{}: {description}", if redo { "Redid" } else { "Undid" }), ""),
            Err(reason) => self.say(Kind::Info, if redo { "Nothing to redo" } else { "Nothing to undo" }, reason),
        }
    }

    pub(crate) fn say_refusal(&mut self, title: &str, command: &str, error: &CommandError) {
        let words = self.command_error_words(command, error);
        self.say(Kind::Refusal { near: None }, title, words);
    }

    pub(crate) fn say_applied(&mut self, commands: &[&str], applied: Result<Option<(String, usize)>, String>) {
        match applied {
            Ok(Some(_)) if commands.iter().all(|command| words::answers_in_place(command)) => {
                self.say(Kind::CanvasEdit, "", "");
            }
            Ok(Some((description, count))) => {
                let detail = format!("{count} {} changed.", if count == 1 { "item" } else { "items" });
                if self.palette.form.is_some() || super::modal_open(self) {
                    self.say(Kind::DialogResult, description, detail);
                } else {
                    self.say(Kind::HiddenEdit { undo: true }, description, detail);
                }
            }
            Ok(None) => {}
            Err(error) => {
                self.say(Kind::Refusal { near: None }, "Not done", error);
            }
        }
    }

    pub(crate) fn toast(&mut self, title: impl Into<String>, detail: impl Into<String>, undo: bool) {
        self.push_toast_kind(title.into(), detail.into(), undo, None, false);
    }

    pub(crate) fn toast_with_action(&mut self, title: impl Into<String>, detail: impl Into<String>, action: (&'static str, Action)) {
        self.push_toast_kind(title.into(), detail.into(), false, Some(action), false);
    }

    fn push_toast_kind(&mut self, title: String, detail: String, undo: bool, action: Option<(&'static str, Action)>, sticky: bool) {
        let id = self.ui.next_toast;
        self.ui.next_toast += 1;
        let now = self.ui.now;
        toasts::push(
            &mut self.ui.toasts,
            Toast {
                id,
                title,
                detail,
                undo,
                action,
                born: now,
                leaving: false,
                sticky,
                hovered: false,
                held: 0.0,
                started: false,
                announced: false,
            },
            now,
        );
    }
}

pub(crate) fn inline_note(s: &State, near: &str) -> Option<&str> {
    s.ui.feedback.inline.as_ref().filter(|(key, _)| key == near).map(|(_, note)| note.as_str())
}

pub(crate) fn caption_override(s: &State) -> Option<&str> {
    s.ui.feedback.caption_flash.as_ref().filter(|(_, at)| s.ui.now - *at < UNDO_HOLD).map(|(text, _)| text.as_str())
}

pub(crate) fn caption_lit(s: &State) -> bool {
    caption_override(s).is_some() || s.ui.feedback.caption_at.is_some_and(|at| s.ui.now - at < CAPTION_HOLD)
}

pub(crate) fn saved_lit(s: &State) -> bool {
    s.ui.feedback.saved_at.is_some_and(|at| s.ui.now - at < SAVED_HOLD)
}

pub(crate) fn poll(s: &mut State, now: f64, tx: &mut Tx) -> bool {
    let mut changed = false;
    let dt = (now - s.ui.feedback.last_poll).max(0.0);
    s.ui.feedback.last_poll = now;
    if let Some(head) = s.ui.toasts.first_mut() {
        if head.hovered && head.started && !head.leaving {
            head.held += dt;
        }
    }
    changed |= toasts::expire(&mut s.ui.toasts, now);
    if let Some(head) = s.ui.toasts.first_mut() {
        if !head.announced {
            head.announced = true;
            let how = if head.sticky { LiveRegion::Assertive } else { LiveRegion::Polite };
            tx.announce(toasts::announce_words(head), how);
            changed = true;
        }
    }
    let current = history::last_action(s);
    if current != s.ui.feedback.caption_seen {
        if s.ui.feedback.caption_seen.is_some() {
            s.ui.feedback.caption_at = Some(now);
            changed = true;
        }
        s.ui.feedback.caption_seen = current;
    }
    match s.ui.feedback.caption_at {
        Some(at) if now - at >= CAPTION_HOLD => {
            s.ui.feedback.caption_at = None;
            changed = true;
        }
        Some(at) => tx.wake_at(at + CAPTION_HOLD),
        None => {}
    }
    match s.ui.feedback.caption_flash {
        Some((_, at)) if now - at >= UNDO_HOLD => {
            s.ui.feedback.caption_flash = None;
            changed = true;
        }
        Some((_, at)) => tx.wake_at(at + UNDO_HOLD),
        None => {}
    }
    match s.ui.feedback.saved_at {
        Some(at) if now - at >= SAVED_HOLD => {
            s.ui.feedback.saved_at = None;
            changed = true;
        }
        Some(at) => tx.wake_at(at + SAVED_HOLD),
        None => {}
    }
    changed
}
