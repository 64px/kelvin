use kelvin_engine::core::Call;
use kelvin_engine::core::footprint_defaults;
use kelvin_engine::kiid::Kiid;
use kelvin_engine::sch::field::FieldId;
use kelvin_engine::sch::lib_symbol::PowerKind;
use kelvin_engine::sch::screen::SchItem;
use serde_json::json;

use super::State;
use super::feedback::Kind;
use super::keymap::Action;

pub(super) const TITLE: &str = "Use it for new parts?";

pub(crate) fn offer_for_symbol(s: &mut State, id: Kiid, footprint: &str) {
    let footprint = footprint.trim();
    if footprint.is_empty() {
        return;
    }
    let Some(lib_id) = plain_lib_id(s, id) else { return };
    offer_pair(s, &lib_id, footprint);
}

pub(crate) fn offer_batch(s: &mut State, pairs: Vec<(String, String)>) {
    let mut seen: Vec<String> = Vec::new();
    let mut queued = 0;
    for (lib_id, footprint) in pairs {
        if seen.contains(&lib_id) {
            continue;
        }
        seen.push(lib_id.clone());
        if queued >= 3 {
            break;
        }
        if is_plain(s, &lib_id) && offer_pair(s, &lib_id, &footprint) {
            queued += 1;
        }
    }
}

fn is_plain(s: &State, lib_id: &str) -> bool {
    let Some((nickname, _)) = lib_id.split_once(':') else { return false };
    nickname != "power" && plain_lib(s, lib_id).is_some()
}

fn plain_lib_id(s: &State, id: Kiid) -> Option<String> {
    let design = s.engine.as_ref()?.design();
    for doc in design.documents().into_iter().filter(|doc| matches!(doc, kelvin_engine::core::DocId::Screen(_))) {
        let screen = design.screen(doc);
        for item in &screen.items {
            let SchItem::Symbol(symbol) = item else { continue };
            if symbol.uuid != id {
                continue;
            }
            let lib_id = symbol.lib_id.format();
            if !is_plain(s, &lib_id) {
                return None;
            }
            return Some(lib_id);
        }
    }
    None
}

fn plain_lib(s: &State, lib_id: &str) -> Option<kelvin_engine::sch::LibSymbol> {
    let design = s.engine.as_ref()?.design();
    for doc in design.documents().into_iter().filter(|doc| matches!(doc, kelvin_engine::core::DocId::Screen(_))) {
        let screen = design.screen(doc);
        if let Some(lib) = screen.lib_symbols.iter().find(|(name, _)| name.as_str() == lib_id).map(|(_, lib)| lib) {
            return (lib.power == PowerKind::Normal && lib.field(FieldId::Footprint).is_none_or(|field| field.text.text.is_empty())).then(|| lib.clone());
        }
    }
    let lib = design.library_manager.symbol(lib_id).ok()?;
    (lib.power == PowerKind::Normal && lib.field(FieldId::Footprint).is_none_or(|field| field.text.text.is_empty())).then_some(lib)
}

fn offer_pair(s: &mut State, lib_id: &str, footprint: &str) -> bool {
    if footprint.is_empty() || s.ui.feedback.footprint_offered.contains(lib_id) {
        return false;
    }
    if let Some(file) = s.engine.as_ref().and_then(|engine| engine.project.as_ref()).map(|project| &project.file) {
        if footprint_defaults::lookup(file, lib_id).is_some() {
            return false;
        }
    }
    s.ui.feedback.footprint_offered.insert(lib_id.to_string());
    s.ui.feedback.footprint_offers.push((lib_id.to_string(), footprint.to_string()));
    show_next(s);
    true
}

pub(crate) fn show_next(s: &mut State) -> bool {
    if s.ui.toasts.iter().any(|toast| toast.title == TITLE) {
        return false;
    }
    s.ui.feedback.footprint_offer = None;
    let Some(pair) = s.ui.feedback.footprint_offers.first().cloned() else { return false };
    s.ui.feedback.footprint_offers.remove(0);
    s.ui.feedback.footprint_offer = Some(pair.clone());
    s.toast_with_action(TITLE, format!("New {} parts will start with {}.", pair.0, pair.1), ("Use it", Action::UseFootprintDefault));
    true
}

pub(crate) fn scene(s: &mut State) {
    s.set_view(super::View::Schematic);
    let Some(document) = super::palette::form::sheet_of(s).0 else { return };
    s.engine_call(Call { command: "symbol.place".into(), args: json!({ "document": document, "lib_id": "Device:R", "at": [50_800_000, 50_800_000], "annotate": true }) });
    let placed = s.engine.as_ref().and_then(|engine| {
        let design = engine.design();
        design.documents().into_iter().filter(|doc| matches!(doc, kelvin_engine::core::DocId::Screen(_))).find_map(|doc| {
            design.screen(doc).items.iter().find_map(|item| match item {
                SchItem::Symbol(symbol) if symbol.position == kelvin_engine::geom::V2::new(508_000, 508_000) => Some(symbol.uuid),
                _ => None,
            })
        })
    });
    if let Some(id) = placed {
        offer_for_symbol(s, id, "Resistor_SMD:R_0402_1005Metric");
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use kelvin_engine::sch::screen::SchItem;

    use super::*;

    fn opened(name: &str) -> (State, PathBuf) {
        let dir = crate::test_ref::scratch(&format!("footprint-offer-{name}"));
        crate::test_ref::copy_dir(&crate::test_ref::reference("kicad/demos/pic_programmer"), &dir);
        let mut s = State::blank();
        s.install(crate::shell::open::open(&dir.join("pic_programmer.kicad_pro"), s.look(), None).unwrap());
        s.set_view(super::super::View::Schematic);
        (s, dir)
    }

    #[test]
    fn declining_stores_nothing() {
        let (mut s, dir) = opened("decline");
        let document = super::super::palette::form::sheet_of(&s).0.expect("the sheet has a document");
        s.engine_call(Call { command: "symbol.place".into(), args: json!({ "document": document, "lib_id": "Device:R", "at": [50_800_000, 50_800_000], "annotate": true }) });
        let placed = s.engine.as_ref().unwrap().design().documents().into_iter().filter(|doc| matches!(doc, kelvin_engine::core::DocId::Screen(_))).find_map(|doc| {
            s.engine.as_ref().unwrap().design().screen(doc).items.iter().find_map(|item| match item {
                SchItem::Symbol(symbol) if symbol.position == kelvin_engine::geom::V2::new(508_000, 508_000) => Some(symbol.uuid),
                _ => None,
            })
        }).expect("the R is placed");
        offer_for_symbol(&mut s, placed, "Resistor_SMD:R_0402_1005Metric");
        assert!(s.ui.toasts.iter().any(|toast| toast.title == TITLE), "the offer shows");
        assert_eq!(s.ui.feedback.footprint_offer, Some(("Device:R".to_string(), "Resistor_SMD:R_0402_1005Metric".to_string())));
        s.ui.now += 30.0;
        super::super::feedback::poll(&mut s, s.ui.now, &mut rune::Tx::default());
        assert!(!s.ui.toasts.iter().any(|toast| toast.title == TITLE), "the toast has passed");
        let file = &s.engine.as_ref().unwrap().project.as_ref().unwrap().file;
        assert_eq!(footprint_defaults::lookup(file, "Device:R"), None, "declining stores nothing");
        offer_for_symbol(&mut s, placed, "Resistor_SMD:R_0402_1005Metric");
        assert!(!s.ui.toasts.iter().any(|toast| toast.title == TITLE), "the offer is made once");
        let _ = std::fs::remove_dir_all(dir);
    }
}

pub(crate) fn use_default(s: &mut State) {
    let Some((lib_id, footprint)) = s.ui.feedback.footprint_offer.take() else {
        s.say(Kind::Info, "No footprint offer", "Assign a footprint to a placed part first. Kelvin then offers to start new parts of that kind with it.");
        return;
    };
    let mut merged: serde_json::Map<String, serde_json::Value> = s
        .engine
        .as_ref()
        .and_then(|engine| engine.project.as_ref())
        .map(|project| footprint_defaults::defaults(&project.file))
        .unwrap_or_default()
        .into_iter()
        .map(|(key, value)| (key, json!(value)))
        .collect();
    merged.insert(lib_id.clone(), json!(footprint));
    match s.engine_apply(Call { command: "symbol.set_footprint_defaults".into(), args: json!({ "defaults": merged }) }) {
        Ok(_) => s.say(Kind::Info, "Footprint default set", format!("New {lib_id} parts will start with {footprint}.")),
        Err(error) => s.say(Kind::Refusal { near: None }, "Not done", error),
    }
    show_next(s);
}
