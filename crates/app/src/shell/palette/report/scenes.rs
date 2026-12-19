use std::path::PathBuf;

use rune::TextEdit;

use super::facts::{BoardFacts, Facts, Identity, ProblemFact};
use super::{Delivery, Setup, Stage, begin, with};
use crate::shell::State;

const LINE: &str = "Saving the board freezes the window for a minute";

fn fixture() -> Facts {
    let problem = |id: u64, summary: &str, note: &str| ProblemFact { id, summary: summary.to_owned(), note: Some(note.to_owned()) };
    Facts {
        version: format!("Kelvin {} (release build)", env!("CARGO_PKG_VERSION")),
        kicad: "10.0.8".to_owned(),
        system: "Windows, x86_64".to_owned(),
        graphics: "NVIDIA GeForce RTX 4070".to_owned(),
        problems: vec![
            problem(1, "save failed: permission denied (after common.Control.save) \u{d7}2", "Save failed: ~/boards/amp/amp.kicad_pcb is read-only"),
            problem(2, "load failed: not found (after common.Control.open)", "Library not found: Connector_PinHeader_2.54mm"),
            problem(3, "refused: other", "Footprint U3 uses a library that is not in the table"),
        ],
        board: Some(BoardFacts { file: "amp.kicad_pcb".to_owned(), items: "62 footprints, 418 tracks, 71 vias, 3 zones, 54 nets, 4 copper layers".to_owned() }),
    }
}

fn open_with(s: &mut State, offer: Option<&str>, gh: bool) {
    begin(s, Setup { facts: fixture(), identity: Identity::default(), document: None, offer: offer.map(str::to_owned), gh: gh.then(|| PathBuf::from("gh")), waits: super::gh::Waits::default(), browser: |_| true });
}

pub fn form(s: &mut State) {
    open_with(s, Some("Claude"), true);
    with(s, |report| report.line = TextEdit::new(LINE));
}

pub fn facts(s: &mut State) {
    form(s);
    with(s, |report| report.board = true);
}

pub fn drafting(s: &mut State) {
    facts(s);
    with(s, |report| report.stage = Stage::Drafting);
}

fn drafted(s: &mut State, offer: Option<&str>, gh: bool) {
    open_with(s, offer, gh);
    with(s, |report| {
        report.stage = Stage::Draft;
        report.title = TextEdit::new("Saving a board freezes the window");
        report.body = TextEdit::new("**Steps**\n1. Open a board.\n2. Choose File > Save.\n\n**Expected**\nThe board saves in a second.\n\n**Actual**\nThe window stops answering for about a minute, then the save fails with a read-only error.");
    });
}

pub fn draft(s: &mut State) {
    drafted(s, Some("Claude"), true);
}

pub fn draft_manual(s: &mut State) {
    open_with(s, None, false);
}

pub fn draft_no_gh(s: &mut State) {
    drafted(s, None, false);
}

pub fn confirm(s: &mut State) {
    draft(s);
    with(s, |report| {
        report.delivery = Delivery::Gh;
        report.account = Some("hridaya423".to_owned());
        report.stage = Stage::Confirm;
    });
}

pub fn confirm_browser(s: &mut State) {
    drafted(s, None, false);
    with(s, |report| {
        report.delivery = Delivery::Browser;
        report.stage = Stage::Confirm;
    });
}

pub fn filed(s: &mut State) {
    confirm(s);
    with(s, |report| report.stage = Stage::Filed("https://github.com/hridaya423/kelvin/issues/412".to_owned()));
}

pub fn failed(s: &mut State) {
    confirm(s);
    with(s, |report| report.stage = Stage::Failed("HTTP 422: Validation failed".to_owned()));
}

pub fn unknown(s: &mut State) {
    confirm(s);
    with(s, |report| {
        report.detached = true;
        report.stage = Stage::Unknown("gh did not answer within 60s. It is still running and may still file the issue; Kelvin stopped waiting".to_owned());
    });
}

pub fn quarantined(s: &mut State) {
    draft(s);
    with(s, |report| {
        report.agent_draft = Some(super::AgentDraft { board: true, title: report.title.text.clone(), body: report.body.text.clone() });
    });
}
