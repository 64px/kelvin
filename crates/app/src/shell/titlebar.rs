use rune::{Color, Cursor, Cx, El, el, icon, row, text};

use super::chrome::{disabled_with, icon_button};
use super::frame::{BAR_H, Frame};
use super::keymap::{Action, alt_name};
use super::model::Severity;
use super::open::Opening;
use super::palette::menu::{Menu, Pick, Row};
use super::palette::{Target, disabled};
use super::{State, View, agent, checks, hud, icons, project_menu, workspace};
use crate::theme::{Colors, motion, radius, size, space, step, text as ty};

const ITEM_Y: f32 = (BAR_H - space::ROW_H) / 2.0;
const GAP: f32 = 8.0;
const NARROW: f32 = 1100.0;
const TITLE_MIN: f32 = 96.0;
const TITLE_UNMEASURED: f32 = 160.0;
const RIGHT_UNMEASURED: f32 = 400.0;
const TOGGLE_BESIDE_TITLE: f32 = space::ROW_H + 8.0;
const OPEN_TOGGLE_INSET: f32 = 36.0;
const SPLIT_ANCHOR: &str = "view-split";

pub fn mac_titlebar() -> rune::Titlebar {
    rune::Titlebar::new(BAR_H).traffic_lights(20.0, 19.0)
}

pub fn leading(cx: &Cx<State>) -> f32 {
    cx.chrome_insets().leading
}

const MENU_UNMEASURED: f32 = 76.0;

fn menu_w(cx: &Cx<State>) -> f32 {
    cx.layout_size(super::palette::menubar::BUTTON).map_or(MENU_UNMEASURED, |[w, _]| w)
}

fn lead_start(cx: &Cx<State>) -> f32 {
    if cfg!(target_os = "macos") { (leading(cx) + 4.0).max(space::EDGE) } else { space::EDGE + menu_w(cx) + 4.0 }
}

fn bare_title_x(cx: &Cx<State>, menu: bool) -> f32 {
    if cfg!(target_os = "macos") { (leading(cx) + 12.0).max(space::EDGE) } else if menu { lead_start(cx) } else { space::EDGE }
}

fn band(c: &Colors, left: f32) -> El {
    el().key("titlebar")
        .pin(Some(left), Some(0.0), Some(0.0), None)
        .h(BAR_H)
        .fill(c.panel)
        .border_sides([0.0, 0.0, 0.5, 0.0], c.rule)
        .window_drag()
}

fn stop(control: El, rank: i32) -> El {
    control.tab_index(rank).preserve_focus_on_press(true)
}

fn toggle(s: &State, key: &str, glyph: &'static rune::Icon, name: &str, on: bool, action: Action, off: Option<&'static str>) -> El {
    let c = &s.theme.c;
    let button = icon_button(c, key.into(), glyph, space::ROW_H, on).fill(Color::TRANSPARENT).role("switch").label(name).checked(on);
    match off {
        Some(reason) => disabled_with(button, Some(reason)),
        None => button.help(s.action_name(action)).help_keys(s.keymap.caps(action)).on_press_tx(move |s: &mut State, tx| {
            if tx.by_keys() {
                tx.instant();
            }
            super::dock::run_by_key(s, tx.by_keys(), action);
        }),
    }
}

fn dock_toggle(s: &State, key: &str, glyph: &'static rune::Icon, name: &str, side: super::dock::Side, action: Action, off: Option<&'static str>) -> El {
    let on = super::dock::stored_open(s, side);
    toggle(s, key, glyph, name, on, action, off)
}

fn hidden_reason(s: &State, side: super::dock::Side, width: f32, none: &'static str) -> Option<&'static str> {
    if !super::dock::has_content(s, side) {
        Some(none)
    } else if super::dock::stored_open(s, side) && width <= 0.0 {
        Some("Hidden while the window is this narrow")
    } else {
        None
    }
}

fn title_button(s: &State, room: f32) -> El {
    let c = &s.theme.c;
    let list = workspace::tabs(s);
    let name = list.iter().find(|tab| tab.active).map_or_else(|| "Kelvin".to_owned(), |tab| tab.title.clone());
    let others = || list.iter().filter(|tab| !tab.active);
    let proposal = others().any(|tab| tab.agent.is_some());
    let attention = (proposal || others().any(|tab| tab.unsaved)).then(|| if proposal { c.accent } else { c.ink_muted });
    let edited = hud::unsaved(s);
    let open = s.palette.menu.as_ref().is_some_and(|menu| menu.anchor == Some(project_menu::ANCHOR));
    let chevron = el()
        .ml(-4.0)
        .child(icon(&icons::CHEVRON_DOWN, 12.0).color(c.ink_muted))
        .children(attention.map(|fill| el().key("project-attention").absolute(9.0, -2.0).size(size::DOT, size::DOT).radius(radius::FULL).fill(fill).a11y_hidden()));
    let mut button = row()
        .key(project_menu::ANCHOR)
        .h(space::ROW_H)
        .max_w(room)
        .px(4.0)
        .gap(GAP)
        .items_center()
        .radius(radius::ROW)
        .fill(if open { c.selected_wash } else { Color::TRANSPARENT })
        .hover(c.hover)
        .press(c.pressed)
        .cursor(Cursor::Pointer)
        .motion(motion::FAST)
        .role("button")
        .label(if edited { format!("{name}, edited, switch project") } else { format!("{name}, switch project") })
        .help("Switch project")
        .on_press_tx(|s: &mut State, tx| {
            tx.instant();
            project_menu::toggle(s);
        })
        .child(text(name).font(ty::BODY_STRONG).color(c.ink).truncate_middle().min_w(0.0).shrink())
        .child(chevron)
        .children(edited.then(|| text("Edited").font(ty::BODY).color(c.ink_muted)));
    if list.len() > 1 {
        button = button.help_keys(s.keymap.caps(Action::NextTab));
    }
    button
}

fn home_button(c: &Colors) -> El {
    row()
        .key(project_menu::ANCHOR)
        .h(space::ROW_H)
        .px(4.0)
        .gap(GAP)
        .items_center()
        .radius(radius::ROW)
        .hover(c.hover)
        .press(c.pressed)
        .cursor(Cursor::Pointer)
        .motion(motion::FAST)
        .role("button")
        .label("Kelvin, back to the start")
        .on_press(|s: &mut State| crate::project_manager::welcome::open(s))
        .child(text("Kelvin").font(ty::BODY_STRONG).color(c.ink))
}

fn mark(severity: Severity, count: usize, c: &Colors) -> El {
    row().gap(step::S1H).items_center().child(checks::severity_mark(severity, c)).child(text(count.to_string()).font(ty::FIGURE).color(c.ink))
}

fn checks_button(s: &State) -> El {
    let c = &s.theme.c;
    let live = matches!(s.ui.view, View::Board | View::Schematic) && matches!(s.opening, Opening::Ready);
    let counted = (live && s.checks.ran()).then(|| {
        let badges = s.checks.badges().unwrap_or([(0, false); 3]);
        (badges[0].0, badges[1].0)
    });
    let label = match counted {
        Some((errors, warnings)) => format!("Checks, {errors} errors, {warnings} warnings"),
        None => "Checks, not checked yet".to_owned(),
    };
    let button = row()
        .key("checks")
        .h(space::ROW_H)
        .pl(8.0)
        .pr(step::S2H)
        .gap(GAP)
        .items_center()
        .radius(radius::CHIP)
        .fill(if live && super::dock::stored_open(s, super::dock::Side::Bottom) && super::dock::bottom_tab(s) == super::dock::BottomTab::Checks { c.active } else { Color::TRANSPARENT })
        .role("button")
        .label(label)
        .child(icon(&icons::CHECKS, 16.0).color(c.ink_muted))
        .child(text("Checks").font(ty::BODY_MEDIUM).color(c.ink))
        .children(counted.map(|(errors, warnings)| row().gap(GAP).items_center().child(mark(Severity::Error, errors, c)).child(mark(Severity::Warning, warnings, c))));
    if !live {
        return disabled_with(button, Some("Checks run on the board and the schematic"));
    }
    let button = button
        .hover(c.hover)
        .press(c.pressed)
        .press_scale(motion::PRESS_SCALE)
        .cursor(Cursor::Pointer)
        .motion(motion::FAST)
        .on_press_tx(|s: &mut State, tx| {
            if tx.by_keys() {
                tx.instant();
            }
            super::dock::run_by_key(s, tx.by_keys(), Action::ToggleChecks);
        });
    match counted {
        Some(_) => {
            let name = s.action_name(Action::ToggleChecks);
            let name = if s.checks.shown == checks::Checker::Design && s.engine.as_ref().is_some_and(|engine| s.checks.stale(engine.revision())) {
                format!("{name} \u{00b7} Out of date")
            } else {
                name
            };
            button.help(name).help_keys(s.keymap.caps(Action::ToggleChecks))
        }
        None => button.help("Not checked yet"),
    }
}

fn split_rows(s: &State) -> Vec<Row> {
    let pair = s.workspace.split;
    let mut rows: Vec<Row> = super::palette::menubar::SPLIT_MENU
        .iter()
        .filter(|(_, partner, _)| *partner != s.ui.view && workspace::split::available(s, *partner))
        .map(|(label, partner, action)| {
            let target = Target::Command(*action);
            let off = disabled(s, &target);
            Row::Item { label: s.tr(label).to_owned(), keys: s.keymap.caps(*action), pick: Pick::Run(target), disabled: off, checked: Some(pair.on && pair.holds(*partner) && pair.holds(s.ui.view)) }
        })
        .collect();
    if workspace::split::active(s) {
        let target = Target::Command(Action::SwapSplitSides);
        let off = disabled(s, &target);
        rows.push(Row::Separator);
        rows.push(Row::Item { label: s.tr("Swap Sides").to_owned(), keys: s.keymap.caps(Action::SwapSplitSides), pick: Pick::Run(target), disabled: off, checked: None });
    }
    if pair.on {
        let target = Target::Command(Action::CloseSplit);
        let off = disabled(s, &target);
        rows.push(Row::Item { label: s.tr("Close Split").to_owned(), keys: s.keymap.caps(Action::CloseSplit), pick: Pick::Run(target), disabled: off, checked: None });
    }
    rows
}

pub(super) fn toggle_split_menu(s: &mut State) {
    if s.palette.menu.as_ref().is_some_and(|menu| menu.anchor == Some(SPLIT_ANCHOR)) {
        s.palette.menu = None;
        return;
    }
    let rows = split_rows(s);
    if !rows.is_empty() {
        s.palette.menu = Some(Menu { at: [0.0, 0.0], rows, open: None, open_sub: None, clear: None, anchor: Some(SPLIT_ANCHOR) });
    }
}

fn split_control(s: &State, frame: &Frame) -> Option<El> {
    if !workspace::split::possible(s) {
        return None;
    }
    let c = &s.theme.c;
    let narrow = workspace::split::stored_both(s) && frame.free()[2] < super::dock::SPLIT_MIN_CANVAS_W;
    let active = workspace::split::stored_both(s) && !narrow;
    let help = if narrow {
        "Too narrow for two editors. Make the window wider."
    } else if active {
        "Show one editor"
    } else {
        "Show two editors side by side"
    };
    let main = icon_button(c, "view-split-toggle".into(), &icons::SPLIT, space::ICON_BUTTON, active)
        .role("switch")
        .label("Split view")
        .checked(active)
        .help(help)
        .help_keys(s.keymap.caps(Action::SplitView))
        .on_press_tx(|s: &mut State, tx| {
            if tx.by_keys() {
                tx.instant();
            }
            super::dock::run_by_key(s, tx.by_keys(), Action::SplitView);
        })
        .on_secondary_press(|s: &mut State, _, _| toggle_split_menu(s));
    let chevron = row()
        .key("view-split-menu")
        .w(14.0)
        .h(space::ICON_BUTTON)
        .center()
        .radius(radius::BUTTON)
        .hover(c.hover)
        .press(c.pressed)
        .press_scale(motion::PRESS_SCALE)
        .cursor(Cursor::Pointer)
        .motion(motion::FAST)
        .role("button")
        .label("Split view menu")
        .help("Split view menu")
        .on_press(|s: &mut State| toggle_split_menu(s))
        .on_secondary_press(|s: &mut State, _, _| toggle_split_menu(s))
        .child(icon(&icons::CHEVRON_DOWN, 12.0).color(c.ink_muted));
    Some(
        row()
            .key(SPLIT_ANCHOR)
            .h(space::ROW_H)
            .gap(2.0)
            .items_center()
            .child(main)
            .child(chevron),
    )
}

fn right_cluster(s: &State, window_w: f32, editing: bool, frame: &Frame) -> El {
    let presence = s.doc.agent.session.as_ref().filter(|_| editing && window_w >= NARROW).map(|session| agent::presence(s, session));
    let no_panel = hidden_reason(s, super::dock::Side::Right, frame.inspector, "This view has no inspector");
    stop(row().key("bar-right"), 3)
        .pin(None, Some(ITEM_Y), Some(space::EDGE), None)
        .h(space::ROW_H)
        .gap(4.0)
        .items_center()
        .children(presence)
        .children(split_control(s, frame))
        .child(hud::search_trigger(s).mr(4.0))
        .children(editing.then(|| checks_button(s)))
        .children(editing.then(|| dock_toggle(s, "bar-inspector", &icons::INSPECTOR, "Inspector", super::dock::Side::Right, Action::ToggleInspector, no_panel)))
}

pub fn view(s: &State, cx: &Cx<State>, frame: &Frame) -> El {
    let c = &s.theme.c;
    let window_w = cx.layout_size("shell").map_or(1440.0, |[w, _]| w);
    let editing = !s.manager.shown;
    let home = s.manager.shown && s.engine.is_none();
    let local = |x: f32| x - frame.bar_x();
    let toggle_x = if frame.sidebar > 0.0 { frame.sidebar - OPEN_TOGGLE_INSET } else { lead_start(cx) };
    let title_x = if frame.sidebar > 0.0 { frame.sidebar + 12.0 } else if editing { toggle_x + TOGGLE_BESIDE_TITLE } else { bare_title_x(cx, !home) };
    let right_w = cx.layout_size("bar-right").map_or(RIGHT_UNMEASURED, |[w, _]| w);
    let switch_end = window_w - space::EDGE - right_w - GAP;
    let switch_max = (switch_end - hud::SWITCH_W).max(title_x + TITLE_MIN + GAP);
    let room = if home { switch_end - title_x } else { (switch_max - GAP - title_x).max(TITLE_MIN) };
    let title_w = cx.layout_size(project_menu::ANCHOR).map_or(TITLE_UNMEASURED, |[w, _]| w);
    let switch_x = ((window_w - hud::SWITCH_W) / 2.0).max(title_x + title_w + GAP).min(switch_max);
    let title = if home { home_button(c) } else { title_button(s, room) };
    let menu = (!cfg!(target_os = "macos") && !home).then(|| {
        let open = s.palette.menu.as_ref().is_some_and(|menu| menu.anchor == Some(super::palette::menubar::BUTTON));
        let button = row()
            .key(super::palette::menubar::BUTTON)
            .h(space::ROW_H)
            .px(8.0)
            .gap(step::S1H)
            .items_center()
            .radius(radius::ROW)
            .fill(if open { c.active } else { Color::TRANSPARENT })
            .hover(c.hover)
            .press(c.pressed)
            .cursor(Cursor::Pointer)
            .motion(motion::FAST)
            .role("button")
            .label("Menu")
            .help("Menu")
            .help_keys([alt_name()])
            .on_press(|s: &mut State| super::palette::menu::toggle_bar(s, None))
            .child(icon(&icons::MENU, 16.0).color(c.ink_muted))
            .child(text("Menu").font(ty::BODY_MEDIUM).color(c.ink));
        stop(button, 1).absolute(local(space::EDGE), ITEM_Y)
    });
    let sidebar_off = hidden_reason(s, super::dock::Side::Left, frame.sidebar, "This view has no sidebar");
    let sidebar = editing.then(|| stop(dock_toggle(s, "bar-sidebar", &icons::SIDEBAR, "Sidebar", super::dock::Side::Left, Action::ToggleLeftDock, sidebar_off), 1).absolute(local(toggle_x), ITEM_Y));
    band(c, frame.bar_x())
        .children(menu)
        .children(sidebar)
        .child(stop(title, 1).absolute(local(title_x), ITEM_Y))
        .children((!home).then(|| stop(hud::switch(s), 1).absolute(local(switch_x), ITEM_Y)))
        .child(right_cluster(s, window_w, editing, frame))
}

pub fn plain(s: &State, cx: &Cx<State>, name: String, edited: bool) -> El {
    let c = &s.theme.c;
    let title = row()
        .key("bar-title")
        .h(space::ROW_H)
        .gap(GAP)
        .items_center()
        .child(text(name).font(ty::BODY_STRONG).color(c.ink))
        .children(edited.then(|| text("Edited").font(ty::BODY).color(c.ink_muted)));
    band(c, 0.0)
        .child(title.absolute(bare_title_x(cx, false), ITEM_Y))
        .child(stop(row().key("bar-right"), 3).pin(None, Some(ITEM_Y), Some(space::EDGE), None).h(space::ROW_H).child(hud::search_trigger(s)))
}
