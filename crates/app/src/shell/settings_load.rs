use kelvin_engine::settings::common_settings::new_common_settings;
use kelvin_engine::settings::eeschema_settings::new_eeschema_settings;
use kelvin_engine::settings::json_settings::SettingsError;
use kelvin_engine::settings::footprint_editor_settings::new_footprint_editor_settings;
use kelvin_engine::settings::layer_ids::LAYER_RATSNEST;
use kelvin_engine::settings::pcbnew_settings::new_pcbnew_settings;
use kelvin_engine::settings::pl_editor_settings::new_pl_editor_settings;
use kelvin_engine::settings::symbol_editor_settings::new_symbol_editor_settings;

use std::path::Path;

use serde_json::json;

use super::{State, habits, toolbar_config};
use crate::dialogs::{app_settings, session_only, write_app_settings};

pub(crate) fn turn_on_auto_pan_once(dir: &Path) {
    if crate::kelvin_json::read(dir).pointer("/migrations/auto_pan_on").is_some() {
        return;
    }
    let mut common = new_common_settings();
    match common.load_from_file(Some(dir)) {
        Ok(()) if !common.values.input_auto_pan => {
            common.values.input_auto_pan = true;
            write_app_settings(new_common_settings, &common.values, dir);
        }
        Ok(()) | Err(SettingsError::Missing(_)) => {}
        Err(_) => return,
    }
    crate::update_notice::remember_in(dir, "migrations", "auto_pan_on", json!(true));
}

impl State {
    pub(crate) fn load_app_settings(&mut self) {
        if !session_only() && let Some(dir) = kelvin_engine::project::user_settings_dir() {
            turn_on_auto_pan_once(&dir);
        }
        self.ui.common = Box::new(app_settings(new_common_settings));
        self.ui.habits = habits::Habits::load(kelvin_engine::project::user_settings_dir().as_deref());
        self.apply_habits();
        self.ui.toolbars = Box::new(toolbar_config::Toolbars::load());
        self.ui.eeschema = Box::new(app_settings(new_eeschema_settings));
        self.ui.pcbnew = Box::new(app_settings(new_pcbnew_settings));
        self.appearance.set_visible(LAYER_RATSNEST, self.ui.pcbnew.pcb_display_ratsnest_global);
        self.follow_system = crate::preferences::appearance::follows_system_at_start();
        *self.ui.symbol_editor = app_settings(new_symbol_editor_settings);
        *self.ui.footprint_editor = app_settings(new_footprint_editor_settings);
        *self.ui.pl_editor = app_settings(new_pl_editor_settings);
        self.load_editor_grids(None);
        self.symbol_editor.hide_electrical_types = !self.ui.symbol_editor.show_pin_electrical_type;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn saved_auto_pan(dir: &Path) -> bool {
        let mut common = new_common_settings();
        common.load_from_file(Some(dir)).unwrap();
        common.values.input_auto_pan
    }

    fn write_auto_pan(dir: &Path, on: bool, icon_size: i32) {
        let mut common = new_common_settings();
        common.values.input_auto_pan = on;
        common.values.appearance_toolbar_icon_size = icon_size;
        write_app_settings(new_common_settings, &common.values, dir);
    }

    #[test]
    fn a_0_2_0_settings_folder_with_auto_pan_off_turns_it_on_once_and_the_users_later_choice_holds() {
        let dir = crate::test_ref::scratch("auto-pan-once");
        write_auto_pan(&dir, false, 32);
        assert!(!saved_auto_pan(&dir), "0.2.0 wrote auto_pan false");
        turn_on_auto_pan_once(&dir);
        assert!(saved_auto_pan(&dir), "the first start turns it on");
        let mut common = new_common_settings();
        common.load_from_file(Some(&dir)).unwrap();
        assert_eq!(common.values.appearance_toolbar_icon_size, 32, "no other value of kicad_common.json changes");
        assert!(!std::fs::read_to_string(dir.join("kicad_common.json")).unwrap().contains("auto_pan_on"), "the marker is not in a file KiCad reads");
        write_auto_pan(&dir, false, 32);
        turn_on_auto_pan_once(&dir);
        assert!(!saved_auto_pan(&dir), "a user who turned it off again keeps it off");
    }
}
