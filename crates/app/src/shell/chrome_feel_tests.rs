use rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, col};
use rune_kit::glyphs;

use super::chrome::{self, Weight};
use crate::theme::Theme;

struct Bench {
    theme: Theme,
    pressed: u32,
}

fn view(s: &Bench, _: &mut Cx<Bench>) -> El {
    let c = &s.theme.c;
    col()
        .size(300.0, 200.0)
        .gap(12.0)
        .child(chrome::icon_button(c, "small".into(), &glyphs::CLOSE, 20.0, false).on_press(|s: &mut Bench| s.pressed += 1))
        .child(chrome::tool_button(c, "tool".into(), &glyphs::CLOSE, 36.0, true).on_press(|s: &mut Bench| s.pressed += 1))
        .child(chrome::button(&s.theme.kit, "ok", "OK", Weight::Primary).on_press(|s: &mut Bench| s.pressed += 1))
}

fn bench() -> Runtime<Bench> {
    let mut rt = Runtime::new(Bench { theme: Theme::cold(), pressed: 0 }, view, (300.0, 200.0), Env::new(true, 1.0));
    rt.frame(0.0);
    rt
}

fn info(rt: &Runtime<Bench>, key: &str) -> rune::ElementInfo {
    rt.elements().into_iter().find(|e| e.key.as_deref() == Some(key)).unwrap_or_else(|| panic!("{key} is on screen"))
}

#[test]
fn an_icon_button_asked_for_20_points_still_has_a_28_point_target() {
    let rt = bench();
    let rect = info(&rt, "small").rect;
    assert!(rect[2] >= 28.0 && rect[3] >= 28.0, "icon target {rect:?}");
}

#[test]
fn a_held_press_keeps_the_size_of_a_control_and_the_press_still_lands() {
    let mut rt = bench();
    for key in ["small", "tool", "ok"] {
        let rest = info(&rt, key);
        let (x, y) = (rest.rect[0] + rest.rect[2] / 2.0, rest.rect[1] + rest.rect[3] / 2.0);
        rt.pointer_move(x, y);
        rt.pointer_down(x, y);
        for _ in 0..8 {
            rt.frame(1.0 / 60.0);
        }
        let held = info(&rt, key);
        assert!((held.scale - 1.0).abs() < 1e-3, "{key} scaled to {} while held", held.scale);
        assert_eq!(held.rect, rest.rect, "{key} moved while held");
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
    }
    assert_eq!(rt.state.pressed, 3, "each release pressed its control once");
}

#[test]
fn tab_reaches_an_icon_button_with_a_visible_focus_ring() {
    let mut rt = bench();
    rt.key(KeyEvent { key: Key::Tab, mods: Mods::default() });
    rt.frame(1.0 / 60.0);
    let first = rt.elements().into_iter().find(|e| e.focused).expect("Tab focuses a control");
    assert_eq!(first.key.as_deref(), Some("small"));
    assert!(first.focus_visible, "keyboard focus shows its ring");
}
