use serde_json::Value;

use crate::kiid::Kiid;

use super::Call;
use super::args::ArgKind;
use super::commands::find_command;

pub(super) fn call_ids(calls: &[Call]) -> Vec<Kiid> {
    let mut ids = Vec::new();
    for call in calls {
        let Some(def) = find_command(&call.command) else { continue };
        for arg in def.args.iter().filter(|arg| matches!(arg.kind, ArgKind::Id | ArgKind::Ids)) {
            match call.args.get(arg.name) {
                Some(Value::String(text)) => ids.extend(Kiid::parse(text)),
                Some(Value::Array(list)) => ids.extend(list.iter().filter_map(Value::as_str).filter_map(Kiid::parse)),
                _ => {}
            }
        }
    }
    ids
}

pub fn describe(calls: &[Call]) -> String {
    let titles: Vec<&str> = calls.iter().map(|call| find_command(&call.command).map_or(call.command.as_str(), |def| def.title)).collect();
    titles.join(", ")
}
