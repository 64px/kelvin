use std::path::Path;

use serde_json::{Value, json};

use super::{State, feedback, keymap};
use super::keymap::{Action, Preset};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Habits {
    pub two_finger_pans: bool,
    pub smooth_motion: bool,
}

impl Habits {
    pub const KICAD: Self = Self { two_finger_pans: false, smooth_motion: false };
    pub const KELVIN: Self = Self { two_finger_pans: true, smooth_motion: true };

    pub(crate) fn defaults(dir: Option<&Path>) -> Habits {
        Habits {
            two_finger_pans: dir.is_none_or(|dir| !dir.join("kicad_common.json").exists()),
            smooth_motion: true,
        }
    }

    pub fn load(dir: Option<&Path>) -> Habits {
        let mut habits = Self::defaults(dir);
        if let Some(dir) = dir {
            let stored = crate::update_notice::section(dir, "habits");
            if let Some(on) = stored.get("two_finger_pans").and_then(Value::as_bool) {
                habits.two_finger_pans = on;
            }
            if let Some(on) = stored.get("smooth_motion").and_then(Value::as_bool) {
                habits.smooth_motion = on;
            }
        }
        habits
    }

    pub fn save(&self, dir: &Path) {
        crate::update_notice::remember_in(dir, "habits", "two_finger_pans", json!(self.two_finger_pans));
        crate::update_notice::remember_in(dir, "habits", "smooth_motion", json!(self.smooth_motion));
    }

    pub(crate) fn value(&self, key: &str) -> bool {
        match key {
            "two_finger_pans" => self.two_finger_pans,
            "smooth_motion" => self.smooth_motion,
            _ => false,
        }
    }

    pub(crate) fn set_value(&mut self, key: &str, on: bool) {
        match key {
            "two_finger_pans" => self.two_finger_pans = on,
            "smooth_motion" => self.smooth_motion = on,
            _ => {}
        }
    }
}

impl State {
    pub(super) fn switch_keymap(&mut self) {
        let preset = if self.keymap.preset == Preset::Kelvin { Preset::KiCad } else { Preset::Kelvin };
        self.use_keymap(preset);
        self.say(feedback::Kind::Info, "Keymap", format!("{}. Every tooltip and hint follows it.", preset.name()));
    }

    pub(crate) fn work_like(&mut self, kicad: bool, quiet: bool) {
        let (preset, habits) = if kicad { (Preset::KiCad, Habits::KICAD) } else { (Preset::Kelvin, Habits::KELVIN) };
        if !quiet && let Some(p) = self.preferences.as_mut() {
            p.work_like = Some(preset);
            p.habits = habits;
            return;
        }
        self.work_like_in(preset, habits, quiet, keymap::session_settings_dir().as_deref());
    }

    pub(crate) fn work_like_in(&mut self, preset: Preset, habits: Habits, quiet: bool, dir: Option<&Path>) {
        self.use_keymap_in(preset, dir);
        self.ui.habits = habits;
        if let Some(dir) = dir {
            habits.save(dir);
        }
        self.apply_habits();
        if quiet {
            return;
        }
        let title = "Keymap, scroll and motion";
        match preset {
            Preset::KiCad if habits == Habits::KICAD => self.say_with_action(title, "Keys, scroll and motion now follow KiCad. Work like Kelvin undoes it.", ("See what differs", Action::ComingFromKicad)),
            Preset::Kelvin if habits == Habits::KELVIN => self.say(feedback::Kind::Info, title, "Keys, scroll and motion are Kelvin's again."),
            _ => {}
        }
    }

    pub(crate) fn apply_habits(&mut self) {
        for canvas in &mut self.canvases {
            canvas.set_smooth(self.ui.habits.smooth_motion);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_of_two_finger_pans_follows_the_presence_of_kicad_common_json() {
        let dir = crate::test_ref::scratch("habits-default");
        assert_eq!(Habits::load(Some(&dir)), Habits { two_finger_pans: true, smooth_motion: true }, "no KiCad settings: today's pan stays");
        std::fs::write(dir.join("kicad_common.json"), b"{}").unwrap();
        assert_eq!(Habits::load(Some(&dir)), Habits { two_finger_pans: false, smooth_motion: true }, "a KiCad settings folder: scroll zooms");
        assert_eq!(Habits::load(None), Habits { two_finger_pans: true, smooth_motion: true });
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn habits_are_stored_in_their_own_section_and_the_rest_of_kelvin_json_stays() {
        let dir = crate::test_ref::scratch("habits-store");
        let kicad = b"kicad_common.json is written by KiCad alone";
        std::fs::write(dir.join("kicad_common.json"), kicad).unwrap();
        crate::preferences::appearance::save(&dir, crate::theme::Appearance::Cold).unwrap();
        let habits = Habits { two_finger_pans: true, smooth_motion: false };
        habits.save(&dir);
        assert_eq!(Habits::load(Some(&dir)), habits);
        assert_eq!(crate::preferences::appearance::load(&dir), crate::theme::Appearance::Cold, "the appearance section of kelvin.json stays");
        assert_eq!(std::fs::read(dir.join("kicad_common.json")).unwrap(), kicad, "kicad_common.json is untouched byte for byte");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
