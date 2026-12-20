use super::*;
use serde_json::json;

fn agent(name: &str) -> Author {
    Author::Agent { name: name.into() }
}

fn set_value(engine: &mut Engine, reference: &str, text: &str, author: Author) {
    let call = Call { command: "field.set".into(), args: json!({ "id": reference, "field": "Value", "text": text }) };
    edit(engine, &[call], false, author).unwrap();
}

fn who(since: &Since) -> Vec<(String, Vec<String>)> {
    since.changes.iter().map(|moved| (moved.by.clone(), moved.items.clone())).collect()
}

#[test]
fn what_the_user_and_another_agent_changed_is_named_and_the_own_edits_are_left_out() {
    let mut engine = Engine::open(&whole_project("pic_programmer")).unwrap();
    let seen = engine.revision();
    set_value(&mut engine, "R1", "22k", Author::Human);
    set_value(&mut engine, "R2", "33k", agent("claude"));
    set_value(&mut engine, "R3", "44k", agent("codex"));
    let since = changes_since(&engine, seen, Some("claude"));
    assert_eq!(who(&since), [("the user".to_owned(), vec!["R1".to_owned()]), ("codex".to_owned(), vec!["R3".to_owned()])]);
    assert!(since.moved());
    let alone = changes_since(&engine, engine.revision() - 1, Some("codex"));
    assert!(!alone.moved(), "{alone:?}");
}

#[test]
fn an_agent_that_took_back_its_own_edit_did_not_move_the_design_under_itself() {
    let mut engine = Engine::open(&whole_project("pic_programmer")).unwrap();
    let seen = engine.revision();
    set_value(&mut engine, "R1", "22k", agent("claude"));
    let me = agent("claude");
    undo(&mut engine, false, Some(&me), false).unwrap();
    assert!(!changes_since(&engine, seen, Some("claude")).moved());
    undo(&mut engine, true, Some(&me), false).unwrap();
    assert!(!changes_since(&engine, seen, Some("claude")).moved());
}

#[test]
fn edits_older_than_the_kept_list_read_as_moved_and_newer_ones_stay_listable() {
    let mut engine = Engine::open(&whole_project("pic_programmer")).unwrap();
    let start = engine.revision();
    for n in 0..70 {
        set_value(&mut engine, "R1", &format!("{n}k"), Author::Human);
    }
    let old = changes_since(&engine, start, None);
    assert!(!old.complete && old.moved());
    let seen = engine.revision();
    set_value(&mut engine, "R2", "5k", Author::Human);
    let recent = changes_since(&engine, seen, None);
    assert!(recent.complete);
    assert_eq!(who(&recent), [("the user".to_owned(), vec!["R2".to_owned()])]);
}

fn r1_call(engine: &Engine, text: &str) -> Call {
    let uuid = engine.ax().names().symbols("R1").unwrap()[0].uuid.to_string();
    Call { command: "field.set".into(), args: json!({ "id": uuid, "field": "Value", "text": text }) }
}

#[test]
fn a_draft_that_is_taken_back_leaves_no_note_and_no_revision() {
    let mut engine = Engine::open(&whole_project("pic_programmer")).unwrap();
    let seen = engine.revision();
    let mut draft = engine.begin_draft().unwrap();
    let (first, second) = (r1_call(&engine, "1k"), r1_call(&engine, "2k"));
    engine.extend_draft(&mut draft, &[first]).unwrap();
    engine.extend_draft(&mut draft, &[second]).unwrap();
    engine.abort_draft(draft);
    assert_eq!(engine.edits_after(seen).notes.len(), 0);
    assert_eq!(engine.revision(), seen);
}

#[test]
fn a_committed_draft_is_one_note_with_its_label_and_author() {
    let mut engine = Engine::open(&whole_project("pic_programmer")).unwrap();
    let seen = engine.revision();
    let mut draft = engine.begin_draft().unwrap();
    let (first, second) = (r1_call(&engine, "1k"), r1_call(&engine, "2k"));
    engine.extend_draft(&mut draft, &[first]).unwrap();
    engine.extend_draft(&mut draft, &[second]).unwrap();
    engine.commit_draft(draft, "set both", agent("claude"));
    let notes = engine.edits_after(seen).notes;
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert_eq!((notes[0].label.as_str(), notes[0].author.clone()), ("set both", Some(agent("claude"))));
}
