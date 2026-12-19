use kelvin_engine::geom::V2;
use rune::{Cursor, El, Span, col, el, row, text};

use super::super::chrome::{self, Weight};
use super::super::frame::Frame;
use super::super::keymap::Action;
use super::super::{BOARD, SHEET, State, View, stage};
use super::facts::{self, Check, Link};
use super::reveal::{self, Reveal};
use crate::theme::{motion, radius, space, text as ty};

pub(super) const MARGIN_TOP: f32 = 24.0;
pub(super) const MARGIN_LEFT: f32 = 24.0;
const SENTENCE_W: f32 = 560.0;
const WIDE: f32 = 1100.0;

enum Piece {
    Said(String),
    Plain(&'static str),
    Command(&'static str),
}

fn sentence(s: &State, pieces: &[Piece]) -> El {
    let mut words = String::new();
    let mut spans = Vec::new();
    for piece in pieces {
        match piece {
            Piece::Said(said) => words.push_str(said),
            Piece::Plain(plain) => words.push_str(plain),
            Piece::Command(command) => {
                spans.push(Span::new(words.len(), words.len() + command.len()).mono());
                words.push_str(command);
            }
        }
    }
    rune::rich(words, spans).font(ty::ONBOARD_LEAD).color(s.theme.c.ink).max_w(SENTENCE_W)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Phase {
    Drawing,
    Search,
    Gap,
    Locate,
    Armed,
    Routing,
    Prove,
    Remaining,
    Done,
    Unexpected,
    Unknown,
}

pub(super) fn phase(s: &State) -> Phase {
    let Some(facts) = s.tour_facts().filter(|_| s.ui.view == View::Board) else { return Phase::Drawing };
    match (facts.link, facts.routing, facts.armed, facts.check) {
        (_, true, ..) => Phase::Routing,
        (_, _, true, ..) => Phase::Armed,
        (Link::Unknown, ..) => Phase::Unknown,
        (Link::Joined, _, _, Check::Fresh { errors: 0, warnings: 0 }) if facts.seen => Phase::Done,
        (Link::Joined, _, _, Check::Fresh { errors: 0, warnings: 0 }) => Phase::Unexpected,
        (Link::Joined, _, _, Check::Fresh { .. }) => Phase::Remaining,
        (Link::Joined, ..) => Phase::Prove,
        (Link::Open, _, _, Check::Never) => Phase::Search,
        (Link::Open, _, _, Check::Fresh { .. }) if facts.expected => Phase::Locate,
        (Link::Open, _, _, Check::Fresh { .. }) => Phase::Unexpected,
        (Link::Open, ..) => Phase::Gap,
    }
}

fn margin_key(s: &State) -> String {
    format!("tour-margin-{:?}", phase(s))
}

fn words_of(s: &State, phase: Phase) -> Vec<Piece> {
    match (phase, s.tour_keys()) {
        (Phase::Unexpected, _) if s.tour_facts().is_some_and(|facts| facts.link == Link::Open) => vec![Piece::Plain("DRC found something other than the gap. Run DRC again.")],
        (Phase::Locate, _) if s.tour.as_ref().is_some_and(|tour| tour.keyboard) => vec![Piece::Plain("Choose Route from R1 to start at pad 2.")],
        (Phase::Routing, Some(false)) => vec![Piece::Plain("Preview the track to D1 before you connect it.")],
        (Phase::Routing, Some(true)) => vec![Piece::Plain("The track is still a preview.")],
        _ => words(phase),
    }
}

fn words(phase: Phase) -> Vec<Piece> {
    match phase {
        Phase::Drawing => vec![Piece::Plain("This wire connects the resistor R1 to the LED D1.")],
        Phase::Search => vec![Piece::Plain("This line needs copper. Search for "), Piece::Command("drc"), Piece::Plain(".")],
        Phase::Gap => vec![Piece::Plain("The gap is open. Run DRC again.")],
        Phase::Locate => vec![Piece::Plain("Start at R1, pad 2. Right-click it and choose Route.")],
        Phase::Armed => vec![Piece::Plain("Click pad 2 of R1 to start.")],
        Phase::Routing => vec![Piece::Plain("Move to pad 2 of D1. Click to connect.")],
        Phase::Prove => vec![Piece::Plain("The track is in place. Run DRC again.")],
        Phase::Remaining => vec![Piece::Plain("Select the finding to see what remains.")],
        Phase::Done => vec![Piece::Plain("R1 and D1 are connected.")],
        Phase::Unexpected => vec![Piece::Plain("Kelvin did not see the gap before it closed. Undo it, then run DRC.")],
        Phase::Unknown => vec![Piece::Plain("Kelvin could not read the connection.")],
    }
}

fn primary(s: &State, key: &str, label: &str) -> El {
    chrome::button(&s.theme.kit, key, label, Weight::Primary).h(32.0)
}

fn secondary(s: &State, key: &str, label: &str) -> El {
    chrome::button(&s.theme.kit, key, label, Weight::Secondary).h(28.0)
}

fn cancel_route(s: &State) -> El {
    secondary(s, "tour-cancel-route", "Cancel route").on_press_tx(|s: &mut State, tx| {
        tx.instant();
        super::super::tools::selection_tool(s);
    })
}

fn undo(s: &State) -> El {
    secondary(s, "tour-undo", "Undo").on_press_tx(|s: &mut State, tx| {
        tx.instant();
        s.run(Action::Undo);
        tx.focus_when_shown("checks-run", tx.by_keys());
    })
}

pub(super) fn run_is_primary(s: &State) -> bool {
    matches!(phase(s), Phase::Gap | Phase::Prove | Phase::Remaining | Phase::Unexpected)
}

pub(super) fn search_is_primary(s: &State) -> bool {
    matches!(phase(s), Phase::Search)
}

fn action(s: &State, phase: Phase) -> Vec<El> {
    match (phase, s.tour_keys()) {
        (Phase::Drawing, _) => vec![primary(s, "tour-show-board", "Show on board").autofocus().on_press_tx(|s: &mut State, tx| {
            tx.instant();
            s.tour_show_board(tx.by_keys());
            tx.focus_when_shown("search", tx.by_keys());
        })],
        (Phase::Locate, _) => vec![primary(s, "tour-route-from", "Route from R1").label("Route from R1, pad 2").autofocus().on_press_tx(|s: &mut State, tx| {
            tx.instant();
            s.tour_route_from_r1(tx.by_keys());
        })],
        (Phase::Routing, Some(false)) => vec![
            primary(s, "tour-preview", "Preview to D1").label("Preview the track to D1, pad 2").autofocus().on_press_tx(|s: &mut State, tx| {
                tx.instant();
                s.tour_preview_to_d1();
            }),
            cancel_route(s),
        ],
        (Phase::Routing, Some(true)) if s.tour_preview_ready() => vec![
            primary(s, "tour-connect", "Connect to D1").label("Connect the track to D1, pad 2").autofocus().on_press_tx(|s: &mut State, tx| {
                tx.instant();
                s.tour_connect_to_d1();
                tx.focus_when_shown("checks-run", true);
            }),
            cancel_route(s),
        ],
        (Phase::Routing, Some(true)) => vec![chrome::button_if(&s.theme.kit, "tour-connect-wait", "Connect to D1", Weight::Primary, false).h(32.0), cancel_route(s)],
        (Phase::Armed | Phase::Routing, _) => vec![cancel_route(s)],
        (Phase::Prove, _) => vec![undo(s)],
        (Phase::Unexpected, _) if s.tour_facts().is_some_and(|facts| facts.link == Link::Joined) => vec![primary(s, "tour-undo-gap", "Undo").autofocus().on_press_tx(|s: &mut State, tx| {
            tx.instant();
            s.run(Action::Undo);
            tx.focus_when_shown("checks-run", tx.by_keys());
        })],
        (Phase::Done, _) => vec![
            primary(s, "tour-back", &s.tour_back_label()).autofocus().on_press_tx(|s: &mut State, tx| {
                tx.instant();
                s.tour_leaves(tx);
            }),
            undo(s),
        ],
        (Phase::Unknown, _) => vec![primary(s, "tour-retry", "Try again").autofocus().on_press_tx(|s: &mut State, tx| {
            tx.instant();
            s.tour_retry();
        })],
        _ => Vec::new(),
    }
}

pub fn margin(s: &State, frame: &Frame) -> Option<El> {
    if s.tour.is_none() {
        return super::entry::line(s, frame);
    }
    if s.ui.palette_open || !matches!(s.ui.view, View::Schematic | View::Board) {
        return None;
    }
    let phase = phase(s);
    let noted = s.tour_noted();
    let slip = s.tour.as_ref().and_then(|tour| tour.slip.clone()).map(|said| Piece::Said(said + " "));
    let words = noted.map_or_else(|| words_of(s, phase), |note| slip.into_iter().chain([Piece::Plain(note.words())]).collect());
    let buttons = action(s, phase);
    let wide = s.ui.window_size[0] >= WIDE;
    let line = if wide {
        row().key(margin_key(s)).gap(12.0).items_center().child(sentence(s, &words)).children(buttons)
    } else {
        let actions = (!buttons.is_empty()).then(|| row().gap(8.0).items_center().children(buttons));
        col().key(margin_key(s)).gap(8.0).items_start().child(text("Temporary copy").font(ty::LABEL).color(s.theme.c.ink_muted)).child(sentence(s, &words)).children(actions)
    };
    Some(frame.pin_in_focus(s, line.transition(motion::at_once()), Some(MARGIN_TOP), None, None, Some(MARGIN_LEFT)))
}

pub fn reveal_stage(s: &State, frame: &Frame, scale: f32) -> Option<El> {
    let reveal = s.tour.as_ref()?.reveal;
    let warm = reveal.is_none();
    if warm && s.ui.view != View::Schematic {
        return None;
    }
    let [_, _, width, height] = frame.free();
    let edge = reveal.map_or(1.0 / scale, |reveal| (reveal.edge(s.ui.now, width) * scale).round() / scale);
    let under = stage::slot(s, SHEET).pin(Some(0.0), Some(0.0), None, None).size(width, height);
    let under = if warm { under.secondary_on_down(stage::menu_on_press(s)) } else { under.inert() };
    let over = stage::slot(s, BOARD).pin(Some(0.0), Some(0.0), None, None).size(width, height);
    let over = if warm { over.inert() } else { over.secondary_on_down(stage::menu_on_press(s)) };
    let grids = |view| (!warm).then(|| super::super::tools::grid_of(s, view)).flatten();
    let clip = el().key("tour-reveal").pin(Some(0.0), Some(0.0), None, Some(0.0)).w(edge).clip_rounded(0.0).transition(motion::at_once()).child(over).children(grids(View::Board));
    Some(el().key("tour-stage").w_full().h_full().transition(motion::at_once()).child(under).children(grids(View::Schematic)).child(clip))
}

pub fn title(s: &State, room: f32) -> El {
    let c = &s.theme.c;
    let edited = super::super::hud::unsaved(s);
    let compact = s.ui.window_size[0] < super::super::titlebar::NARROW;
    row()
        .key("tour-title")
        .h(space::ROW_H)
        .max_w(room)
        .gap(8.0)
        .items_center()
        .child(text("Tour \u{b7} Lamp").font(ty::BODY_STRONG).color(c.ink))
        .children((!compact).then(|| text("Temporary copy").font(ty::BODY).color(c.ink_muted)))
        .children(edited.then(|| text("Edited").font(ty::BODY).color(c.ink_muted)))
}

fn leave_el(s: &State, key: &str) -> El {
    let c = &s.theme.c;
    row()
        .key(key.to_owned())
        .h(space::ROW_H)
        .px(10.0)
        .items_center()
        .radius(radius::CHIP)
        .role("button")
        .label("Leave tour")
        .help("Leave the tour and go back to your work")
        .cursor(Cursor::Pointer)
        .hover(c.hover)
        .press(c.pressed)
        .motion(motion::FAST)
        .on_press_tx(|s: &mut State, tx| {
            tx.instant();
            s.tour_leaves(tx);
        })
        .child(text("Leave tour").font(ty::BODY_MEDIUM).color(c.ink))
}

pub fn leave_button(s: &State) -> Option<El> {
    s.tour.as_ref()?;
    Some(leave_el(s, "tour-leave").opacity(if s.ui.palette_open { 0.0 } else { 1.0 }))
}

pub fn leave_over(s: &State) -> Option<El> {
    s.tour.as_ref().filter(|_| s.ui.palette_open)?;
    Some(leave_el(s, "tour-leave-over").pin(None, Some((super::super::frame::BAR_H - space::ROW_H) / 2.0), Some(space::EDGE), None))
}

impl State {
    pub(super) fn tour_show_board(&mut self, by_keys: bool) {
        let from = self.ui.view;
        self.set_view(View::Board);
        self.tour_highlight();
        let [_, _, width, _] = Frame::of(self, self.ui.window_size).free();
        let ready = self.ui.habits.smooth_motion && self.canvases[BOARD].drawn_whole;
        let Some(tour) = self.tour.as_mut() else { return };
        let middle = (tour.layout.window[0][0] + tour.layout.window[1][0]) as f32 / 2.0;
        if from == View::Schematic && !by_keys && ready && !tour.revealed && !crate::theme::motion::reduced() && reveal::middle_is_safe(middle, width) {
            tour.reveal = Some(Reveal::new(middle));
            tour.revealed = true;
        }
    }

    pub(in crate::shell) fn tour_revealing(&self) -> bool {
        self.tour.as_ref().is_some_and(|tour| tour.reveal.is_some())
    }

    pub(super) fn tour_highlight(&mut self) {
        if let Some(code) = self.doc.nets.iter().find(|net| net.name == facts::NET).map(|net| net.code) {
            self.set_net(Some(code));
        }
    }

    pub(super) fn tour_route_from_r1(&mut self, by_keys: bool) {
        let held = self.ui.pointer;
        let Some(tour) = self.tour.as_mut() else { return };
        tour.note = None;
        tour.keys = by_keys.then_some(false);
        tour.held = held.filter(|_| by_keys);
        let pad = tour.anchors.pads[0];
        super::super::tools::route::route_from_pad(self, pad);
    }

    pub(in crate::shell) fn tour_keyboard_holds(&mut self, point: [f32; 2]) -> bool {
        let Some(tour) = self.tour.as_mut().filter(|tour| tour.keys.is_some()) else { return false };
        let held = *tour.held.get_or_insert(point);
        if (point[0] - held[0]).hypot(point[1] - held[1]) < 4.0 {
            return true;
        }
        self.tour_pointer_takes_over();
        false
    }

    pub(in crate::shell) fn tour_keyboard_owns(&self) -> bool {
        self.tour.as_ref().is_some_and(|tour| tour.keys.is_some())
    }

    pub(in crate::shell) fn tour_pointer_takes_over(&mut self) {
        if let Some(tour) = self.tour.as_mut() {
            (tour.keys, tour.held, tour.keyboard, tour.reveal) = (None, None, false, None);
        }
    }

    pub(super) fn tour_keys(&self) -> Option<bool> {
        let tour = self.tour.as_ref()?;
        self.tour_facts().filter(|facts| facts.routing)?;
        tour.keys
    }

    pub(super) fn tour_preview_to_d1(&mut self) {
        let Some(tour) = self.tour.as_ref() else { return };
        let target = tour.anchors.board[1];
        if super::super::tools::route::tour_move_to(self, V2::new(target[0] as i32, target[1] as i32))
            && let Some(tour) = self.tour.as_mut()
        {
            tour.keys = Some(true);
        }
    }

    pub(super) fn tour_preview_ready(&self) -> bool {
        let Some(tour) = self.tour.as_ref() else { return false };
        let target = tour.anchors.board[1];
        super::super::tools::route::tour_head_at(self, V2::new(target[0] as i32, target[1] as i32))
    }

    pub(super) fn tour_connect_to_d1(&mut self) {
        let Some(tour) = self.tour.as_ref() else { return };
        let target = tour.anchors.board[1];
        super::super::tools::route::tour_fix_at(self, V2::new(target[0] as i32, target[1] as i32));
    }

    pub(super) fn tour_retry(&mut self) {
        if let Some(tour) = self.tour.as_mut() {
            tour.edge.retry();
            tour.note = None;
        }
    }

    pub(in crate::shell) fn tour_run_primary(&self) -> bool {
        self.tour.is_some() && run_is_primary(self)
    }

    pub(in crate::shell) fn tour_search_primary(&self) -> bool {
        self.tour.is_some() && search_is_primary(self)
    }

    pub(super) fn tour_back_label(&self) -> String {
        match self.tour.as_ref().map(|tour| tour.origin.doc.project.as_str()) {
            Some(project) if !project.is_empty() => format!("Back to {project}"),
            _ => "Back to projects".to_owned(),
        }
    }
}
