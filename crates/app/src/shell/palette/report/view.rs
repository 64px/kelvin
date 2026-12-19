use rune::{El, ScrollSpec, TextEdit, col, el, row, text};
use rune_kit::{Checkbox, TextArea, TextInput};

use super::super::super::State;
use super::super::super::chrome::{self, Weight};
use super::super::super::dialog_shell::{Action, Body, Footer, Primary, Spec, Width, dialog};
use super::{Report, Stage, TRACKER, back_to_draft, confirm, copy_link, draft, draft_with_agent, file_now, open_issue, open_on_github, stop_drafting, toggle_board, write_myself};
use crate::theme::{Colors, radius, space, step, text as ty};

const WIDTH: f32 = 640.0;
const LABEL_W: f32 = 112.0;
const LOG_H: f32 = 96.0;

fn line_edit(s: &mut State) -> &mut TextEdit {
    match s.palette.report.as_mut() {
        Some(report) => &mut report.line,
        None => &mut s.palette.spare,
    }
}

fn title_edit(s: &mut State) -> &mut TextEdit {
    match s.palette.report.as_mut() {
        Some(report) => &mut report.title,
        None => &mut s.palette.spare,
    }
}

fn body_edit(s: &mut State) -> &mut TextEdit {
    match s.palette.report.as_mut() {
        Some(report) => &mut report.body,
        None => &mut s.palette.spare,
    }
}

fn label(c: &Colors, words: &str) -> El {
    text(words.to_owned()).font(ty::LABEL_STRONG).color(c.ink)
}

fn hint(c: &Colors, words: impl Into<String>) -> El {
    text(words.into()).font(ty::LABEL).color(c.ink_muted).wrap().w_full()
}

fn fact(c: &Colors, name: &str, value: &str) -> El {
    let shown = text(value.to_owned()).font(ty::MONO).color(c.ink).wrap_anywhere();
    let shown = if value.lines().count() > 3 {
        col().key("report-log").max_h(LOG_H).grow(1.0).min_w(0.0).scroll(ScrollSpec { stick_bottom: false }).scroll_edge_fade(16.0).child(shown)
    } else {
        col().grow(1.0).min_w(0.0).child(shown)
    };
    row().w_full().gap(step::S3).items_start().child(text(name.to_owned()).font(ty::LABEL).color(c.ink_muted).w(LABEL_W)).child(shown)
}

fn facts(s: &State, report: &Report) -> El {
    let c = &s.theme.c;
    let rows = report.facts.rows(report.board);
    let missing = report.facts.board.is_some() && !report.board;
    col().key("report-facts").w_full().gap(step::S1H).child(label(c, "Shared with the report")).child(
        col().w_full().fill(c.well).radius(radius::ROW).border(0.5, c.rule).padding(step::S3).gap(step::S1H).children(rows.iter().map(|(name, value)| fact(c, name, value))).children(missing.then(|| row().gap(step::S3).child(text("Board".to_owned()).font(ty::LABEL).color(c.ink_muted).w(LABEL_W)).child(text("Not included".to_owned()).font(ty::LABEL).color(c.ink_muted)))),
    )
}

fn board_box(s: &State, report: &Report) -> Option<El> {
    let c = &s.theme.c;
    report.facts.board.as_ref()?;
    let said = match (&report.stage, &report.offer) {
        (Stage::Ask, Some(name)) => format!("Adds the file name and the item counts. {name} reads the board only when this is on."),
        _ => "Adds the file name and the item counts. Off by default.".to_owned(),
    };
    Some(col().w_full().gap(step::S1).child(Checkbox::new(report.board).label("Include my board details").on_toggle(toggle_board).build(&s.theme.kit).key("report-board")).child(hint(c, said)))
}

fn field(s: &State, name: &str, input: El) -> El {
    col().w_full().gap(step::S1).child(label(&s.theme.c, name)).child(input)
}

fn ask(s: &State, report: &Report) -> El {
    let c = &s.theme.c;
    let name = report.offer.clone().unwrap_or_default();
    let line = TextInput::new(&report.line)
        .width(None)
        .label("What went wrong?")
        .placeholder("One line is enough")
        .text_style(ty::BODY)
        .height(space::ROW_H)
        .on_edit(line_edit)
        .on_submit(move |s: &mut State, _| draft_with_agent(s))
        .build(&s.theme.kit)
        .key("report-line")
        .autofocus();
    col().w_full().gap(step::S4).child(field(s, "What went wrong?", line)).children(board_box(s, report)).child(facts(s, report)).child(hint(c, format!("{name} writes a draft from your line and these facts. You edit it before anything leaves Kelvin.")))
}

fn drafting(s: &State, report: &Report) -> El {
    let c = &s.theme.c;
    let name = report.run.as_ref().map(|run| run.name.clone()).unwrap_or_default();
    let reading = if report.board { " It may read the board." } else { "" };
    col().w_full().gap(step::S4).child(text(format!("{name} is writing the report.{reading}")).role("status").font(ty::BODY).color(c.ink).wrap()).child(facts(s, report))
}

fn draft_form(s: &State, report: &Report) -> El {
    let c = &s.theme.c;
    let title = TextInput::new(&report.title).width(None).label("Title").placeholder("What went wrong, in a few words").text_style(ty::BODY).height(space::ROW_H).on_edit(title_edit).build(&s.theme.kit).key("report-title").autofocus();
    let body = TextArea::new(&report.body).width(None).label("Description").placeholder("What you did, what you expected, what happened").auto_grow(5, 9).wrap_anywhere().on_edit(body_edit).build(&s.theme.kit).key("report-body");
    col()
        .w_full()
        .gap(step::S4)
        .children(report.notice.clone().map(|notice| text(notice).role("status").font(ty::LABEL).color(c.ink_muted).wrap()))
        .child(field(s, "Title", title))
        .child(field(s, "Description", body))
        .children(board_box(s, report))
        .child(facts(s, report))
}

fn confirm_card(s: &State, report: &Report) -> El {
    let c = &s.theme.c;
    let (title, body) = report.outgoing();
    let repo = draft::repo_of(TRACKER).unwrap_or(TRACKER);
    let sheet = col().key("report-preview").max_h(LOG_H * 2.0).fill(c.well).radius(radius::ROW).border(0.5, c.rule).padding(step::S3).scroll(ScrollSpec { stick_bottom: false }).scroll_edge_fade(16.0).child(text(body).font(ty::MONO).color(c.ink).wrap_anywhere());
    col()
        .w_full()
        .gap(step::S4)
        .child(col().gap(step::S1).child(label(c, "Repository")).child(text(repo.to_owned()).font(ty::MONO).color(c.ink)))
        .child(col().gap(step::S1).child(label(c, "Title")).child(text(title).font(ty::BODY).color(c.ink).wrap()))
        .child(col().gap(step::S1).child(label(c, "Posted as")).child(hint(c, "The GitHub account that gh is signed in to. The issue is public.")))
        .child(col().gap(step::S1).child(label(c, "Exactly this text")).child(sheet))
}

fn settled(s: &State, words: String, url: Option<&str>, error: bool) -> El {
    let c = &s.theme.c;
    col().w_full().gap(step::S2).child(text(words).role(if error { "alert" } else { "status" }).font(ty::BODY).color(if error { c.error } else { c.ink }).wrap()).children(url.map(|url| text(url.to_owned()).key("report-url").font(ty::MONO).color(c.ink).wrap_anywhere()))
}

fn body(s: &State, report: &Report) -> El {
    let repo = draft::repo_of(TRACKER).unwrap_or(TRACKER);
    match &report.stage {
        Stage::Ask => ask(s, report),
        Stage::Drafting => drafting(s, report),
        Stage::Draft => draft_form(s, report),
        Stage::Confirm => confirm_card(s, report),
        Stage::Filing => settled(s, format!("Filing the issue in {repo}\u{2026}"), None, false),
        Stage::Filed(url) => settled(s, "Issue filed.".to_owned(), Some(url), false),
        Stage::Failed(error) => settled(s, format!("gh could not file it: {error}"), None, true),
    }
}

fn button(s: &State, key: &str, label: &str, weight: Weight) -> El {
    chrome::button(&s.theme.kit, key, label, weight)
}

fn footer(s: &State, report: &Report) -> Footer {
    let titled = !report.title.text.trim().is_empty();
    let reason = if titled { None } else { Some("Add a title first") };
    let github = || {
        let action = Action::new("report-github", "Open on GitHub", open_on_github);
        match reason {
            Some(reason) => action.disabled(reason),
            None => action,
        }
    };
    let open_github_primary = || match reason {
        Some(reason) => Primary::Blocked { key: "report-github".to_owned(), label: "Open on GitHub".to_owned(), reason: reason.to_owned() },
        None => Primary::Built(button(s, "report-github", "Open on GitHub", Weight::Primary).default_button().on_press_tx(open_on_github)),
    };
    let close = Some(("Close", super::super::dismiss as fn(&mut State)));
    let summary = report.notice.clone().filter(|_| report.stage == Stage::Draft);
    match &report.stage {
        Stage::Ask => {
            let name = report.offer.clone().unwrap_or_default();
            let primary = if report.line.text.trim().is_empty() {
                Primary::Blocked { key: "report-draft".to_owned(), label: format!("Draft with {name}"), reason: "Write one line first".to_owned() }
            } else {
                Primary::Ready { key: "report-draft".to_owned(), label: format!("Draft with {name}"), press: draft_with_agent }
            };
            Footer::Actions { summary: None, error: false, extra: vec![Action::new("report-myself", "Write it myself", |s, _| write_myself(s))], cancel: close, primary }
        }
        Stage::Drafting => Footer::Actions { summary: None, error: false, extra: Vec::new(), cancel: Some(("Stop", stop_drafting)), primary: Primary::None },
        Stage::Draft if report.can_file() => {
            let file = match reason {
                Some(reason) => Primary::Blocked { key: "report-file".to_owned(), label: "File it now".to_owned(), reason: reason.to_owned() },
                None => Primary::Ready { key: "report-file".to_owned(), label: "File it now".to_owned(), press: confirm },
            };
            Footer::Actions { summary, error: false, extra: vec![github()], cancel: close, primary: file }
        }
        Stage::Draft => Footer::Actions { summary, error: false, extra: Vec::new(), cancel: close, primary: open_github_primary() },
        Stage::Confirm => {
            let repo = draft::repo_of(TRACKER).unwrap_or(TRACKER);
            Footer::Actions { summary: None, error: false, extra: Vec::new(), cancel: Some(("Back", back_to_draft)), primary: Primary::Risky { key: "report-confirm".to_owned(), label: format!("File in {repo}"), press: file_now } }
        }
        Stage::Filing => Footer::Actions { summary: Some("Waiting for gh".to_owned()), error: false, extra: Vec::new(), cancel: None, primary: Primary::None },
        Stage::Filed(_) => Footer::Actions { summary: None, error: false, extra: vec![Action::new("report-copy-link", "Copy link", copy_link)], cancel: close, primary: Primary::Ready { key: "report-open-issue".to_owned(), label: "Open issue".to_owned(), press: open_issue } },
        Stage::Failed(_) => Footer::Actions { summary: None, error: true, extra: vec![Action::new("report-retry", "Try again", |s, _| back_to_draft(s))], cancel: close, primary: open_github_primary() },
    }
}

pub fn view(s: &State, report: &Report, window: [f32; 2]) -> El {
    let content = el().key("report").w_full().px(space::DIALOG_PAD).py(step::S4).child(body(s, report));
    let spec = Spec {
        key: "palette",
        scrim: "palette-scrim",
        content: "report-dialog",
        role: "dialog",
        title: "Report a problem".to_owned(),
        subject: None,
        width: Width::Fixed(WIDTH),
        height_hint: None,
        top: None,
        click_outside: false,
        close: Some(super::super::dismiss),
    };
    dialog(s, window, spec, Body::Scroll(content), footer(s, report))
}
