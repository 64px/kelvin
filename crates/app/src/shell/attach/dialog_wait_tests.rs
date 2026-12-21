use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};

use kelvin_engine::core::Call;
use serde_json::{Value, json};

use super::tests::{ask, pic_programmer};
use super::{Event, Listening, State, listen};
use crate::shell::confirm::{self, Dialog, Reply};
use crate::shell::open;

const ASKED: &str = "Kelvin is asking 'Recover unsaved changes'; the person must answer it in the app";

fn attached(s: &mut State) -> Listening {
    let listening = listen(0, None, Arc::new(|| {})).unwrap();
    s.agents.token = Some(listening.token.clone());
    s.agents.sessions.push((1, "Probe".into(), 0.0));
    listening
}

fn call(s: &mut State, tool: &str) -> Receiver<Result<Value, String>> {
    let (reply, answer) = channel();
    s.agents.queued.push_back(Event::Call { session: 1, tool: tool.into(), args: json!({}), reply });
    s.agent_events();
    answer
}

fn stale_autosave(test: &str) -> (PathBuf, PathBuf) {
    let project = pic_programmer(test);
    let directory = project.parent().unwrap().to_path_buf();
    let _ = std::fs::remove_dir_all(directory.join(".history"));
    let mut s = State::blank();
    s.install(open::open(&project, s.look(), None).unwrap());
    s.agents.sessions.push((1, "Probe".into(), 0.0));
    let history = kelvin_engine::vcs::HistoryConfig::load();
    let retitle = |s: &mut State, title: &str| {
        s.engine.as_mut().unwrap().apply_batch(&[Call { command: "schematic.set_page_settings".into(), args: json!({ "title": title }) }]).unwrap();
    };
    retitle(&mut s, "First edit");
    assert!(s.run_autosave(&history));
    ask(&mut s, "save", json!({}));
    s.finish_autosave_for_test();
    retitle(&mut s, "Edited after the agent's save");
    assert!(s.run_autosave(&history));
    std::mem::forget(s);
    (project, directory)
}

#[test]
fn a_call_made_while_the_recovery_dialog_is_open_is_held_and_names_the_dialog() {
    let (project, directory) = stale_autosave("recovery-held");
    let mut s = State::blank();
    let listening = attached(&mut s);
    s.check_autosave(&directory, |_, _| {});
    assert!(s.confirm.is_open() && s.engine.is_none());
    let answer = call(&mut s, "summary");
    assert!(answer.try_recv().is_err(), "the call waits for the person");
    assert_eq!(listening.token.held_for(1).as_deref(), Some(ASKED));
    std::fs::remove_dir_all(project.parent().unwrap()).unwrap();
}

#[test]
fn a_held_call_runs_on_the_opened_project_when_the_person_answers() {
    let (project, directory) = stale_autosave("recovery-answered");
    let mut s = State::blank();
    let listening = attached(&mut s);
    let opened = project.clone();
    s.check_autosave(&directory, move |s, _| s.install(open::open(&opened, s.look(), None).unwrap()));
    let answer = call(&mut s, "summary");
    assert!(answer.try_recv().is_err());
    for _ in 0..4 {
        if s.confirm.is_open() {
            confirm::answer(&mut s, Reply::No);
            s.agent_events();
        }
    }
    assert!(!s.confirm.is_open() && s.engine.is_some());
    let text = answer.try_recv().expect("the held call is answered").unwrap()["text"].as_str().unwrap().to_owned();
    assert!(text.contains("parts: 63"), "{text}");
    assert_eq!(listening.token.held_for(1), None);
    std::fs::remove_dir_all(project.parent().unwrap()).unwrap();
}

#[test]
fn a_dialog_does_not_hold_a_call_that_has_a_design_to_run_on() {
    let project = pic_programmer("dialog-with-design");
    let mut s = State::blank();
    let listening = attached(&mut s);
    s.install(open::open(&project, s.look(), None).unwrap());
    confirm::show(&mut s, Dialog::new("Some question", "Answer me", |_, _| {}));
    let answer = call(&mut s, "summary");
    assert!(answer.try_recv().expect("answered at once").unwrap()["text"].as_str().unwrap().contains("parts: 63"));
    assert_eq!(listening.token.held_for(1), None);
    std::fs::remove_dir_all(project.parent().unwrap()).unwrap();
}
