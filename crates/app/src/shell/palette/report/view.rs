use rune::{El, ScrollSpec, TextEdit, col, el, row, text};
use rune_kit::glyphs;
use rune_kit::{Checkbox, TextArea, TextInput};

use super::super::super::State;
use super::super::super::chrome::{self, Weight};
use super::super::super::dialog_shell::{Action, Body, Footer, Primary, Spec, Width, dialog};
use super::{Delivery, Report, Stage, TRACKER, back_to_draft, check_github, copy_link, copy_report, discard, draft, draft_with_agent, file_now, leave, open_browser, open_issue, remove_problem, review_browser, review_file, stop_drafting, stop_job, toggle_board, toggle_problems, write_myself};
use crate::theme::{Colors, radius, space, step, text as ty};

const WIDTH: f32 = 640.0;
const LABEL_W: f32 = 112.0;
const LOG_H: f32 = 112.0;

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

fn repo() -> &'static str {
    draft::repo_of(TRACKER).unwrap_or(TRACKER)
}

fn well(c: &Colors) -> El {
    col().w_full().fill(c.well).radius(radius::ROW).border(0.5, c.rule).padding(step::S3).gap(step::S1H)
}

fn fact(c: &Colors, name: &str, value: &str) -> El {
    row().w_full().gap(step::S3).items_start().child(text(name.to_owned()).font(ty::LABEL).color(c.ink_muted).w(LABEL_W)).child(col().grow(1.0).min_w(0.0).child(text(value.to_owned()).font(ty::MONO).color(c.ink).wrap_anywhere()))
}

fn problem_row(s: &State, index: usize, summary: String, shown: String) -> El {
    let c = &s.theme.c;
    let remove = chrome::icon_button(c, format!("report-remove-{index}"), &glyphs::CLOSE, space::FIELD_H, false).label("Leave this problem out").help("Leave this out of the report").on_press(move |s: &mut State| remove_problem(s, summary.clone()));
    row().w_full().gap(step::S2).items_start().child(col().grow(1.0).min_w(0.0).child(text(shown).font(ty::MONO).color(c.ink).wrap_anywhere())).child(remove)
}

fn facts(s: &State, report: &Report) -> El {
    let c = &s.theme.c;
    let choice = report.choice();
    let mut lines = well(c).key("report-facts");
    for (name, value) in report.facts.lines(choice) {
        lines = lines.child(fact(c, name, &value));
    }
    if report.facts.board.is_some() && !report.board {
        lines = lines.child(fact(c, "Board", "Not included: the file name, item counts and the text of each problem stay out."));
    }
    let shown = report.facts.shown_problems(choice);
    let count = if report.problems { format!("Recent problems ({})", shown.len()) } else { "Recent problems".to_owned() };
    let toggle = Checkbox::new(report.problems).label(count).on_toggle(toggle_problems).build(&s.theme.kit).key("report-problems");
    let mut list = col().key("report-log").w_full().gap(step::S1);
    for (index, (summary, text_shown)) in shown.iter().cloned().enumerate() {
        list = list.child(problem_row(s, index, summary, text_shown));
    }
    let problems = if !report.problems {
        hint(c, "Left out of the report.")
    } else if shown.is_empty() {
        hint(c, "No problems recorded.")
    } else {
        col().w_full().max_h(LOG_H).scroll(ScrollSpec { stick_bottom: false }).scroll_edge_fade(16.0).child(list)
    };
    col().key("report-shared").w_full().gap(step::S1H).child(label(c, "Shared with the report")).child(lines).child(well(c).child(toggle).child(problems))
}

fn board_box(s: &State, report: &Report) -> Option<El> {
    let c = &s.theme.c;
    report.facts.board.as_ref()?;
    Some(col().w_full().gap(step::S1).child(Checkbox::new(report.board).label("Include my board details").on_toggle(toggle_board).build(&s.theme.kit).key("report-board")).child(hint(c, "Adds the board file name, the item counts and the text of problems from this board.")))
}

fn field(s: &State, name: &str, input: El) -> El {
    col().w_full().gap(step::S1).child(label(&s.theme.c, name)).child(input)
}

fn ask(s: &State, report: &Report) -> El {
    let c = &s.theme.c;
    let name = report.offer.clone().unwrap_or_default();
    let line = TextInput::new(&report.line).width(None).label("What went wrong?").placeholder("One line is enough").text_style(ty::BODY).height(space::ROW_H).on_edit(line_edit).build(&s.theme.kit).key("report-line").autofocus();
    col().w_full().gap(step::S4).child(field(s, "What went wrong?", line)).children(board_box(s, report)).child(facts(s, report)).child(hint(c, format!("Draft with {name} sends your description and the facts above to {name}. Nothing is posted to GitHub.")))
}

fn drafting(s: &State, report: &Report) -> El {
    let c = &s.theme.c;
    let name = report.run.as_ref().map(|run| run.name.clone()).or_else(|| report.offer.clone()).unwrap_or_default();
    col()
        .w_full()
        .gap(step::S4)
        .child(col().w_full().gap(step::S1).child(label(c, "Your description")).child(text(report.line.text.trim().to_owned()).font(ty::BODY).color(c.ink).wrap()))
        .child(text(format!("{name} is writing the report from your description and the facts below.")).role("status").font(ty::BODY).color(c.ink).wrap())
        .child(facts(s, report))
}

fn draft_form(s: &State, report: &Report) -> El {
    let c = &s.theme.c;
    let title = TextInput::new(&report.title).width(None).label("Title").placeholder("What went wrong, in a few words").text_style(ty::BODY).height(space::ROW_H).on_edit(title_edit).build(&s.theme.kit).key("report-title").autofocus();
    let body = TextArea::new(&report.body).width(None).label("Description").placeholder("What you did, what you expected, what happened").auto_grow(5, 9).wrap_anywhere().on_edit(body_edit).build(&s.theme.kit).key("report-body");
    col()
        .w_full()
        .gap(step::S4)
        .child(hint(c, format!("This goes to {} on GitHub, a public tracker. You review the exact text before anything is sent.", repo())))
        .child(field(s, "Title", title))
        .child(field(s, "Description", body))
        .children(board_box(s, report))
        .child(facts(s, report))
}

fn exact_text(s: &State, report: &Report) -> El {
    let c = &s.theme.c;
    let (_, body) = report.outgoing();
    col().w_full().gap(step::S1).child(label(c, "Exactly this text")).child(well(c).key("report-preview").child(text(body).font(ty::MONO).color(c.ink).wrap_anywhere()))
}

fn confirm_card(s: &State, report: &Report) -> El {
    let c = &s.theme.c;
    let (title, _) = report.outgoing();
    let line = |name: &str, value: String| col().w_full().gap(step::S1).child(label(c, name)).child(text(value).font(ty::BODY).color(c.ink).wrap());
    let top = match report.delivery {
        Delivery::Gh => col()
            .w_full()
            .gap(step::S4)
            .child(line("Repository", format!("{} (public)", repo())))
            .child(line("Posting as", report.account.clone().unwrap_or_default()))
            .child(hint(c, "Kelvin files this through gh as that account. It is public as soon as it posts.")),
        Delivery::Browser => col()
            .w_full()
            .gap(step::S4)
            .child(line("Destination", format!("{}/issues/new, opened in your browser", repo())))
            .child(hint(c, "Your browser receives this text in the address. A long report is cut to fit; Copy report copies all of it. Nothing is posted until you submit the issue on GitHub.")),
    };
    col().w_full().gap(step::S4).child(top).child(line("Title", title)).child(exact_text(s, report))
}

fn settled(s: &State, words: String, url: Option<&str>, error: bool) -> El {
    let c = &s.theme.c;
    col().w_full().gap(step::S2).child(text(words).role(if error { "alert" } else { "status" }).font(ty::BODY).color(if error { c.error } else { c.ink }).wrap()).children(url.map(|url| text(url.to_owned()).key("report-url").font(ty::MONO).color(c.ink).wrap_anywhere()))
}

fn body(s: &State, report: &Report) -> El {
    let c = &s.theme.c;
    let stage = match &report.stage {
        Stage::Ask => ask(s, report),
        Stage::Drafting => drafting(s, report),
        Stage::Draft => draft_form(s, report),
        Stage::Checking => settled(s, "Asking gh which GitHub account is signed in to github.com\u{2026}".to_owned(), None, false),
        Stage::Confirm => confirm_card(s, report),
        Stage::Filing => settled(s, format!("Filing the issue in {} as {}\u{2026}", repo(), report.account.clone().unwrap_or_default()), None, false),
        Stage::Filed(url) => settled(s, "Issue filed.".to_owned(), Some(url), false),
        Stage::Failed(error) => settled(s, format!("GitHub or gh refused the issue: {error}. Nothing was filed."), None, true),
        Stage::Unknown(why) => settled(s, format!("Kelvin does not know whether the issue was filed: {why}. Check GitHub before you file it again."), None, true),
    };
    col().w_full().gap(step::S4).children(report.notice.clone().map(|notice| text(notice).key("report-notice").role("status").font(ty::LABEL).color(c.ink_muted).wrap())).child(stage)
}

fn button(s: &State, key: &str, label: &str, weight: Weight) -> El {
    chrome::button(&s.theme.kit, key, label, weight)
}

fn footer(s: &State, report: &Report) -> Footer {
    let reason = if report.titled() { None } else { Some("Add a title first") };
    let blocked = |key: &str, label: &str, reason: &str| Primary::Blocked { key: key.to_owned(), label: label.to_owned(), reason: reason.to_owned() };
    let ready = |key: &str, label: &str, press: fn(&mut State)| Primary::Ready { key: key.to_owned(), label: label.to_owned(), press };
    let gated = |key: &str, label: &str, press: fn(&mut State)| match reason {
        Some(reason) => blocked(key, label, reason),
        None => ready(key, label, press),
    };
    let close = Some(("Close", leave_fn as fn(&mut State)));
    let none = |extra: Vec<Action>, cancel, primary| Footer::Actions { summary: None, error: false, extra, cancel, primary };
    match &report.stage {
        Stage::Ask => {
            let name = report.offer.clone().unwrap_or_default();
            let label = format!("Draft with {name}");
            let primary = if report.line.text.trim().is_empty() { blocked("report-draft", &label, "Write one line first") } else { ready("report-draft", &label, draft_with_agent) };
            none(vec![Action::new("report-myself", "Write it myself", |s, _| write_myself(s))], close, primary)
        }
        Stage::Drafting => none(Vec::new(), Some(("Stop", stop_drafting as fn(&mut State))), Primary::None),
        Stage::Draft => {
            let discard = Action::new("report-discard", "Discard draft", |s, _| discard(s)).danger();
            let primary = if report.gh.is_some() { gated("report-file", "Review and file", review_file) } else { gated("report-github", "Open on GitHub", review_browser) };
            let mut extra = Vec::new();
            if report.gh.is_some() {
                let github = Action::new("report-github", "Open on GitHub", |s, _| review_browser(s));
                extra.push(match reason {
                    Some(reason) => github.disabled(reason),
                    None => github,
                });
            }
            extra.push(discard);
            none(extra, close, primary)
        }
        Stage::Checking => none(Vec::new(), Some(("Stop", stop_job as fn(&mut State))), Primary::None),
        Stage::Confirm => match report.delivery {
            Delivery::Gh => {
                let account = report.account.clone().unwrap_or_default();
                none(Vec::new(), Some(("Back", back_to_draft as fn(&mut State))), Primary::Risky { key: "report-confirm".to_owned(), label: format!("File as {account}"), press: file_now })
            }
            Delivery::Browser => none(vec![Action::new("report-copy", "Copy report", copy_report)], Some(("Back", back_to_draft as fn(&mut State))), Primary::Built(button(s, "report-open", "Open on GitHub", Weight::Primary).default_button().on_press(open_browser))),
        },
        Stage::Filing => none(Vec::new(), Some(("Stop", stop_job as fn(&mut State))), Primary::None),
        Stage::Filed(_) => none(vec![Action::new("report-copy-link", "Copy link", copy_link)], close, ready("report-open-issue", "Open issue", open_issue)),
        Stage::Failed(_) => Footer::Actions { summary: None, error: true, extra: vec![Action::new("report-github", "Open on GitHub", |s, _| {
            back_to_draft(s);
            review_browser(s);
        })], cancel: close, primary: ready("report-back", "Back to draft", back_to_draft) },
        Stage::Unknown(_) => {
            let primary = if report.checked_github { ready("report-back", "Back to draft", back_to_draft) } else { blocked("report-back", "Back to draft", "Check GitHub first") };
            Footer::Actions { summary: None, error: true, extra: vec![Action::new("report-check", "Check GitHub", |s, _| check_github(s))], cancel: close, primary }
        }
    }
}

fn leave_fn(s: &mut State) {
    leave(s);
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
        close: Some(leave_fn),
    };
    dialog(s, window, spec, Body::Scroll(content), footer(s, report))
}
