use std::collections::{BTreeMap, VecDeque};

use kelvin_engine::ax::toon;
use kelvin_plugins::REPLY_RESULT_BYTES;
use serde_json::{Map, Value, json};

use crate::do_tool::Answer;

const LIMIT: usize = 200;
const MAX_CHARS: usize = 64;
const KEPT_LIMIT: usize = 8;

pub fn kept_id(id: &str) -> bool {
    id.strip_prefix('r').is_some_and(|digits| !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit()))
}

pub fn take_kept(reply: &mut Value, keys: &mut Keys) {
    let Some(map) = reply.as_object_mut() else { return };
    if let Some(Value::String(full)) = map.remove("result_kept") {
        let id = keys.store_kept(full);
        map.insert("result_id".into(), json!(id));
        map.insert("hint".into(), json!(format!("do {{job: \"{id}\", from: 0}} reads the full result in pages of at most {REPLY_RESULT_BYTES} bytes")));
    }
}

struct Held {
    intent: String,
    revision: Option<u64>,
    project: Option<String>,
    blocked: bool,
}

#[derive(Default)]
pub struct Keys {
    local: bool,
    order: VecDeque<String>,
    held: BTreeMap<String, Held>,
    kept_order: VecDeque<String>,
    kept: BTreeMap<String, String>,
    kept_last: u64,
    created: Option<Created>,
}

struct Created {
    key: String,
    path: String,
    intent: String,
    reply: Option<(String, Vec<String>)>,
}

pub fn key_of(given: &Map<String, Value>) -> Result<Option<String>, String> {
    match given.get("key").filter(|value| !value.is_null()) {
        None => Ok(None),
        Some(Value::String(text)) if text.chars().count() <= MAX_CHARS => Ok((!text.is_empty()).then(|| text.clone())),
        Some(Value::String(text)) => Err(format!("do: key has {} characters; a key is at most {MAX_CHARS}", text.chars().count())),
        Some(other) => Err(format!("do: key takes text, not {other}")),
    }
}

fn intent(args: &Value) -> String {
    let mut canonical = args.clone();
    if let Some(map) = canonical.as_object_mut() {
        map.retain(|name, value| match name.as_str() {
            "key" => false,
            "preview" | "save" => value.as_bool() == Some(true),
            "verify" => !value.is_null() && value.as_str() != Some("both"),
            _ => !value.is_null(),
        });
    }
    canonical.sort_all_objects();
    kelvin_engine::vcs::sha256::hash256_hex_string(canonical.to_string().as_bytes())
}

const CONFLICT: &str = "do: this key was used for a different request or project. Inspect the open design before choosing a new key.";

impl Keys {
    pub fn local() -> Self {
        Self { local: true, ..Self::default() }
    }

    pub fn leave_project(&mut self) {
        if let Some(created) = self.created.take()
            && !self.order.contains(&created.key)
        {
            self.order.push_back(created.key);
            if self.order.len() > LIMIT {
                self.order.pop_front();
            }
        }
        self.held.clear();
        self.kept.clear();
        self.kept_order.clear();
    }

    pub fn check_new_project(&self, key: &str) -> Result<(), String> {
        if self.order.iter().any(|used| used == key) || self.created.as_ref().is_some_and(|c| c.key == key) {
            return Err(CONFLICT.to_owned());
        }
        Ok(())
    }

    pub fn created(&self, key: &str, path: &str, args: &Value) -> Result<Option<Option<Answer>>, String> {
        let Some(created) = self.created.as_ref().filter(|created| created.key == key) else {
            return self.check_new_project(key).map(|()| None);
        };
        if created.path != path || created.intent != intent(args) {
            return Err(CONFLICT.to_owned());
        }
        if self.held.contains_key(key) {
            return Ok(Some(None));
        }
        Ok(Some(created.reply.as_ref().map(|(text, png_base64)| Answer { text: format!("repeated: true\n{text}"), png_base64: png_base64.clone() })))
    }

    pub fn store_created(&mut self, key: String, path: String, args: &Value) {
        self.created = Some(Created { key, path, intent: intent(args), reply: None });
    }

    pub fn store_created_reply(&mut self, text: &str, png_base64: &[String]) {
        if let Some(created) = &mut self.created {
            created.reply = Some(if self.held.contains_key(&created.key) {
                ("replayed: true\napplied: false\nsaved: false\nnext: Inspect the open design before making another change.".to_owned(), Vec::new())
            } else {
                (text.to_owned(), png_base64.to_vec())
            });
        }
    }

    pub(super) fn repeated(&self, key: &str, args: &Value, current: impl FnOnce() -> Result<(Option<u64>, Option<String>), String>) -> Result<Option<Answer>, String> {
        let Some(held) = self.held.get(key) else {
            if self.order.iter().any(|used| used == key)
                || self.created.as_ref().is_some_and(|created| created.key == key && (created.reply.is_some() || created.intent != intent(args)))
            {
                return Err(CONFLICT.to_owned());
            }
            return Ok(None);
        };
        if held.intent != intent(args) {
            return Err(CONFLICT.to_owned());
        }
        let (revision, project) = current()?;
        if !self.local && held.project != project {
            return Err(CONFLICT.to_owned());
        }
        let reply = json!({
            "repeated": true, "replayed": true, "applied": false, "saved": false,
            "original_revision": held.revision, "current_revision": revision,
            "original_save_blocked": held.blocked, "persisted": false, "blocked": false,
            "next": "Inspect the open design and the files on disk. This retry made no changes."
        });
        Ok(Some(Answer { text: toon::to_string(&reply), png_base64: Vec::new() }))
    }

    pub fn store_kept(&mut self, text: String) -> String {
        self.kept_last += 1;
        let id = format!("r{}", self.kept_last);
        self.kept_order.push_back(id.clone());
        self.kept.insert(id.clone(), text);
        while self.kept_order.len() > KEPT_LIMIT {
            if let Some(dropped) = self.kept_order.pop_front() {
                self.kept.remove(&dropped);
            }
        }
        id
    }

    pub fn kept_page(&self, id: &str, from: usize) -> Result<Value, String> {
        let Some(text) = self.kept.get(id) else {
            let held: Vec<&str> = self.kept_order.iter().map(String::as_str).collect();
            return Err(format!("no kept result {id}; {}", if held.is_empty() { "no result is kept".to_owned() } else { format!("kept results are {}", held.join(", ")) }));
        };
        if from > text.len() {
            return Err(format!("{id} has {} bytes; from: {from} is past the end", text.len()));
        }
        let start = text.floor_char_boundary(from);
        let end = text.floor_char_boundary((start + REPLY_RESULT_BYTES).min(text.len()));
        let mut page = json!({ "result_id": id, "from": start, "result": &text[start..end], "result_bytes": text.len() });
        if end < text.len() {
            page["next_from"] = json!(end);
        }
        Ok(page)
    }

    pub(super) fn store(&mut self, key: String, args: &Value, revision: Option<u64>, project: Option<String>, blocked: bool) -> Option<String> {
        if self.held.insert(key.clone(), Held { intent: intent(args), revision, project, blocked }).is_some() {
            return None;
        }
        self.order.push_back(key);
        if self.order.len() <= LIMIT {
            return None;
        }
        let dropped = self.order.pop_front()?;
        self.held.remove(&dropped);
        Some(dropped)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::do_keys::{Keys, take_kept};
    use crate::do_tool::{Answer, run};

    struct Fake {
        executes: usize,
    }

    fn fake(state: &mut Fake, tool: &str, args: serde_json::Value) -> Result<Answer, String> {
        let text = match tool {
            "execute" => {
                state.executes += 1;
                let code = args["code"].as_str().unwrap_or_default();
                if code.contains("boom") {
                    return Err("error: boom".to_owned());
                }
                if code == "read" {
                    json!({ "result": 1 }).to_string()
                } else {
                    json!({ "applied": true, "n": state.executes }).to_string()
                }
            }
            "summary" => json!({ "board": {}, "unsaved": [] }).to_string(),
            "check" => json!({ "errors": 0, "warnings": 0, "rules": [] }).to_string(),
            _ => json!({ "saved": ["a.kicad_pcb"] }).to_string(),
        };
        Ok(Answer { text, png_base64: Vec::new() })
    }

    fn call(state: &mut Fake, keys: &mut Keys, args: serde_json::Value) -> Result<String, String> {
        run(state, keys, fake, args).map(|answer| answer.text)
    }

    #[test]
    fn a_repeated_key_applies_once_and_a_failed_call_is_not_remembered() {
        let mut state = Fake { executes: 0 };
        let mut keys = Keys::default();
        let first = call(&mut state, &mut keys, json!({ "code": "place", "key": "k1", "verify": "none" })).unwrap();
        assert!(!first.contains("repeated") && state.executes == 1, "{first}");
        let again = call(&mut state, &mut keys, json!({ "code": "place", "key": "k1", "verify": "none" })).unwrap();
        assert!(again.contains("repeated: true") && state.executes == 1, "{again}");
        assert!(call(&mut state, &mut keys, json!({ "code": "boom", "key": "k2", "verify": "none" })).is_err());
        assert!(call(&mut state, &mut keys, json!({ "code": "boom", "key": "k2", "verify": "none" })).is_err());
        assert_eq!(state.executes, 3);
        call(&mut state, &mut keys, json!({ "code": "place", "key": "k2", "verify": "none" })).unwrap();
        assert_eq!(state.executes, 4);
        call(&mut state, &mut keys, json!({ "code": "place", "key": "k3", "preview": true, "verify": "none" })).unwrap();
        let stored = call(&mut state, &mut keys, json!({ "code": "place", "key": "k3", "verify": "none" })).unwrap();
        assert!(!stored.contains("repeated") && state.executes == 6, "{stored}");
        let read = call(&mut state, &mut keys, json!({ "code": "read", "key": "k4", "verify": "none" })).unwrap();
        let read_again = call(&mut state, &mut keys, json!({ "code": "read", "key": "k4", "verify": "none" })).unwrap();
        assert!(!read.contains("repeated") && !read_again.contains("repeated") && state.executes == 8, "{read_again}");
    }

    #[test]
    fn a_changed_key_is_refused_before_the_checkpoint_or_script_runs() {
        let mut state = Fake { executes: 0 };
        let mut keys = Keys::default();
        let first = json!({"key": "step", "code": "place", "verify": "none"});
        call(&mut state, &mut keys, first.clone()).unwrap();
        for (name, change) in [("checkpoint", json!("before")), ("code", json!("replace")), ("save", json!(true)), ("verify", json!("both"))] {
            let mut changed = first.clone();
            changed[name] = change;
            assert_eq!(call(&mut state, &mut keys, changed).unwrap_err(), super::CONFLICT);
        }
        let retry = call(&mut state, &mut keys, json!({"verify":"none", "save":false, "key":"step", "code":"place"})).unwrap();
        assert!(retry.lines().any(|line| line == "replayed: true"), "{retry}");
        assert_eq!(state.executes, 1);
    }

    #[test]
    fn a_key_dropped_at_the_limit_is_said_in_the_reply_that_drops_it() {
        let mut state = Fake { executes: 0 };
        let mut keys = Keys::default();
        for n in 0..200 {
            call(&mut state, &mut keys, json!({ "code": "place", "key": format!("k{n}"), "verify": "none" })).unwrap();
        }
        let overflowing = call(&mut state, &mut keys, json!({ "code": "place", "key": "k200", "verify": "none" })).unwrap();
        assert!(overflowing.contains("dropped_key") && overflowing.contains("k0"), "{overflowing}");
        call(&mut state, &mut keys, json!({ "code": "place", "key": "k0", "verify": "none" })).unwrap();
        assert_eq!(state.executes, 202);
        let kept = call(&mut state, &mut keys, json!({ "code": "place", "key": "k200", "verify": "none" })).unwrap();
        assert!(kept.contains("repeated: true") && state.executes == 202, "{kept}");
    }

    #[test]
    fn a_cut_script_result_can_be_read_to_the_end() {
        let full = json!({ "refs": (0..2_000).map(|n| format!("R{n}")).collect::<Vec<_>>() }).to_string();
        assert!(full.len() > 6_000 && full.len() <= 24_000, "{}", full.len());
        let mut reply = json!({ "result": "cut", "result_bytes": full.len(), "result_kept": full.clone() });
        let mut keys = Keys::default();
        take_kept(&mut reply, &mut keys);
        assert_eq!(reply["result_id"], json!("r1"));
        assert!(reply.get("result_kept").is_none(), "{reply}");
        assert!(reply["hint"].as_str().is_some_and(|hint| hint.contains("do {job: \"r1\", from: 0}")), "{reply}");
        let mut joined = String::new();
        let mut from = 0;
        loop {
            let page = keys.kept_page("r1", from).unwrap();
            joined.push_str(page["result"].as_str().unwrap());
            match page["next_from"].as_u64() {
                Some(next) => from = next as usize,
                None => break,
            }
        }
        assert_eq!(joined, full);
    }

    #[test]
    fn kept_results_keep_only_the_last_eight_and_name_the_held_ones() {
        let mut keys = Keys::default();
        for n in 0..9 {
            assert_eq!(keys.store_kept(format!("result {n}")), format!("r{}", n + 1));
        }
        let dropped = keys.kept_page("r1", 0).unwrap_err();
        assert!(dropped.contains("no kept result r1") && dropped.contains("r2") && dropped.contains("r9"), "{dropped}");
        assert_eq!(keys.kept_page("r9", 0).unwrap()["result"], json!("result 8"));
        let past = keys.kept_page("r9", 99).unwrap_err();
        assert!(past.contains("past the end"), "{past}");
    }
}
