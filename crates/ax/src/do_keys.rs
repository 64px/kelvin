use std::collections::{BTreeMap, VecDeque};

use kelvin_engine::ax::toon;
use serde_json::{Map, Value, json};

use crate::do_tool::Answer;

const LIMIT: usize = 200;
const MAX_CHARS: usize = 64;

struct Held {
    reply: Value,
    png_base64: Vec<String>,
}

#[derive(Default)]
pub struct Keys {
    order: VecDeque<String>,
    held: BTreeMap<String, Held>,
}

pub fn key_of(given: &Map<String, Value>) -> Result<Option<String>, String> {
    match given.get("key").filter(|value| !value.is_null()) {
        None => Ok(None),
        Some(Value::String(text)) if text.chars().count() <= MAX_CHARS => Ok((!text.is_empty()).then(|| text.clone())),
        Some(Value::String(text)) => Err(format!("do: key has {} characters; a key is at most {MAX_CHARS}", text.chars().count())),
        Some(other) => Err(format!("do: key takes text, not {other}")),
    }
}

impl Keys {
    pub fn repeated(&self, key: &str) -> Option<Answer> {
        let held = self.held.get(key)?;
        let mut reply = held.reply.clone();
        reply["repeated"] = json!(true);
        Some(Answer { text: toon::to_string(&reply), png_base64: held.png_base64.clone() })
    }

    pub fn store(&mut self, key: String, reply: &Value, png_base64: Vec<String>) -> Option<String> {
        if self.held.insert(key.clone(), Held { reply: reply.clone(), png_base64 }).is_some() {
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

    use crate::do_keys::Keys;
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
}
