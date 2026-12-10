use kelvin_engine::action::find_action;
use rune::{KeyPlatform, Keybind};

use super::{Action, kicad_chord};

pub const MAC_RESERVED: &[&str] = &[
    "mod+h", "mod+m", "mod+w", "mod+q", "mod+space", "ctrl+space", "mod+tab", "mod+backquote", "mod+shift+3", "mod+shift+4",
    "mod+shift+5", "mod+f5", "mod+ctrl+f", "mod+comma",
];

pub fn mod_name() -> &'static str {
    if KeyPlatform::current() == KeyPlatform::Mac { "Cmd" } else { "Ctrl" }
}

pub fn alt_name() -> &'static str {
    if KeyPlatform::current() == KeyPlatform::Mac { "Option" } else { "Alt" }
}

pub(super) fn mac_keys(action: Action, keys: Keybind) -> Keybind {
    let mac = KeyPlatform::Mac;
    match action {
        Action::RouteCorner45 => keys.on(mac, "ctrl+alt+w"),
        Action::MoveIndividually | Action::PluginContentManager => keys.on(mac, "ctrl+alt+m"),
        Action::CycleArcEditMode => keys.on(mac, "alt+shift+space"),
        Action::ZoomTool | Action::Hotkeys => keys.on(mac, "none"),
        Action::ToggleHierarchy => keys.on(mac, "alt+h"),
        Action::CloseProject => keys.on(mac, "mod+w"),
        _ => keys,
    }
}

pub fn kicad_caps(name: &str) -> Vec<String> {
    let platform = KeyPlatform::current();
    let Some(chord) = find_action(name).and_then(|a| kicad_chord(a.get_default_hot_key())) else { return Vec::new() };
    Keybind::new(&chord).chords_on(platform).first().map(|c| c.keycaps_on(platform)).unwrap_or_default()
}
