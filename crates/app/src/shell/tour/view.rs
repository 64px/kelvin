use kelvin_engine::geom::V2;
use rune::{Cursor, El, Span, col, el, row, text};

use super::super::chrome::{self, Weight};
use super::super::frame::Frame;
use super::super::keymap::Action;
use super::super::{BOARD, SHEET, State, View, stage};
use super::facts::{Check, Note};
use super::reveal::{self, Reveal};
use crate::theme::{motion, radius, space, text as ty};

const MARGIN_TOP: f32 = 24.0;
const MARGIN_LEFT: f32 = 24.0;
const SENTENCE_W: f32 = 560.0;
const WIDE: f32 = 1100.0;

enum Piece {
    Plain(&'static str),
    Command(&'static str),
}

fn sentence(s: &State, pieces: &[Piece]) -> El {
    let mut words = String::new();
    let mut spans = Vec::new();
    for piece in pieces {
        match piece {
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
enum Phase {
    Drawing,
    Search,
    Gap,
    Locate,
    Armed,
    Routing,
    Prove,
    Remaining,
    Done,
}

fn phase(s: &State) -> Phase {
    let Some(facts) = s.tour_facts().filter(|_| s.ui.view == View::Board) else { return Phase::Drawing };
    match (facts.routing, facts.armed, facts.open, facts.check) {
        (true, ..) => Phase::Routing,
        (_, true, ..) => Phase::Armed,
        (_, _, false, Check::Fresh { errors: 0, warnings: 0 }) => Phase::Done,
        (_, _, false, Check::Fresh { .. }) => Phase::Remaining,
        (_, _, false, _) => Phase::Prove,
        (_, _, true, Check::Never) => Phase::Search,
        (_, _, true, Check::Stale) => Phase::Gap,
        (_, _, true, Check::Fresh { .. }) => Phase::Locate,
    }
}

fn margin_key(s: &State) -> String {
    format!("tour-margin-{:?}", phase(s))
}

fn words_of(s: &State, phase: Phase) -> Vec<Piece> {
    match (phase, s.tour_keys()) {
        (Phase::Routing, Some(false)) => vec![Piece::Plain("Preview the track to D1 before you connect it.")],
        (Phase::Routing, Some(true)) => vec![Piece::Plain("The track is still a preview.")],
        _ => words(phase),
    }
}

fn words(phase: Phase) -> Vec<Piece> {
    match phase {
        Phase::Drawing => vec![Piece::Plain("This wire connects the resistor R1 to the LED D1.")],
        Phase::Search => vec![Piece::Plain("The thin line still needs copper. Search for "), Piece::Command("drc"), Piece::Plain(" to check the board.")],
        Phase::Gap => vec![Piece::Plain("The gap is open. Search for "), Piece::Command("drc"), Piece::Plain(" to check the board again.")],
        Phase::Locate => vec![Piece::Plain("Right-click pad 2 of R1 and choose Route.")],
        Phase::Armed => vec![Piece::Plain("Click pad 2 of R1 to start.")],
        Phase::Routing => vec![Piece::Plain("Move to pad 2 of D1. Click to connect.")],
        Phase::Prove => vec![Piece::Plain("The track is in place. Run DRC again.")],
        Phase::Remaining => vec![Piece::Plain("Select the finding to see what remains.")],
        Phase::Done => vec![Piece::Plain("R1 and D1 are connected.")],
    }
}

fn cancel_route(s: &State) -> El {
    chrome::button(&s.theme.kit, "tour-cancel-route", "Cancel route", Weight::Secondary).on_press_tx(|s: &mut State, tx| {
        tx.instant();
        super::super::tools::selection_tool(s);
    })
}

fn action(s: &State, phase: Phase) -> Vec<El> {
    let k = &s.theme.kit;
    match (phase, s.tour_keys()) {
        (Phase::Drawing, _) => vec![chrome::button(k, "tour-show-board", "Show on board", Weight::Primary).autofocus().on_press_tx(|s: &mut State, tx| {
            tx.instant();
            s.tour_show_board(tx.by_keys());
        })],
        (Phase::Locate, _) => vec![chrome::button(k, "tour-route-from", "Route from R1", Weight::Secondary).on_press_tx(|s: &mut State, tx| {
            tx.instant();
            s.tour_route_from_r1(tx.by_keys());
        })],
        (Phase::Routing, Some(false)) => vec![
            chrome::button(k, "tour-preview", "Preview to D1", Weight::Primary).on_press_tx(|s: &mut State, tx| {
                tx.instant();
                s.tour_preview_to_d1();
            }),
            cancel_route(s),
        ],
        (Phase::Routing, Some(true)) => vec![
            chrome::button(k, "tour-connect", "Connect to D1", Weight::Primary).on_press_tx(|s: &mut State, tx| {
                tx.instant();
                s.tour_connect_to_d1();
            }),
            cancel_route(s),
        ],
        (Phase::Armed | Phase::Routing, _) => vec![cancel_route(s)],
        (Phase::Done, _) => vec![chrome::button(k, "tour-back", &s.tour_back_label(), Weight::Primary).autofocus().on_press_tx(|s: &mut State, tx| {
            tx.instant();
            s.leave_tour();
        })],
        _ => Vec::new(),
    }
}

fn search_button(s: &State) -> El {
    chrome::button(&s.theme.kit, "tour-search", "Search", Weight::Primary).on_press_tx(|s: &mut State, tx| {
        tx.instant();
        s.run(Action::Palette);
    })
}

pub fn margin(s: &State, frame: &Frame) -> Option<El> {
    s.tour.as_ref()?;
    if s.ui.palette_open || !matches!(s.ui.view, View::Schematic | View::Board) {
        return None;
    }
    let phase = phase(s);
    let noted = s.tour_noted();
    let words = noted.map_or_else(|| words_of(s, phase), |note| vec![Piece::Plain(note.words())]);
    let buttons = if noted == Some(Note::CheckFirst) { vec![search_button(s)] } else { action(s, phase) };
    let wide = s.ui.window_size[0] >= WIDE;
    let line = if wide {
        row().key(margin_key(s)).gap(12.0).items_center().child(sentence(s, &words)).children(buttons)
    } else {
        col().key(margin_key(s)).gap(8.0).items_start().child(sentence(s, &words)).children(buttons)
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
    let clip = el().key("tour-reveal").pin(Some(0.0), Some(0.0), None, Some(0.0)).w(edge).clip_rounded(0.0).transition(motion::at_once()).child(over);
    Some(el().key("tour-stage").w_full().h_full().transition(motion::at_once()).child(under).child(clip))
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

pub fn leave_button(s: &State) -> Option<El> {
    s.tour.as_ref()?;
    let c = &s.theme.c;
    Some(
        row()
            .key("tour-leave")
            .h(space::ROW_H)
            .px(10.0)
            .items_center()
            .radius(radius::CHIP)
            .role("button")
            .label("Leave tour")
            .cursor(Cursor::Pointer)
            .hover(c.hover)
            .press(c.pressed)
            .motion(motion::FAST)
            .on_press_tx(|s: &mut State, tx| {
                tx.instant();
                s.leave_tour();
            })
            .child(text("Leave tour").font(ty::BODY_MEDIUM).color(c.ink)),
    )
}

impl State {
    pub(super) fn tour_show_board(&mut self, by_keys: bool) {
        let from = self.ui.view;
        self.set_view(View::Board);
        let [_, _, width, _] = Frame::of(self, self.ui.window_size).free();
        let Some(tour) = self.tour.as_mut() else { return };
        let middle = (tour.layout.window[0][0] + tour.layout.window[1][0]) as f32 / 2.0;
        if from == View::Schematic && !by_keys && !crate::theme::motion::reduced() && reveal::middle_is_safe(middle, width) {
            tour.reveal = Some(Reveal::new(middle));
        }
    }

    pub(super) fn tour_route_from_r1(&mut self, by_keys: bool) {
        let Some(tour) = self.tour.as_mut() else { return };
        tour.keys = by_keys.then_some(false);
        let pad = tour.anchors.pads[0];
        super::super::tools::route::route_from_pad(self, pad);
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

    pub(super) fn tour_connect_to_d1(&mut self) {
        let Some(tour) = self.tour.as_ref() else { return };
        let target = tour.anchors.board[1];
        super::super::tools::route::tour_fix_at(self, V2::new(target[0] as i32, target[1] as i32));
    }

    pub(super) fn tour_back_label(&self) -> String {
        match self.tour.as_ref().map(|tour| tour.origin.doc.project.as_str()) {
            Some(project) if !project.is_empty() => format!("Back to {project}"),
            _ => "Back to projects".to_owned(),
        }
    }
}
