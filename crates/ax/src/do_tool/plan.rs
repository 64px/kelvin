use kelvin_engine::core::{FileArg, find_vcs_command};
use kelvin_plugins::{Operation, Route, operation, route_of};
use serde_json::{Value, json};

use super::{Answer, Inner, as_json, script_of, with_json};

pub struct Outcome {
    pub answer: Answer,
    pub stopped: Option<String>,
}

pub enum Ran {
    Pure(Answer),
    Mixed(Outcome),
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Script,
    Edit,
    Query,
    Vcs,
    Project,
}

fn reads_given(op: &Operation, args: &Value) -> bool {
    op.args.iter().filter(|def| def.file == Some(FileArg::Reads)).any(|def| match args.get(def.name) {
        None | Some(Value::Null) => false,
        Some(Value::String(text)) => !text.is_empty(),
        Some(Value::Array(items)) => !items.is_empty(),
        Some(_) => true,
    })
}

fn kind_of(step: &Value) -> Kind {
    let Some(name) = step["command"].as_str() else { return Kind::Script };
    match route_of(name) {
        Route::Project => Kind::Project,
        Route::Step { .. } => {
            if find_vcs_command(name).is_some() {
                Kind::Vcs
            } else if operation(name).is_some_and(|op| op.command) {
                Kind::Edit
            } else {
                Kind::Query
            }
        }
        Route::Script => match operation(name) {
            Some(op) if !op.command => Kind::Query,
            Some(op) if reads_given(&op, &step["args"]) => Kind::Edit,
            _ => Kind::Script,
        },
    }
}

fn with_why(mut args: Value, why: &Option<String>) -> Value {
    if let (Some(text), Some(map)) = (why, args.as_object_mut()) {
        map.insert("why".into(), json!(text));
    }
    args
}

fn command_of(step: &Value) -> String {
    step["command"].as_str().unwrap_or_default().to_owned()
}

fn args_of(step: &Value) -> Value {
    step["args"].as_object().cloned().map(Value::Object).unwrap_or_else(|| json!({}))
}

const RESULT_CAP: usize = 6_144;

fn capped(value: Value) -> Value {
    let text = serde_json::to_string(&value).unwrap_or_default();
    if text.len() <= RESULT_CAP {
        return value;
    }
    let end = text.floor_char_boundary(RESULT_CAP);
    json!({ "truncated": true, "bytes": text.len(), "preview": &text[..end] })
}

fn cap_text(text: &str) -> String {
    if text.len() <= RESULT_CAP { text.to_owned() } else { format!("{}\u{2026}", &text[..text.floor_char_boundary(RESULT_CAP)]) }
}

fn stop_text(n: usize) -> String {
    format!("stopped at step {n}; steps before it ran and stay (undo takes back the design steps; files are not taken back)")
}

fn ok_entry(n: usize, step: &Value, result: Value) -> Value {
    json!({ "n": n, "command": command_of(step), "ok": true, "result": capped(result) })
}

fn err_entry(n: usize, step: &Value, error: &str) -> Value {
    json!({ "n": n, "command": command_of(step), "ok": false, "error": cap_text(error) })
}

fn add_path(path: &str, files: &mut Vec<Value>, seen: &mut Vec<String>) {
    if path.is_empty() || seen.iter().any(|known| known == path) {
        return;
    }
    let metadata = std::fs::metadata(path).ok();
    if metadata.as_ref().is_some_and(|data| data.is_dir()) {
        return;
    }
    seen.push(path.to_owned());
    files.push(json!({ "path": path, "bytes": metadata.map_or(0, |data| data.len()) }));
}

fn collect_files(value: &Value, files: &mut Vec<Value>, seen: &mut Vec<String>, depth: usize) {
    if depth > 3 {
        return;
    }
    let Some(map) = value.as_object() else { return };
    for key in ["written", "files"] {
        if let Some(items) = map.get(key).and_then(Value::as_array) {
            for item in items {
                match item {
                    Value::String(path) => add_path(path, files, seen),
                    Value::Object(_) => {
                        if let Some(path) = item["path"].as_str() {
                            add_path(path, files, seen);
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    for key in ["path", "archive"] {
        if let Some(path) = map.get(key).and_then(Value::as_str) {
            add_path(path, files, seen);
        }
    }
    for key in ["output", "result"] {
        if let Some(inner) = map.get(key) {
            collect_files(inner, files, seen, depth + 1);
        }
    }
}

struct Mixed {
    steps: Vec<Value>,
    applied: bool,
    changed: u64,
    designed: bool,
    output: Vec<Value>,
    reports: Vec<Value>,
    left_undone: u64,
    png_base64: Vec<String>,
    files: Vec<Value>,
    seen: Vec<String>,
    stopped: Option<String>,
}

impl Mixed {
    fn merge(&mut self, value: &Value, png_base64: Vec<String>) {
        self.png_base64.extend(png_base64);
        if value["applied"] == true {
            self.applied = true;
        }
        if let Some(changed) = value["changed"].as_u64() {
            self.designed = true;
            self.changed += changed;
        }
        if let Some(output) = value["output"].as_array() {
            self.output.extend(output.iter().cloned());
        }
        if let Some(reports) = value["reports"].as_array() {
            self.reports.extend(reports.iter().cloned());
        }
        if let Some(left) = value["left_undone"].as_u64() {
            self.left_undone += left;
        }
        collect_files(value, &mut self.files, &mut self.seen, 0);
    }

    fn stop(&mut self, n: usize) {
        self.stopped = Some(stop_text(n));
    }
}

fn group_result(value: &Value, at: usize) -> Value {
    value["output"].as_array().and_then(|output| output.iter().find(|entry| entry["step"].as_u64() == Some(at as u64)).and_then(|entry| entry.get("output").cloned())).unwrap_or_else(|| json!(true))
}

fn call_step<S>(state: &mut S, inner: Inner<S>, kind: Kind, step: &Value, preview: bool, why: &Option<String>) -> Result<(Value, Vec<String>), String> {
    let name = command_of(step);
    let answer = match kind {
        Kind::Edit => inner(state, "edit", with_why(with_json(json!({ "calls": [step.clone()], "preview": preview })), why))?,
        Kind::Query => inner(state, "query", with_why(with_json(json!({ "name": name, "args": args_of(step) })), why))?,
        Kind::Vcs | Kind::Project => {
            if preview {
                return Err(format!("preview changes nothing: step {name} was not run"));
            }
            let tool = if kind == Kind::Vcs { "vcs" } else { "project" };
            inner(state, tool, with_why(with_json(json!({ "name": name, "args": args_of(step) })), why))?
        }
        Kind::Script => unreachable!("script steps run as a group"),
    };
    let png_base64 = answer.png_base64.clone();
    Ok((as_json(answer)?, png_base64))
}

pub fn run_plan<S>(state: &mut S, inner: Inner<S>, plan: &[Value], preview: bool, why: &Option<String>) -> Result<Ran, String> {
    let kinds: Vec<Kind> = plan.iter().map(kind_of).collect();
    if kinds.iter().all(|kind| *kind == Kind::Script) {
        return Ok(Ran::Pure(inner(state, "execute", with_why(with_json(json!({ "code": script_of(plan)?, "preview": preview })), why))?));
    }
    let mut mixed = Mixed { steps: Vec::new(), applied: false, changed: 0, designed: false, output: Vec::new(), reports: Vec::new(), left_undone: 0, png_base64: Vec::new(), files: Vec::new(), seen: Vec::new(), stopped: None };
    let mut at = 0;
    while at < plan.len() && mixed.stopped.is_none() {
        if kinds[at] == Kind::Script {
            let start = at;
            while at < plan.len() && kinds[at] == Kind::Script {
                at += 1;
            }
            let group = &plan[start..at];
            match inner(state, "execute", with_why(with_json(json!({ "code": script_of(group)?, "preview": preview })), why)) {
                Ok(answer) => {
                    let png_base64 = answer.png_base64.clone();
                    let value = as_json(answer)?;
                    mixed.merge(&value, png_base64);
                    for (offset, step) in group.iter().enumerate() {
                        let result = group_result(&value, offset);
                        mixed.steps.push(ok_entry(start + offset + 1, step, result));
                    }
                }
                Err(error) => {
                    for (offset, step) in group.iter().enumerate() {
                        mixed.steps.push(err_entry(start + offset + 1, step, &error));
                    }
                    mixed.stop(start + 1);
                }
            }
        } else {
            let step = &plan[at];
            match call_step(state, inner, kinds[at], step, preview, why) {
                Ok((value, png_base64)) => {
                    let designed = matches!(kinds[at], Kind::Edit);
                    mixed.merge(&value, png_base64);
                    if designed {
                        mixed.designed = true;
                    }
                    mixed.steps.push(ok_entry(at + 1, step, value));
                }
                Err(error) => {
                    mixed.steps.push(err_entry(at + 1, step, &error));
                    mixed.stop(at + 1);
                }
            }
            at += 1;
        }
    }
    let mut reply = json!({});
    if mixed.applied {
        reply["applied"] = json!(true);
    }
    if mixed.designed {
        reply["changed"] = json!(mixed.changed);
    }
    if !mixed.output.is_empty() {
        reply["output"] = json!(mixed.output);
    }
    if !mixed.reports.is_empty() {
        reply["reports"] = json!(mixed.reports);
    }
    if mixed.left_undone > 0 {
        reply["left_undone"] = json!(mixed.left_undone);
    }
    reply["steps"] = json!(mixed.steps);
    if !mixed.files.is_empty() {
        reply["files_written"] = json!(mixed.files);
    }
    if let Some(stopped) = &mixed.stopped {
        reply["stopped"] = json!(stopped);
    }
    Ok(Ran::Mixed(Outcome { answer: Answer { text: serde_json::to_string(&reply).unwrap_or_default(), png_base64: mixed.png_base64 }, stopped: mixed.stopped }))
}
