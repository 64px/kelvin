use std::collections::{HashMap, HashSet};

use std::path::Path;
use kelvin_engine::action::hotkey_store::HotkeyStore;
use kelvin_engine::action::hotkeys_basic::read_hot_key_config_into_actions;
use kelvin_engine::action::{BoundAction, default_bindings, find_action};
use super::UserHotkeys;
use rune::KeyPlatform;

use super::{Action, Binding, Keymap, ROWS, Row, differs::{DIFFERENCES, lacks_kicad_key}, kicad_caps, kicad_chord};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(in crate::shell) enum KeySource {
    Active,
    User,
    KiCad,
}

pub(in crate::shell) struct KeyHit {
    pub action: Action,
    pub source: KeySource,
}

pub(in crate::shell) struct Differing {
    pub id: &'static str,
    pub label: String,
    pub yours: Vec<String>,
    pub kicads: Vec<String>,
    pub reason: &'static str,
}

fn canon_chord(chord: &rune::Chord, platform: KeyPlatform) -> String {
    format!("{:?}+{:?}", chord.mods_on(platform), chord.key())
}

pub(in crate::shell) fn differing(keymap: &Keymap) -> Vec<Differing> {
    let mut seen = HashSet::new();
    let mut rows = Vec::new();
    for binding in &keymap.binds {
        if !seen.insert(binding.id) {
            continue;
        }
        let platform = KeyPlatform::current();
        if !lacks_kicad_key(keymap, binding.id, platform) {
            continue;
        }
        let written = DIFFERENCES.iter().find(|(id, _)| platform == KeyPlatform::Mac && *id == binding.id);
        let reason = written.map_or("", |(_, reason)| *reason);
        rows.push(Differing { id: binding.id, label: binding.name.clone(), yours: keymap.caps(binding.action), kicads: kicad_caps(binding.id), reason });
    }
    rows
}

pub(in crate::shell) fn action_named(id: &str) -> Option<Action> {
    ROWS.iter().find(|row| !id.is_empty() && row.1 == id).map(|row| row.0)
}

pub fn pcb_action_named(id: &str) -> Option<Action> {
    let of_board = id.starts_with("pcbnew.") || id.starts_with("common.");
    ROWS.iter().find(|row| of_board && row.1 == id).map(|row| row.0)
}

pub(super) fn index(binds: &[Binding], bound: &[BoundAction<'static>]) -> HashMap<String, Vec<KeyHit>> {
    let platform = KeyPlatform::current();
    let mut by_chord: HashMap<String, Vec<KeyHit>> = HashMap::new();
    let add = |chord: rune::Chord, action: Action, source: KeySource, by_chord: &mut HashMap<String, Vec<KeyHit>>| {
        let hits = by_chord.entry(canon_chord(&chord, platform)).or_default();
        if !hits.iter().any(|hit| hit.action == action && hit.source == source) {
            hits.push(KeyHit { action, source });
        }
    };
    for binding in binds {
        for chord in binding.keys.chords_on(platform) {
            add(*chord, binding.action, KeySource::Active, &mut by_chord);
        }
    }
    let mut seen: HashSet<&'static str> = HashSet::new();
    for &Row(action, id, ..) in ROWS {
        if !id.is_empty() && seen.insert(id)
            && let Some(kicad_action) = find_action(id)
        {
            for code in [kicad_action.get_default_hot_key(), kicad_action.get_default_hot_key_alt()] {
                if let Some(spec) = kicad_chord(code)
                    && let Ok(chord) = spec.parse::<rune::Chord>()
                {
                    add(chord, action, KeySource::KiCad, &mut by_chord);
                }
            }
        }
    }
    for bound_action in bound {
        if let Some(action) = action_named(bound_action.action.name) {
            for code in [bound_action.hot_key, bound_action.hot_key_alt] {
                if let Some(spec) = kicad_chord(code)
                    && let Ok(chord) = spec.parse::<rune::Chord>()
                {
                    add(chord, action, KeySource::User, &mut by_chord);
                }
            }
        }
    }
    for hits in by_chord.values_mut() {
        hits.sort_by_key(|hit| hit.source);
        hits.dedup_by(|later, earlier| later.action == earlier.action);
    }
    by_chord
}

impl Keymap {
    pub(in crate::shell) fn key_hits(&self, chord: &rune::Chord) -> &[KeyHit] {
        self.by_chord.get(&canon_chord(chord, KeyPlatform::current())).map_or(&[], Vec::as_slice)
    }
}

pub(super) fn kicad_hotkeys(settings_dir: Option<&Path>) -> UserHotkeys {
    let mut bound = default_bindings();
    if let Some(dir) = settings_dir {
        read_hot_key_config_into_actions(&dir.join("user.hotkeys"), &mut bound);
    }
    kicad_hotkeys_of(bound)
}

pub(in crate::shell) fn kicad_hotkeys_of(bound: Vec<BoundAction<'static>>) -> UserHotkeys {
    let store = HotkeyStore::init(bound.clone(), false);
    let mut keys = HashMap::new();
    for hotkey in store.get_sections().iter().flat_map(|section| &section.hot_keys) {
        if let Some(&index) = hotkey.actions.first() {
            keys.insert(store.actions[index].action.name, (hotkey.edit_keycode, hotkey.edit_keycode_alt));
        }
    }
    UserHotkeys { keys, bound }
}
