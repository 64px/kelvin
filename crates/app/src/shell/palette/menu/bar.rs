use super::super::super::{State, tools};
use super::{Menu, SHEETS};

const ALT_TAP_MS: i64 = 800;

pub(in crate::shell) fn toggle_bar(s: &mut State, tx: Option<&mut rune::Tx>) {
    if s.palette.menu.as_ref().is_some_and(|menu| menu.anchor == Some(super::super::menubar::BUTTON)) {
        s.palette.menu = None;
        return;
    }
    let rows = super::super::menubar::bar_rows(s);
    s.palette.menu = Some(Menu { at: [0.0, 0.0], rows, open: None, open_sub: None, clear: None, anchor: Some(super::super::menubar::BUTTON) });
    if let Some(tx) = tx {
        tx.focus_when_shown(format!("{}-0", SHEETS[0]), true);
    }
}

pub(in crate::shell) fn bar_key(s: &mut State, ev: &rune::KeyEvent, tx: &mut rune::Tx) -> bool {
    bar_key_on(s, ev, tx, rune::KeyPlatform::current())
}

pub(super) fn bar_key_on(s: &mut State, ev: &rune::KeyEvent, tx: &mut rune::Tx, platform: rune::KeyPlatform) -> bool {
    let mac = platform == rune::KeyPlatform::Mac;
    let alt = |modifier: &rune::Modifier| matches!(modifier, rune::Modifier::AltLeft | rune::Modifier::AltRight);
    match &ev.key {
        rune::Key::Modifier { modifier, pressed: true } if alt(modifier) && !ev.mods.ctrl && !ev.mods.shift && !ev.mods.logo => {
            if mac {
                s.palette.alt_down = None;
                return false;
            }
            s.palette.alt_down = Some(tools::now_ms() as i64);
            true
        }
        rune::Key::Modifier { modifier, pressed: false } if alt(modifier) => {
            let alone = s.palette.alt_down.take().is_some_and(|at| tools::now_ms() as i64 - at < ALT_TAP_MS);
            if alone && !mac && !s.ui.palette_open {
                toggle_bar(s, Some(tx));
            }
            !mac
        }
        rune::Key::Modifier { .. } => {
            s.palette.alt_down = None;
            true
        }
        rune::Key::Function(10) if !ev.mods.ctrl && !ev.mods.alt && !ev.mods.shift && !s.ui.palette_open => {
            s.palette.alt_down = None;
            if mac {
                false
            } else {
                toggle_bar(s, Some(tx));
                true
            }
        }
        _ => {
            s.palette.alt_down = None;
            false
        }
    }
}
