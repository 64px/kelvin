use kelvin_engine::core::{Call, Diff, describe};
use rune::{El, ScrollSpec, col, el, icon, row, spacer, text};
use rune_kit::glyphs;
use serde_json::Value;

use super::State;
use super::chrome::{Cut, surface};
use super::keymap::Action;
use super::attach::RunCard;
use super::model::{AgentSession, Proposal};
use crate::theme::{Colors, motion, radius, size as sizes, space, text as ty};

pub const CARD_W: f32 = 440.0;
const LINE_CHARS: usize = 52;
const LINE_H: f32 = 18.0;
pub(super) const LINES_SHOWN: usize = 12;

pub(super) fn proposal_lines(p: &Proposal) -> usize {
    let wrapped: usize = p.commands.iter().take(p.files).map(|line| line.chars().count().div_ceil(LINE_CHARS).max(1)).sum();
    wrapped + p.commands.len() - p.files.min(p.commands.len())
}

pub(super) fn presence_dot(c: &Colors, busy: bool) -> El {
    let halo = el().key("presence-halo")
        .absolute(-4.0, -4.0)
        .size(14.0, 14.0)
        .radius(radius::FULL)
        .fill(c.ink.alpha(0.18))
        .looping(motion::breathe(1.0, 0.0));
    el().size(6.0, 6.0).radius(radius::FULL).fill(c.ink).children(busy.then_some(halo))
}

fn elapsed(secs: u32) -> String {
    format!("{}:{:02}", secs / 60, secs % 60)
}

fn short(text: String) -> String {
    text.chars().take(80).collect()
}

pub(super) fn activity(tool: &str, args: &Value) -> String {
    if let Some(why) = args["why"].as_str().filter(|text| !text.trim().is_empty()) {
        return why.trim().chars().take(80).map(|c| if c.is_control() { ' ' } else { c }).collect();
    }
    let words = match tool {
        "render" if args["view"].as_str() == Some("schematic") => "Looking at the schematic",
        "render" => "Looking at the board",
        "search" => "Looking for a command",
        "open" => "Opening the design",
        "check" => "Running the check",
        "query" if args["name"].as_str().is_some_and(|name| name.starts_with("schematic.")) => "Reading the schematic",
        "summary" | "query" => "Reading the design",
        "find" => "Finding items in the design",
        "edit" | "apply_batch" => return serde_json::from_value::<Vec<Call>>(args["calls"].clone()).map_or_else(|_| "Working".to_owned(), |calls| short(describe(&calls))),
        "save" => "Saving the design",
        "undo" => "Taking the last change back",
        "redo" => "Making the change again",
        "vcs" => "Using Git",
        "project" => "Working on the project",
        _ => "Working",
    };
    words.to_owned()
}

pub(super) fn changed(diff: &Diff) -> String {
    let counts = [(diff.added.len(), "added"), (diff.modified.len(), "changed"), (diff.removed.len(), "removed")];
    counts.into_iter().filter(|(count, _)| *count > 0).map(|(count, verb)| format!("{count} {verb}")).collect::<Vec<_>>().join(", ")
}

pub fn presence(s: &State, session: &AgentSession) -> El {
    let c = &s.theme.c;
    let pending = s.doc.agent.proposal.is_some();
    let doing = if pending { "Waiting for your review".to_owned() } else { session.activity.clone() };
    row()
        .key("agent")
        .h(space::ROW_H)
        .px(space::ROW_PAD)
        .gap(space::ROW_PAD)
        .items_center()
        .max_w(280.0)
        .radius(radius::CHIP)
        .fill(c.hover)
        .role("status")
        .label(format!("{} is attached", session.name))
        .child(presence_dot(c, !pending))
        .child(text(session.name.clone()).font(ty::LABEL_STRONG).color(c.ink))
        .child(Cut::Tail.text(doing).font(ty::LABEL).color(c.ink_muted).shrink())
        .child(text(elapsed(session.elapsed_s)).font(ty::FIGURE).color(c.ink_muted))
}

fn button(s: &State, key: &str, label: &str, caps: Vec<String>, primary: bool) -> El {
    super::chrome::button_caps(&s.theme.kit, &s.theme.c, key, label, caps, super::chrome::Weight::of(primary))
}

fn answers(s: &State) -> El {
    let c = &s.theme.c;
    let line = row().padding(8.0).pt(12.0).gap(8.0).items_center();
    let reject = |label, primary| button(s, "reject", label, s.keymap.caps(Action::RejectProposal), primary).on_press(|s: &mut State| s.run(Action::RejectProposal));
    if s.proposal_stale() {
        return line
            .child(el().ml(4.0).size(sizes::STATUS_DOT, sizes::STATUS_DOT).radius(radius::FULL).fill(c.error).a11y_hidden())
            .child(text("No longer applies").font(ty::LABEL_STRONG).color(c.ink))
            .child(spacer())
            .child(reject("Dismiss", true));
    }
    line.child(spacer())
        .child(reject("Reject", false))
        .child(button(s, "accept", "Accept", s.keymap.caps(Action::AcceptProposal), true).on_press(|s: &mut State| s.run(Action::AcceptProposal)))
}

pub fn proposal(s: &State, p: &Proposal, width: f32) -> El {
    let c = &s.theme.c;
    let line = |(index, cmd): (usize, &String)| {
        let line = text(cmd.clone()).font(if index < p.files { ty::MONO } else { ty::LABEL }).help(cmd.clone());
        if index < p.files { line.color(c.ink).wrap() } else { crate::shell::chrome::cut(line.color(c.ink_muted).max_lines(1), cmd, Cut::Middle) }
    };
    let ghost = s.agents.ghost.as_ref();
    let status = ghost.map(|ghost| {
        if let Some(reason) = &ghost.stale {
            format!("No longer applies: {reason}")
        } else if s.engine.as_ref().is_some_and(|engine| engine.revision() != ghost.revision) {
            "Updating the preview…".to_owned()
        } else {
            ghost.words().unwrap_or_else(|| "DRC near the change: not checked".to_owned())
        }
    });
    let mut commands = col()
        .key("proposal-lines")
        .padding(10.0)
        .gap(2.0)
        .radius(radius::ROW)
        .fill(c.well)
        .children(p.commands.iter().enumerate().map(line));
    if let Some(ghost) = ghost
        && ghost.stale.is_none()
        && s.engine.as_ref().is_some_and(|engine| engine.revision() == ghost.revision)
        && let super::ghost_diff::Drc::Delta { new, .. } = &ghost.drc
    {
        for (index, finding) in new.iter().enumerate() {
            commands = commands.child(text(finding.clone()).key(format!("proposal-risk-{index}")).font(ty::LABEL).color(c.ink).wrap());
        }
    }
    let answers_in_bar = s.agent_bar.open && super::agentbar::waiting(s);
    let lines = if answers_in_bar { 4 } else { LINES_SHOWN };
    if status.is_some() || proposal_lines(p) > lines {
        commands = commands.max_h(LINE_H * lines as f32).scroll(ScrollSpec { stick_bottom: false })
            .scroll_edge_fade(LINE_H).focusable(true).role("region").label("Proposed changes and new violations");
    }
    surface(c)
        .key("proposal")
        .w(width)
        .on_layout(|s: &mut State, [_, y, _, height]| s.agent_bar.card_bottom = Some(y + height))
        .padding(4.0)
        .transition(motion::rise(motion::MODERATE, motion::MODERATE_EXIT, -6.0))
        .role(if answers_in_bar { "region" } else { "dialog" })
        .label(format!("Proposal from {}", p.author))
        .child(
            col().px(12.0)
                .pt(10.0)
                .pb(12.0)
                .gap(6.0)
                .child(row().gap(8.0).items_center().child(icon(&glyphs::SPARKLE, 14.0).color(c.ink)).child(text(format!("Proposal from {}", p.author)).font(ty::LABEL).color(c.ink_muted)))
                .child(Cut::Tail.text(p.title.clone()).font(ty::BODY_STRONG).color(c.ink))
                .child(text(p.summary.clone()).font(ty::LABEL).color(c.ink_muted))
                .children(status.map(|words| text(words).key("proposal-status").font(ty::LABEL_STRONG).color(c.ink).wrap())),
        )
        .child(commands.mx(8.0))
        .children((!answers_in_bar).then(|| answers(s)))
}

pub(super) fn proposal_card(s: &State, frame: &super::frame::Frame) -> Option<El> {
    if !crate::ai_switch::on(s) {
        return None;
    }
    let proposal = s.doc.agent.proposal.as_ref()?;
    let [_, _, free_w, _] = frame.focus_rect(s);
    let width = CARD_W.min((free_w - 2.0 * space::EDGE).max(0.0));
    Some(frame.pin_in_focus(s, row().key("proposal-row").justify_center().child(self::proposal(s, proposal, width)), Some(56.0), Some(space::EDGE), None, Some(space::EDGE)))
}

pub(super) fn agent_run_card(s: &State, frame: &super::frame::Frame, notices: Option<[f32; 2]>) -> Option<El> {
    let card = s.agents.run_card.as_ref()?;
    if !crate::ai_switch::on(s) || s.doc.agent.proposal.is_some() {
        return None;
    }
    let [_, _, free_w, free_h] = frame.focus_rect(s);
    let below = if s.agent_bar.open { super::agentbar::LIFT + 2.0 * space::ROW_H } else { 0.0 };
    let width = CARD_W.min((free_w - 2.0 * space::EDGE).max(0.0));
    let top = 56.0 + notices.map_or(0.0, |[_, h]| h + space::ROW_PAD);
    Some(frame.pin_in_focus(s, row().key("run-row").justify_end().child(run_card(s, card, width, free_h - top - space::ROW_PAD - below)), Some(top), Some(space::EDGE), None, None))
}

fn run_card(s: &State, card: &RunCard, width: f32, height: f32) -> El {
    let c = &s.theme.c;
    let caps = |action| if width < CARD_W { Vec::new() } else { s.keymap.caps(action) };
    let step_word = if card.steps == 1 { "step" } else { "steps" };
    let mut details = col().key("run-details").gap(4.0).padding(space::ROW_PAD);
    match &card.review {
        None => {
            details = details.child(Cut::Tail.text(card.latest.clone()).font(ty::BODY_STRONG).color(c.ink))
                .child(text("Comparing with the saved design…").font(ty::LABEL).color(c.ink_muted));
        }
        Some(Err(error)) => {
            details = details
                .child(text("Could not compare the changes. Check the saved design before you decide.").font(ty::LABEL).color(c.warning).wrap())
                .child(super::explain::details(error, c));
        }
        Some(Ok(review)) => {
            for line in &review.summaries {
                details = details.child(text(line.clone()).font(ty::LABEL_STRONG).color(c.ink).wrap());
            }
            let item = |line: &String| text(line.clone()).font(ty::LABEL).color(c.ink).wrap();
            details = details.children(review.items.iter().take(2).map(item));
            for picture in &review.pictures {
                let (w, h) = picture.size();
                let wide = (width - 5.0 * space::ROW_PAD).max(1.0);
                details = details.child(el().size(wide, wide * h as f32 / w as f32).pixels(picture).role("img").label("Before, after and changes"));
            }
            details = details.children(review.items.iter().skip(2).map(item));
        }
    }
    let notice = card.person_changed.then(|| row().gap(space::ROW_PAD).items_center()
        .child(el().size(sizes::STATUS_DOT, sizes::STATUS_DOT).radius(radius::FULL).fill(c.warning).a11y_hidden())
        .child(text("You changed the design during this run. Undo run stops at your change.").font(ty::LABEL).color(c.ink).shrink().wrap()));
    let body = col().key("run-lines").mx(space::ROW_PAD).radius(radius::ROW).fill(c.well)
        .max_h((height - if card.person_changed { 160.0 } else { 112.0 }).clamp(56.0, 400.0))
        .scroll(ScrollSpec { stick_bottom: false }).scroll_edge_fade(LINE_H).focusable(true).role("region").label("Changes since the last save").child(details);
    surface(c)
        .key("agent-run")
        .w(width)
        .padding(4.0)
        .transition(motion::rise(motion::MODERATE, motion::MODERATE_EXIT, -6.0))
        .role("dialog")
        .label(format!("Run from {}", card.author))
        .child(col().px(12.0).py(space::ROW_PAD).gap(4.0)
            .child(row().gap(space::ROW_PAD).items_center()
                .child(icon(&glyphs::SPARKLE, 14.0).color(c.ink))
                .child(Cut::Tail.text(format!("{} · {} {step_word}", card.author, card.steps)).font(ty::BODY_STRONG).color(c.ink).shrink()))
            .child(text("Changes since the last save").font(ty::LABEL).color(c.ink_muted))
            .children(notice))
        .child(body)
        .child(row().padding(space::ROW_PAD).gap(space::ROW_PAD).items_center()
            .child(spacer())
            .child(button(s, "undo-run", "Undo run", caps(Action::UndoAgentRun), false).on_press(|s: &mut State| s.run(Action::UndoAgentRun)))
            .child(button(s, "keep-run", "Keep", caps(Action::KeepAgentRun), true).on_press(|s: &mut State| s.run(Action::KeepAgentRun))))
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use kelvin_ax::ax::TOOLS;
    use kelvin_ax::do_keys::Keys;
    use kelvin_ax::do_tool::{Answer, run};

    use super::activity;

    type Log = Vec<(String, Value)>;

    fn recorded(log: &mut Log, tool: &str, args: Value) -> Result<Answer, String> {
        log.push((tool.to_owned(), args));
        Ok(Answer { text: "{}".to_owned(), png_base64: Vec::new() })
    }

    #[test]
    fn the_presence_line_never_shows_a_tool_name() {
        let mut tools: Vec<&str> = TOOLS.iter().map(|def| def.name).collect();
        tools.extend(["open", "do", "execute", "plugin", "vcs", "project", "preview_batch", "redo"]);
        for tool in &tools {
            let words = activity(tool, &json!({}));
            assert!(!words.is_empty() && words != *tool && words != tool.replace('_', " "), "{tool}: {words}");
        }
        assert_eq!(activity("render", &json!({})), "Looking at the board");
        assert_eq!(activity("render", &json!({ "view": "schematic" })), "Looking at the schematic");
        assert_eq!(activity("search", &json!({})), "Looking for a command");
        assert_eq!(activity("open", &json!({})), "Opening the design");
        assert_eq!(activity("check", &json!({})), "Running the check");
        assert_eq!(activity("execute", &json!({ "why": "Moving 6 capacitors near U3" })), "Moving 6 capacitors near U3");
        let long = "x".repeat(120);
        assert_eq!(activity("do", &json!({ "why": long })).chars().count(), 80);
    }

    #[test]
    fn why_reaches_the_inner_call_truncated_at_eighty_characters() {
        let mut log = Log::new();
        run(&mut log, &mut Keys::default(), recorded, json!({ "code": "return 1;", "verify": "none", "why": "y".repeat(120) })).unwrap();
        let sent = log.iter().find(|(tool, _)| tool == "execute").expect("the execute inner call").1["why"].as_str().unwrap();
        assert_eq!(sent.chars().count(), 80);
        let mut log = Log::new();
        run(&mut log, &mut Keys::default(), recorded, json!({ "code": "return 1;", "verify": "none" })).unwrap();
        let sent = log.iter().find(|(tool, _)| tool == "execute").expect("the execute inner call").1.clone();
        assert!(sent.get("why").is_none(), "{sent}");
    }
}
