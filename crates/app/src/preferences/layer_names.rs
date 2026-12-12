// Port of KiCad 10.0.8 pcbnew/dialogs/panel_fp_user_layer_names.cpp (the User Layer Names page of the footprint editor: the map design_settings.default_footprint_layer_names).

use std::collections::BTreeMap;

use kelvin_engine::pcb::layer::{Lset, PcbLayerId};
use rune::TextEdit;
use serde_json::Value;

use super::pages::File;
use super::{Preferences, panel};
use crate::shell::State;

pub const PATH: &str = "design_settings.default_footprint_layer_names";

pub fn user_layers() -> Vec<PcbLayerId> {
    Lset::user_defined_layers().ui_order()
}

fn layer_of(text: &str) -> Option<PcbLayerId> {
    let text = text.trim();
    let number = text.strip_prefix("User.").unwrap_or(text);
    let layer = PcbLayerId::name_to_layer(&format!("User.{}", number.trim().parse::<u32>().ok()?))?;
    user_layers().contains(&layer).then_some(layer)
}

impl Preferences {
    pub fn layer_names(&self) -> BTreeMap<String, String> {
        let Some(Value::Object(map)) = self.json(File::FootprintEditor, PATH) else { return BTreeMap::new() };
        map.iter()
            .filter_map(|(key, name)| Some((key.clone(), name.as_str()?.to_owned())))
            .filter(|(key, _)| layer_of(key).is_some())
            .collect()
    }

    fn store_layer_names(&mut self, names: &BTreeMap<String, String>) {
        let map = names.iter().map(|(key, name)| (key.clone(), Value::from(name.clone()))).collect();
        self.put(File::FootprintEditor, PATH, Value::Object(map));
    }

    pub fn layer_name_edits(&self) -> Vec<(PcbLayerId, TextEdit)> {
        let names = self.layer_names();
        user_layers().into_iter().map(|layer| (layer, TextEdit::new(names.get(&layer.name()).map_or("", String::as_str)))).collect()
    }
}

impl State {
    pub fn layer_name_edited(&mut self, index: usize) {
        let preferences = panel(self);
        let Some((layer, edit)) = preferences.layer_name_edits.get(index) else { return };
        let (layer, name) = (*layer, edit.text.trim().to_owned());
        let mut names = preferences.layer_names();
        names.remove(&layer.name());
        if name.is_empty() {
            preferences.layer_name_error = None;
            preferences.store_layer_names(&names);
            return;
        }
        if names.values().any(|other| *other == name) {
            preferences.layer_name_error = Some(format!("Layer name {name} already in use."));
            return;
        }
        preferences.layer_name_error = None;
        names.insert(layer.name(), name);
        preferences.store_layer_names(&names);
    }
}
