// Port of KiCad 10.0.8 common/widgets/lib_tree.cpp (LIB_TREE::onHeaderContextMenu) and common/lib_tree_model_adapter.cpp (the shown columns, SetShownColumns), over the rows of the chooser.

use kelvin_engine::settings::eeschema_settings::new_eeschema_settings;
use kelvin_engine::settings::pcbnew_settings::new_pcbnew_settings;
use kelvin_engine::project::user_settings_dir;
use rune::{Cursor, El, col, row, text};
use rune_kit::{Button, ButtonVariant, Checkbox, glyphs};

use super::chooser::Chooser;
use super::keymap::Action;
use super::palette::menu::{Menu, Pick, Row};
use super::palette::Target;
use super::State;
use crate::dialogs::session_only;
use crate::shell::chrome;
use crate::theme::{Colors, kit, radius, space, text as ty};

pub const AVAILABLE: [&str; 2] = ["Item", "Description"];

fn configured(s: &State, chooser: &Chooser) -> Vec<String> {
    if chooser.footprints { s.ui.pcbnew.base.params.lib_tree_columns.clone() } else { s.ui.eeschema.base.params.lib_tree_columns.clone() }
}

pub fn normalized(list: &[String]) -> Vec<String> {
    let mut shown: Vec<String> = Vec::new();
    for name in list {
        if AVAILABLE.contains(&name.as_str()) && !shown.contains(name) {
            shown.push(name.clone());
        }
    }
    if shown.is_empty() {
        shown = AVAILABLE.iter().map(|name| (*name).to_owned()).collect();
    }
    if shown[0] != "Item" {
        shown.retain(|name| name != "Item");
        shown.insert(0, "Item".to_owned());
    }
    shown
}

pub fn shown(s: &State, chooser: &Chooser) -> Vec<String> {
    normalized(&configured(s, chooser))
}

pub fn configurable(chooser: &Chooser) -> bool {
    chooser.blocks.is_none() && chooser.unfold.is_none()
}

pub fn open(s: &mut State) {
    if let Some(chooser) = s.chooser.as_mut().filter(|chooser| configurable(chooser)) {
        chooser.columns_open = true;
    }
}

pub fn toggle_popover(s: &mut State) {
    if let Some(chooser) = s.chooser.as_mut().filter(|chooser| configurable(chooser)) {
        chooser.columns_open = !chooser.columns_open;
    }
}

pub fn close_popover(s: &mut State) {
    if let Some(chooser) = s.chooser.as_mut() {
        chooser.columns_open = false;
    }
}

pub fn menu(s: &mut State, at: [f32; 2]) {
    let Some(_chooser) = s.chooser.as_ref().filter(|chooser| configurable(chooser)) else { return };
    s.palette.menu = Some(Menu {
        at,
        rows: vec![Row::Item { label: "Select Columns...".to_owned(), keys: Vec::new(), pick: Pick::Run(Target::Command(Action::SelectLibTreeColumns)), disabled: None, checked: None }],
        open: None,
        open_sub: None,
        clear: None,
        anchor: None,
    });
}

fn apply(s: &mut State, footprints: bool, wanted: Vec<String>) {
    if footprints {
        s.ui.pcbnew.base.params.lib_tree_columns.clone_from(&wanted);
    } else {
        s.ui.eeschema.base.params.lib_tree_columns.clone_from(&wanted);
    }
    persist(footprints, wanted);
}

pub fn toggle(s: &mut State, index: usize) {
    let Some(name) = AVAILABLE.get(index).map(|name| (*name).to_owned()) else { return };
    let Some(chooser) = s.chooser.as_ref() else { return };
    let footprints = chooser.footprints;
    let mut wanted = shown(s, chooser);
    if wanted.contains(&name) {
        wanted.retain(|candidate| *candidate != name);
    } else {
        wanted.push(name);
    }
    apply(s, footprints, normalized(&wanted));
}

pub fn reset(s: &mut State) {
    let Some(chooser) = s.chooser.as_ref() else { return };
    let footprints = chooser.footprints;
    apply(s, footprints, AVAILABLE.iter().map(|name| (*name).to_owned()).collect());
}

fn persist(footprints: bool, wanted: Vec<String>) {
    if session_only() {
        return;
    }
    let Some(dir) = user_settings_dir() else { return };
    if footprints {
        let mut settings = new_pcbnew_settings();
        let _ = settings.load_from_file(Some(&dir));
        settings.values.base.params.lib_tree_columns = wanted;
        settings.save_to_file(Some(&dir), false);
    } else {
        let mut settings = new_eeschema_settings();
        let _ = settings.load_from_file(Some(&dir));
        settings.values.base.params.lib_tree_columns = wanted;
        settings.save_to_file(Some(&dir), false);
    }
}

pub fn popover(s: &State, chooser: &Chooser, c: &Colors) -> El {
    let k = kit(c);
    let wanted = shown(s, chooser);
    let rows = AVAILABLE.iter().enumerate().map(|(index, name)| {
        let on = wanted.iter().any(|candidate| candidate == name);
        let check = Checkbox::new(on).on_toggle(move |s: &mut State| toggle(s, index)).build(&k).key(format!("chooser-column-check-{index}")).label((*name).to_owned());
        row()
            .key(format!("chooser-column-{index}"))
            .h(space::ROW_H)
            .px(8.0)
            .gap(8.0)
            .items_center()
            .radius(radius::ROW)
            .fill(if on { c.accent_wash } else { rune::Color::TRANSPARENT })
            .hover(c.hover).press(c.pressed)
            .cursor(Cursor::Pointer)
            .on_press(move |s: &mut State| toggle(s, index))
            .child(check)
            .child(text((*name).to_owned()).font(ty::LABEL).color(c.ink))
    });
    let close = chrome::icon_button(c, "chooser-columns-close".to_owned(), &glyphs::CLOSE, space::ICON_BUTTON, false).label("Close columns").help("Close columns (Esc)").on_press(|s: &mut State| close_popover(s));
    col()
        .key("chooser-columns-popover")
        .w(280.0)
        .gap(6.0)
        .p(10.0)
        .fill(c.raised)
        .radius(radius::SHEET)
        .border(0.5, c.edge)
        .shadow(24.0, 64.0, c.shadow)
        .role("menu")
        .label("Columns")
        .child(row().h(space::ROW_H).items_center().child(text("Columns").font(ty::LABEL_STRONG).color(c.ink)).child(rune::spacer()).child(close))
        .child(text("Check the columns to show. The Item column always comes first.").font(ty::LABEL).color(c.ink_muted).wrap())
        .child(col().gap(2.0).children(rows))
        .child(Button::new("Reset columns").variant(ButtonVariant::Ghost).on_press(|s: &mut State| reset(s)).build(&k).key("chooser-columns-reset"))
}
