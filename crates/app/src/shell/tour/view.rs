use rune::{Cursor, El, Span, col, el, row, text};

use super::super::chrome::{self, Weight};
use super::super::frame::Frame;
use super::super::{BOARD, SHEET, State, View, stage};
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

fn margin_key(s: &State) -> String {
    format!("tour-margin-{:?}", s.ui.view)
}

pub fn margin(s: &State, frame: &Frame) -> Option<El> {
    s.tour.as_ref()?;
    let (words, action) = match s.ui.view {
        View::Schematic => (vec![Piece::Plain("This wire connects the resistor R1 to the LED D1.")], Some(("tour-show-board", "Show on board"))),
        View::Board => (vec![Piece::Plain("The thin line still needs copper. Search for "), Piece::Command("drc"), Piece::Plain(" to check the board.")], None),
        _ => return None,
    };
    let button = action.map(|(key, label)| chrome::button(&s.theme.kit, key, label, Weight::Primary).on_press_tx(|s: &mut State, tx| {
        tx.instant();
        s.tour_show_board(tx.by_keys());
    }));
    let wide = s.ui.window_size[0] >= WIDE;
    let line = if wide {
        row().key(margin_key(s)).gap(12.0).items_center().child(sentence(s, &words)).children(button)
    } else {
        col().key(margin_key(s)).gap(8.0).child(sentence(s, &words)).children(button)
    };
    Some(frame.pin_in_focus(s, line.transition(motion::at_once()), Some(MARGIN_TOP), None, None, Some(MARGIN_LEFT)))
}

pub fn reveal_stage(s: &State, frame: &Frame, scale: f32) -> Option<El> {
    let reveal = s.tour.as_ref()?.reveal?;
    let [_, _, width, height] = frame.free();
    let edge = (reveal.edge(s.ui.now, width) * scale).round() / scale;
    let under = stage::slot(s, SHEET).inert().pin(Some(0.0), Some(0.0), None, None).size(width, height);
    let over = stage::slot(s, BOARD).secondary_on_down(stage::menu_on_press(s)).pin(Some(0.0), Some(0.0), None, None).size(width, height);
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
}
