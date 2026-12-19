use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::Value;

use super::draft::{self, URL_CAP};
use super::facts::{BoardFacts, Facts, Gathered, Identity};
use super::gh::{self, Gh};
use super::{Check, Setup, Stage, begin, confirm, draft_with_agent, drafted, file_now, poll, toggle_board, with};
use crate::shell::agentbar::Home;
use crate::shell::attach::Event;
use crate::shell::layout_tests::runtime;
use crate::shell::{State, palette};

const HOME: &str = "/Users/hridyaagrawal";
const USER: &str = "hridyaagrawal";

fn owner() -> Identity {
    Identity::new(vec![HOME.to_owned(), r"C:\Users\hridyaagrawal".to_owned()], Some(USER.to_owned()))
}

fn facts(board: bool) -> Facts {
    Facts {
        version: "Kelvin 0.2.1 (release build)".to_owned(),
        system: "macOS, aarch64".to_owned(),
        graphics: "Apple M2".to_owned(),
        last_refused: Some("Save: read-only".to_owned()),
        log: vec!["Save: read-only".to_owned()],
        board: board.then(|| BoardFacts { file: "secret-amp.kicad_pcb".to_owned(), items: "977 footprints, 1 tracks".to_owned() }),
    }
}

fn setup(facts: Facts, offer: Option<&str>, check: Check) -> Setup {
    Setup { facts, identity: owner(), offer: offer.map(str::to_owned), check }
}

fn scratch(name: &str) -> PathBuf {
    crate::test_ref::scratch(name)
}

fn program(dir: &Path, name: &str, script: &str) -> PathBuf {
    let python = dir.join(format!("{name}.py"));
    std::fs::write(&python, script).unwrap();
    let path = dir.join(if cfg!(windows) { format!("{name}.cmd") } else { name.to_owned() });
    let body = if cfg!(windows) { format!("@python \"{}\" %*\r\n", python.display()) } else { format!("#!/bin/sh\nexec python3 '{}' \"$@\"\n", python.display()) };
    std::fs::write(&path, body).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    path
}

fn fake_gh(dir: &Path, mode: &str) -> (PathBuf, PathBuf) {
    let record = dir.join("gh-record.jsonl");
    let script = format!(
        "import json, sys, time\nargs = sys.argv[1:]\nmode = {mode:?}\nentry = {{'argv': args}}\nif '--body-file' in args:\n    entry['body'] = open(args[args.index('--body-file') + 1], encoding='utf-8').read()\nopen({record:?}, 'a', encoding='utf-8').write(json.dumps(entry) + '\\n')\nif mode == 'ok':\n    if args[:2] != ['auth', 'status']:\n        print('Creating issue in hridaya423/kelvin')\n        print('https://github.com/hridaya423/kelvin/issues/7')\nelif mode == 'out':\n    sys.stderr.write('You are not logged into any GitHub hosts.\\n')\n    sys.exit(1)\nelif mode == 'error':\n    sys.stderr.write('HTTP 401: Bad credentials\\n')\n    sys.exit(1)\nelif mode == 'hang':\n    time.sleep(8)\n",
        record = record.display().to_string(),
    );
    (program(dir, "gh", &script), record)
}

fn recorded(record: &Path) -> Vec<Value> {
    std::fs::read_to_string(record).unwrap_or_default().lines().map(|line| serde_json::from_str(line).unwrap()).collect()
}

fn until(s: &mut State, what: &str, done: impl Fn(&State) -> bool) {
    let started = Instant::now();
    while !done(s) {
        assert!(started.elapsed() < Duration::from_secs(60), "timed out waiting for {what}");
        poll(s);
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn a_home_folder_and_a_user_name_never_reach_the_draft_or_the_address() {
    let who = owner();
    let spoiled = "Open /Users/hridyaagrawal/boards/amp.kicad_pcb failed, C:\\Users\\Hridyaagrawal\\amp.kicad_pcb and c:/users/hridyaagrawal/x too; mail me@example.com, bearer abcdefgh12345678, token=ghp_abcdefghijklmnop1234567890, owner hridyaagrawal. Item 1d4b0c3e-5a6f-4b7c-8d9e-0a1b2c3d4e5f is hridyaagrawalish.";
    let clean = who.redact(spoiled);
    for leak in ["Users/hridyaagrawal", "Users\\Hridyaagrawal", "users/hridyaagrawal", "me@example.com", "abcdefgh12345678", "ghp_abcdef"] {
        assert!(!clean.contains(leak), "{leak} survived: {clean}");
    }
    assert!(clean.contains("~/boards/amp.kicad_pcb") && clean.contains("1d4b0c3e-5a6f-4b7c-8d9e-0a1b2c3d4e5f") && clean.contains("hridyaagrawalish"), "paths become ~, ids and longer words stay: {clean}");
    assert!(clean.contains("owner <user>."), "{clean}");

    let mut s = State::blank();
    begin(&mut s, setup(facts(false), None, Check::Done(Gh::Missing)));
    with(&mut s, |report| {
        report.title = rune::TextEdit::new("Crash in /Users/hridyaagrawal/amp");
        report.body = rune::TextEdit::new("hridyaagrawal saw it at C:\\Users\\hridyaagrawal\\amp.kicad_pcb");
    });
    let report = s.palette.report.as_ref().unwrap();
    let (title, body) = report.outgoing();
    let url = report.link().unwrap().url;
    for text in [title, body, url] {
        assert!(!text.contains(USER) && !text.contains("Users") && !text.contains("Hridyaagrawal"), "{text}");
    }
    assert!(url_text(report).contains("~"));
}

fn url_text(report: &super::Report) -> String {
    report.link().unwrap().url
}

#[test]
fn the_facts_gathered_from_the_log_and_the_graphics_name_are_redacted() {
    let problems: VecDeque<String> = ["Save: /Users/hridyaagrawal/amp.kicad_pcb is read-only\nsecond line".to_owned()].into();
    let gathered = Facts::gather(&owner(), Gathered { version: "Kelvin 0.2.1 at /Users/hridyaagrawal/k", graphics: Some("GPU of hridyaagrawal"), problems: &problems, board: None });
    let text = gathered.text(true);
    assert!(!text.contains(USER) && !text.contains("Users"), "{text}");
    assert!(text.contains("Save: ~/amp.kicad_pcb is read-only") && !text.contains("second line"), "{text}");
}

#[test]
fn board_details_stay_out_of_everything_that_leaves_kelvin_until_the_box_is_ticked() {
    let board = facts(true);
    for secret in ["secret-amp.kicad_pcb", "977 footprints"] {
        assert!(!board.text(false).contains(secret), "{secret} is off by default");
        assert!(board.text(true).contains(secret), "{secret} is in when asked");
        assert!(!draft::prompt("it froze", &board.text(false), false).contains(secret));
    }
    let mut s = State::blank();
    begin(&mut s, setup(board, None, Check::Done(Gh::Missing)));
    with(&mut s, |report| report.title = rune::TextEdit::new("It froze"));
    let report = s.palette.report.as_ref().unwrap();
    assert!(!report.outgoing().1.contains("secret-amp") && !report.link().unwrap().url.contains("secret-amp"));
    toggle_board(&mut s);
    let report = s.palette.report.as_ref().unwrap();
    assert!(report.outgoing().1.contains("secret-amp.kicad_pcb") && report.link().unwrap().url.contains("secret-amp.kicad_pcb"));
}

#[test]
fn a_long_report_keeps_the_address_under_the_cap_and_puts_the_whole_text_on_the_clipboard() {
    let tracker = "https://github.com/hridaya423/kelvin";
    let short = draft::issue_link(tracker, "Title", "A short body").unwrap();
    assert_eq!(short.clipboard, None);
    assert_eq!(short.url, "https://github.com/hridaya423/kelvin/issues/new?title=Title&body=A%20short%20body");
    for length in [2_600, 3_000, 6_999, 20_000] {
        let body = "é \u{2713} step\n".repeat(length / 10);
        let link = draft::issue_link(tracker, "A title that is not short", &body).unwrap();
        assert!(link.url.len() <= URL_CAP, "{length}: {} bytes", link.url.len());
        let full = link.clipboard.clone().expect("a body this long goes to the clipboard");
        assert_eq!(full, format!("A title that is not short\n\n{body}"));
        assert!(link.url.contains("%0A%0A%28The%20full%20report%20was%20too%20long"), "{length}: the address says where the rest is");
        assert!(link.url.len() + 10 > URL_CAP, "{length}: as much of the body as fits is kept: {}", link.url.len());
    }
    assert!(draft::issue_link("", "t", "b").is_none());
}

#[test]
fn an_agent_reply_in_the_fixed_form_becomes_the_draft_and_anything_else_falls_back_to_the_form() {
    let good = "TITLE: Save freezes the window\nSTEPS: 1. Open the board\n2. Press Save\nEXPECTED: It saves in a second\nACTUAL:\nThe window stops answering";
    let reply = draft::parse_reply(good).unwrap();
    assert_eq!(reply.title, "Save freezes the window");
    assert_eq!(reply.body, "**Steps**\n1. Open the board\n2. Press Save\n\n**Expected**\nIt saves in a second\n\n**Actual**\nThe window stops answering");
    let wrapped = format!("Here is the report.\n```\n{}\n```", good.replace("TITLE:", "**Title:**"));
    assert_eq!(draft::parse_reply(&wrapped), Some(reply));
    let long = format!("TITLE: {}\nSTEPS: a\nEXPECTED: b\nACTUAL: c", "x".repeat(121));
    for bad in ["", "I could not tell what went wrong.", "TITLE: only a title", "TITLE: t\nSTEPS: a\nACTUAL: c\nEXPECTED: b", "TITLE:\nSTEPS: a\nEXPECTED: b\nACTUAL: c", "TITLE: t\nSTEPS:\nEXPECTED: b\nACTUAL: c", long.as_str()] {
        assert_eq!(draft::parse_reply(bad), None, "{bad:?}");
    }

    let mut s = State::blank();
    begin(&mut s, setup(facts(false), Some("Claude"), Check::Done(Gh::Missing)));
    with(&mut s, |report| report.line = rune::TextEdit::new("It froze in /Users/hridyaagrawal/amp"));
    let report = s.palette.report.as_mut().unwrap();
    drafted(report, super::Done::Answer("I think the board is fine.".to_owned()));
    assert_eq!(report.stage, Stage::Draft);
    assert_eq!((report.title.text.as_str(), report.body.text.as_str()), ("It froze in ~/amp", ""), "the person's line is kept for them to edit");
    assert!(report.notice.as_deref().is_some_and(|notice| notice.contains("Claude") && notice.contains("Write the report here")));
    drafted(report, super::Done::Answer(good.to_owned()));
    assert_eq!((report.title.text.as_str(), report.notice.clone()), ("Save freezes the window", None));
}

#[test]
fn gh_gets_its_arguments_as_a_vector_and_the_report_as_a_file() {
    let dir = scratch("report-gh-argv");
    let (program, record) = fake_gh(&dir, "ok");
    let title = "Crash on Save as; $(touch pwned) `x` 'y'";
    let body = "Line one\n\n```\n$(touch pwned)\n```\nUnicode: \u{e9} \u{2713}";
    let url = gh::create_issue(&program, "hridaya423/kelvin", title, body, gh::CREATE_WAIT).unwrap();
    assert_eq!(url, "https://github.com/hridaya423/kelvin/issues/7");
    let calls = recorded(&record);
    let [call] = calls.as_slice() else { panic!("{calls:?}") };
    let argv: Vec<&str> = call["argv"].as_array().unwrap().iter().map(|word| word.as_str().unwrap()).collect();
    assert_eq!(&argv[..7], ["issue", "create", "--repo", "hridaya423/kelvin", "--title", title, "--body-file"]);
    assert_eq!(argv.len(), 8, "{argv:?}");
    assert_eq!(call["body"], body, "the file holds exactly the report");
    assert!(!Path::new(argv[7]).exists(), "the report file is removed");
    assert!(!Path::new("pwned").exists(), "no shell ran the title");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_gh_failure_or_a_gh_that_hangs_comes_back_as_words_not_as_a_hang() {
    let dir = scratch("report-gh-fail");
    let (bad, _) = fake_gh(&dir, "error");
    let error = gh::create_issue(&bad, "hridaya423/kelvin", "t", "b", gh::CREATE_WAIT).unwrap_err();
    assert!(error.contains("HTTP 401: Bad credentials"), "{error}");
    let slow = scratch("report-gh-hang");
    let (hang, _) = fake_gh(&slow, "hang");
    let started = Instant::now();
    let error = gh::create_issue(&hang, "hridaya423/kelvin", "t", "b", Duration::from_millis(400)).unwrap_err();
    assert!(error.contains("did not answer within 400ms") && started.elapsed() < Duration::from_secs(6), "{error} after {:?}", started.elapsed());
    let missing = gh::create_issue(&dir.join("no-gh"), "hridaya423/kelvin", "t", "b", gh::CREATE_WAIT).unwrap_err();
    assert!(missing.contains("did not start"), "{missing}");
    std::fs::remove_dir_all(dir).unwrap();
    std::fs::remove_dir_all(slow).unwrap();
}

#[test]
fn file_it_now_is_offered_only_when_gh_is_on_the_path_and_signed_in() {
    let dir = scratch("report-gh-status");
    let (ok, _) = fake_gh(&dir, "ok");
    assert_eq!(gh::status(std::slice::from_ref(&dir)), Gh::Ready(ok));
    let signed_out = scratch("report-gh-out");
    fake_gh(&signed_out, "out");
    assert_eq!(gh::status(std::slice::from_ref(&signed_out)), Gh::LoggedOut);
    assert_eq!(gh::status(&[dir.join("empty")]), Gh::Missing);

    let mut rt = runtime(1440.0, 900.0);
    let shown = |rt: &mut rune::Runtime<State>, check: Gh| {
        rt.update(|s: &mut State, _| {
            begin(s, setup(facts(false), None, Check::Done(check)));
            with(s, |report| report.title = rune::TextEdit::new("It froze"));
        });
        rt.frame(1.0 / 60.0);
        let has = |key: &str| rt.elements().iter().any(|element| element.key.as_deref() == Some(key));
        (has("report-file"), has("report-github"))
    };
    assert_eq!(shown(&mut rt, Gh::Ready(PathBuf::from("gh"))), (true, true));
    assert_eq!(shown(&mut rt, Gh::LoggedOut), (false, true));
    assert_eq!(shown(&mut rt, Gh::Missing), (false, true));
    std::fs::remove_dir_all(dir).unwrap();
    std::fs::remove_dir_all(signed_out).unwrap();
}

#[test]
fn filing_asks_first_names_the_repository_and_shows_the_new_link() {
    let dir = scratch("report-file");
    let (program, record) = fake_gh(&dir, "ok");
    let mut s = State::blank();
    begin(&mut s, setup(facts(false), None, Check::Done(Gh::Ready(program))));
    with(&mut s, |report| {
        report.title = rune::TextEdit::new("It froze at /Users/hridyaagrawal/amp");
        report.body = rune::TextEdit::new("It froze.");
    });
    assert!(recorded(&record).is_empty(), "opening the surface posts nothing");
    file_now(&mut s);
    assert_eq!(s.palette.report.as_ref().unwrap().stage, Stage::Draft, "a click on the draft alone does not file");
    confirm(&mut s);
    assert_eq!(s.palette.report.as_ref().unwrap().stage, Stage::Confirm);
    assert!(recorded(&record).is_empty(), "the confirm step posts nothing");
    file_now(&mut s);
    until(&mut s, "the new issue", |s| matches!(s.palette.report.as_ref().unwrap().stage, Stage::Filed(_)));
    assert_eq!(s.palette.report.as_ref().unwrap().stage, Stage::Filed("https://github.com/hridaya423/kelvin/issues/7".to_owned()));
    let calls = recorded(&record);
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert_eq!(calls[0]["argv"][3], "hridaya423/kelvin");
    assert_eq!(calls[0]["argv"][5], "It froze at ~/amp");
    assert!(calls[0]["body"].as_str().unwrap().starts_with("It froze.\n\n**Facts**\n- Version: Kelvin 0.2.1"));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_filing_that_fails_shows_gh_s_error_and_closing_waits_for_a_filing_in_flight() {
    let dir = scratch("report-file-fails");
    let (program, _) = fake_gh(&dir, "error");
    let mut s = State::blank();
    begin(&mut s, setup(facts(false), None, Check::Done(Gh::Ready(program))));
    with(&mut s, |report| report.title = rune::TextEdit::new("t"));
    confirm(&mut s);
    file_now(&mut s);
    assert!(!palette::report::close(&mut s), "closing while gh runs would lose the new link");
    until(&mut s, "gh to fail", |s| matches!(s.palette.report.as_ref().unwrap().stage, Stage::Failed(_)));
    let Stage::Failed(error) = s.palette.report.as_ref().unwrap().stage.clone() else { unreachable!() };
    assert!(error.contains("HTTP 401"), "{error}");
    assert!(palette::report::close(&mut s) && s.palette.report.is_none());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn with_ai_off_the_surface_opens_as_an_empty_form_with_no_agent_wording() {
    let mut s = State::blank();
    s.ui.ai = false;
    s.run(crate::shell::keymap::Action::ReportBug);
    let report = s.palette.report.as_ref().expect("the surface opens");
    assert_eq!((report.stage.clone(), report.title.text.as_str(), report.body.text.as_str()), (Stage::Draft, "", ""));
    let mut rt = runtime(1440.0, 900.0);
    rt.update(|s: &mut State, _| {
        s.ui.ai = false;
        s.run(crate::shell::keymap::Action::ReportBug);
    });
    rt.frame(1.0 / 60.0);
    let [left, top, width, height] = rt.elements().iter().find(|element| element.key.as_deref() == Some("report-dialog")).expect("the dialog is on screen").rect;
    for element in rt.elements().iter().filter(|element| element.rect[0] >= left && element.rect[1] >= top && element.rect[0] + element.rect[2] <= left + width + 0.5 && element.rect[1] + element.rect[3] <= top + height + 0.5) {
        for words in [element.text.as_deref(), element.label.as_deref()].into_iter().flatten() {
            let lower = words.to_lowercase();
            assert!(!lower.contains("agent") && !lower.contains("claude") && !lower.contains("codex") && !lower.contains("draft with"), "{words:?}");
        }
    }
}

#[test]
fn the_agent_run_is_read_only_and_may_reach_the_board_only_when_the_box_is_ticked() {
    let dir = scratch("report-agent");
    let bin = dir.join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    let record = dir.join("claude-record.json");
    let reply = "TITLE: Save freezes the window\nSTEPS: 1. Press Save\nEXPECTED: It saves\nACTUAL: It hangs at /Users/hridyaagrawal/amp";
    let script = format!(
        "import json, os, sys\nprompt = sys.stdin.read()\nopen({record:?}, 'w', encoding='utf-8').write(json.dumps({{'argv': sys.argv[1:], 'run': os.environ.get('KELVIN_AGENT_RUN'), 'prompt': prompt}}))\nprint(json.dumps({{'type': 'result', 'result': {reply:?}}}))\n",
        record = record.display().to_string(),
    );
    program(&bin, "claude", &script);
    let mut seen: Vec<(bool, Value)> = Vec::new();
    for board in [false, true] {
        let mut s = State::blank();
        s.agents.listening(crate::shell::attach::listen(0, None, std::sync::Arc::new(|| {})).unwrap());
        s.agent_bar.home = Some(Home::in_folder(&dir, vec![bin.clone()], Some(dir.join("kelvin"))));
        s.agent_bar.scan();
        let offer = super::agent::offered(&mut s, false);
        assert_eq!(offer.as_deref(), Some("Claude"));
        begin(&mut s, setup(facts(true), offer.as_deref(), Check::Done(Gh::Missing)));
        assert_eq!(s.palette.report.as_ref().unwrap().stage, Stage::Ask);
        with(&mut s, |report| report.line = rune::TextEdit::new("It froze for hridyaagrawal"));
        if board {
            toggle_board(&mut s);
        }
        draft_with_agent(&mut s);
        assert_eq!(s.palette.report.as_ref().unwrap().stage, Stage::Drafting);
        until(&mut s, "the draft", |s| s.palette.report.as_ref().unwrap().stage != Stage::Drafting);
        let report = s.palette.report.as_ref().unwrap();
        assert_eq!((report.stage.clone(), report.title.text.as_str()), (Stage::Draft, "Save freezes the window"));
        assert!(report.body.text.contains("It hangs at ~/amp") && !report.body.text.contains("Users"), "{}", report.body.text);
        let held: Value = serde_json::from_str(&std::fs::read_to_string(&record).unwrap()).unwrap();
        let run = held["run"].as_str().unwrap().to_owned();
        let connected = Event::Connected { session: 1, name: "Claude".to_owned(), run: Some(run), level: None };
        assert_eq!(s.agents.denies(&connected), !board, "without the box the run's connection is refused");
        seen.push((board, held));
    }
    for (board, held) in &seen {
        let argv = held["argv"].to_string();
        assert!(argv.contains(r#"\"--level\",\"read\""#), "the run asks for read access only: {argv}");
        let prompt = held["prompt"].as_str().unwrap();
        assert!(prompt.contains("User's line: It froze for <user>") && !prompt.contains(USER), "{prompt}");
        assert_eq!(prompt.contains("secret-amp.kicad_pcb"), *board, "{prompt}");
        assert!(prompt.contains(if *board { "You may read the open board" } else { "Use no tools." }));
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_brief_stays_under_600_characters_with_either_sentence_about_tools() {
    for board in [true, false] {
        let brief = draft::prompt("", "", board);
        let held = brief.split("\n\nUser's line").next().unwrap();
        assert!(held.chars().count() < 600, "{} characters", held.chars().count());
    }
}
