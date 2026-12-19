use super::tests::*;
use super::*;
use crate::shell::frame::{ABOVE_PALETTE, Frame};
use crate::shell::keymap::Action;
use crate::shell::layout_tests::{rect_of, runtime};
use crate::shell::palette::{self, Target};
use crate::shell::State;

fn text_on_screen(rt: &rune::Runtime<State>, words: &str) -> bool {
    rt.elements().iter().any(|e| e.text.as_deref().is_some_and(|text| text.contains(words)))
}

#[test]
fn search_opens_the_card_in_the_drawing_sheet_editor() {
    let mut rt = runtime(1440.0, 900.0);
    rt.update(|s: &mut State, _| crate::shell::drawing_sheet_editor::open_new(s));
    frames(&mut rt, 3);
    rt.update(|s: &mut State, tx| {
        assert!(s.ds.is_some(), "the drawing sheet editor is open");
        s.ui.palette_open = true;
        s.ui.query = rune::TextEdit::new("whats new");
        let hits = palette::hits(s);
        let at = hits.iter().position(|hit| hit.target == Target::Command(Action::WhatsNew)).expect("Search finds What's new in the drawing sheet editor");
        assert!(hits[at].disabled.is_none(), "and it is enabled there");
        s.ui.palette_index = at;
        palette::activate(s, tx);
    });
    frames(&mut rt, 3);
    let card = rect_of(&rt, "whats-new-card");
    assert!(rt.find("palette").is_none(), "Search closed");
    assert!(card[0] >= crate::shell::drawing_sheet_editor::tree::WIDTH && card[0] + card[2] <= 1440.0, "the card sits beside the page, right of the tree: {card:?}");
    assert!(card[1] >= crate::shell::frame::BAR_H && card[1] + card[3] <= 900.0 - ABOVE_PALETTE, "and above the tool strip: {card:?}");
    press(&mut rt, "whats-new-close");
    assert!(rt.find("whats-new-card").is_none(), "Close closes it there too");
}

#[test]
fn the_card_is_sized_against_the_free_canvas_above_the_bottom_dock() {
    for (width, height) in [(1440.0, 900.0), (960.0, 640.0)] {
        let mut rt = runtime(width, height);
        install_board(&mut rt);
        rt.update(|s: &mut State, _| {
            let board = crate::shell::dock::kind_of(crate::shell::View::Board);
            s.ui.docks[board].bottom = true;
            stand_in_agent(s, "whats-new-agent-present", true);
            open_list_of(s, "0.2.1");
        });
        frames(&mut rt, 4);
        rt.update(|s: &mut State, _| assert!(Frame::of(s, s.ui.window_size).dock > 100.0, "the bottom dock is open"));
        let card = rect_of(&rt, "whats-new-card");
        let free = std::rc::Rc::new(std::cell::Cell::new([0.0f32; 4]));
        let out = free.clone();
        rt.update(move |s: &mut State, _| out.set(Frame::of(s, s.ui.window_size).free()));
        let free = free.get();
        assert!(card[1] + card[3] <= free[1] + free[3] - ABOVE_PALETTE + 0.5, "{width}: the card ends at {} but the free canvas allows {}", card[1] + card[3], free[1] + free[3] - ABOVE_PALETTE);
        assert!(card[0] >= free[0] && card[0] + card[2] <= free[0] + free[2], "{width}: the card is inside the free canvas");
    }
}

#[test]
fn the_card_says_how_many_things_scrolls_to_the_last_one_and_remembers_where_it_was() {
    let mut rt = board_with_the_list((960.0, 640.0));
    assert!(text_on_screen(&rt, "9 new things"), "the count is on the card");
    rt.update(|s: &mut State, _| {
        assert_eq!(s.whats_new_held.shown.get(), 1.0, "the card overflows, so the indicator shows");
        assert_eq!(s.whats_new_held.thumb.get()[1], 0.0, "at the top the indicator is at the top");
    });
    let body = rect_of(&rt, "whats-new-body");
    let last_before = rect_of(&rt, "whats-new-item-automatic-updates");
    assert!(last_before[1] + last_before[3] > body[1] + body[3] + 0.5, "the last item starts below the fold");
    for _ in 0..16 {
        rt.wheel(body[0] + body[2] * 0.5, body[1] + body[3] * 0.5, -120.0);
        frames(&mut rt, 4);
    }
    let last_after = rect_of(&rt, "whats-new-item-automatic-updates");
    assert!(last_after[1] + last_after[3] <= body[1] + body[3] + 0.5, "scrolling brings the last item into the card: {last_after:?} in {body:?}");
    let moved = rt.elements().iter().find(|e| e.key.as_deref() == Some("whats-new-more")).map(|e| e.rect[1]);
    rt.update(|s: &mut State, _| assert!(s.whats_new_held.thumb.get()[1] > 10.0, "the indicator travelled down: {:?}; at {moved:?}", s.whats_new_held.thumb.get()));

    press(&mut rt, "whats-new-close");
    assert!(rt.find("whats-new-card").is_none());
    frames(&mut rt, 40);
    rt.update(|s: &mut State, _| open_list_of(s, "0.2.1"));
    frames(&mut rt, 4);
    let reopened = rect_of(&rt, "whats-new-item-automatic-updates");
    assert!((reopened[1] - last_after[1]).abs() < 1.0, "reopened where it was left: {reopened:?} against {last_after:?}");

    let big = board_with_the_list((1920.0, 1200.0));
    let mut big = big;
    big.update(|s: &mut State, _| assert_eq!(s.whats_new_held.shown.get(), 0.0, "a card that fits shows no indicator"));
}

#[test]
fn a_focused_try_it_near_the_bottom_stops_clear_of_the_fade() {
    let mut rt = board_with_the_list((960.0, 640.0));
    let reached = (0..40).any(|_| {
        rt.key(rune::KeyEvent { key: rune::Key::Tab, mods: rune::Mods::default() });
        rt.frame(1.0 / 60.0);
        frames(&mut rt, 10);
        rt.elements().iter().any(|e| e.key.as_deref() == Some("whats-new-try-trusted-agent") && e.focused)
    });
    assert!(reached, "Tab reaches the Trusted agent Try it");
    let body = rect_of(&rt, "whats-new-body");
    let button = rect_of(&rt, "whats-new-try-trusted-agent");
    assert!(button[1] + button[3] <= body[1] + body[3] - 24.0 + 0.5, "the focused button ends at {} and the fade starts at {}", button[1] + button[3], body[1] + body[3] - 24.0);
    assert!(button[1] >= body[1] - 0.5, "and is not above the card");
}

#[test]
fn a_version_looked_up_without_a_file_says_so() {
    let mut rt = runtime(1440.0, 900.0);
    install_board(&mut rt);
    rt.update(|s: &mut State, _| open_list_of(s, "0.0.1"));
    frames(&mut rt, 2);
    assert!(rt.find("whats-new-card").is_some() && rt.find("whats-new-item-manual").is_none(), "the card lists nothing");
    assert!(text_on_screen(&rt, "Kelvin 0.0.1 has no list of changes."), "and says so");
    assert!(!text_on_screen(&rt, "9 new things"), "and shows no count of another release");
}
