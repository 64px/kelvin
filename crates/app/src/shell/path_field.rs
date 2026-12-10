use std::path::Path;

use rune::{El, Tx, col, row, text};
use rune_kit::glyphs;

use super::State;
use super::chrome::icon_button;
use crate::theme::{Colors, radius, space, step, text as ty};

const FIELD_H: f32 = 32.0;

pub enum PathKind {
    Folder,
    Save,
}

fn message(value: &str, kind: &PathKind) -> Option<String> {
    let value = value.trim();
    if value.is_empty() || value.contains('$') {
        return None;
    }
    let path = Path::new(value);
    match kind {
        PathKind::Folder => {
            if path.exists() && !path.is_dir() {
                Some("That path is a file, not a folder.".to_owned())
            } else {
                None
            }
        }
        PathKind::Save => {
            let parent = path.parent()?;
            if parent.as_os_str().is_empty() {
                return None;
            }
            if !parent.exists() {
                Some("Folder does not exist.".to_owned())
            } else if !parent.is_dir() {
                Some("That path is a file, not a folder.".to_owned())
            } else if parent.metadata().is_ok_and(|meta| meta.permissions().readonly()) {
                Some("Folder is not writable.".to_owned())
            } else {
                None
            }
        }
    }
}

pub fn path_field(c: &Colors, key: &str, input: El, value: &str, kind: PathKind, browse: fn(&mut State, &mut Tx)) -> El {
    let shown_input = input.grow(1.0).min_w(0.0);
    let boxed = row()
        .key(format!("{key}-box"))
        .h(FIELD_H)
        .px(step::S2H)
        .gap(space::BUTTON_GAP)
        .items_center()
        .fill(c.well)
        .radius(radius::ROW)
        .border(0.5, c.edge)
        .focus_within_ring(1.0, -1.0, c.accent);
    let boxed = if value.is_empty() { boxed } else { boxed.help(value.to_owned()) }.child(shown_input);
    let button = icon_button(c, format!("{key}-browse"), &glyphs::FOLDER_OPEN, space::ICON_BUTTON, false)
        .help("Browse\u{2026}")
        .on_press_tx(browse);
    let line = row().w_full().gap(space::BUTTON_GAP).items_center().child(boxed.grow(1.0).min_w(0.0)).child(button);
    match message(value, &kind) {
        Some(words) => col()
            .key(format!("{key}-field"))
            .w_full()
            .gap(step::S1H)
            .child(line)
            .child(text(words).key(format!("{key}-message")).font(ty::LABEL).color(c.warning).wrap()),
        None => col().key(format!("{key}-field")).w_full().child(line),
    }
}
