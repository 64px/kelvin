use serde_json::{Map, Value};

use crate::do_keys::{kept_id, key_of};

use super::{Action, Held, Undo, long};

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Verify {
    All,
    Drc,
    Erc,
    Off,
}

pub(super) struct Request {
    pub(super) action: Option<Action>,
    pub(super) checkpoint: Option<String>,
    pub(super) preview: bool,
    pub(super) verify: Verify,
    pub(super) save: bool,
    pub(super) accept: Vec<String>,
    pub(super) key: Option<String>,
    pub(super) why: Option<String>,
}

const TAKES: [&str; 17] = ["code", "plan", "plugin", "undo", "checkpoint", "preview", "verify", "save", "accept", "key", "limit", "wait", "job", "from", "stop", "discard", "why"];

pub(super) const WHY_MAX: usize = 80;

fn flag(given: &Map<String, Value>, name: &str) -> Result<bool, String> {
    match given.get(name) {
        None | Some(Value::Null) => Ok(false),
        Some(Value::Bool(value)) => Ok(*value),
        Some(other) => Err(format!("do: {name} takes true or false, not {other}")),
    }
}

fn kept_request(given: &Map<String, Value>) -> Result<Request, String> {
    let Some(job) = given.get("job").filter(|job| !job.is_null()) else {
        return Err("do: from goes with job: \"r1\"".to_owned());
    };
    let Some(id) = job.as_str() else { return Err(format!("do: job is a job id, not {job}")) };
    if !kept_id(id) {
        return Err(format!("do: no job {id} here; a job is polled on the server that ran it"));
    }
    let extra: Vec<&str> = ["code", "plan", "plugin", "undo", "checkpoint", "save", "stop", "discard", "key", "why"].into_iter().filter(|name| given.get(*name).is_some_and(|value| !value.is_null())).collect();
    if !extra.is_empty() {
        return Err(format!("do: job {id} reads a kept result; give job and from alone, not {}", extra.join(", ")));
    }
    let from = match given.get("from").filter(|value| !value.is_null()) {
        None => 0,
        Some(value) => usize::try_from(value.as_u64().ok_or_else(|| format!("do: from is a whole number, 0 or more, not {value}"))?).map_err(|_| format!("do: from is a whole number, 0 or more, not {value}"))?,
    };
    Ok(Request { action: Some(Action::Kept(id.to_owned(), from)), checkpoint: None, preview: false, verify: Verify::All, save: false, accept: Vec::new(), key: None, why: None })
}

pub(super) fn parse(args: &Value) -> Result<Request, String> {
    parse_request(args, false)
}

pub fn validate_create(args: &Value) -> Result<(Option<String>, bool), String> {
    let request = parse_request(args, true)?;
    if request.preview {
        return Err("do: preview cannot create a project. Open an existing project to preview an edit.".into());
    }
    match &request.action {
        Some(Action::Kept(..) | Action::Undo(_)) => return Err("do: create cannot resume a job or undo an edit".into()),
        Some(Action::Plan(steps)) => {
            for (index, step) in steps.iter().enumerate() {
                let name = step["command"].as_str().ok_or_else(|| format!("do: plan[{index}] needs a command name"))?;
                if !matches!(kelvin_plugins::route_of(name), kelvin_plugins::Route::Project) && kelvin_plugins::operation(name).is_none() {
                    return Err(format!("do: unknown command {name} at plan[{index}]"));
                }
                if step.get("args").is_some_and(|args| !args.is_object()) {
                    return Err(format!("do: plan[{index}] args must be an object"));
                }
            }
        }
        _ => {}
    }
    Ok((request.key, request.action.is_none() && !request.save && request.checkpoint.is_none()))
}

fn parse_request(args: &Value, create: bool) -> Result<Request, String> {
    let Some(given) = args.as_object() else { return Err("do takes an object: {code}, {plan}, {plugin} or {undo}".to_owned()) };
    let unknown: Vec<&str> = given.keys().map(String::as_str).filter(|key| !TAKES.contains(key)).collect();
    if unknown.contains(&"path") {
        return Err(format!("do has no argument path: this server is attached to the app, which holds the design; {} are all it takes", TAKES.join(", ")));
    }
    if !unknown.is_empty() {
        return Err(format!("do has no argument {}; it takes {}", unknown.join(", "), TAKES.join(", ")));
    }
    if given.get("job").is_some_and(|job| !job.is_null()) || given.get("from").is_some_and(|from| !from.is_null()) {
        return kept_request(given);
    }
    long::bounds(given)?;
    let (preview, save) = (flag(given, "preview")?, flag(given, "save")?);
    let named: Vec<&str> = TAKES[..4].iter().copied().filter(|key| given.get(*key).is_some_and(|value| !value.is_null())).collect();
    if named.len() > 1 || (!create && named.is_empty() && !save && !given.get("checkpoint").is_some_and(|name| !name.is_null())) {
        return Err(format!("do takes one of code, plan, plugin or undo{}; got {}. Example: do {{code: \"return kelvin.find({{kind: 'part', ref: 'R1'}})\"}}", if save { "" } else { ", or save alone" }, if named.is_empty() { "none".to_owned() } else { named.join(" and ") }));
    }
    let action = match named.first().copied() {
        None => None,
        Some("code") => Some(Action::Code(given["code"].as_str().ok_or("do: code is the text of a function body")?.to_owned())),
        Some("plan") => Some(Action::Plan(given["plan"].as_array().filter(|plan| !plan.is_empty() && plan.iter().all(Value::is_object)).ok_or("do: plan is a list of {command, args}, at least one")?.clone())),
        Some("plugin") => Some(Action::Plugin(given["plugin"].as_object().ok_or("do: plugin is an object such as {action: \"list\"}")?.clone())),
        _ => Some(Action::Undo(match given["undo"].as_str() {
            Some("undo") => Undo::Last,
            Some("redo") => Undo::Redo,
            Some("all") => Undo::All,
            Some(word) if word.strip_prefix("to:").is_some_and(|name| !name.is_empty()) => Undo::To(word["to:".len()..].to_owned()),
            _ => return Err(format!("do: undo takes \"undo\", \"redo\", \"all\" or \"to:NAME\", not {}", given["undo"])),
        })),
    };
    let checkpoint = match given.get("checkpoint").filter(|value| !value.is_null()) {
        None => None,
        Some(name) => Some(name.as_str().filter(|name| !name.is_empty()).ok_or("do: checkpoint is a name")?.to_owned()),
    };
    match &action {
        Some(Action::Undo(_)) if preview => return Err("do: undo and redo have no preview; do one and take it back with the other".to_owned()),
        Some(Action::Plugin(plugin)) if preview && !matches!(plugin.get("action").and_then(Value::as_str), Some("run" | "list")) => {
            return Err("do: preview goes with plugin action run or list; the other actions write files".to_owned());
        }
        _ => {}
    }
    let verify = match given.get("verify").filter(|value| !value.is_null()).map(|value| value.as_str().ok_or(value)) {
        None => Verify::All,
        Some(Ok("both")) => Verify::All,
        Some(Ok("drc")) => Verify::Drc,
        Some(Ok("erc")) => Verify::Erc,
        Some(Ok("none")) => Verify::Off,
        Some(other) => return Err(format!("do: verify {} is not drc, erc, both or none", other.map_or_else(ToString::to_string, |text| format!("{text:?}")))),
    };
    let accept = match given.get("accept").filter(|value| !value.is_null()) {
        None => Vec::new(),
        Some(value) => value
            .as_array()
            .and_then(|words| words.iter().map(|word| word.as_str().filter(|word| Held::ACCEPTED.iter().any(|held| held.accept_word() == Some(*word))).map(str::to_owned)).collect::<Option<Vec<_>>>())
            .ok_or_else(|| format!("do: accept is a list of rules, capped and no_check, not {value}"))?,
    };
    let key = key_of(given)?;
    let why = match given.get("why").filter(|value| !value.is_null()) {
        None => None,
        Some(value) => Some(value.as_str().ok_or_else(|| format!("do: why is a short text, not {value}"))?.chars().take(WHY_MAX).collect()),
    };
    Ok(Request { action, checkpoint, preview, verify, save, accept, key, why })
}
