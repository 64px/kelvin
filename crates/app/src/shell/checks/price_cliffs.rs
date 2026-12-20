use kelvin_engine::fab::choice;
use kelvin_engine::fab::cliffs::price_cliffs;
use kelvin_engine::kiid::Kiid;
use kelvin_engine::pcb::drc::code::DrcCode;
use kelvin_engine::pcb::marker::PcbMarker;

use super::super::State;
use super::super::model::Violation;
use super::run::without_severity;

const PREFIX: &str = "Price cliff: ";
const SECOND_LINE: usize = 44;

pub(super) fn rule(code_title: &str, text: &str) -> String {
    let message = without_severity(text);
    match message.strip_prefix(PREFIX).and_then(|rest| rest.split_once(": ")) {
        Some((kind, _)) => format!("{PREFIX}{kind}"),
        None => code_title.to_owned(),
    }
}

fn shortened(item: &str) -> String {
    if item.chars().count() <= SECOND_LINE {
        return item.to_owned();
    }
    let (mut depth, mut spaces) = (0usize, Vec::new());
    for (at, letter) in item.char_indices().take_while(|(at, _)| *at <= SECOND_LINE) {
        match letter {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            ' ' if depth == 0 => spaces.push(at),
            _ => {}
        }
    }
    let ends_on_number = |at: usize| item[..at].rsplit(' ').next().is_some_and(|word| word.parse::<f64>().is_ok());
    match spaces.into_iter().rev().find(|at| !ends_on_number(*at)) {
        Some(at) => format!("{}\u{2026}", &item[..at]),
        None => item.to_owned(),
    }
}

pub(super) fn row_texts(violation: &Violation) -> Option<(String, String)> {
    let message = without_severity(&violation.message);
    let (kind, rest) = message.strip_prefix(PREFIX)?.split_once(": ")?;
    let item = rest.split_once(". ").map_or(rest, |(item, _)| item);
    Some((format!("{PREFIX}{kind}"), shortened(item)))
}

impl State {
    pub(in crate::shell) fn list_price_cliffs(&mut self) {
        let Some(engine) = self.engine.as_ref() else { return };
        let Some(house) = engine.project.as_ref().and_then(|project| choice::read(&project.file)).map(|choice| choice.house()) else { return };
        let Some((_, board)) = engine.design().board.as_ref() else { return };
        let markers: Vec<PcbMarker> = price_cliffs(house, board)
            .into_iter()
            .map(|cliff| PcbMarker {
                uuid: Kiid::random(),
                code: DrcCode::GenericWarning,
                message: format!("{}: {}. {}. To drop back to the standard price use {}", cliff.kind.title(), cliff.item, cliff.why, cliff.back),
                items: cliff.ids,
                position: cliff.at,
                layer: cliff.layer.0,
            })
            .collect();
        if !markers.is_empty() {
            self.list_injected_markers(markers);
        }
    }
}

pub(in crate::shell) fn scene(s: &mut State) {
    use kelvin_engine::core::Call;
    use kelvin_engine::fab::stackup::Preset;
    if let Some(project) = s.engine.as_mut().and_then(|engine| engine.project.as_mut()) {
        choice::write(&mut project.file, Preset::find("jlcpcb-2").expect("the JLCPCB 2 layer preset"));
    }
    let via = "(via (at 60 40) (size 0.4) (drill 0.15) (layers \"F.Cu\" \"B.Cu\") (net \"\") (uuid \"eeeeeeee-0000-4000-8000-000000000601\"))";
    s.engine_call(Call { command: "item.add".into(), args: serde_json::json!({ "document": "pic_programmer.kicad_pcb", "text": via }) });
    crate::shell::workspace::scenes::split_checks(s);
    s.ui.selected_violation = s.doc.violations.iter().find(|violation| violation.message.contains("Price cliff: small holes")).map(|violation| violation.id);
}

#[cfg(test)]
mod tests {
    use kelvin_engine::core::Call;
    use kelvin_engine::fab::choice;
    use kelvin_engine::fab::stackup::Preset;
    use kelvin_engine::kiid::Kiid;
    use serde_json::json;

    use super::super::Checker;
    use super::{row_texts, rule, shortened};

    fn small_via_markers(s: &crate::shell::State) -> Vec<(String, Vec<Kiid>)> {
        let drc = s.checks.drc.as_ref().map(|finished| &finished.markers.markers[..]).unwrap_or_default();
        drc.iter().filter(|marker| marker.node.text.contains("Price cliff: small holes")).map(|marker| (marker.node.text.clone(), marker.node.items.iter().map(|(id, _)| *id).collect())).collect()
    }

    #[test]
    fn a_cliff_row_is_titled_by_its_kind_and_its_second_line_stops_at_a_word_not_inside_a_coordinate() {
        assert_eq!(rule("Warning", "Warning: Price cliff: small holes: via at (60, 40). Why"), "Price cliff: small holes");
        assert_eq!(rule("Warning", "Warning: Something else"), "Warning");
        assert_eq!(shortened("via at (60, 40) with a 0.15 mm drill and 0.4 mm pad"), "via at (60, 40) with a 0.15 mm drill and\u{2026}");
        assert_eq!(shortened("track on F.Cu from (221.756, 99.26) to (222.36, 99.26), 0.1 mm wide"), "track on F.Cu from (221.756, 99.26) to\u{2026}");
        assert_eq!(shortened("board outline 160.02 x 99.06 mm"), "board outline 160.02 x 99.06 mm");
        let violation = crate::shell::model::Violation {
            id: 1,
            severity: crate::shell::model::Severity::Warning,
            rule: String::new(),
            message: "Warning: Price cliff: board size: board outline 160.02 x 99.06 mm. JLCPCB charges more. To drop back".to_owned(),
            items: Vec::new(),
            ids: Vec::new(),
            place: crate::shell::model::Place::Board { marker: true },
            at: Default::default(),
            sheets: Vec::new(),
        };
        assert_eq!(row_texts(&violation), Some(("Price cliff: board size".to_owned(), "board outline 160.02 x 99.06 mm".to_owned())));
    }

    #[test]
    fn a_small_via_under_the_chosen_fab_is_listed_in_checks_with_the_via_to_jump_to() {
        let (directory, mut s) = crate::shell::plot_board_tests::board_copy("price-cliff");
        let engine = s.engine.as_mut().unwrap();
        choice::write(&mut engine.project.as_mut().unwrap().file, Preset::find("jlcpcb-2").unwrap());
        s.list_price_cliffs();
        assert!(small_via_markers(&s).is_empty(), "the demo board has no small via");
        let via = "eeeeeeee-0000-4000-8000-000000000601";
        let text = format!("(via (at 60 40) (size 0.4) (drill 0.15) (layers \"F.Cu\" \"B.Cu\") (net \"\") (uuid \"{via}\"))");
        s.engine_apply(Call { command: "item.add".into(), args: json!({ "document": "pic_programmer.kicad_pcb", "text": text }) }).unwrap();
        s.list_price_cliffs();
        let listed = small_via_markers(&s);
        assert_eq!(listed.len(), 1, "{listed:?}");
        assert_eq!(listed[0].1, vec![Kiid::parse(via).unwrap()]);
        assert!(listed[0].0.contains("0.15 mm drill") && listed[0].0.contains("To drop back to the standard price"), "{}", listed[0].0);
        s.show_checker(Checker::Design);
        assert!(s.doc.violations.iter().any(|violation| violation.ids == vec![Kiid::parse(via).unwrap()]), "the row selects the via");
        let _ = std::fs::remove_dir_all(&directory);
    }
}
