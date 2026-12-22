use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::{Value, json};

use crate::fab::stitch::{self, Along, Request, Setting};
use crate::pcb::board::Board;
use crate::pcb::layer::Lset;
use crate::pcb::track::{BoardTrack, Via};

use super::args::{ArgDef, ArgKind, Args};
use super::commands::{CommandDef, merge_filled};
use super::commit::Commit;
use super::design::{DocId, Item};
use super::pcb_item::BoardItem;
use super::CommandError;

pub(super) const STITCH_VIAS: CommandDef = CommandDef {
    name: "board.stitch_vias",
    effects: &[],
    title: "Add stitching vias",
    description: "Places free through vias for a net at an even spacing along the board edge or along a copper zone's \
                  outline, in one undo step. A via is placed only where the net has zone copper outline on two or more \
                  layers. Places that would break a clearance, hole, keepout or edge rule are skipped: the board is \
                  checked with the full DRC and refilled zones, and a via behind a new violation is taken out again. \
                  Zones are refilled. The output counts the places tried, skipped and filled, the violations \
                  before and after (equal or fewer: no placed via broke a rule), how many placed vias the filled zones \
                  of the net reach on each layer (connected), and the vias reached on fewer than two layers (isolated). removed_for counts, by DRC rule, the violations that took vias out. After 8 rounds that still find a new violation, nothing is placed and gave_up is true.",
    args: &[
        ArgDef::new("net", ArgKind::Text, "The net name. Required when along is edge. When along is zone, it narrows the zones to choose from and may be left out if zone names one or the board has one copper zone."),
        ArgDef::new("along", ArgKind::Text, "Where the vias go.").values(&["edge", "zone"]).default("\"edge\""),
        ArgDef::new("zone", ArgKind::Id, "The copper zone to follow when along is zone. Left out, the only copper zone (of net, if given); several are refused."),
        ArgDef::new("spacing", ArgKind::Integer, "The distance from one via to the next in nanometres, 2000000 when not given."),
        ArgDef::new("offset", ArgKind::Integer, "How far inside the edge or zone outline the via centres lie, in nanometres. When not given: the copper to edge clearance (along the edge only) plus half the via plus 0.25 mm."),
        ArgDef::new("diameter", ArgKind::Integer, "The via diameter in nanometres, given with drill. When not given: the via size of the net's class if it meets the board's minimum via diameter, annular width and drill, else the first predefined via size that does, else the class size raised to them."),
        ArgDef::new("drill", ArgKind::Integer, "The drill diameter in nanometres, given with diameter. Left out with diameter, the via size is chosen as diameter describes."),
        ArgDef::new("fill_gaps", ArgKind::Bool, "Where a place is blocked, try spots up to 1 mm nearer to or further from the edge and between the places, keeping 0.8 of the spacing, so that no gap that has room is left. Left out, false."),
        ArgDef::new("keep_away", ArgKind::Json, "Nets that the vias stay further from than the design rules ask, such as [{\"net\":\"RF_ANT\",\"distance\":560000}]. distance is in nanometres, from the edge of the via to the copper of that net on any layer: tracks, pads, vias, filled zones and copper shapes. Left out, only the design rules count."),
    ],
    kicad_actions: &[],
    run: stitch_vias,
};

fn length(args: &Args, name: &str) -> Result<Option<i32>, CommandError> {
    args.opt_int(name)
        .map(|value| i32::try_from(value).ok().filter(|value| *value >= 0).ok_or_else(|| CommandError::argument(name, format!("{value} is out of range"))))
        .transpose()
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct KeepAway {
    net: String,
    distance: i32,
}

fn keep_away(board: &Board, args: &Args, own: i32) -> Result<Vec<(i32, i32)>, CommandError> {
    let invalid = |message: String| CommandError::argument("keep_away", message);
    let Some(given) = args.opt_json("keep_away").filter(|given| !given.is_null()) else { return Ok(Vec::new()) };
    let rows: Vec<KeepAway> = serde_json::from_value(given.clone()).map_err(|error| invalid(error.to_string()))?;
    rows.into_iter()
        .map(|KeepAway { net: name, distance }| {
            let net = stitch::net_code(board, &name).map_err(|error| invalid(error.to_string()))?;
            if net == own {
                return Err(invalid(format!("{name:?} is the net of the vias")));
            }
            if distance < 0 {
                return Err(invalid(format!("the distance to {name:?} is below zero")));
            }
            Ok((net, distance))
        })
        .collect()
}

fn connections(board: &Board, net: i32, vias: &[Via]) -> (Value, Value) {
    let zones: Vec<_> = board.zones.iter().filter(|zone| !zone.is_rule_area && zone.net == net).collect();
    let mut counted: BTreeMap<String, usize> = BTreeMap::new();
    let mut reached = vec![0usize; vias.len()];
    for layer in zones.iter().fold(Lset::EMPTY, |all, zone| all.or(zone.layers)).copper_only().seq() {
        let count = counted.entry(layer.standard_name()).or_default();
        for (via, layers) in vias.iter().zip(&mut reached) {
            if zones.iter().any(|zone| zone.layers.contains(layer) && zone.hit_test_filled_area(layer, via.pos, 0)) {
                *count += 1;
                *layers += 1;
            }
        }
    }
    let alone: Vec<[f64; 2]> = vias.iter().zip(&reached).filter(|(_, layers)| **layers < 2).take(10).map(|(via, _)| [f64::from(via.pos.x) / 1e6, f64::from(via.pos.y) / 1e6]).collect();
    (json!(counted), json!(alone))
}

fn stitch_vias(commit: &mut Commit, args: &Args) -> Result<(), CommandError> {
    let size = match (length(args, "diameter")?, length(args, "drill")?) {
        (Some(diameter), Some(drill)) => Some((diameter, drill)),
        (None, None) => None,
        (Some(_), None) => return Err(CommandError::argument("drill", "give the drill with the diameter".to_string())),
        (None, Some(_)) => return Err(CommandError::argument("diameter", "give the diameter with the drill".to_string())),
    };
    let spacing = length(args, "spacing")?.unwrap_or(stitch::DEFAULT_SPACING);
    let offset = length(args, "offset")?;
    let refused = |error: crate::fab::FabError| CommandError::Refused(error.to_string());
    let design = commit.design();
    let Some((path, board)) = &design.board else {
        return Err(CommandError::Refused("the project has no board".to_string()));
    };
    let (net, along) = if args.text("along") == "zone" {
        let (net, zone) = stitch::zone_for(board, args.opt_text("net"), args.opt_id("zone")).map_err(refused)?;
        (net, Along::Zone(zone))
    } else {
        let name = args.opt_text("net").ok_or_else(|| CommandError::argument("net", "name the net of the vias".to_string()))?;
        (stitch::net_code(board, name).map_err(refused)?, Along::Edge)
    };
    let keep_away = keep_away(board, args, net)?;
    let rules_file = design.drc_rules_file().map(|file| file.to_string_lossy().into_owned()).unwrap_or_default();
    let setting = Setting { path, project: commit.project_file().ok(), rules: design.drc_rules.as_deref(), rules_file: &rules_file, teardrops: !design.keep_nets_on_commit };
    let stitched = stitch::stitch(board, &setting, &Request { net, along, spacing, offset, size, fill_gaps: args.opt_bool("fill_gaps").unwrap_or(false), keep_away }).map_err(refused)?;
    let mut report = json!({
        "net": board.net_name(net),
        "diameter": stitched.diameter,
        "drill": stitched.drill,
        "spacing": spacing,
        "offset": stitched.offset,
        "places_tried": stitched.counts.candidates,
        "skipped_without_room": stitched.counts.no_room,
        "removed_by_drc": stitched.counts.removed_by_drc,
        "placed": stitched.vias.len(),
        "drc_rounds": stitched.counts.rounds,
        "gave_up": stitched.counts.gave_up,
        "violations_before": stitched.counts.violations_before,
        "violations_after": stitched.counts.violations_after,
    });
    if !stitched.counts.removed_for.is_empty() {
        report["removed_for"] = json!(stitched.counts.removed_for);
    }
    if !stitched.refused.is_empty() {
        report["warnings"] = stitched.refused.iter().map(|&zone| crate::pcb::zone_fill::refused_zone_warning(zone)).collect::<Vec<_>>().into();
    }
    if stitched.vias.is_empty() {
        let counts = &stitched.counts;
        let why = if counts.gave_up {
            format!("gave up after {} rounds: a new violation kept taking vias out", counts.rounds)
        } else if !counts.removed_for.is_empty() {
            format!("every candidate via was taken out by DRC ({})", counts.removed_for.keys().copied().collect::<Vec<_>>().join(", "))
        } else if counts.candidates == 0 {
            "no place along the edge or zone outline had room for a via".to_string()
        } else {
            format!("no via fit: {} places tried, {} without room, {} removed by DRC", counts.candidates, counts.no_room, counts.removed_by_drc)
        };
        report["left"] = json!([{ "what": format!("stitching vias on {}", board.net_name(net)), "why": why, "fix": "try fill_gaps: true or a larger spacing" }]);
    }
    if let Some(filled) = &stitched.filled {
        let (connected, isolated) = connections(filled, net, &stitched.vias);
        report["connected"] = connected;
        report["isolated"] = isolated;
        merge_filled(commit, filled)?;
        for via in stitched.vias {
            commit.add(DocId::Board, Item::Board(BoardItem::Track(BoardTrack::Via(via))))?;
        }
    }
    commit.output(report);
    Ok(())
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use crate::pcb::layer::F_CU;
    use crate::pcb::track::{BoardTrack, Via};

    use super::super::pcb_tests::{PAD, board, call, footprint};
    use super::super::{DocId, Engine};

    fn stitched_board() -> Engine {
        let mut engine = board("stitch", "");
        let zone = "(zone (net \"GND\") (layers \"F.Cu\" \"B.Cu\") (uuid \"dddddddd-0000-4000-8000-000000000001\") (hatch edge 0.5) \
                    (connect_pads (clearance 0.2)) (min_thickness 0.2) (filled_areas_thickness no) (fill (thermal_gap 0.3) (thermal_bridge_width 0.3)) \
                    (polygon (pts (xy 0 0) (xy 20 0) (xy 20 10) (xy 0 10))))";
        let edge = "(gr_rect (start 0 0) (end 20 10) (stroke (width 0.1) (type default)) (fill no) (layer \"Edge.Cuts\") (uuid \"dddddddd-0000-4000-8000-000000000002\"))";
        let track = "(segment (start 1 1.1) (end 19 1.1) (width 0.2) (layer \"F.Cu\") (net \"SIG\") (uuid \"dddddddd-0000-4000-8000-000000000003\"))";
        let calls: Vec<_> = [edge, zone, track].iter().map(|text| call("item.add", json!({ "document": "b.kicad_pcb", "text": text }))).collect();
        engine.apply_batch(&calls).unwrap();
        engine
    }

    fn vias(engine: &Engine) -> Vec<Via> {
        engine.design().pcb().tracks.iter().filter_map(|item| match item {
            BoardTrack::Via(via) => Some(via.clone()),
            BoardTrack::Track(_) => None,
        }).collect()
    }

    #[test]
    fn stitching_keeps_clear_of_other_nets_and_undoes_in_one_step() {
        let mut engine = stitched_board();
        let before = engine.design().render(DocId::Board);
        let applied = engine.apply_batch(&[call("board.stitch_vias", json!({ "net": "GND" }))]).unwrap();
        let report = &applied.output[0];
        let vias = vias(&engine);
        assert!(vias.len() > 10, "{report}");
        assert_eq!(report["placed"], vias.len(), "{report}");
        assert!(vias.iter().all(|via| via.is_free && engine.design().pcb().net_name(via.net) == "GND"));
        let radius = report["diameter"].as_i64().unwrap() as i32 / 2;
        assert!(vias.iter().all(|via| (via.pos.y - 1_100_000).abs() >= radius + 100_000 + 200_000 || via.pos.x < 1_000_000 || via.pos.x > 19_000_000), "{report}");
        assert_eq!(report["violations_after"], report["violations_before"], "{report}");
        engine.undo().unwrap();
        assert_eq!(engine.design().render(DocId::Board), before);
    }

    #[test]
    fn stitching_that_places_no_via_says_so_in_left() {
        let mut engine = stitched_board();
        let applied = engine.apply_batch(&[call("board.stitch_vias", json!({ "net": "GND", "offset": 20_000_000 }))]).unwrap();
        let report = &applied.output[0];
        assert_eq!(report["placed"], 0, "{report}");
        assert_eq!(report["left"][0]["what"], "stitching vias on GND", "{report}");
        assert!(report["left"][0]["why"].as_str().unwrap().contains("room"), "{report}");
        assert!(report["left"][0]["fix"].as_str().unwrap().starts_with("try fill_gaps"), "{report}");
    }

    #[test]
    fn keep_away_measures_from_the_via_edge_to_the_track_the_pad_and_the_filled_zone_of_the_net_on_every_layer() {
        let track = "(segment (start 10 0.9) (end 10 9.1) (width 0.4) (layer \"B.Cu\") (net \"RF\") (uuid \"dddddddd-0000-4000-8000-000000000004\"))";
        let zone = "(zone (net \"RF\") (layer \"F.Cu\") (uuid \"dddddddd-0000-4000-8000-000000000005\") (hatch edge 0.5) (priority 1) (connect_pads (clearance 0.2)) (min_thickness 0.2) \
                    (fill (thermal_gap 0.3) (thermal_bridge_width 0.3)) (polygon (pts (xy 15 6) (xy 18 6) (xy 18 9.5) (xy 15 9.5))))";
        let pad = footprint(&format!("(pad \"1\" smd circle (at -7 -2) (size 1 1) (layers \"F.Cu\") (net \"RF\") (uuid \"{PAD}\")) \
                    (pad \"2\" smd circle (at 6.5 -2.25) (size 1 1) (layers \"F.Cu\") (net \"RF\") (uuid \"dddddddd-0000-4000-8000-000000000006\"))"));
        let distance = 1_500_000;
        for along in ["edge", "zone"] {
            let nearest = |keep_away: Value| {
                let mut engine = stitched_board();
                let calls: Vec<_> = [track, zone, &pad].iter().map(|text| call("item.add", json!({ "document": "b.kicad_pcb", "text": text }))).collect();
                engine.apply_batch(&calls).unwrap();
                let applied = engine.apply_batch(&[call("board.stitch_vias", json!({ "net": "GND", "along": along, "offset": 1_500_000, "spacing": 1_000_000, "keep_away": keep_away }))]).unwrap();
                let report = &applied.output[0];
                assert!(report["violations_after"].as_u64() <= report["violations_before"].as_u64(), "{report}");
                let radius = report["diameter"].as_f64().unwrap() / 2.0;
                let board = engine.design().pcb();
                let fill = board.zones.iter().find(|zone| board.net_name(zone.net) == "RF").unwrap().fill_poly_set(F_CU);
                assert!(fill.outline_count() > 0, "the RF zone is not filled: {report}");
                let mut nearest = [f64::MAX; 3];
                for via in vias(&engine) {
                    let to_track = f64::from((via.pos.x - 10_000_000).abs()) - 200_000.0;
                    let to_pad = f64::from(via.pos.x - 3_000_000).hypot(f64::from(via.pos.y - 8_000_000)) - 500_000.0;
                    let to_fill = (fill.squared_distance(via.pos, false) as f64).sqrt();
                    for (least, found) in nearest.iter_mut().zip([to_track, to_pad, to_fill]) {
                        *least = least.min(found - radius);
                    }
                }
                nearest
            };
            let (free, kept) = (nearest(json!(null)), nearest(json!([{ "net": "RF", "distance": distance }])));
            let distance = f64::from(distance);
            assert!(free.iter().all(|&found| found < 0.8 * distance), "{along}: {free:?}");
            assert!(kept.iter().all(|&found| found >= distance - 2.0 && found < 2.0 * distance), "{along}: {kept:?}");
        }
    }

    #[test]
    fn keep_away_refuses_a_net_the_board_does_not_have_and_the_net_of_the_vias() {
        let mut engine = stitched_board();
        for (row, said) in [
            (json!({ "net": "NOPE", "distance": 1 }), "the board has no net \"NOPE\""),
            (json!({ "net": "GND", "distance": 1 }), "is the net of the vias"),
            (json!({ "net": "SIG", "distance": -1 }), "below zero"),
            (json!({ "net": "SIG", "distance_mm": 1 }), "distance_mm"),
        ] {
            let error = engine.apply_batch(&[call("board.stitch_vias", json!({ "net": "GND", "keep_away": [row] }))]).unwrap_err().error.to_string();
            assert!(error.contains("keep_away") && error.contains(said), "{error}");
        }
    }

    #[test]
    fn a_net_poured_on_one_layer_is_refused() {
        let mut engine = stitched_board();
        let error = engine.apply_batch(&[call("board.stitch_vias", json!({ "net": "SIG" }))]).unwrap_err();
        assert!(error.error.to_string().contains("fewer than two layers"), "{}", error.error);
    }
}
