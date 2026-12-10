use std::collections::HashSet;

use kelvin_engine::action::table::ACTIONS;
use rune::{Chord, KeyPlatform};

use super::{Keymap, Preset, ROWS, kicad_chord};

pub(in crate::shell) const DIFFERENCES: &[(&str, &str)] = &[
    ("eeschema.EditorTool.showHierarchy", "Cmd+H hides the app on macOS."),
    ("common.Interactive.cycleArcEditMode", "Cmd+Space opens Spotlight."),
    ("pcbnew.InteractiveRouter.SwitchRounding45", "Cmd+W closes the project on macOS."),
    ("pcbnew.InteractiveMove.moveIndividually", "Cmd+M minimizes the window on macOS."),
    ("kicad.Control.pluginContentManager", "Cmd+M minimizes the window on macOS."),
    ("common.Control.zoomTool", "Cmd+F5 needs the Fn key and the system takes it; use the palette."),
    ("common.SuiteControl.listHotKeys", "Cmd+F1 needs the Fn key and the system takes it; use the palette."),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rows_that_differ_from_kicad_are_exactly_the_documented_ones() {
        let keymap = Keymap::with_hotkeys(Preset::Kelvin, None);
        let mac = KeyPlatform::Mac;
        let row_ids: HashSet<&str> = ROWS.iter().map(|row| row.1).filter(|id| !id.is_empty()).collect();
        let sim_ids: HashSet<&str> = crate::simulator::keys::SIMULATOR_KEYS.iter().map(|(id, _, _)| *id).collect();
        let mut missing: HashSet<&str> = HashSet::new();
        for action in ACTIONS {
            if !row_ids.contains(action.name) && !sim_ids.contains(action.name) {
                continue;
            }
            let code = action.default_hotkey_mac.unwrap_or(action.default_hotkey);
            let Some(spec) = kicad_chord(code) else { continue };
            let Ok(want) = spec.parse::<Chord>() else { continue };
            let mut held = keymap
                .binds
                .iter()
                .filter(|bind| bind.id == action.name)
                .flat_map(|bind| bind.keys.chords_on(mac).iter().copied())
                .chain(crate::simulator::keys::SIMULATOR_KEYS.iter().filter(|(id, _, _)| *id == action.name).filter_map(|(_, _, spec)| spec.parse::<Chord>().ok()));
            if !held.any(|chord| chord.same_keys(&want, mac)) {
                missing.insert(action.name);
            }
        }
        let documented: HashSet<&str> = DIFFERENCES.iter().map(|(id, _)| *id).collect();
        assert_eq!(missing, documented);
        for (id, reason) in DIFFERENCES {
            assert!(reason.ends_with('.') && !reason.contains("  "), "{id} reason is one sentence: {reason}");
        }
    }
}
