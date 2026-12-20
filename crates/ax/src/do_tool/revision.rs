use serde_json::json;

use super::{Inner, facts_of};

pub(super) fn guard<S>(state: &mut S, inner: Inner<S>, local: bool, if_revision: Option<u64>) -> Result<(), String> {
    let (true, Some(saw)) = (local, if_revision) else { return Ok(()) };
    match facts_of(state, inner)?.stamp.0 {
        Some(now) if now != saw => Err(json!({ "error": "stale_revision", "applied": false, "you_saw": saw, "now": now, "next": "open {} reads the design as it is now; then repeat the edit. Nothing was changed." }).to_string()),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::super::{Answer, Keys, run, said};

    struct Session {
        revision: u64,
        ran: Vec<String>,
    }

    fn call(session: &mut Session, tool: &str, _args: Value) -> Result<Answer, String> {
        let reply = match tool {
            "summary" => json!({"board": {}, "revision": session.revision}),
            "execute" => {
                session.ran.push(tool.to_owned());
                json!({"revision": session.revision, "result": 1})
            }
            "check" => json!({"revision": session.revision}),
            other => panic!("unexpected {other}"),
        };
        Ok(said(reply.to_string()))
    }

    #[test]
    fn a_script_that_names_an_older_revision_is_refused_before_it_runs() {
        let mut session = Session { revision: 7, ran: Vec::new() };
        let refused = run(&mut session, &mut Keys::local(), call, json!({"code": "return 1", "if_revision": 6})).unwrap_err();
        let refusal: Value = serde_json::from_str(&refused).unwrap();
        assert_eq!((refusal["error"].as_str(), refusal["applied"].as_bool(), refusal["you_saw"].as_u64(), refusal["now"].as_u64()), (Some("stale_revision"), Some(false), Some(6), Some(7)));
        assert!(session.ran.is_empty(), "{:?}", session.ran);
    }

    #[test]
    fn a_script_that_names_the_current_revision_runs_and_a_call_without_one_is_not_checked() {
        let mut session = Session { revision: 7, ran: Vec::new() };
        let mut keys = Keys::local();
        run(&mut session, &mut keys, call, json!({"code": "return 1", "if_revision": 7})).unwrap();
        assert_eq!(session.ran, ["execute"]);
        session.revision = 8;
        run(&mut session, &mut keys, call, json!({"code": "return 1"})).unwrap();
        assert_eq!(session.ran.len(), 2, "no if_revision, no check");
    }

    #[test]
    fn if_revision_is_refused_on_a_call_that_has_nothing_to_guard_or_names_no_revision() {
        let mut session = Session { revision: 7, ran: Vec::new() };
        for args in [json!({"save": true, "if_revision": 7}), json!({"code": "return 1", "if_revision": -1}), json!({"code": "return 1", "if_revision": "7"}), json!({"undo": "undo", "if_revision": 7})] {
            let refused = run(&mut session, &mut Keys::local(), call, args.clone()).unwrap_err();
            assert!(refused.contains("if_revision"), "{args}: {refused}");
        }
    }
}
