use std::collections::HashSet;

use kelvin_engine::core::{Applied, Call, Engine};
use kelvin_engine::geom::V2;
use kelvin_engine::pcb::track::BoardTrack;
use kelvin_engine::sch::common::unescape_string;
use serde_json::{Value, json};

use crate::error::Failure;

pub const SUGAR: [(&str, &str, &str); 3] = [
    ("board.add_track", "net", "Also takes: net (checked: the track must start on that net)"),
    ("board.route", "waypoints", "Also takes: waypoints [[x,y],...] in nm: straight board.add_track segments through them, with no router, shove or clearance search"),
    ("symbol.assign_footprints", "assignments", "Also takes: assignments as a map {\"R1\": \"Lib:Name\"}"),
];

pub(crate) fn text_for(command: &str) -> Option<String> {
    let lines: Vec<&str> = SUGAR.iter().filter(|(name, _, _)| *name == command).map(|(_, _, text)| *text).collect();
    (!lines.is_empty()).then(|| lines.join("; "))
}

pub(crate) fn rewrite(calls: &mut [Call]) -> Vec<Option<String>> {
    let mut asked = Vec::with_capacity(calls.len());
    for call in calls.iter_mut() {
        let mut net = None;
        if let Some(args) = call.args.as_object_mut() {
            if call.command == "board.add_track"
                && let Some(Value::String(want)) = args.get("net").cloned().filter(|value| value.is_string())
            {
                args.remove("net");
                net = Some(want);
            }
            if call.command == "symbol.assign_footprints"
                && let Some(Value::Object(map)) = args.get("assignments").cloned()
            {
                let mut entries: Vec<(String, Value)> = map.into_iter().collect();
                entries.sort_by(|left, right| left.0.cmp(&right.0));
                args.insert(
                    "assignments".to_owned(),
                    Value::Array(entries.into_iter().map(|(reference, footprint)| json!({ "reference": reference, "footprint": footprint })).collect()),
                );
            }
        }
        asked.push(net);
    }
    asked
}

pub(crate) fn expand_routes(calls: &mut Vec<Call>, asked: &mut Vec<Option<String>>) -> Result<(), Failure> {
    let old_calls = std::mem::take(calls);
    let old_asked = std::mem::take(asked);
    let mut done_calls = Vec::with_capacity(old_calls.len());
    let mut done_asked = Vec::with_capacity(old_asked.len());
    for (index, (mut call, net)) in old_calls.into_iter().zip(old_asked).enumerate() {
        let waypoints = call.args.get("waypoints").cloned();
        let plain_route = call.command == "board.route" && call.args.is_object();
        if !plain_route || waypoints.is_none() {
            done_calls.push(call);
            done_asked.push(net);
            continue;
        }
        let target = format!("calls[{index}] board.route waypoints");
        let Some(Value::Array(points)) = waypoints else {
            return Err(Failure::new("bad arguments", target, "waypoints is not a list of [x, y] points", "pass waypoints: [[x, y], ...] in nanometres, or leave it out"));
        };
        let args = call.args.as_object_mut().expect("a route call has object arguments");
        let from = args.remove("from").unwrap_or(Value::Null);
        let to = args.remove("to").unwrap_or(Value::Null);
        let layer = args.remove("layer").unwrap_or_else(|| json!("F.Cu"));
        let width = args.remove("width");
        args.remove("waypoints");
        args.remove("net");
        args.remove("mode");
        let chain: Vec<Value> = std::iter::once(from).chain(points).chain(std::iter::once(to)).collect();
        for pair in chain.windows(2) {
            let mut segment = serde_json::Map::new();
            segment.insert("layer".to_owned(), layer.clone());
            segment.insert("start".to_owned(), pair[0].clone());
            segment.insert("end".to_owned(), pair[1].clone());
            if let Some(width) = &width {
                segment.insert("width".to_owned(), width.clone());
            }
            done_calls.push(Call { command: "board.add_track".to_owned(), args: Value::Object(segment) });
            done_asked.push(None);
        }
    }
    *calls = done_calls;
    *asked = done_asked;
    Ok(())
}

fn point_at(value: &Value) -> Option<V2> {
    let pair = value.as_array()?;
    let number = |index: usize| -> Option<i64> { pair.get(index).and_then(Value::as_i64).or_else(|| pair.get(index).and_then(Value::as_f64).map(|float| float as i64)) };
    Some(V2::new(i32::try_from(number(0)?).ok()?, i32::try_from(number(1)?).ok()?))
}

pub(crate) fn check_nets(engine: &Engine, resolved: &[Call], asked: &[Option<String>], applied: &Applied) -> Result<(), Failure> {
    let Some((_, board)) = engine.design().board.as_ref() else { return Ok(()) };
    let added: HashSet<&str> = applied.diff.added.iter().map(|change| change.id.as_str()).collect();
    let placed: Vec<&kelvin_engine::pcb::track::Track> = board
        .tracks
        .iter()
        .filter_map(|track| match track {
            BoardTrack::Track(segment) if added.contains(segment.uuid.to_string().as_str()) => Some(segment),
            _ => None,
        })
        .collect();
    for (index, (call, want)) in resolved.iter().zip(asked.iter()).enumerate() {
        let Some(want) = want else { continue };
        let target = format!("calls[{index}] board.add_track");
        let hint = format!("start the track on a pad, via or track of {want}, or leave net out");
        let start = call.args.get("start").and_then(point_at);
        let segment = start.and_then(|at| placed.iter().find(|segment| segment.start == at));
        let Some(segment) = segment else {
            return Err(Failure::new("wrong net", target, format!("no track was added at the start point, so it cannot be on net {want}"), hint));
        };
        let raw = board.net_name(segment.net);
        let shown = unescape_string(raw);
        if want.as_str() != raw && want.as_str() != shown.as_str() {
            let actual = if shown.is_empty() { "no-net".to_owned() } else { shown };
            return Err(Failure::new("wrong net", target, format!("the track starts on net {actual}, not {want}"), hint));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn assign_footprints_takes_a_map() {
        let mut calls = vec![Call { command: "symbol.assign_footprints".to_owned(), args: json!({ "assignments": { "R1": "Lib:R", "C1": "Lib:C" } }) }];
        let asked = rewrite(&mut calls);
        assert_eq!(asked, vec![None]);
        assert_eq!(calls[0].args, json!({ "assignments": [{ "reference": "C1", "footprint": "Lib:C" }, { "reference": "R1", "footprint": "Lib:R" }] }));
    }

    #[test]
    fn add_track_net_is_taken_out_and_asked_for_later() {
        let mut calls = vec![Call { command: "board.add_track".to_owned(), args: json!({ "layer": "F.Cu", "start": [0, 0], "end": [1, 1], "net": "VCC" }) }];
        let asked = rewrite(&mut calls);
        assert_eq!(asked, vec![Some("VCC".to_owned())]);
        assert!(calls[0].args.get("net").is_none());
    }

    #[test]
    fn route_waypoints_become_straight_segments() {
        let mut calls = vec![Call { command: "board.route".to_owned(), args: json!({ "from": [0, 0], "to": [3, 3], "waypoints": [[1, 1], [2, 2]], "layer": "B.Cu", "width": 250000 }) }];
        let mut asked = vec![None];
        expand_routes(&mut calls, &mut asked).unwrap();
        assert_eq!(asked.len(), 3);
        assert!(calls.iter().all(|call| call.command == "board.add_track"));
        assert_eq!(calls[0].args, json!({ "layer": "B.Cu", "start": [0, 0], "end": [1, 1], "width": 250000 }));
        assert_eq!(calls[2].args, json!({ "layer": "B.Cu", "start": [2, 2], "end": [3, 3], "width": 250000 }));
    }
}
