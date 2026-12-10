// Port of KiCad 10.0.8 common/dialog_about/dialog_about.cpp.

use rune::{El, Key, Tx, col, el, row, text};

use super::super::State;
use super::super::dialog_shell::{Action, Body, Footer, Primary, Spec, Width, dialog};
use super::hotkeys::chip;
use crate::theme::{Colors, radius, space, text as ty};

const WIDTH: f32 = 640.0;
const TITLE: &str = "Kelvin";
const COPIED: &str = "Copied\u{2026}";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tab {
    About,
    Version,
    License,
}

impl Tab {
    const ALL: [Tab; 3] = [Tab::About, Tab::Version, Tab::License];

    fn name(self) -> &'static str {
        match self {
            Tab::About => "About",
            Tab::Version => "Version",
            Tab::License => "License",
        }
    }
}

pub struct About {
    pub tab: Tab,
    pub copied: bool,
}

const DESCRIPTION: &str = "Kelvin is an agent-native PCB design tool in Rust. It is a port of KiCad 10.0.8 with a new command core, a wgpu renderer, and a Rune user interface.\n\nKelvin reads and writes the file formats of KiCad 10 and keeps KiCad's behavior. The contributors of KiCad wrote the design that Kelvin ports.";

const LICENSE: &str = "Kelvin is free software: you can redistribute it and modify it under the terms of the GNU General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.\n\nKelvin is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.\n\nSPDX-License-Identifier: GPL-3.0-or-later";

pub fn build_version() -> String {
    format!("Version: {}", kelvin_engine::pcb::export::BUILD_VERSION)
}

pub fn lib_version() -> String {
    format!("kelvin-engine {0}, kelvin-render {0}, kelvin-app {0}", env!("CARGO_PKG_VERSION"))
}

pub fn version_info_data(title: &str) -> String {
    let profile = if cfg!(debug_assertions) { "debug" } else { "release" };
    let endianness = if cfg!(target_endian = "little") { "Little endian" } else { "Big endian" };
    let bitness = if cfg!(target_pointer_width = "64") { "64 bit" } else { "32 bit" };
    format!(
        "Application: {title} {arch}\n\nVersion: {version}, {profile} build\nLibraries:\n\t{libs}\n\nPlatform: {os}, {bitness}, {endianness}\n\nBuild Info:\n\tKiCad: {kicad}\n\tKelvin: {kelvin}",
        arch = std::env::consts::ARCH,
        version = kelvin_engine::pcb::export::BUILD_VERSION,
        libs = lib_version(),
        os = std::env::consts::OS,
        kicad = kelvin_engine::pcb::export::MAJOR_MINOR_PATCH_VERSION,
        kelvin = env!("CARGO_PKG_VERSION"),
    )
}

fn about_state(s: &mut State) -> Option<&mut About> {
    s.palette.about.as_mut()
}

pub fn open(s: &mut State) {
    s.ui.palette_open = true;
    s.palette.form = None;
    s.palette.hotkeys = None;
    s.palette.about = Some(About { tab: Tab::About, copied: false });
}

fn page(tab: Tab) -> String {
    match tab {
        Tab::About => DESCRIPTION.to_owned(),
        Tab::Version => version_info_data(TITLE),
        Tab::License => LICENSE.to_owned(),
    }
}

pub fn view(s: &State, about: &About, window: [f32; 2]) -> El {
    let c = &s.theme.c;
    let tabs = Tab::ALL.iter().fold(row().role("tablist").label("About sections").gap(4.0), |tabs, &tab| {
        tabs.child(chip(&format!("about-tab-{}", tab.name()), tab.name(), about.tab == tab, c).on_press(move |s: &mut State| {
            if let Some(about) = about_state(s) {
                about.tab = tab;
            }
        }))
    });
    let content = col().key("about")
        .w_full()
        .pt(12.0)
        .child(el().px(space::DIALOG_PAD).pb(8.0).child(text(lib_version()).font(ty::LABEL).color(c.ink_muted).wrap()))
        .child(el().px(space::DIALOG_PAD).pb(8.0).child(tabs))
        .child(body(about.tab, c).mb(12.0));
    let spec = Spec {
        key: "palette",
        scrim: "palette-scrim",
        content: "about-dialog",
        role: "dialog",
        title: format!("About {TITLE}"),
        subject: Some(build_version()),
        width: Width::Fixed(WIDTH),
        height_hint: None,
        top: None,
        click_outside: true,
        close: Some(super::dismiss),
    };
    dialog(s, window, spec, Body::Scroll(content), footer(about)).on_key(|s: &mut State, ev, _| {
        let close = ev.key == Key::Enter;
        if close {
            super::dismiss(s);
        }
        close
    })
}

fn body(tab: Tab, c: &Colors) -> El {
    el().key("about-page")
        .mx(space::DIALOG_PAD)
        .padding(12.0)
        .h(220.0)
        .radius(radius::ROW)
        .fill(c.well)
        .border(0.5, c.rule)
        .child(text(page(tab)).font(ty::LABEL).color(c.ink).wrap().w_full())
}

fn footer(about: &About) -> Footer {
    let copy = Action::new("about-copy", if about.copied { COPIED } else { "Copy Version Info" }, |s: &mut State, tx: &mut Tx| {
        tx.copy(version_info_data(TITLE));
        if let Some(about) = about_state(s) {
            about.copied = true;
        }
    });
    Footer::Actions { summary: None, error: false, extra: vec![copy], cancel: None, primary: Primary::Ready { key: "about-ok".to_owned(), label: "OK".to_owned(), press: super::dismiss } }
}

pub fn scene(s: &mut State) {
    open(s);
}

pub fn scene_version(s: &mut State) {
    open(s);
    if let Some(about) = about_state(s) {
        about.tab = Tab::Version;
        about.copied = true;
    }
}

pub fn scene_license(s: &mut State) {
    open(s);
    if let Some(about) = about_state(s) {
        about.tab = Tab::License;
    }
}
