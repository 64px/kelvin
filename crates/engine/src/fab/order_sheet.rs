use crate::pcb::board::Board;
use crate::pcb::board_stackup::board_stackup;
use crate::pcb::layer::{copper_stack, F_CU};
use crate::pcb::pad::PadAttrib;
use crate::pcb::setup::is_prm_specified;
use crate::pcb::track::BoardTrack;

use super::checks::{millimetres, outline};
use super::house::{ounces, Copper, House};

fn smallest_clearance(board: &Board) -> Option<i32> {
    let mut values = Vec::new();
    if let Some(loaded) = &board.legacy.loaded_net_settings {
        values.push(loaded.default_net_class.clearance.get());
        values.extend(loaded.net_classes.values().map(|class| class.clearance.get()));
    }
    values.push(board.legacy.default_net_class.clearance.unwrap_or(0));
    values.extend(board.legacy.net_classes.iter().map(|class| class.values.clearance.unwrap_or(0)));
    values.push(board.legacy.min_clearance.unwrap_or(0));
    values.into_iter().filter(|value| *value > 0).min()
}

pub fn order_sheet(house: House, board: &Board) -> Vec<(&'static str, String)> {
    let stackup = board_stackup(board);
    let copper = Copper::of(board);
    let size = outline(board);
    let size_text = if size.width <= 0 || size.height <= 0 { "not set".to_string() } else { format!("{} x {} mm", millimetres(size.width), millimetres(size.height)) };
    let thickness_text = if board.design.board_thickness <= 0 {
        "not set".to_string()
    } else {
        let thickness = f64::from(board.design.board_thickness) / 1e6;
        let nearest = house.thicknesses_mm().iter().copied().reduce(|best, offered| if (offered - thickness).abs() < (best - thickness).abs() { offered } else { best });
        let base = format!("{} mm", millimetres(board.design.board_thickness));
        match nearest {
            Some(offered) if (offered - thickness).abs() >= 0.02 => format!("{base} (not offered; nearest {} mm)", millimetres((offered * 1e6).round() as i32)),
            _ => base,
        }
    };
    let weight = |thickness: i32| (ounces(thickness) * 10.0).round() / 10.0;
    let copper_text = if copper.layers > 2 { format!("{} oz outer, {} oz inner", weight(copper.outer), weight(copper.inner)) } else { format!("{} oz", weight(copper.outer)) };
    let finish_text = if is_prm_specified(&stackup.finish_type) { stackup.finish_type.clone() } else { "not set".to_string() };
    let (mut track_min, mut drill_min, mut via_pair) = (None::<i32>, None::<i32>, None::<(i32, i32)>);
    let lower = |slot: &mut Option<i32>, value: i32| *slot = Some(slot.map_or(value, |old: i32| old.min(value)));
    for item in board.tracks.iter() {
        match item {
            BoardTrack::Track(segment) if segment.layer.is_copper() => lower(&mut track_min, segment.width),
            BoardTrack::Track(_) => {}
            BoardTrack::Via(via) => {
                let drill = via.padstack.drill.size.x;
                if drill > 0 {
                    lower(&mut drill_min, drill);
                    let diameter = copper_stack(board.copper_layer_count).into_iter().filter(|layer| via.is_on_layer(*layer, board)).map(|layer| via.width(layer)).min().unwrap_or_else(|| via.width(F_CU));
                    let pair = (diameter, drill);
                    via_pair = Some(via_pair.map_or(pair, |old| if pair < old { pair } else { old }));
                }
            }
        }
    }
    for pad in board.footprints.iter().flat_map(|footprint| &footprint.pads) {
        let drill = pad.padstack.drill.size;
        if drill.x <= 0 {
            continue;
        }
        lower(&mut drill_min, if drill.y > 0 { drill.x.min(drill.y) } else { drill.x });
    }
    let clearance_min = smallest_clearance(board);
    let track_space_text = match (track_min, clearance_min) {
        (Some(track), Some(space)) => format!("{} / {} mm", millimetres(track), millimetres(space)),
        (Some(track), None) => format!("{} mm / not set", millimetres(track)),
        (None, Some(space)) => format!("not set / {} mm", millimetres(space)),
        (None, None) => "not set".to_string(),
    };
    let drill_text = drill_min.map_or_else(|| "not set".to_string(), |drill| format!("{} mm", millimetres(drill)));
    let via_text = via_pair.map_or_else(|| "not set".to_string(), |(diameter, drill)| format!("{} / {} mm", millimetres(diameter), millimetres(drill)));
    let has_bom = board.footprints.iter().any(|footprint| {
        !footprint.excluded_from_bom_for_variant(&board.current_variant) && !footprint.dnp_for_variant(&board.current_variant) && !footprint.value().eq_ignore_ascii_case("dnp") && footprint.pads.iter().any(|pad| pad.attribute != PadAttrib::Npth)
    });
    vec![
        ("Layers", board.copper_layer_count.to_string()),
        ("Board size", size_text),
        ("Board thickness", thickness_text),
        ("Copper weight", copper_text),
        ("Surface finish", finish_text),
        ("Impedance control", if stackup.has_dielectric_constrains { "yes" } else { "no" }.to_string()),
        ("Minimum track / space", track_space_text),
        ("Smallest drill", drill_text),
        ("Minimum via", via_text),
        ("Panel", "single".to_string()),
        ("Assembly", if house.assembles() && has_bom { "yes" } else { "no" }.to_string()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn value(board: &Board, label: &str) -> String {
        order_sheet(House::Jlcpcb, board).into_iter().find(|(found, _)| *found == label).map(|(_, text)| text).unwrap_or_else(|| panic!("no {label} line"))
    }

    #[test]
    fn an_unset_finish_reads_not_set() {
        let (_, mut board) = super::super::house_rules::tests::board("order-finish", None, &[]);
        board.design.stackup.finish_type = String::new();
        board.design.has_stackup = true;
        assert_eq!(value(&board, "Surface finish"), "not set");
    }

    #[test]
    fn thickness_off_the_offered_list_names_the_nearest() {
        let (_, mut board) = super::super::house_rules::tests::board("order-thickness", None, &[]);
        board.design.board_thickness = 1_500_000;
        assert_eq!(value(&board, "Board thickness"), "1.5 mm (not offered; nearest 1.6 mm)");
    }
}
