use serde_json::{Value, json};

const SESSION_IDS: [&str; 5] = ["retry_build", "rule_id", "rule_source", "continue_id", "dropped_key"];
const SESSION_WORDS: [&str; 7] = ["job", "snapshot", "result_id", "continue_id", "rule_id", "expected_rules", "checkpoint"];

fn names_session(value: &Value) -> bool {
    let text = value.to_string();
    SESSION_WORDS.iter().any(|word| text.contains(word))
}

fn forget_session_ids(value: &mut Value) {
    match value {
        Value::Object(fields) => {
            let cut = fields.remove("result_id").is_some();
            for name in SESSION_IDS {
                fields.remove(name);
            }
            if cut {
                fields.insert("result_cut".into(), json!("The full value is not kept after this command. Return less from the script."));
            }
            if fields.get("hint").is_some_and(names_session) {
                fields.remove("hint");
            }
            let drop_next = match fields.get_mut("next") {
                Some(Value::Array(rows)) => {
                    rows.retain(|row| !names_session(row));
                    rows.is_empty()
                }
                Some(other) => names_session(other),
                None => false,
            };
            if drop_next {
                fields.remove("next");
            }
            for (name, field) in fields {
                if name != "result" {
                    forget_session_ids(field);
                }
            }
        }
        Value::Array(items) => items.iter_mut().for_each(forget_session_ids),
        _ => {}
    }
}

pub(super) fn encode(reply: &Value) -> String {
    let mut reply = reply.clone();
    forget_session_ids(&mut reply);
    reply.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_one_shot_reply_names_no_id_that_dies_with_the_process_and_keeps_every_other_hint() {
        let mut reply = json!({
            "result": "cut", "result_bytes": 9000, "result_id": "r1", "retry_build": {"snapshot": "r2"}, "hint": "do {job: \"r1\", from: 0} reads it",
            "rule_id": "x", "verify": {"drc": {"unchanged": [{"continue_id": "c_1", "note": "kept"}]}},
            "next": [{"call": "do {job: \"r1\"}", "why": "page"}, {"call": "render {violation: 3}", "why": "look"}],
            "saved": {"no": "new_error", "hint": "fix what verify names"},
        });
        forget_session_ids(&mut reply);
        assert_eq!(reply, json!({
            "result": "cut", "result_bytes": 9000, "result_cut": "The full value is not kept after this command. Return less from the script.",
            "verify": {"drc": {"unchanged": [{"note": "kept"}]}},
            "next": [{"call": "render {violation: 3}", "why": "look"}],
            "saved": {"no": "new_error", "hint": "fix what verify names"},
        }));
    }
}
