use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

use serde_json::Value;

use super::draft::{self, URL_CAP};
use super::facts::{BoardFacts, Choice, Facts, Gathered, Identity, ProblemFact};
use super::{Delivery, Setup, Stage, back_to_draft, begin, check_github, discard, draft_with_agent, escape, file_now, gather, gh, leave, open_browser, poll, remove_problem, review_browser, review_file, stop_job, toggle_board, toggle_problems, with};
use crate::shell::agentbar::Home;
use crate::shell::feedback::{Kind, Problem};
use crate::shell::layout_tests::runtime;
use crate::shell::{State, palette};

const HOME: &str = "/Users/hridyaagrawal";
const USER: &str = "hridyaagrawal";

fn owner() -> Identity {
    Identity::new(vec![HOME.to_owned(), r"C:\Users\hridyaagrawal".to_owned()], Some(USER.to_owned()))
}

fn quiet() -> std::collections::BTreeSet<String> {
    Default::default()
}

fn choice(board: bool) -> Choice<'static> {
    Choice { board, problems: true, removed: Box::leak(Box::new(quiet())) }
}

fn facts(board: bool) -> Facts {
    Facts {
        version: "Kelvin 0.2.1 (release build)".to_owned(),
        kicad: "10.0.8".to_owned(),
        system: "macOS, aarch64".to_owned(),
        graphics: "Apple M2".to_owned(),
        problems: vec![ProblemFact { summary: "save failed: permission denied".to_owned(), note: Some("Save failed: SecretLib is read-only".to_owned()) }],
        board: board.then(|| BoardFacts { file: "secret-amp.kicad_pcb".to_owned(), items: "977 footprints, 1 tracks".to_owned() }),
    }
}

fn nobrowser(_: &str) -> bool {
    false
}

fn browser(_: &str) -> bool {
    true
}

fn setup(facts: Facts, offer: Option<&str>, gh: Option<PathBuf>, document: Option<PathBuf>) -> Setup {
    Setup { facts, identity: owner(), document, offer: offer.map(str::to_owned), gh, browser }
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
        "import json, os, sys, time\nargs = sys.argv[1:]\nmode = {mode:?}\nstdin = ''\nif args[:2] == ['issue', 'create']:\n    stdin = sys.stdin.buffer.read().decode('utf-8')\nopen({record:?}, 'a', encoding='utf-8').write(json.dumps({{'argv': args, 'stdin': stdin, 'host': os.environ.get('GH_HOST')}}) + '\\n')\nif args[:1] == ['api']:\n    if mode == 'hanglogin':\n        time.sleep(30)\n    if mode == 'nologin':\n        sys.stderr.write('You are not logged in to github.com\\n')\n        sys.exit(1)\n    print('hridaya423')\n    sys.exit(0)\nif mode == 'reject':\n    sys.stderr.write('HTTP 422: Validation failed\\n')\n    sys.exit(1)\nelif mode == 'hang':\n    time.sleep(8)\nelif mode == 'nourl':\n    print('done')\nelif mode == 'otherrepo':\n    print('https://github.com/someone/else/issues/9')\nelif mode == 'otherhost':\n    print('https://evil.example/hridaya423/kelvin/issues/9')\nelse:\n    print('Creating issue in hridaya423/kelvin')\n    print('https://github.com/hridaya423/kelvin/issues/7')\n",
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

fn stage(s: &State) -> Stage {
    s.palette.report.as_ref().unwrap().stage.clone()
}

fn report(s: &State) -> &super::Report {
    s.palette.report.as_ref().unwrap()
}

fn titled(s: &mut State, title: &str) {
    with(s, |report| report.title = rune::TextEdit::new(title));
}

fn through_gh(s: &mut State) {
    review_file(s);
    until(s, "the account", |s| stage(s) == Stage::Confirm);
    file_now(s);
    until(s, "the new issue", |s| matches!(stage(s), Stage::Filed(_)));
}

#[test]
fn a_home_folder_a_user_name_and_other_private_paths_never_reach_the_draft_or_the_address() {
    let who = owner();
    let spoiled = "Open /Users/hridyaagrawal/boards/amp.kicad_pcb failed, C:\\Users\\Hridyaagrawal\\amp.kicad_pcb and c:/users/hridyaagrawal/x too; also \\\\fileserver\\share\\amp.kicad_pcb, /Users/bob/work/b.kicad_pcb, C:\\Users\\alice\\b.kicad_pcb and /data/clients/acme/c.kicad_pcb; mail me@example.com, bearer abcdefgh12345678, token=ghp_abcdefghijklmnop1234567890, owner hridyaagrawal. Item 1d4b0c3e-5a6f-4b7c-8d9e-0a1b2c3d4e5f is hridyaagrawalish.";
    let clean = who.redact(spoiled);
    for leak in ["Users/hridyaagrawal", "Users\\Hridyaagrawal", "users/hridyaagrawal", "fileserver", "bob", "alice", "acme", "me@example.com", "abcdefgh12345678", "ghp_abcdef"] {
        assert!(!clean.contains(leak), "{leak} survived: {clean}");
    }
    assert!(clean.contains("~/boards/amp.kicad_pcb") && clean.contains("<network path>") && clean.contains("~other/work/b.kicad_pcb") && clean.contains("~other/b.kicad_pcb") && clean.contains("<path>"), "{clean}");
    assert!(clean.contains("1d4b0c3e-5a6f-4b7c-8d9e-0a1b2c3d4e5f") && clean.contains("hridyaagrawalish") && clean.contains("owner <user>."), "{clean}");

    let mut s = State::blank();
    begin(&mut s, setup(facts(false), None, None, None));
    with(&mut s, |report| {
        report.title = rune::TextEdit::new("Crash in /Users/hridyaagrawal/amp");
        report.body = rune::TextEdit::new("hridyaagrawal saw it at C:\\Users\\hridyaagrawal\\amp.kicad_pcb");
    });
    let (title, body) = report(&s).outgoing();
    let url = report(&s).link().unwrap().url;
    for text in [title, body, url] {
        assert!(!text.contains(USER) && !text.contains("Users") && !text.contains("Hridyaagrawal"), "{text}");
    }
}

#[test]
fn problems_are_kept_as_allowlisted_summaries_that_count_repeats_and_carry_the_document_and_command() {
    let mut blank = State::blank();
    blank.run(crate::shell::keymap::Action::ReportBug);
    assert_eq!(blank.ui.feedback.command, Some("common.SuiteControl.reportBug"), "the command that ran last is remembered by its id");
    let mut s = crate::test_ref::installed_pic();
    let dir = s.engine.as_ref().unwrap().design().dir.clone();
    s.ui.feedback.command = Some("common.Control.save");
    s.say(Kind::SaveFailed, "Save failed", "/Users/hridyaagrawal/secretproj/pic.kicad_pcb: Permission denied; U3 uses SecretLib:LM7805");
    s.say(Kind::SaveFailed, "Save failed", "again: Permission denied");
    s.say(Kind::Info, "Saved", "not a problem");
    let [problem] = s.ui.feedback.problems.iter().cloned().collect::<Vec<Problem>>().try_into().expect("one row for the repeats");
    assert_eq!((problem.kind, problem.class, problem.command, problem.count), ("save failed", "permission denied", Some("common.Control.save"), 2));
    assert_eq!(problem.document, Some(dir.clone()));
    let facts = gather(&s, &owner());
    assert_eq!(facts.problems[0].summary, "save failed: permission denied (after common.Control.save) \u{d7}2");
    assert!(!facts.problems[0].summary.contains("secretproj") && !facts.problems[0].summary.contains("SecretLib"));
    let elsewhere = Facts::gather(&owner(), Gathered { version: "v", kicad: "k", graphics: None, problems: &s.ui.feedback.problems, document: Some(Path::new("/some/other/project")), board: None });
    assert_eq!(elsewhere.problems[0].note, None, "the text of a problem from another document is not carried");
    assert!(facts.problems[0].note.is_some());
}

#[test]
fn the_version_is_the_package_version_and_kicad_compatibility_is_its_own_line() {
    let s = State::blank();
    let found = gather(&s, &owner());
    assert!(found.version.starts_with(&format!("Kelvin {} (", env!("CARGO_PKG_VERSION"))), "{}", found.version);
    assert!(!found.version.contains("10.0.8"));
    assert_eq!(found.kicad, kelvin_engine::pcb::export::MAJOR_MINOR_PATCH_VERSION);
    let rows = found.lines(choice(false));
    assert!(rows.iter().any(|(name, value)| *name == "KiCad compatibility" && value == &found.kicad));
}

#[test]
fn a_long_report_keeps_the_whole_address_under_the_cap_title_included() {
    let tracker = "https://github.com/hridaya423/kelvin";
    let short = draft::issue_link(tracker, "Title", "A short body").unwrap();
    assert_eq!((short.url.as_str(), short.cut), ("https://github.com/hridaya423/kelvin/issues/new?title=Title&body=A%20short%20body", false));
    for length in [2_600, 3_000, 6_999, 20_000] {
        let body = "\u{e9} \u{2713} step\n".repeat(length / 10);
        let link = draft::issue_link(tracker, "A title that is not short", &body).unwrap();
        assert!(link.url.len() <= URL_CAP && link.cut, "{length}: {} bytes", link.url.len());
        assert!(link.url.contains("Use%20Copy%20report"), "the address says where the rest is");
        assert!(link.url.len() + 10 > URL_CAP, "{length}: as much of the body as fits is kept: {}", link.url.len());
    }
    let long_title = "\u{2713}".repeat(5_000);
    let link = draft::issue_link(tracker, &long_title, "body").unwrap();
    assert!(link.url.len() <= URL_CAP, "a long title cannot defeat the cap: {}", link.url.len());
    assert!(link.url.matches("%E2%9C%93").count() == draft::TITLE_MAX);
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
    begin(&mut s, setup(facts(false), Some("Claude"), None, None));
    with(&mut s, |report| report.line = rune::TextEdit::new("It froze in /Users/hridyaagrawal/amp"));
    let report = s.palette.report.as_mut().unwrap();
    super::drafted(report, super::Done::Answer("I think the board is fine.".to_owned()));
    assert_eq!(report.stage, Stage::Draft);
    assert_eq!((report.title.text.as_str(), report.body.text.as_str()), ("It froze in ~/amp", ""), "the person's line is kept for them to edit");
    assert!(report.notice.as_deref().is_some_and(|notice| notice.contains("Claude") && notice.contains("Write the report here")));
    super::drafted(report, super::Done::Answer(good.to_owned()));
    assert_eq!((report.title.text.as_str(), report.notice.clone()), ("Save freezes the window", None));
}

#[test]
fn only_a_native_gh_exe_runs_on_windows_and_the_returned_address_must_be_this_repository() {
    assert!(gh::native(Path::new("C:/Tools/gh.exe"), true) && gh::native(Path::new("C:/Tools/GH.EXE"), true));
    for shim in ["C:/Tools/gh.cmd", "C:/Tools/gh.bat", "C:/Tools/gh", "C:/Tools/gh.ps1"] {
        assert!(!gh::native(Path::new(shim), true), "{shim}");
    }
    assert!(gh::native(Path::new("/usr/bin/gh"), false));
    let repo = "github.com/hridaya423/kelvin";
    assert_eq!(draft::repo_of("https://github.com/hridaya423/kelvin"), Some(repo));
    assert_eq!(draft::repo_of("https://example.com/hridaya423/kelvin"), None);
    assert!(draft::issue_number_url("https://github.com/hridaya423/kelvin/issues/412", repo));
    for wrong in ["https://github.com/someone/else/issues/9", "https://evil.example/hridaya423/kelvin/issues/9", "https://github.com/hridaya423/kelvin/issues/", "https://github.com/hridaya423/kelvin/issues/12/edit", "https://github.com/hridaya423/kelvin/pull/12"] {
        assert!(!draft::issue_number_url(wrong, repo), "{wrong}");
    }
}

#[test]
fn gh_is_pinned_to_the_host_and_repository_gets_the_report_on_stdin_and_names_the_account_without_a_file() {
    let dir = scratch("report-gh-argv");
    let (program, record) = fake_gh(&dir, "ok");
    let cancel = AtomicBool::new(false);
    let before: Vec<_> = std::fs::read_dir(std::env::temp_dir()).unwrap().flatten().map(|entry| entry.file_name()).collect();
    assert_eq!(gh::login(&program, &cancel, gh::LOGIN_WAIT), Ok("hridaya423".to_owned()));
    let title = "Crash on Save as; $(touch pwned) `x` 'y'";
    let body = "Line one\n\n```\n$(touch pwned)\n```\nUnicode: \u{e9} \u{2713}";
    let outcome = gh::create_issue(&program, "github.com/hridaya423/kelvin", title, body, &cancel, gh::CREATE_WAIT);
    assert_eq!(outcome, gh::Outcome::Filed("https://github.com/hridaya423/kelvin/issues/7".to_owned()));
    let calls = recorded(&record);
    assert_eq!(calls[0]["argv"], serde_json::json!(["api", "--hostname", "github.com", "user", "--jq", ".login"]));
    assert_eq!(calls[1]["argv"], serde_json::json!(["issue", "create", "--repo", "github.com/hridaya423/kelvin", "--title", title, "--body-file", "-"]));
    assert_eq!(calls[1]["stdin"], body, "the report arrives on stdin, exactly");
    assert!(!Path::new("pwned").exists(), "no shell ran the title");
    let after: Vec<_> = std::fs::read_dir(std::env::temp_dir()).unwrap().flatten().map(|entry| entry.file_name()).collect();
    assert!(after.iter().all(|name| before.contains(name) || !(name.to_string_lossy().starts_with("kelvin-report-") && name.to_string_lossy().ends_with(".md"))), "no report file is left in the temp folder");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_rejection_is_told_apart_from_an_unknown_outcome_and_a_wrong_address_is_never_taken_as_filed() {
    let cancel = AtomicBool::new(false);
    let run = |mode: &str, wait: Duration| {
        let dir = scratch("report-gh-outcomes");
        let (program, _) = fake_gh(&dir, mode);
        let started = Instant::now();
        let outcome = gh::create_issue(&program, "github.com/hridaya423/kelvin", "t", "b", &cancel, wait);
        std::fs::remove_dir_all(dir).unwrap();
        (outcome, started.elapsed())
    };
    let (rejected, _) = run("reject", gh::CREATE_WAIT);
    assert!(matches!(&rejected, gh::Outcome::Rejected(why) if why.contains("HTTP 422")), "{rejected:?}");
    for mode in ["nourl", "otherrepo", "otherhost"] {
        let (outcome, _) = run(mode, gh::CREATE_WAIT);
        assert!(matches!(outcome, gh::Outcome::Unknown(_)), "{mode}: {outcome:?}");
    }
    let (hung, took) = run("hang", Duration::from_millis(400));
    assert!(matches!(&hung, gh::Outcome::Unknown(why) if why.contains("400ms")) && took < Duration::from_secs(6), "{hung:?} after {took:?}");
    let dir = scratch("report-gh-missing");
    let missing = gh::create_issue(&dir.join("no-gh"), "github.com/hridaya423/kelvin", "t", "b", &cancel, gh::CREATE_WAIT);
    assert!(matches!(&missing, gh::Outcome::Rejected(why) if why.contains("did not start")), "{missing:?}");
    let (signed_out, _) = fake_gh(&dir, "nologin");
    assert!(gh::login(&signed_out, &cancel, gh::LOGIN_WAIT).unwrap_err().contains("not logged in"));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn nothing_asks_gh_until_review_and_file_is_pressed_and_nothing_posts_until_the_confirm() {
    let dir = scratch("report-flow");
    let (program, record) = fake_gh(&dir, "ok");
    let mut s = State::blank();
    begin(&mut s, setup(facts(false), None, Some(program.clone()), None));
    titled(&mut s, "It froze at /Users/hridyaagrawal/amp");
    with(&mut s, |report| report.body = rune::TextEdit::new("It froze."));
    assert!(recorded(&record).is_empty(), "opening the surface runs no gh");
    file_now(&mut s);
    assert_eq!(stage(&s), Stage::Draft, "the draft cannot file");
    review_file(&mut s);
    until(&mut s, "the account", |s| stage(s) == Stage::Confirm);
    assert_eq!((report(&s).account.as_deref(), report(&s).delivery), (Some("hridaya423"), Delivery::Gh));
    let calls = recorded(&record);
    assert_eq!(calls.len(), 1, "only the account lookup ran: {calls:?}");
    file_now(&mut s);
    until(&mut s, "the new issue", |s| matches!(stage(s), Stage::Filed(_)));
    assert_eq!(stage(&s), Stage::Filed("https://github.com/hridaya423/kelvin/issues/7".to_owned()));
    let calls = recorded(&record);
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[1]["argv"][3], "github.com/hridaya423/kelvin");
    assert_eq!(calls[1]["argv"][5], "It froze at ~/amp");
    assert!(calls[1]["stdin"].as_str().unwrap().starts_with("It froze.\n\n**Facts**\n- Version: Kelvin 0.2.1"));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_gh_that_cannot_name_an_account_leaves_browser_delivery_only() {
    let dir = scratch("report-nologin");
    let (program, record) = fake_gh(&dir, "nologin");
    let mut s = State::blank();
    begin(&mut s, setup(facts(false), None, Some(program), None));
    titled(&mut s, "t");
    review_file(&mut s);
    until(&mut s, "the answer", |s| stage(s) != Stage::Checking);
    assert_eq!(stage(&s), Stage::Draft);
    assert!(report(&s).gh.is_none() && report(&s).notice.as_deref().is_some_and(|notice| notice.contains("not logged in") && notice.contains("browser")));
    review_file(&mut s);
    assert_eq!(stage(&s), Stage::Draft, "no second try without gh");
    assert_eq!(recorded(&record).len(), 1);
    let mut rt = runtime(1440.0, 900.0);
    rt.update(|s: &mut State, _| {
        begin(s, setup(facts(false), None, None, None));
        titled(s, "t");
    });
    rt.frame(1.0 / 60.0);
    let has = |key: &str| rt.elements().iter().any(|element| element.key.as_deref() == Some(key));
    assert!(has("report-github") && !has("report-file"));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn an_unknown_filing_blocks_a_retry_until_github_was_checked_and_a_rejection_asks_gh_again() {
    let dir = scratch("report-unknown");
    let (program, record) = fake_gh(&dir, "hang");
    let mut s = State::blank();
    begin(&mut s, setup(facts(false), None, Some(program), None));
    titled(&mut s, "t");
    review_file(&mut s);
    until(&mut s, "the account", |s| stage(s) == Stage::Confirm);
    file_now(&mut s);
    assert_eq!(stage(&s), Stage::Filing);
    assert!(!leave(&mut s), "the dialog stays while gh is filing");
    escape_through_palette(&mut s);
    until(&mut s, "the stopped filing", |s| matches!(stage(s), Stage::Unknown(_)));
    let Stage::Unknown(why) = stage(&s) else { unreachable!() };
    assert!(why.contains("stopped gh"), "{why}");
    assert!(!report(&s).checked_github);
    let mut rt = runtime(1440.0, 900.0);
    let focusable = |rt: &rune::Runtime<State>, key: &str| rt.elements().iter().find(|element| element.key.as_deref() == Some(key)).map(|element| element.focusable);
    rt.update(|s: &mut State, _| {
        begin(s, setup(facts(false), None, None, None));
        with(s, |report| {
            report.stage = Stage::Unknown("x".to_owned());
        });
    });
    rt.frame(1.0 / 60.0);
    let blocked = focusable(&rt, "report-back");
    rt.update(|s: &mut State, _| {
        check_github(s);
    });
    rt.frame(1.0 / 60.0);
    assert_eq!((blocked, focusable(&rt, "report-back")), (Some(false), Some(true)), "Back to draft waits for Check GitHub");
    check_github(&mut s);
    assert!(report(&s).checked_github);
    back_to_draft(&mut s);
    review_file(&mut s);
    until(&mut s, "a fresh account lookup", |s| stage(s) == Stage::Confirm);
    assert_eq!(recorded(&record).iter().filter(|call| call["argv"][0] == "api").count(), 2, "a retry asks gh for the account again");
    std::fs::remove_dir_all(dir).unwrap();
}

fn escape_through_palette(s: &mut State) {
    palette::dismiss(s);
}

#[test]
fn escape_follows_the_stage_and_closing_keeps_the_draft_per_document_until_it_is_discarded_or_filed() {
    let dir = PathBuf::from("/boards/amp");
    let other = PathBuf::from("/boards/other");
    let mut s = State::blank();
    begin(&mut s, setup(facts(false), None, None, Some(dir.clone())));
    titled(&mut s, "It froze");
    with(&mut s, |report| report.body = rune::TextEdit::new("Steps follow"));
    review_browser(&mut s);
    assert_eq!(stage(&s), Stage::Confirm);
    escape_through_palette(&mut s);
    assert_eq!(stage(&s), Stage::Draft, "Esc on the confirm step goes back");
    escape_through_palette(&mut s);
    assert!(s.palette.report.is_none() && !s.ui.palette_open, "Esc on the draft closes it");
    begin(&mut s, setup(facts(false), None, None, Some(dir.clone())));
    assert_eq!((report(&s).title.text.as_str(), report(&s).body.text.as_str(), report(&s).stage.clone()), ("It froze", "Steps follow", Stage::Draft), "the draft came back");
    begin(&mut s, setup(facts(false), None, None, Some(other.clone())));
    assert_eq!(report(&s).title.text, "", "another document has its own draft");
    begin(&mut s, setup(facts(false), None, None, Some(dir.clone())));
    discard(&mut s);
    assert_eq!(report(&s).title.text, "");
    assert!(!s.palette.report_drafts.contains_key(&Some(dir.clone())), "discard removes the kept draft at once");
    leave(&mut s);
    begin(&mut s, setup(facts(false), None, None, Some(dir.clone())));
    assert_eq!(report(&s).title.text, "", "a discarded draft stays gone");
    titled(&mut s, "Filed one");
    with(&mut s, |report| report.stage = Stage::Filed("https://github.com/hridaya423/kelvin/issues/1".to_owned()));
    leave(&mut s);
    begin(&mut s, setup(facts(false), None, None, Some(dir)));
    assert_eq!(report(&s).title.text, "", "a filed report is not offered again");
}

#[test]
fn the_browser_step_shows_the_text_and_tells_when_the_browser_did_not_open() {
    let mut s = State::blank();
    begin(&mut s, setup(facts(false), None, None, None));
    titled(&mut s, "It froze");
    review_browser(&mut s);
    open_browser(&mut s);
    assert!(report(&s).notice.as_deref().is_some_and(|notice| notice.contains("Opened github.com")));
    with(&mut s, |report| report.browser = nobrowser);
    open_browser(&mut s);
    assert!(report(&s).notice.as_deref().is_some_and(|notice| notice.contains("could not open your browser") && notice.contains("Copy report")), "{:?}", report(&s).notice);
    check_github(&mut s);
    assert!(report(&s).notice.as_deref().is_some_and(|notice| notice.contains("could not open")));
    let mut rt = runtime(1440.0, 900.0);
    rt.update(|s: &mut State, _| {
        begin(s, setup(facts(true), None, None, None));
        titled(s, "It froze");
        review_browser(s);
    });
    rt.frame(1.0 / 60.0);
    let has = |key: &str| rt.elements().iter().any(|element| element.key.as_deref() == Some(key));
    assert!(has("report-preview") && has("report-copy") && has("report-open"));
}

#[test]
fn with_ai_off_the_surface_opens_as_an_empty_form_with_no_agent_wording_even_when_an_agent_is_installed() {
    let dir = scratch("report-ai-off");
    fake_claude(&dir);
    let mut s = with_claude(&dir);
    s.ui.ai = false;
    s.run(crate::shell::keymap::Action::ReportBug);
    let found = report(&s);
    assert_eq!((found.stage.clone(), found.title.text.as_str(), found.body.text.as_str(), found.offer.clone()), (Stage::Draft, "", "", None));
    let mut rt = runtime(1440.0, 900.0);
    rt.update(|s: &mut State, _| {
        *s = with_claude(&dir);
        s.ui.ai = false;
        s.run(crate::shell::keymap::Action::ReportBug);
    });
    rt.frame(1.0 / 60.0);
    let elements = rt.elements();
    let [left, top, width, height] = elements.iter().find(|element| element.key.as_deref() == Some("report-dialog")).expect("the dialog is on screen").rect;
    let inside: Vec<_> = elements.iter().filter(|element| element.rect[0] >= left && element.rect[1] >= top && element.rect[0] + element.rect[2] <= left + width + 0.5 && element.rect[1] + element.rect[3] <= top + height + 0.5).collect();
    assert!(inside.len() > 5);
    for element in inside {
        for words in [element.text.as_deref(), element.label.as_deref()].into_iter().flatten() {
            let lower = words.to_lowercase();
            assert!(!lower.contains("agent") && !lower.contains("claude") && !lower.contains("codex") && !lower.contains("draft with"), "{words:?}");
        }
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn problems_can_be_left_out_one_by_one_or_as_a_section() {
    let mut s = State::blank();
    let mut held = facts(false);
    held.problems.push(ProblemFact { summary: "refused: other".to_owned(), note: None });
    begin(&mut s, setup(held, None, None, None));
    assert!(report(&s).facts.text(report(&s).choice()).contains("Recent problems (2)"));
    remove_problem(&mut s, "refused: other".to_owned());
    let text = report(&s).facts.text(report(&s).choice());
    assert!(text.contains("Recent problems (1)") && !text.contains("refused: other"), "{text}");
    toggle_problems(&mut s);
    let text = report(&s).facts.text(report(&s).choice());
    assert!(!text.contains("Recent problems") && !text.contains("permission denied"), "{text}");
}

fn fake_claude(dir: &Path) -> PathBuf {
    let bin = dir.join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    let record = dir.join("claude-record.json");
    let reply = "TITLE: Save freezes the window\nSTEPS: 1. Press Save\nEXPECTED: It saves\nACTUAL: It hangs at /Users/hridyaagrawal/amp";
    let script = format!(
        "import json, os, sys\nprompt = sys.stdin.buffer.read().decode('utf-8')\nopen({record:?}, 'w', encoding='utf-8').write(json.dumps({{'argv': sys.argv[1:], 'env': sorted(os.environ), 'prompt': prompt}}))\nprint(json.dumps({{'type': 'result', 'result': {reply:?}}}))\n",
        record = record.display().to_string(),
    );
    program(&bin, "claude", &script);
    record
}

fn with_claude(dir: &Path) -> State {
    let mut s = State::blank();
    s.agent_bar.home = Some(Home::in_folder(dir, vec![dir.join("bin")], None));
    s.agent_bar.scan();
    s
}

#[test]
fn the_drafting_agent_has_no_tools_no_connection_to_kelvin_and_only_the_text_that_was_ticked() {
    let dir = scratch("report-agent");
    let record = fake_claude(&dir);
    let mut seen: Vec<(bool, Value)> = Vec::new();
    for board in [false, true] {
        let mut s = with_claude(&dir);
        let offer = super::agent::offered(&mut s, false);
        assert_eq!(offer.as_deref(), Some("Claude"));
        begin(&mut s, setup(facts(true), offer.as_deref(), None, None));
        with(&mut s, |report| report.line = rune::TextEdit::new("It froze for hridyaagrawal"));
        if board {
            toggle_board(&mut s);
        }
        draft_with_agent(&mut s);
        assert_eq!(stage(&s), Stage::Drafting);
        until(&mut s, "the draft", |s| stage(s) != Stage::Drafting);
        assert_eq!((stage(&s), report(&s).title.text.as_str()), (Stage::Draft, "Save freezes the window"));
        assert!(report(&s).body.text.contains("It hangs at ~/amp"), "{}", report(&s).body.text);
        seen.push((board, serde_json::from_str(&std::fs::read_to_string(&record).unwrap()).unwrap()));
    }
    for (board, held) in &seen {
        let argv = held["argv"].to_string();
        assert!(argv.contains("--strict-mcp-config") && !argv.contains("mcp-config\",\"{") && !argv.contains("--allowedTools") && !argv.contains("attach"), "no MCP server is configured: {argv}");
        let env: Vec<&str> = held["env"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
        assert!(!env.iter().any(|key| key.starts_with("KELVIN_")), "nothing of Kelvin's reaches the agent: {env:?}");
        let prompt = held["prompt"].as_str().unwrap();
        assert!(prompt.contains("User's line: It froze for <user>") && !prompt.contains(USER) && prompt.contains("You have no tools"), "{prompt}");
        assert_eq!(prompt.contains("secret-amp.kicad_pcb") && prompt.contains("SecretLib"), *board, "{prompt}");
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn only_claude_and_codex_draft_without_tools_and_neither_launch_names_kelvin() {
    let dir = scratch("report-launch");
    let work = dir.join("work");
    for (name, drafts) in [("claude", true), ("codex", true), ("droid", false)] {
        let program = program(&dir, name, "print('x')\n");
        let found = crate::shell::agentbar::agents::detect(&[dir.clone()]);
        let agent = found.iter().find(|agent| agent.program == program).expect("detected");
        let launch = agent.launch_text("hello", &work, vec![("PATH".to_owned(), "/bin".to_owned()), ("KELVIN_ATTACH_TOKEN".to_owned(), "secret".to_owned())]);
        assert_eq!(launch.is_some(), drafts, "{name}");
        if let Some(launch) = launch {
            let all = format!("{:?}{:?}", launch.args, launch.env);
            assert!(!all.contains("mcp_servers") && !all.contains("--attach") && !all.contains("secret") && !all.contains("KELVIN_"), "{name}: {all}");
            assert!(launch.files.is_empty() && launch.stdin == "hello");
        }
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn untick_the_board_box_and_a_draft_written_with_board_details_is_thrown_away() {
    let dir = scratch("report-invalidate");
    fake_claude(&dir);
    let mut s = with_claude(&dir);
    begin(&mut s, setup(facts(true), Some("Claude"), None, None));
    with(&mut s, |report| report.line = rune::TextEdit::new("It froze"));
    toggle_board(&mut s);
    draft_with_agent(&mut s);
    until(&mut s, "the draft", |s| stage(s) != Stage::Drafting);
    assert_eq!(report(&s).agent_board, Some(true));
    with(&mut s, |report| report.body = rune::TextEdit::new("Edited by hand"));
    toggle_board(&mut s);
    assert_eq!((stage(&s), report(&s).title.text.as_str(), report(&s).body.text.as_str()), (Stage::Ask, "", ""), "the board-derived draft is cleared");
    assert!(report(&s).notice.as_deref().is_some_and(|notice| notice.contains("Board details were taken out")));
    toggle_board(&mut s);
    draft_with_agent(&mut s);
    toggle_board(&mut s);
    assert_eq!(stage(&s), Stage::Ask, "a run in progress with board details stops when the box is unticked");
    assert!(report(&s).run.is_none());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn escape_stops_a_drafting_agent_and_returns_to_the_form_with_the_line_kept() {
    let dir = scratch("report-drafting-escape");
    fake_claude(&dir);
    let mut s = with_claude(&dir);
    begin(&mut s, setup(facts(false), Some("Claude"), None, None));
    with(&mut s, |report| report.line = rune::TextEdit::new("It froze"));
    draft_with_agent(&mut s);
    assert_eq!(stage(&s), Stage::Drafting);
    escape_through_palette(&mut s);
    assert_eq!((stage(&s), report(&s).line.text.as_str()), (Stage::Ask, "It froze"));
    assert!(report(&s).run.is_none());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_brief_stays_under_600_characters() {
    let brief = draft::prompt("", "");
    let held = brief.split("\n\nUser's line").next().unwrap();
    assert!(held.chars().count() < 600, "{} characters", held.chars().count());
}

#[test]
fn a_real_failure_with_project_data_reaches_the_prompt_the_address_the_clipboard_and_gh_only_while_the_box_is_ticked() {
    let dir = scratch("report-consent");
    let (program, record) = fake_gh(&dir, "ok");
    let mut s = crate::test_ref::installed_pic();
    let document = s.engine.as_ref().unwrap().design().dir.clone();
    s.ui.feedback.command = Some("common.Control.save");
    s.say(Kind::SaveFailed, "Save failed", "/Users/hridyaagrawal/secretproj/amp.kicad_pcb: Permission denied; U3 uses SecretLib:LM7805");
    let secrets = ["secretproj", "SecretLib", "LM7805", "pic_programmer.kicad_pcb"];
    let held = gather(&s, &owner());
    begin(&mut s, setup(held, Some("Claude"), Some(program), Some(document)));
    assert!(report(&s).facts.board.is_some(), "the project is open, so the box is offered");
    let outputs = |s: &State| {
        let report = report(s);
        let (title, body) = report.outgoing();
        let prompt = draft::prompt("It froze", &report.facts.text(report.choice()));
        let url = report.link().unwrap().url;
        let copy = draft::copy_text(&title, &body);
        (prompt, url, copy)
    };
    let mut filed = 0;
    for (round, board) in [false, true, false].into_iter().enumerate() {
        if report(&s).board != board {
            toggle_board(&mut s);
        }
        titled(&mut s, "It froze");
        with(&mut s, |report| report.stage = Stage::Draft);
        let (prompt, url, copy) = outputs(&s);
        for (name, text) in [("prompt", &prompt), ("address", &url), ("clipboard", &copy)] {
            for secret in secrets {
                assert_eq!(text.contains(secret), board, "round {round}, {name}, {secret}: {text}");
            }
            assert!(text.replace("%20", " ").contains("permission denied") && text.contains("common.Control.save"), "the allowlisted summary stays: {name}");
        }
        through_gh(&mut s);
        let stdin = recorded(&record)[filed * 2 + 1]["stdin"].as_str().unwrap().to_owned();
        filed += 1;
        for secret in secrets {
            assert_eq!(stdin.contains(secret), board, "round {round}, gh stdin, {secret}: {stdin}");
        }
        assert!(!stdin.contains("hridyaagrawal"));
        with(&mut s, |report| report.stage = Stage::Draft);
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn stop_while_asking_gh_for_the_account_ends_the_wait_and_keeps_gh_for_another_try() {
    let dir = scratch("report-stop-login");
    let (program, _) = fake_gh(&dir, "hanglogin");
    let mut s = State::blank();
    begin(&mut s, setup(facts(false), None, Some(program), None));
    titled(&mut s, "t");
    review_file(&mut s);
    assert_eq!(stage(&s), Stage::Checking);
    let started = Instant::now();
    escape_through_palette(&mut s);
    until(&mut s, "the stop", |s| stage(s) != Stage::Checking);
    assert!(started.elapsed() < Duration::from_secs(10), "the stop did not wait for gh");
    assert_eq!(stage(&s), Stage::Draft);
    assert!(report(&s).gh.is_some() && report(&s).notice.as_deref().is_some_and(|notice| notice.contains("Stopped before gh named an account")));
    std::fs::remove_dir_all(dir).unwrap();
}
