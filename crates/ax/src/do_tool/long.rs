use serde_json::{Map, Value, json};

const NETS_NAMED: usize = 20;

pub(super) fn bounds(given: &Map<String, Value>) -> Result<(), String> {
    for (name, most) in [("limit", 900), ("wait", 300)] {
        if let Some(seconds) = given.get(name).filter(|value| !value.is_null()) && !seconds.as_u64().is_some_and(|seconds| (1..=most).contains(&seconds)) {
            return Err(format!("do: {name} is seconds from 1 to {most}, not {seconds}"));
        }
    }
    Ok(())
}

fn stopped_run(value: &Value) -> Option<&Value> {
    match value {
        Value::Object(fields) if fields.get("stopped").is_some_and(Value::is_string) && fields.contains_key("not_tried") => Some(value),
        Value::Object(fields) => fields.values().find_map(stopped_run),
        Value::Array(items) => items.iter().find_map(stopped_run),
        _ => None,
    }
}

fn cut_short(reply: &Value, limit: u64) -> Option<Map<String, Value>> {
    let run = stopped_run(reply)?;
    let mut out = Map::new();
    out.insert("stopped".into(), run["stopped"].clone());
    if run["stopped"] == "time_limit" {
        out.insert("limit".into(), json!(format!("this call had {limit} s; do takes limit: up to 900")));
    }
    let listed = run["not_tried"].as_array();
    let left = run["not_tried"].as_u64().or_else(|| run["not_tried_count"].as_u64()).unwrap_or(0);
    if left == 0 {
        return Some(out);
    }
    let of = run["of"].as_u64().or_else(|| run["connections"].as_u64()).unwrap_or(left);
    out.insert("left".into(), json!(format!("{left} of {of} connections not tried")));
    let nets: std::collections::BTreeSet<&str> = run["not_tried_nets"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .chain(listed.into_iter().flatten().filter_map(|entry| entry["net"].as_str()))
        .collect();
    let named: Vec<Value> = nets.iter().take(NETS_NAMED).map(|net| json!(net)).collect();
    let more = nets.len().saturating_sub(NETS_NAMED);
    let longer = if run["stopped"] == "time_limit" { ", limit: 600" } else { "" };
    let mut next = format!("do {{code: \"return kelvin.apply('board.autoroute', {{nets: {}}})\"{longer}}}", Value::Array(named).to_string().replace('"', "'"));
    if more > 0 {
        next.push_str(&format!(" and {more} more nets"));
    }
    out.insert("continue".into(), json!(next));
    Some(out)
}

pub(super) fn report(reply: &mut Value, limit: u64) {
    let Some(summary) = cut_short(reply, limit) else { return };
    for report in reply.get_mut("reports").and_then(Value::as_array_mut).into_iter().flatten() {
        if let Some(fields) = report.as_object_mut() {
            fields.remove("not_tried_nets");
        }
    }
    if let Some(object) = reply.as_object_mut() {
        object.extend(summary);
    }
}
