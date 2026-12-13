use kelvin_engine::jobs::{RPT_SEVERITY_ERROR, RPT_SEVERITY_WARNING};
use rune::{Align, Color, Cursor, Drag, El, GrowthSpec, Icon, Key, KeyEvent, Phase, Side, Tx, col, el, icon, row, spacer, text};
use rune_kit::{Button, ButtonVariant, Checkbox, ControlSize, Kit, SegmentedControl, TextInput};

use super::edit::{CheckPick, pick, pick_now};
use super::run::{Checker, Problem, Row, Section, without_severity};
use super::{panel_kit, row_key, severity_mark};
use super::super::chrome::{glide, hovered, icon_button};
use super::super::keymap::Action;
use super::super::model::{Place, Severity, Violation, length};
use super::super::{List, SCH_IU_NM, State, icons};
use crate::theme::{Colors, motion, radius, space, step, stroke, text as ty};

const DETAIL_DEFAULT: f32 = 340.0;
const DETAIL_MIN: f32 = 280.0;
const MARK_CELL: f32 = 16.0;
const ITEM_CELL: f32 = 52.0;
const LOC_CELL: f32 = 120.0;
const GROUP_H: f32 = 26.0;
const STAMP_HIDE_W: f32 = 820.0;
const WORD_HIDE_W: f32 = 700.0;
const COUNTS_HIDE_W: f32 = 560.0;
const MORE_MENU_W: f32 = 280.0;

static PREVIOUS: Icon = Icon {
    name: "kelvin-marker-previous",
    view: 16.0,
    body: r#"<g fill="none" stroke="currentColor" stroke-width="1.25" stroke-linecap="round" stroke-linejoin="round"><path d="M4.5 10L8 6.5L11.5 10"/></g>"#,
};
static NEXT: Icon = Icon {
    name: "kelvin-marker-next",
    view: 16.0,
    body: r#"<g fill="none" stroke="currentColor" stroke-width="1.25" stroke-linecap="round" stroke-linejoin="round"><path d="M4.5 6.5L8 10L11.5 6.5"/></g>"#,
};
static MORE: Icon = Icon {
    name: "kelvin-checks-more",
    view: 16.0,
    body: r#"<g fill="currentColor"><circle cx="3.5" cy="8" r="1.1"/><circle cx="8" cy="8" r="1.1"/><circle cx="12.5" cy="8" r="1.1"/></g>"#,
};

pub(super) fn short_item(item: &str) -> String {
    if let Some(rest) = item.strip_prefix("Footprint ") {
        return rest.split_whitespace().next().unwrap_or_default().to_owned();
    }
    if let Some((_, tail)) = item.rsplit_once(" of ") {
        return tail.split_whitespace().next().unwrap_or_default().to_owned();
    }
    item.split_whitespace().next().unwrap_or_default().to_owned()
}

fn item_label(s: &State, v: &Violation) -> String {
    let id = v.ids.first();
    let component = id.and_then(|id| s.doc.components.iter().find(|c| c.symbols.iter().any(|r| r.id == *id))).map(|c| c.reference.clone());
    let footprint = || {
        let (id, (_, board)) = (id?, s.engine.as_ref()?.design().board.as_ref()?);
        board.footprints.iter().find(|fp| fp.uuid == *id || fp.pads.iter().any(|pad| pad.uuid == *id)).map(|fp| fp.reference().to_owned())
    };
    match component.or_else(footprint) {
        Some(reference) if !reference.contains(' ') => reference,
        _ => v.items.first().map_or_else(String::new, |item| short_item(item)),
    }
}

fn location(s: &State, v: &Violation) -> String {
    let scale = match v.place {
        Place::Sheet(_) => i64::from(SCH_IU_NM),
        Place::Board { .. } => 1,
    };
    let (x, _) = length(i64::from(v.at.x) * scale, s.doc.cursor.units);
    let (y, _) = length(i64::from(v.at.y) * scale, s.doc.cursor.units);
    format!("{x}, {y}")
}

fn elapsed(seconds: f64) -> String {
    if seconds >= 60.0 { format!("{} min {} s", seconds as u64 / 60, seconds as u64 % 60) } else { format!("{seconds:.2} s") }
}

fn stamp_text(s: &State) -> String {
    if let Some(running) = &s.checks.running {
        if !running.busy {
            return "Starting\u{2026}".to_owned();
        }
        let phase = running.progress.message();
        let phase = if phase.is_empty() { "Starting\u{2026}".to_owned() } else { phase };
        return match running.progress.fraction() {
            Some(fraction) => format!("{phase} \u{2014} {}%", (fraction * 100.0) as u64),
            None => phase,
        };
    }
    if let Some((seconds, cancelled)) = s.checks.finished() {
        if cancelled {
            return format!("Cancelled after {}", elapsed(seconds));
        }
        let ago = s.ui.now - s.checks.done_at;
        let relative = if s.checks.done_at == 0.0 || ago < 60.0 {
            "just now".to_owned()
        } else if ago < 3600.0 {
            format!("{} min ago", (ago / 60.0) as u64)
        } else {
            format!("{} h ago", (ago / 3600.0) as u64)
        };
        let stamp = format!("Completed in {}, {relative}", elapsed(seconds));
        let stale = s.checks.shown == Checker::Design && s.engine.as_ref().is_some_and(|engine| s.checks.stale(engine.revision()));
        return if stale { format!("{stamp} \u{00b7} out of date") } else { stamp };
    }
    if s.checks.problem.as_ref().is_some_and(|problem| problem.checker == s.checks.shown) {
        return "Not run".to_owned();
    }
    "Not checked yet".to_owned()
}

fn run_why(s: &State) -> Option<String> {
    let available = s.engine.as_ref().is_some_and(|engine| match s.checks.shown {
        Checker::Electrical => engine.design().schematic.is_some(),
        Checker::Design => engine.design().board.is_some(),
    });
    let short = s.checks.shown.short();
    if s.checks.running.is_some() {
        Some(format!("A check is running. Cancel it to start {short} again."))
    } else if !available {
        Some(format!("Open a {} to run {short}.", if s.checks.shown == Checker::Design { "board" } else { "schematic" }))
    } else {
        None
    }
}

fn segments(s: &State, k: &Kit) -> El {
    let selected = match (s.checks.shown, s.checks.page()) {
        (Checker::Design, Section::Parity) => 2,
        (Checker::Design, _) => 0,
        (Checker::Electrical, _) => 1,
    };
    SegmentedControl::new(&["DRC", "ERC", "Parity"], Some(selected))
        .fit()
        .label("Checker")
        .on_pick(|s: &mut State, i, tx| {
            if tx.by_keys() {
                tx.instant();
            }
            match i {
                0 => {
                    s.show_checker(Checker::Design);
                    s.show_page(Section::Violations);
                }
                1 => {
                    s.show_checker(Checker::Electrical);
                    s.show_page(Section::Violations);
                }
                _ => {
                    s.show_checker(Checker::Design);
                    s.show_page(Section::Parity);
                }
            }
        })
        .build(k)
        .key("checks-checker")
}

fn severity_chip(s: &State, severity: Severity, bit: i32, name: &str, badge: (usize, bool), show_counts: bool, c: &Colors) -> El {
    let on = s.checks.severities() & bit != 0;
    let (count, overflowed) = badge;
    let chip = row().key(format!("checks-show-{name}"))
        .h(space::FIELD_H)
        .px(step::S2)
        .gap(step::S1H)
        .items_center()
        .radius(radius::TIP)
        .fill(if on { c.active } else { Color::TRANSPARENT })
        .hover(c.hover).press(c.pressed)
        .cursor(Cursor::Pointer)
        .motion(motion::FAST)
        .role("checkbox")
        .checked(on)
        .label(format!("Show {name}"))
        .focusable(true)
        .help(if on { format!("Hide {name}") } else { format!("Show {name}") })
        .on_press_tx(move |s: &mut State, tx| {
            if tx.by_keys() {
                tx.instant();
            }
            s.toggle_severity(bit);
        })
        .child(el().size(step::S2H, step::S2H).center().opacity(if on { 1.0 } else { 0.45 }).child(severity_mark(severity, c)));
    let chip = if show_counts {
        chip.child(text(format!("{count}{}", if overflowed { "+" } else { "" })).font(ty::FIGURE).color(if on { c.ink } else { c.ink_muted }))
    } else {
        chip
    };
    chip
}

fn ignored_chip(s: &State, count: usize, show_word: bool, show_counts: bool, c: &Colors) -> El {
    let on = s.checks.page() == Section::Ignored;
    let chip = row().key("checks-ignored-chip")
        .h(space::FIELD_H)
        .px(step::S2)
        .gap(step::S1H)
        .items_center()
        .radius(radius::TIP)
        .fill(if on { c.active } else { Color::TRANSPARENT })
        .hover(c.hover).press(c.pressed)
        .cursor(Cursor::Pointer)
        .motion(motion::FAST)
        .role("checkbox")
        .checked(on)
        .label("Ignored tests")
        .focusable(true)
        .help("Ignored tests")
        .on_press_tx(move |s: &mut State, tx| {
            if tx.by_keys() {
                tx.instant();
            }
            let back = if s.checks.page() == Section::Ignored { Section::Violations } else { Section::Ignored };
            s.show_page(back);
        })
        .child(el().size(step::S2H, step::S2H).center().child(severity_mark(Severity::Exclusion, c)));
    let chip = if show_counts { chip.child(text(count.to_string()).font(ty::FIGURE).color(if on { c.ink } else { c.ink_muted })) } else { chip };
    if show_word {
        chip.child(text("ignored").font(ty::LABEL).color(if on { c.ink } else { c.ink_muted }))
    } else {
        chip
    }
}

pub fn dock_header(s: &State, dock_w: f32) -> El {
    let c = &s.theme.c;
    let k = panel_kit(c);
    let show_stamp = dock_w >= STAMP_HIDE_W;
    let show_word = dock_w >= WORD_HIDE_W;
    let show_counts = dock_w >= COUNTS_HIDE_W;
    let badges = s.checks.badges().unwrap_or([(0, false); 3]);
    let step_button = |key: &str, glyph: &'static Icon, action: Action| {
        icon_button(c, key.into(), glyph, space::ICON_BUTTON, false)
            .role("button")
            .label(s.action_name(action))
            .help(s.action_name(action))
            .help_keys(s.keymap.caps(action))
            .on_press_tx(move |s: &mut State, tx| super::super::dock::run_by_key(s, tx.by_keys(), action))
    };
    let run = if s.checks.running.is_some() {
        Button::new("Cancel")
            .variant(ButtonVariant::Submit)
            .control_size(ControlSize::Regular)
            .help(s.action_name(Action::CancelCheck))
            .on_press_tx(|s: &mut State, tx| super::super::dock::run_by_key(s, tx.by_keys(), Action::CancelCheck))
            .build(&k)
            .key("checks-run")
    } else {
        let action = if s.checks.shown == Checker::Design { Action::RunDrc } else { Action::RunErc };
        let why = run_why(s);
        Button::new(format!("Run {}", s.checks.shown.short()))
            .variant(ButtonVariant::Submit)
            .control_size(ControlSize::Regular)
            .disabled(why.is_some())
            .help(why.unwrap_or_else(|| s.action_name(action)))
            .on_press_tx(move |s: &mut State, tx| super::super::dock::run_by_key(s, tx.by_keys(), action))
            .build(&k)
            .key("checks-run")
    };
    let stamp = show_stamp.then(|| stamp_text(s)).map(|words| crate::shell::chrome::cut(text(words.clone()).font(ty::LABEL).color(c.ink_muted), &words, crate::shell::chrome::Cut::Tail).key("checks-stamp"));
    row().key("checks-header")
        .h(space::CONTROL)
        .px(step::S4)
        .gap(step::S2)
        .items_center()
        .child(segments(s, &k))
        .child(severity_chip(s, Severity::Error, RPT_SEVERITY_ERROR, "errors", badges[0], show_counts, c))
        .child(severity_chip(s, Severity::Warning, RPT_SEVERITY_WARNING, "warnings", badges[1], show_counts, c))
        .child(ignored_chip(s, badges[2].0, show_word, show_counts, c))
        .child(spacer())
        .children(stamp)
        .child(step_button("checks-previous", &PREVIOUS, Action::PrevMarker))
        .child(step_button("checks-next", &NEXT, Action::NextMarker))
        .child(run)
        .child(
            icon_button(c, "checks-more".into(), &MORE, space::ICON_BUTTON, s.checks.more_open)
                .role("button")
                .label("More check actions")
                .help("Options, save report, delete markers")
                .on_press(|s: &mut State| s.checks.more_open = !s.checks.more_open),
        )
}

pub fn overlay(s: &State) -> Option<El> {
    if !s.checks.more_open {
        return None;
    }
    let c = &s.theme.c;
    let k = panel_kit(c);
    let busy = s.checks.running.is_some();
    let option = |label: &str, on: bool, flip: fn(&mut State)| {
        Checkbox::new(on).label(label).disabled(busy).on_toggle(move |s: &mut State| flip(s)).build(&k).key(format!("checks-option-{}", label.to_lowercase().replace(' ', "-")))
    };
    let mut menu = col().key("checks-more-menu").w(MORE_MENU_W).padding(step::S2).gap(step::S1);
    if s.checks.shown == Checker::Electrical {
        menu = menu
            .child(option("Cross-probe Selected Items", s.ui.eeschema.erc_crossprobe, State::toggle_erc_crossprobe))
            .child(option("Center on Cross-probe", s.ui.eeschema.erc_scroll_on_crossprobe, State::toggle_erc_scroll_on_crossprobe))
            .child(option("Show all errors", s.ui.eeschema.erc_show_all_errors, State::toggle_show_all_errors));
    } else {
        menu = menu
            .child(option("Refill all zones before performing DRC", s.checks.refill_zones, |s| s.checks.refill_zones ^= true))
            .child(option("Test for parity between PCB and schematic", s.checks.test_footprints, |s| s.checks.test_footprints ^= true))
            .child(option("Report all errors for each track", s.ui.pcbnew.drc_report_all_track_errors, State::toggle_report_all_track_errors));
    }
    let action = |key: &str, label: &str, pick: CheckPick, k: &Kit| {
        Button::new(label)
            .variant(ButtonVariant::Ghost)
            .control_size(ControlSize::Regular)
            .on_press(move |s: &mut State| {
                pick_now(s, pick.clone());
                s.checks.more_open = false;
            })
            .build(k)
            .key(key.to_owned())
    };
    menu = menu
        .child(el().h(stroke::HAIRLINE).fill(c.rule).my(step::S1))
        .child(action("checks-more-save", "Save report", CheckPick::Save, &k))
        .child(action("checks-more-delete-all", "Delete all markers", CheckPick::DeleteAll(false), &k));
    if s.checks.problem.as_ref().is_some_and(|problem| problem.rules) {
        menu = menu.child(
            Button::new("Show design rules")
                .variant(ButtonVariant::Ghost)
                .control_size(ControlSize::Regular)
                .on_press(|s: &mut State| {
                    s.checks.more_open = false;
                    s.run(Action::DrcRuleEditor);
                })
                .build(&k)
                .key("checks-show-design-rules"),
        );
    }
    Some(
        menu.fill(c.overlay)
            .radius(radius::PANEL)
            .border(0.5, c.edge)
            .shadow(8.0, 24.0, c.shadow)
            .anchored_fit("checks-more", Side::Bottom, Align::End, step::S1)
            .modal_tx(true, |s: &mut State, _tx| s.checks.more_open = false),
    )
}

fn group_row(s: &State, key: String, title: String, count: u32, first: Option<u32>, c: &Colors) -> El {
    let base = row().key(key)
        .h(GROUP_H)
        .px(space::ROW_PAD)
        .gap(step::S2H)
        .items_end()
        .pb(step::HALF)
        .role("heading")
        .label(format!("{title}, {count}"))
        .child(crate::shell::chrome::cut(text(title.clone()).font(ty::LABEL).color(c.ink_muted), &title, crate::shell::chrome::Cut::Tail).shrink())
        .child(spacer())
        .child(text(count.to_string()).font(ty::FIGURE).color(c.ink));
    match first {
        Some(id) => base
            .cursor(Cursor::Pointer)
            .on_press(move |s: &mut State| super::edit::pick_group(s, id, count))
            .on_secondary_press_local(move |s: &mut State, at, _| {
                super::edit::pick_group(s, id, count);
                super::edit::marker_menu(s, id, super::edit::row_rect(at));
            }),
        None => base,
    }
}

fn ignored_row(s: &State, index: usize, c: &Colors) -> El {
    let title = s.checks.ignored().get(index).map(|text| text.trim_start_matches([' ', '\u{2022}']).to_owned()).unwrap_or_default();
    row().key(format!("checks-ignored-{index}"))
        .h(space::ROW_H)
        .px(space::ROW_PAD)
        .gap(step::S2H)
        .items_center()
        .radius(radius::ROW)
        .hover(c.hover).press(c.pressed)
        .role("option")
        .label(title.clone())
        .on_secondary_press(move |s: &mut State, at, _| super::edit::ignored_menu(s, index, [at.x, at.y]))
        .help("Right-click to change the severity of this test")
        .child(el().size(step::S2H, step::S2H).center().child(el().size(6.0, 1.5).radius(radius::FULL).fill(c.ink_muted)))
        .child(crate::shell::chrome::cut(text(title.clone()).font(ty::LABEL).color(c.ink_muted), &title, crate::shell::chrome::Cut::Tail).shrink())
}

fn violation_row(s: &State, v: &Violation, c: &Colors) -> El {
    let id = v.id;
    let selected = s.ui.selected_violation == Some(id) || s.checks.picked.contains(&id);
    let label = item_label(s, v);
    let message = without_severity(&v.message).to_owned();
    let commented = s.checks.node(id).and_then(|node| node.comment.as_ref()).is_some();
    let extra = (v.items.len() > 1).then(|| format!("+{}", v.items.len() - 1));
    row().key(row_key(id))
        .h(space::ROW_H)
        .px(space::ROW_PAD)
        .gap(step::S2H)
        .items_center()
        .radius(radius::ROW)
        .fill(if selected { c.active } else { Color::TRANSPARENT })
        .motion(motion::FAST)
        .cursor(Cursor::Pointer)
        .press(c.pressed)
        .role("option")
        .checked(selected)
        .label(format!("{label}: {message}"))
        .help(v.message.clone())
        .on_press_tx(move |s: &mut State, tx| {
            let mods = tx.mods();
            s.ui.by_key = tx.by_keys();
            super::edit::press_row(s, id, mods.cmd, mods.shift);
            s.ui.by_key = false;
        })
        .on_double_press_tx(move |s: &mut State, tx| {
            if tx.by_keys() {
                tx.instant();
            }
            if let Some(canvas) = super::super::canvas_key(s) {
                tx.focus(canvas, tx.focus_visible());
            }
        })
        .on_secondary_press_local(move |s: &mut State, at, _| super::edit::marker_menu(s, id, super::edit::row_rect(at)))
        .child(el().w(MARK_CELL).center().child(severity_mark(v.severity, c)))
        .child(
            row().w(ITEM_CELL).gap(step::S1).items_center()
                .child(crate::shell::chrome::cut(text(label.clone()).font(ty::LABEL_STRONG).color(if v.severity == Severity::Exclusion { c.ink_muted } else { c.ink }), &label, crate::shell::chrome::Cut::Tail).shrink())
                .children(extra.map(|extra| text(extra).font(ty::FIGURE).color(c.ink_muted))),
        )
        .child(crate::shell::chrome::cut(text(message.clone()).font(if selected { ty::LABEL_STRONG } else { ty::LABEL }).color(c.ink_muted), &message, crate::shell::chrome::Cut::Tail).grow(1.0).shrink().min_w(0.0))
        .children(commented.then(|| icon(&icons::ANNOTATE, 12.0).color(c.ink_muted).a11y_hidden()))
        .child(row().w(LOC_CELL).justify_end().child(text(location(s, v)).font(ty::FIGURE).color(c.ink_muted)))
}

fn list_row(s: &State, i: usize) -> El {
    let c = &s.theme.c;
    match s.checks.rows[i] {
        Row::Marker(id) => match s.doc.violations.iter().find(|v| v.id == id) {
            Some(v) => violation_row(s, v, c),
            None => el().h(space::ROW_H),
        },
        Row::Group { first, count } => {
            let title = s.doc.violations.iter().find(|v| v.id == first).map(|v| v.rule.clone()).unwrap_or_default();
            group_row(s, format!("checks-group-{first}"), title, count, Some(first), c)
        }
        Row::Page { section, count } => group_row(s, format!("checks-page-{section:?}"), section.full_title().to_owned(), count, None, c),
        Row::Ignored(index) => ignored_row(s, index, c),
    }
}

fn list_key(s: &State, i: usize) -> String {
    match s.checks.rows[i] {
        Row::Marker(id) => row_key(id),
        Row::Group { first, .. } => format!("checks-group-{first}"),
        Row::Page { section, .. } => format!("checks-page-{section:?}"),
        Row::Ignored(index) => format!("checks-ignored-{index}"),
    }
}

fn marker_ids(s: &State) -> Vec<u32> {
    s.checks.rows.iter().filter_map(|row| match row { Row::Marker(id) => Some(*id), _ => None }).collect()
}

fn travel(s: &mut State, tx: &mut Tx, id: u32) {
    s.ui.by_key = true;
    s.travel_to_violation(id);
    s.ui.by_key = false;
    tx.scroll_into_view_in("checks-list", row_key(id));
    tx.focus("checks-list", tx.focus_visible());
}

fn focus_canvas(s: &State, tx: &mut Tx) {
    if let Some(canvas) = super::super::canvas_key(s) {
        tx.focus(canvas, tx.focus_visible());
    }
}

fn list_keys(s: &mut State, ev: &KeyEvent, tx: &mut Tx) -> bool {
    if ev.key == Key::Escape {
        focus_canvas(s, tx);
        return true;
    }
    let markers = marker_ids(s);
    if markers.is_empty() {
        return false;
    }
    let current = s.ui.selected_violation.and_then(|id| markers.iter().position(|held| *held == id));
    let at = |index: usize| markers[index];
    match ev.key {
        Key::Down => {
            let next = current.map_or(0, |index| (index + 1).min(markers.len() - 1));
            travel(s, tx, at(next));
            true
        }
        Key::Up => {
            let next = current.map_or(markers.len() - 1, |index| index.saturating_sub(1));
            travel(s, tx, at(next));
            true
        }
        Key::Home => {
            travel(s, tx, at(0));
            true
        }
        Key::End => {
            travel(s, tx, at(markers.len() - 1));
            true
        }
        Key::Enter => {
            let id = at(current.unwrap_or(0));
            if current.is_none() {
                travel(s, tx, id);
            }
            focus_canvas(s, tx);
            true
        }
        Key::Text(ref text) if text == " " => {
            let id = at(current.unwrap_or(0));
            if s.checks.subject(id).is_some_and(|subject| subject.excluded) {
                pick_now(s, CheckPick::RemoveExclusion(id));
            } else {
                pick(s, &CheckPick::Comment(id), tx);
            }
            true
        }
        Key::Delete => {
            let id = at(current.unwrap_or(0));
            pick_now(s, CheckPick::Delete(id));
            tx.focus("checks-list", tx.focus_visible());
            true
        }
        _ => false,
    }
}

fn list(s: &State, c: &Colors) -> El {
    let hover = hovered(s, List::Checks);
    let count = s.checks.rows.len();
    let rows = col().key("violations").growth(GrowthSpec::default()).virtual_rows(count, space::ROW_H, |s: &State, i| list_key(s, i).into(), list_row);
    let body = col().px(step::S1).pb(step::S1).child(glide(List::Checks, hover, space::ROW_H, count, [rows], c));
    crate::shell::chrome::scrolled(
        col().key("checks-list")
            .grow(1.0).min_h(0.0).min_w(0.0)
            .role("listbox")
            .label("Markers")
            .focusable(true)
            .on_key(list_keys),
    )
    .child(body)
}

fn problem_card(k: &Kit, c: &Colors, problem: &Problem) -> El {
    let title = format!("{} incomplete", problem.checker.short());
    let mut said = problem.text.strip_prefix(&format!("{title}: ")).unwrap_or(&problem.text).to_owned();
    if let Some(first) = said.get_mut(..1) {
        first.make_ascii_uppercase();
    }
    let rules = problem.rules.then(|| {
        Button::new("Show design rules")
            .variant(ButtonVariant::Ghost)
            .control_size(ControlSize::Regular)
            .on_press(|s: &mut State| s.run(Action::DrcRuleEditor))
            .build(k)
            .key("checks-show-design-rules")
    });
    row().key("checks-problem")
        .gap(step::S3)
        .px(step::S4)
        .py(step::S3)
        .child(el().w(step::S1).grow(1.0).radius(radius::FULL).fill(c.error))
        .child(
            col().gap(step::S1).min_w(0.0)
                .child(text(title).font(ty::LABEL_STRONG).color(c.ink))
                .child(text(said).font(ty::LABEL).color(c.ink_muted).wrap())
                .children(rules),
        )
}

fn progress_block(s: &State, c: &Colors) -> Option<El> {
    let running = s.checks.running.as_ref().filter(|running| running.busy)?;
    let phase = running.progress.message();
    let phase = if phase.is_empty() { "Starting\u{2026}".to_owned() } else { phase };
    let fraction = running.progress.fraction().map(|f| f as f32);
    let count = (running.phases > 0).then_some((fraction.map_or(0, |at| (at as f64 * running.phases as f64).round() as u64).min(running.phases), running.phases));
    let elapsed = std::time::Duration::from_secs_f64((s.ui.now - running.started).max(0.0));
    Some(
        col().key("checks-progress")
            .transition(motion::enter_only(motion::FAST))
            .px(step::S4)
            .pb(step::S3)
            .gap(step::S1)
            .child(crate::shell::progress::progress_row(c, &phase, count, fraction, Some(elapsed), None)),
    )
}

fn empty_page(s: &State) -> String {
    if s.checks.page() == Section::Parity {
        if let Some(problem) = s.checks.problem.as_ref().filter(|problem| problem.checker == Checker::Design) {
            return problem.text.clone();
        }
        if !s.checks.test_footprints {
            return "The parity test did not run. Open Options, check \u{201c}Test for parity between PCB and schematic\u{201d} and run DRC again.".to_owned();
        }
        if s.checks.drc.as_ref().is_some_and(|f| !f.markers.footprint_tests_run) {
            return "The parity test did not run.".to_owned();
        }
    }
    match s.checks.page() {
        Section::Ignored => "No test is set to ignore.".to_owned(),
        _ if s.checks.hides_markers() => "The filter hides the markers of this page. Press a severity above to show them.".to_owned(),
        Section::Unconnected => "Every connection is routed.".to_owned(),
        _ => "No errors or warnings.".to_owned(),
    }
}

fn note_block(s: &State, k: &Kit, c: &Colors) -> El {
    let shown = s.checks.shown;
    let available = s.engine.as_ref().map(|engine| match shown {
        Checker::Electrical => engine.design().schematic.is_some(),
        Checker::Design => engine.design().board.is_some(),
    });
    let (title, line) = match available {
        None => ("No project".to_owned(), "Open a project to run its checks.".to_owned()),
        Some(false) => match shown {
            Checker::Electrical => ("No schematic".to_owned(), "The project has no schematic to check. Open a project with a schematic to run the ERC.".to_owned()),
            Checker::Design => ("No board".to_owned(), "The project has no board to check. Open a project with a board to run the DRC.".to_owned()),
        },
        Some(true) => {
            let where_ = if shown == Checker::Design { "on the board" } else { "on the canvas" };
            ("Not checked yet".to_owned(), format!("Not checked yet. Run {} to list the markers here and {where_}.", shown.short()))
        }
    };
    let run = (available == Some(true) && !s.checks.ran()).then(|| {
        let action = if shown == Checker::Design { Action::RunDrc } else { Action::RunErc };
        Button::new(format!("Run {}", shown.short()))
            .variant(ButtonVariant::Ghost)
            .control_size(ControlSize::Regular)
            .on_press_tx(move |s: &mut State, tx| super::super::dock::run_by_key(s, tx.by_keys(), action))
            .build(k)
            .key("checks-run-empty")
    });
    col().key("checks-note")
        .px(step::S4)
        .py(step::S3)
        .gap(step::S2)
        .child(text(title).font(ty::LABEL_STRONG).color(c.ink))
        .child(text(line).font(ty::LABEL).color(c.ink_muted).wrap())
        .children(run)
}

fn comment_field(s: &State, v: &Violation, k: &Kit) -> Option<El> {
    let edit = super::edit::comment_of(s, v.id)?;
    let keep = if edit.excluded { "Save comment" } else { "Exclude with comment" };
    let field = TextInput::new(&edit.edit)
        .placeholder("Exclusion comment")
        .label("Exclusion comment")
        .width(None)
        .on_edit(|s: &mut State| &mut s.checks.comment.as_mut().expect("the comment shows while it is in edit").edit)
        .on_submit(|s: &mut State, _| super::edit::commit_comment(s))
        .on_key(|s: &mut State, ev: &rune::KeyEvent, _| {
            let cancel = ev.key == Key::Escape && s.checks.comment.is_some();
            if cancel {
                s.checks.comment = None;
            }
            cancel
        })
        .build(k)
        .key(super::edit::COMMENT_FIELD);
    let keep = Button::new(keep).control_size(ControlSize::Regular).on_press(|s: &mut State| super::edit::commit_comment(s)).build(k).key("checks-comment-keep");
    let cancel = Button::new("Cancel").variant(ButtonVariant::Neutral).control_size(ControlSize::Regular).on_press(|s: &mut State| s.checks.comment = None).build(k).key("checks-comment-cancel");
    Some(col().gap(step::S1H).child(field).child(row().gap(step::S1).child(keep).child(cancel)))
}

fn marker_actions(s: &State, v: &Violation, k: &Kit) -> El {
    let id = v.id;
    let excluded = v.severity == Severity::Exclusion;
    let button = |key: &str, label: &str, pick: CheckPick| {
        Button::new(label).variant(ButtonVariant::Ghost).control_size(ControlSize::Regular).on_press(move |s: &mut State| pick_now(s, pick.clone())).build(k).key(key.to_owned())
    };
    let first = if excluded { button("checks-include", "Remove exclusion", CheckPick::RemoveExclusion(id)) } else { button("checks-exclude", "Exclude", CheckPick::Exclude(id)) };
    let commented = s.checks.node(id).and_then(|node| node.comment.as_ref()).is_some();
    let inspect = s.checks.subject(id).and_then(|subject| super::inspect::kind_of(s.checks.shown, subject.code));
    row().flex_wrap()
        .gap(step::HALF)
        .child(first)
        .child(button("checks-comment", if commented { "Edit comment" } else { "Add comment" }, CheckPick::Comment(id)))
        .children(inspect.map(|kind| button("checks-inspect", kind, CheckPick::Inspect(id))))
        .child(spacer())
        .child(Button::new("Delete marker").variant(ButtonVariant::Danger).control_size(ControlSize::Regular)
            .on_press(move |s: &mut State| pick_now(s, CheckPick::Delete(id))).build(k).key("checks-delete").ml(step::S6))
}

fn detail_marker(s: &State, v: &Violation, k: &Kit, c: &Colors) -> El {
    let comment = s.checks.node(v.id).and_then(|node| node.comment.clone());
    let editing = comment_field(s, v, k);
    let items = v.items.iter().zip(v.ids.iter()).enumerate().map(|(i, (item, item_id))| {
        let item_id = *item_id;
        Button::new(item.clone())
            .variant(ButtonVariant::Ghost)
            .control_size(ControlSize::Regular)
            .help("Select this item")
            .on_press_tx(move |s: &mut State, tx| {
                s.set_selection(std::iter::once(item_id).collect());
                if let Some((lo, hi)) = s.selection_bounds() {
                    s.go_to(lo, hi, !tx.by_keys());
                }
            })
            .build(k)
            .key(format!("checks-item-{i}"))
    });
    col().key("violation-detail")
        .gap(step::S2)
        .child(text(v.rule.clone()).font(ty::BODY_STRONG).color(c.ink).wrap())
        .child(text(without_severity(&v.message).to_owned()).font(ty::BODY).color(c.ink_muted).wrap())
        .child(col().gap(step::S1).items_start().children(items))
        .children(if editing.is_none() { comment.map(|comment| text(comment).font(ty::LABEL).color(c.ink_muted).wrap()) } else { None })
        .children(editing)
        .child(marker_actions(s, v, k))
}

fn detail_summary(s: &State, k: &Kit, c: &Colors) -> El {
    let badges = s.checks.badges().unwrap_or([(0, false); 3]);
    let total = |severity: Severity| s.doc.violations.iter().filter(|v| v.severity == severity).count();
    let mut rules: Vec<(String, u32)> = Vec::new();
    for id in marker_ids(s) {
        if let Some(v) = s.doc.violations.iter().find(|v| v.id == id) {
            match rules.iter_mut().find(|(rule, _)| *rule == v.rule) {
                Some((_, count)) => *count += 1,
                None => rules.push((v.rule.clone(), 1)),
            }
        }
    }
    let action = |key: &str, label: &str, pick: CheckPick, k: &Kit| {
        Button::new(label).variant(ButtonVariant::Ghost).control_size(ControlSize::Regular).on_press(move |s: &mut State| pick_now(s, pick.clone())).build(k).key(key.to_owned())
    };
    let line = |severity: Severity, count: usize, word: &str| {
        row().gap(step::S1H).items_center()
            .child(el().size(step::S2H, step::S2H).center().child(severity_mark(severity, c)))
            .child(text(format!("{count} {word}")).font(ty::LABEL).color(c.ink))
    };
    col().key("checks-summary")
        .gap(step::S2)
        .child(text("Summary").font(ty::BODY_STRONG).color(c.ink))
        .child(line(Severity::Error, badges[0].0, "errors"))
        .child(line(Severity::Warning, badges[1].0, "warnings"))
        .children((badges[2].0 > 0).then(|| line(Severity::Exclusion, badges[2].0, "excluded")))
        .child(text(stamp_text(s)).font(ty::LABEL).color(c.ink_muted).wrap())
        .children(rules.into_iter().map(|(rule, count)| {
            row().gap(step::S2H).items_center()
                .child(crate::shell::chrome::cut(text(rule.clone()).font(ty::LABEL).color(c.ink_muted), &rule, crate::shell::chrome::Cut::Tail).shrink())
                .child(spacer())
                .child(text(count.to_string()).font(ty::FIGURE).color(c.ink))
        }))
        .child(
            row().flex_wrap().gap(step::HALF)
                .child(action("checks-save", "Save report", CheckPick::Save, k))
                .child(action("checks-delete-all", "Delete all markers", CheckPick::DeleteAll(false), k))
                .children((badges[2].0 > 0 || total(Severity::Exclusion) > 0).then(|| action("checks-delete-everything", "Delete exclusions too", CheckPick::DeleteAll(true), k))),
        )
}

fn detail_pane(s: &State, k: &Kit, c: &Colors, dock_w: f32) -> El {
    let width = s.checks.detail_w.clamp(DETAIL_MIN, (dock_w * 0.5).max(DETAIL_MIN));
    let selected = s.ui.selected_violation.and_then(|id| s.doc.violations.iter().find(|v| v.id == id));
    let (key, body) = match super::inspection(s, k, c) {
        Some(report) => ("checks-report-scroll", report),
        None => match selected {
            Some(v) => ("checks-marker-scroll", detail_marker(s, v, k, c)),
            None => ("checks-summary-scroll", detail_summary(s, k, c)),
        },
    };
    col().key("checks-detail-pane")
        .w(width).min_w(0.0)
        .child(crate::shell::chrome::scrolled(col().key(key).grow(1.0).min_h(0.0).px(step::S4).py(step::S3)).child(body))
}

fn detail_splitter(s: &State, dock_w: f32) -> El {
    let c = &s.theme.c;
    let current = s.checks.detail_w;
    let max_w = (dock_w * 0.5).max(DETAIL_MIN);
    let clamp = move |value: f32| value.clamp(DETAIL_MIN, max_w);
    col().key("checks-detail-splitter")
        .w(step::S2)
        .items_center()
        .role("separator")
        .label("Resize detail pane")
        .help("Drag or use the arrow keys to resize; double-click or press Enter to reset")
        .cursor(Cursor::ResizeColumn)
        .focusable(true)
        .tab_index(9)
        .hover(c.hover)
        .press(c.pressed)
        .motion(motion::FAST)
        .on_key(move |s: &mut State, ev: &rune::KeyEvent, tx: &mut Tx| {
            let value = match ev.key {
                Key::Enter => DETAIL_DEFAULT,
                Key::Text(ref text) if text == " " => DETAIL_DEFAULT,
                Key::Left => current + step::S4,
                Key::Right => current - step::S4,
                _ => return false,
            };
            s.checks.detail_w = clamp(value);
            tx.instant();
            true
        })
        .on_drag(move |s: &mut State, d: &mut Drag, tx: &mut Tx| {
            tx.instant();
            if d.phase == Phase::Down {
                d.data = current;
                if d.clicks == 2 {
                    s.checks.detail_w = clamp(DETAIL_DEFAULT);
                    return;
                }
            }
            s.checks.detail_w = clamp(d.data - d.dx);
        })
        .child(el().w(stroke::HAIRLINE).grow(1.0).fill(c.rule))
}

pub fn dock_body(s: &State, dock_w: f32) -> El {
    let c = &s.theme.c;
    let k = panel_kit(c);
    let shown = s.checks.shown;
    let problem = s.checks.problem.as_ref().filter(|problem| problem.checker == shown);
    let available = s.engine.as_ref().map(|engine| match shown {
        Checker::Electrical => engine.design().schematic.is_some(),
        Checker::Design => engine.design().board.is_some(),
    });
    let show_note = available != Some(true) || (!s.checks.ran() && s.checks.running.is_none() && problem.is_none());
    let show_empty = available == Some(true) && s.checks.ran() && s.checks.rows.is_empty() && !(s.checks.page() == Section::Parity && problem.is_some());
    let progress_rule = s.checks.running.as_ref().filter(|running| running.busy).map(|running| {
        let fraction = running.progress.fraction().map_or(1.0, |f| f as f32);
        row().key("checks-progress-rule")
            .h(step::HALF)
            .w_full()
            .child(el().grow(fraction).h_full().fill(c.accent))
            .child(el().grow(1.0 - fraction).h_full().fill(c.rule))
    });
    let area = col().key("checks-list-area")
        .grow(1.0).min_w(0.0).min_h(0.0)
        .px(step::S1)
        .pt(step::S1)
        .children(problem.map(|problem| problem_card(&k, c, problem)))
        .children(progress_block(s, c))
        .children(show_note.then(|| note_block(s, &k, c)))
        .children(show_empty.then(|| {
            col().key("checks-empty").px(step::S3).py(step::S2)
                .child(text(empty_page(s)).font(ty::LABEL).color(c.ink_muted).wrap())
        }))
        .children((!show_note && !s.checks.rows.is_empty()).then(|| list(s, c)));
    let body = if super::comparing(s) {
        crate::shell::chrome::scrolled(col().grow(1.0).min_h(0.0).min_w(0.0)).children(super::inspection(s, &k, c))
    } else {
        row().grow(1.0).min_h(0.0).min_w(0.0).child(area).child(detail_splitter(s, dock_w)).child(detail_pane(s, &k, c, dock_w))
    };
    col().key("checks-dock")
        .grow(1.0).min_h(0.0).w_full().min_w(0.0)
        .children(progress_rule)
        .child(body)
}
