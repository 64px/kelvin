use std::collections::HashSet;

use kelvin_engine::core::{Call, DocId};
use kelvin_engine::sch::screen::SchItem;
use kelvin_engine::sch::wires::symbol_pins;
use serde_json::json;

use super::failure::Fix;
use crate::shell::feedback::Kind;
use crate::shell::{State, View};

const TITLE: &str = "Simulator";

pub(super) fn reference_of(s: &State, owner: &str) -> Option<String> {
    let stripped = owner.chars().next().map(|first| &owner[first.len_utf8()..]);
    s.doc.components.iter().find(|component| !component.symbols.is_empty() && (component.reference == owner || Some(component.reference.as_str()) == stripped)).map(|component| component.reference.clone())
}

pub(super) fn ground_target(s: &State) -> Option<(String, [i64; 2])> {
    let design = s.engine.as_ref()?.design();
    let schematic = design.schematic.as_ref()?;
    let source = s.doc.components.iter().find(|component| component.reference.starts_with('V') && !component.symbols.is_empty())?.symbols[0].id;
    schematic.screens.iter().enumerate().find_map(|(index, entry)| {
        entry.screen.items.iter().find_map(|item| match item {
            SchItem::Symbol(symbol) if symbol.uuid == source => {
                let pins = symbol_pins(symbol, entry.screen.lib_symbols.get(&symbol.sch_symbol_library_name()));
                let pin = pins.iter().find(|pin| pin.number == "2").or(pins.last())?;
                Some((design.name(DocId::Screen(index)), [i64::from(pin.position.x) * 100, i64::from(pin.position.y) * 100]))
            }
            _ => None,
        })
    })
}

impl State {
    pub(crate) fn simulator_apply_fix(&mut self, fix: &Fix) {
        match fix {
            Fix::ShowSymbol(reference) => {
                self.simulator_reveal(reference);
            }
            Fix::ChooseModel(reference) => {
                if self.simulator_reveal(reference) {
                    self.open_sim_model_dialog();
                }
            }
            Fix::AddGround => self.simulator_add_ground(),
        }
    }

    fn simulator_reveal(&mut self, reference: &str) -> bool {
        let Some(first) = self.doc.components.iter().find(|component| component.reference == reference).and_then(|component| component.symbols.first().cloned()) else {
            self.say(Kind::Refusal { near: None }, TITLE, format!("{reference} is no longer in the schematic."));
            return false;
        };
        self.simulator_expand(false);
        self.set_view(View::Schematic);
        if self.sheets.as_ref().is_some_and(|sheets| sheets.current != first.sheet) {
            self.go_to_sheet(first.sheet);
        }
        self.set_selection(HashSet::from([first.id]));
        self.zoom_to_selection(true);
        true
    }

    fn simulator_add_ground(&mut self) {
        let Some((document, at)) = ground_target(self) else {
            return self.say(Kind::Refusal { near: None }, TITLE, "No voltage source was found to connect a ground to.");
        };
        let call = Call { command: "symbol.place".into(), args: json!({ "document": document, "lib_id": "power:GND", "at": at }) };
        self.engine_send_checked(
            vec![call],
            |s| {
                s.say(Kind::HiddenEdit { undo: true }, "Ground added", "A GND symbol is on the minus pin of the first voltage source. Undo removes it.");
                s.simulator_run();
            },
            |s, error| s.say(Kind::Refusal { near: None }, "Ground not added", error),
        );
    }
}
