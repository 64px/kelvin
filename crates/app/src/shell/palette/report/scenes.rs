use std::path::PathBuf;

use rune::TextEdit;

use super::facts::{BoardFacts, Facts, Identity};
use super::gh::Gh;
use super::{Check, Setup, Stage, begin, with};
use crate::shell::State;

const LINE: &str = "Saving the board freezes the window for a minute";

fn fixture(board: bool) -> Facts {
    Facts {
        version: "Kelvin 0.2.1 (release build)".to_owned(),
        system: "Windows, x86_64".to_owned(),
        graphics: "NVIDIA GeForce RTX 4070".to_owned(),
        last_refused: Some("Save failed: ~/boards/amp/amp.kicad_pcb is read-only".to_owned()),
        log: [
            "Library not found: Connector_PinHeader_2.54mm",
            "Footprint U3 uses a library that is not in the table",
            "Save failed: ~/boards/amp/amp.kicad_pcb is read-only",
        ]
        .map(str::to_owned)
        .to_vec(),
        board: board.then(|| BoardFacts { file: "amp.kicad_pcb".to_owned(), items: "62 footprints, 418 tracks, 71 vias, 3 zones, 54 nets, 4 copper layers".to_owned() }),
    }
}

fn open_with(s: &mut State, offer: Option<&str>, gh: Gh) {
    begin(s, Setup { facts: fixture(true), identity: Identity::default(), offer: offer.map(str::to_owned), check: Check::Done(gh) });
}

fn ready() -> Gh {
    Gh::Ready(PathBuf::from("gh"))
}

pub fn form(s: &mut State) {
    open_with(s, Some("Claude"), ready());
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

fn drafted(s: &mut State, offer: Option<&str>, gh: Gh) {
    open_with(s, offer, gh);
    with(s, |report| {
        report.stage = Stage::Draft;
        report.title = TextEdit::new("Saving a board freezes the window");
        report.body = TextEdit::new("**Steps**\n1. Open a board with four copper layers.\n2. Choose File > Save.\n\n**Expected**\nThe board saves in a second.\n\n**Actual**\nThe window stops answering for about a minute, then the save fails with a read-only error.");
    });
}

pub fn draft(s: &mut State) {
    drafted(s, Some("Claude"), ready());
}

pub fn draft_manual(s: &mut State) {
    open_with(s, None, Gh::Missing);
}

pub fn draft_logged_out(s: &mut State) {
    drafted(s, None, Gh::LoggedOut);
}

pub fn confirm(s: &mut State) {
    draft(s);
    with(s, |report| report.stage = Stage::Confirm);
}

pub fn filed(s: &mut State) {
    draft(s);
    with(s, |report| report.stage = Stage::Filed("https://github.com/hridaya423/kelvin/issues/412".to_owned()));
}

pub fn failed(s: &mut State) {
    draft(s);
    with(s, |report| report.stage = Stage::Failed("HTTP 401: Bad credentials. Run gh auth login.".to_owned()));
}
