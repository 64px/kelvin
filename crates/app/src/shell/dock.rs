use std::path::Path;

use kelvin_app::canvas::fit_scale;
use kelvin_render::fit_margin_px;
use rune::{Cursor, Drag, El, Key, Phase, Tx, col, el, icon, row, spacer, text};
use serde_json::{Value, json};

use super::chrome::{Cut, disclosure, icon_button};
use super::frame::{BAR_H, Frame};
use super::keymap::Action;
use super::open::Opening;
use super::workspace::split;
use super::{State, View, checks, design_blocks, footprint_editor, gerbview, hierarchy, icons, inspector, layers_panel, net_inspector, net_navigator, search_pane, symbol_editor, viewer3d};
use crate::theme::{motion, space, text as ty};
use crate::shell::feedback::Kind;

pub(crate) const MIN_CANVAS_W: f32 = 480.0;
const MIN_CANVAS_H: f32 = 240.0;
const SIDEBAR_MIN: f32 = 200.0;
const SIDEBAR_MAX: f32 = 360.0;
const INSPECTOR_MIN: f32 = 240.0;
const INSPECTOR_MAX: f32 = 400.0;
const BOTTOM_MIN: f32 = 120.0;
const BOTTOM_DEFAULT: f32 = 248.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
    Bottom,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Via {
    Pointer,
    Key,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BottomTab {
    Checks,
    Autoroute,
    Search,
    NetInspector,
    Console,
}

impl BottomTab {
    pub fn label(self) -> &'static str {
        match self {
            BottomTab::Checks => "Checks",
            BottomTab::Autoroute => "Autoroute",
            BottomTab::Search => "Search",
            BottomTab::NetInspector => "Net inspector",
            BottomTab::Console => "Console",
        }
    }

    fn id(self) -> &'static str {
        match self {
            BottomTab::Checks => "checks",
            BottomTab::Autoroute => "autoroute",
            BottomTab::Search => "search",
            BottomTab::NetInspector => "net-inspector",
            BottomTab::Console => "console",
        }
    }

    fn from_id(id: &str) -> Option<BottomTab> {
        match id {
            "checks" => Some(BottomTab::Checks),
            "autoroute" => Some(BottomTab::Autoroute),
            "search" => Some(BottomTab::Search),
            "net-inspector" => Some(BottomTab::NetInspector),
            "console" => Some(BottomTab::Console),
            _ => None,
        }
    }

    fn on_demand(self) -> bool {
        matches!(self, BottomTab::Search | BottomTab::NetInspector | BottomTab::Console)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    pub sidebar_w: f32,
    pub inspector_w: f32,
    pub bottom_h: f32,
    pub sidebar: bool,
    pub inspector: bool,
    pub bottom: bool,
    pub tab: BottomTab,
    pub filter_open: bool,
}

impl Layout {
    pub fn defaults(kind: usize) -> Layout {
        Layout {
            sidebar_w: if kind >= 4 { 300.0 } else { 244.0 },
            inspector_w: 272.0,
            bottom_h: BOTTOM_DEFAULT,
            sidebar: true,
            inspector: true,
            bottom: false,
            tab: if kind >= 4 { BottomTab::Search } else { BottomTab::Checks },
            filter_open: false,
        }
    }

    pub fn all_defaults() -> [Layout; 6] {
        [Layout::defaults(0), Layout::defaults(1), Layout::defaults(2), Layout::defaults(3), Layout::defaults(4), Layout::defaults(5)]
    }

    pub(crate) fn to_value(self) -> Value {
        json!({
            "sidebar_w": self.sidebar_w,
            "inspector_w": self.inspector_w,
            "bottom_h": self.bottom_h,
            "sidebar": self.sidebar,
            "inspector": self.inspector,
            "bottom": self.bottom,
            "tab": self.tab.id(),
            "filter_open": self.filter_open,
        })
    }

    pub(crate) fn from_value(value: &Value, kind: usize) -> Layout {
        let mut layout = Layout::defaults(kind);
        let Some(object) = value.as_object() else { return layout };
        if let Some(w) = object.get("sidebar_w").and_then(Value::as_f64) { layout.sidebar_w = w as f32 }
        if let Some(w) = object.get("inspector_w").and_then(Value::as_f64) { layout.inspector_w = w as f32 }
        if let Some(h) = object.get("bottom_h").and_then(Value::as_f64) { layout.bottom_h = h as f32 }
        if let Some(open) = object.get("sidebar").and_then(Value::as_bool) { layout.sidebar = open }
        if let Some(open) = object.get("inspector").and_then(Value::as_bool) { layout.inspector = open }
        if let Some(open) = object.get("bottom").and_then(Value::as_bool) { layout.bottom = open }
        if let Some(tab) = object.get("tab").and_then(Value::as_str).and_then(BottomTab::from_id) { layout.tab = tab }
        if let Some(open) = object.get("filter_open").and_then(Value::as_bool) { layout.filter_open = open }
        layout
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Resolved {
    pub sidebar: f32,
    pub inspector: f32,
    pub dock: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Slide {
    pub started: f64,
    pub from: Resolved,
    pub to: Resolved,
}

pub fn kind_of(view: View) -> usize {
    match view {
        View::Board => 0,
        View::Schematic => 1,
        View::Gerber => 2,
        View::Board3d => 3,
        View::Footprint => 4,
        View::Symbol => 5,
    }
}

fn kind_name(kind: usize) -> &'static str {
    match kind {
        0 => "board",
        1 => "schematic",
        2 => "gerber",
        3 => "viewer3d",
        4 => "footprint",
        _ => "symbol",
    }
}

const BOARD_TABS: [BottomTab; 5] = [BottomTab::Checks, BottomTab::Autoroute, BottomTab::Search, BottomTab::NetInspector, BottomTab::Console];
const SCHEMATIC_TABS: [BottomTab; 3] = [BottomTab::Checks, BottomTab::Search, BottomTab::Console];
const LIBRARY_TABS: [BottomTab; 2] = [BottomTab::Search, BottomTab::Console];
const NO_TABS: [BottomTab; 0] = [];

pub fn tabs_of(view: View) -> &'static [BottomTab] {
    match view {
        View::Board => &BOARD_TABS,
        View::Schematic => &SCHEMATIC_TABS,
        View::Footprint | View::Symbol => &LIBRARY_TABS,
        View::Gerber | View::Board3d => &NO_TABS,
    }
}

const COMPARE_DOCK_H: f32 = 340.0;

pub(crate) const SPLIT_MIN_CANVAS_W: f32 = 2.0 * split::MIN_HALF + split::DIVIDER;
const NARROW_WINDOW: f32 = 1100.0;

fn bottom_limit(height: f32, rail: f32) -> f32 {
    let room = height - BAR_H - rail;
    let expanded = (room - MIN_CANVAS_H).max(BOTTOM_DEFAULT);
    (room * 0.6).clamp(BOTTOM_MIN, expanded)
}

pub fn resolve(layout: &Layout, window: [f32; 2], rail: f32, want: (Option<f32>, Option<f32>), content: [bool; 3], focus: bool, min_canvas_w: f32) -> Resolved {
    let [width, height] = window;
    let side_open = layout.sidebar && content[0] && !focus;
    let mut sidebar = if side_open { layout.sidebar_w.clamp(SIDEBAR_MIN, SIDEBAR_MAX) } else { 0.0 };
    if let Some(want) = want.0.filter(|_| side_open) {
        sidebar = want.min((width * 0.4).max(SIDEBAR_MIN));
    }
    let right_open = layout.inspector && content[1] && !focus;
    let mut inspector = if right_open { layout.inspector_w.clamp(INSPECTOR_MIN, INSPECTOR_MAX) } else { 0.0 };
    if let Some(want) = want.1.filter(|_| right_open) {
        inspector = want.min((width * 0.4).max(INSPECTOR_MIN));
    } else if width < NARROW_WINDOW {
        inspector = inspector.min((width / 4.0).max(INSPECTOR_MIN));
    }
    let bottom_max = bottom_limit(height, rail);
    let mut dock = if layout.bottom && content[2] && !focus { layout.bottom_h.clamp(BOTTOM_MIN, bottom_max) } else { 0.0 };
    if width - sidebar - inspector < min_canvas_w {
        if want.0.is_some() && want.1.is_none() && width - sidebar >= min_canvas_w {
            inspector = 0.0;
        } else {
            sidebar = 0.0;
        }
    }
    if width - sidebar - inspector < min_canvas_w {
        inspector = 0.0;
    }
    if height - BAR_H - rail - dock < MIN_CANVAS_H {
        dock = 0.0;
    }
    Resolved { sidebar, inspector, dock }
}

fn rail_of(s: &State) -> f32 {
    if crate::project_manager::welcome_shown(s) { 0.0 } else { space::STATUS_H }
}

fn content_of(s: &State, view: View) -> [bool; 3] {
    let ready = matches!(s.opening, Opening::Ready);
    let sidebar = match view {
        View::Board => ready && !s.doc.layers.is_empty(),
        View::Schematic => s.sheets.is_some(),
        View::Gerber => s.gerbview.loaded() > 0,
        View::Board3d => split::stored_both(s) || s.viewer3d.built.is_some(),
        View::Footprint | View::Symbol => s.engine.is_some(),
    };
    let inspector = match view {
        View::Board | View::Schematic | View::Footprint => ready,
        View::Gerber => s.gerbview.loaded() > 0 && (s.gerbview.selected.is_some() || s.gerbview.dcodes_open || s.gerbview.export.is_some() || s.gerbview.draw_params.is_some() || s.gerbview.print.is_some()),
        View::Board3d => split::stored_both(s),
        View::Symbol => s.symbol_editor.open.is_some(),
    };
    let bottom = !tabs_of(view).is_empty() && match view {
        View::Board => ready && s.engine.is_some(),
        View::Schematic => ready,
        View::Footprint | View::Symbol => s.engine.is_some(),
        _ => false,
    };
    [sidebar, inspector, bottom]
}

fn want_of(s: &State) -> (Option<f32>, Option<f32>) {
    let left = (s.vcs.open && s.engine.is_some()).then_some(360.0);
    let right = (!split::stored_both(s) && s.ui.view == View::Schematic && s.simulator.as_ref().is_some_and(|simulator| !simulator.expanded)).then_some(crate::simulator::DOCK_W);
    (left, right)
}

pub(crate) fn slide_progress(now: f64, started: f64) -> f32 {
    let t = ((now - started) / f64::from(motion::PANEL_SECS)).clamp(0.0, 1.0) as f32;
    if t >= 1.0 {
        return 1.0;
    }
    motion::panel_progress(t)
}

pub(crate) fn layout_of(s: &State) -> &Layout {
    if split::stored_both(s) {
        s.workspace.split_dock.as_ref().unwrap_or(&s.ui.docks[kind_of(s.ui.view)])
    } else {
        &s.ui.docks[kind_of(s.ui.view)]
    }
}

pub(crate) fn seed_split_layout(s: &mut State) {
    let focused = s.ui.docks[kind_of(s.ui.view)];
    s.workspace.split_dock.get_or_insert(focused);
    reflect(s);
}

fn min_canvas_w(s: &State) -> f32 {
    if split::stored_both(s) { SPLIT_MIN_CANVAS_W } else { MIN_CANVAS_W }
}

pub fn resolved(s: &State, window: [f32; 2], rail: f32) -> Resolved {
    let layout = layout_of(s);
    let mut tall = *layout;
    if crate::shell::checks::comparing(s) {
        tall.bottom_h = tall.bottom_h.max(COMPARE_DOCK_H);
    }
    let fin = resolve(&tall, window, rail, want_of(s), content_of(s, s.ui.view), !s.ui.panels, min_canvas_w(s));
    let Some(slide) = s.ui.slide.filter(|_| window == s.ui.window_size) else { return fin };
    let p = slide_progress(s.ui.now, slide.started);
    Resolved {
        sidebar: slide.from.sidebar + (slide.to.sidebar - slide.from.sidebar) * p,
        inspector: slide.from.inspector + (slide.to.inspector - slide.from.inspector) * p,
        dock: slide.from.dock + (slide.to.dock - slide.from.dock) * p,
    }
}

pub fn run_by_key(s: &mut State, by_key: bool, action: Action) {
    s.ui.action_by_key = by_key;
    s.run_soon(action);
    s.ui.action_by_key = false;
}

pub fn via_of(s: &State) -> Via {
    if s.ui.action_by_key { Via::Key } else { Via::Pointer }
}

pub fn stored_open(s: &State, side: Side) -> bool {
    let layout = layout_of(s);
    match side {
        Side::Left => layout.sidebar,
        Side::Right => layout.inspector,
        Side::Bottom => layout.bottom,
    }
}

pub fn has_content(s: &State, side: Side) -> bool {
    let content = content_of(s, s.ui.view);
    match side {
        Side::Left => content[0],
        Side::Right => content[1],
        Side::Bottom => content[2],
    }
}

pub fn bottom_tab(s: &State) -> BottomTab {
    layout_of(s).tab
}

pub fn bottom_visible(s: &State) -> bool {
    s.ui.panels && layout_of(s).bottom && resolved(s, s.ui.window_size, rail_of(s)).dock > 0.0
}

pub(crate) fn layout_mut(s: &mut State) -> &mut Layout {
    if split::stored_both(s) {
        let focused = s.ui.docks[kind_of(s.ui.view)];
        s.workspace.split_dock.get_or_insert(focused)
    } else {
        let kind = kind_of(s.ui.view);
        &mut s.ui.docks[kind]
    }
}

fn refit(s: &mut State, to: Resolved, animate: bool) {
    let [width, height] = s.ui.window_size;
    let free = [to.sidebar, BAR_H, (width - to.sidebar - to.inspector).max(1.0), (height - BAR_H - to.dock - rail_of(s)).max(1.0)];
    for (view, [_, _, width, height]) in split::rects(s, free) {
        refit_view(s, view, [width, height], animate);
    }
}

fn refit_view(s: &mut State, view: View, [free_w, free_h]: [f32; 2], animate: bool) {
    let index = view.canvas();
    if !s.canvases[index].fitted {
        return;
    }
    let document = s.pcb.as_ref().filter(|_| view == View::Board).map(|pcb| pcb.zoom_to_fit_extent());
    let Some(extent) = document.or_else(|| s.view_extent(view)) else { return };
    let (lo, hi) = extent;
    let insets = s.panel_insets(view);
    let room = [(f64::from(free_w) - insets[0] - insets[2]).max(1.0), (f64::from(free_h) - insets[1] - insets[3]).max(1.0)];
    let zoom = fit_scale(lo, hi, room, fit_margin_px(room));
    let centre = s.canvases[index].centring(lo, hi, insets, zoom);
    if animate {
        s.canvases[index].fly_to((centre, zoom), motion::PANEL);
    } else {
        s.canvases[index].jump_to((centre, zoom));
    }
}

pub(crate) fn refit_fitted(s: &mut State) {
    refit_shown(s, false);
}

pub(crate) fn refit_shown(s: &mut State, animate: bool) {
    let to = resolved(s, s.ui.window_size, rail_of(s));
    refit(s, to, animate);
}

fn drive(s: &mut State, from: Resolved, to: Resolved, via: Via) {
    if via == Via::Pointer && !s.reduced_motion.get() {
        s.ui.slide = Some(Slide { started: s.ui.now, from, to });
        refit(s, to, true);
    } else {
        s.ui.slide = None;
        refit(s, to, false);
    }
}

pub(crate) fn reflect(s: &mut State) {
    let layout = *layout_of(s);
    match s.ui.view {
        View::Board | View::Gerber => {
            s.ui.layers_open = layout.sidebar;
            s.ui.seen_layers = layout.sidebar;
        }
        View::Schematic => {
            s.ui.hierarchy_open = layout.sidebar;
            s.ui.seen_hierarchy = layout.sidebar;
        }
        View::Footprint | View::Symbol => {
            s.ui.library_tree_open = layout.sidebar;
            s.ui.seen_library = layout.sidebar;
        }
        View::Board3d => {}
    }
    s.ui.inspector_open = layout.inspector;
    s.ui.seen_inspector = layout.inspector;
    s.ui.checks_open = layout.bottom && layout.tab == BottomTab::Checks;
    s.ui.seen_checks = s.ui.checks_open;
}

fn sync_mirrors(s: &mut State) {
    let mut changed = false;
    match s.ui.view {
        View::Board | View::Gerber if s.ui.layers_open != s.ui.seen_layers => {
            s.ui.seen_layers = s.ui.layers_open;
            layout_mut(s).sidebar = s.ui.layers_open;
            changed = true;
        }
        _ => {}
    }
    match s.ui.view {
        View::Schematic if s.ui.hierarchy_open != s.ui.seen_hierarchy => {
            s.ui.seen_hierarchy = s.ui.hierarchy_open;
            layout_mut(s).sidebar = s.ui.hierarchy_open;
            changed = true;
        }
        _ => {}
    }
    match s.ui.view {
        View::Footprint | View::Symbol if s.ui.library_tree_open != s.ui.seen_library => {
            s.ui.seen_library = s.ui.library_tree_open;
            layout_mut(s).sidebar = s.ui.library_tree_open;
            changed = true;
        }
        _ => {}
    }
    if s.ui.inspector_open != s.ui.seen_inspector {
        s.ui.seen_inspector = s.ui.inspector_open;
        layout_mut(s).inspector = s.ui.inspector_open;
        changed = true;
    }
    if s.ui.checks_open != s.ui.seen_checks {
        s.ui.seen_checks = s.ui.checks_open;
        if s.ui.checks_open {
            layout_mut(s).tab = BottomTab::Checks;
            layout_mut(s).bottom = true;
        } else if layout_of(s).bottom && layout_of(s).tab == BottomTab::Checks {
            layout_mut(s).bottom = false;
        }
        changed = true;
    }
    if changed {
        s.ui.slide = None;
        refit_fitted(s);
    }
}

pub fn poll(s: &mut State, now: f64) -> bool {
    let mut active = false;
    if let Some((_, started)) = s.ui.ring {
        if (now - started) / f64::from(motion::RING_SECS) >= 1.0 {
            s.ui.ring = None;
        } else {
            active = true;
        }
    }
    if let Some(slide) = s.ui.slide {
        if (now - slide.started) / f64::from(motion::PANEL_SECS) >= 1.0 {
            s.ui.slide = None;
        } else {
            active = true;
        }
    }
    sync_mirrors(s);
    if let Some(size) = rune::memo::layout_size("shell") {
        if size != s.ui.window_size {
            s.ui.window_size = size;
            s.ui.slide = None;
            refit_fitted(s);
        }
    }
    active
}

pub fn toggle(s: &mut State, side: Side, via: Via) {
    let window = s.ui.window_size;
    let rail = rail_of(s);
    let from = resolved(s, window, rail);
    s.ui.panels = true;
    let layout = layout_mut(s);
    match side {
        Side::Left => layout.sidebar = !layout.sidebar,
        Side::Right => layout.inspector = !layout.inspector,
        Side::Bottom => layout.bottom = !layout.bottom,
    }
    let to = resolve(layout_of(s), window, rail, want_of(s), content_of(s, s.ui.view), false, min_canvas_w(s));
    drive(s, from, to, via);
    reflect(s);
    save(s);
}

pub fn set_open(s: &mut State, side: Side, open: bool, via: Via) {
    let window = s.ui.window_size;
    let rail = rail_of(s);
    let from = resolved(s, window, rail);
    s.ui.panels = true;
    match side {
        Side::Left => layout_mut(s).sidebar = open,
        Side::Right => layout_mut(s).inspector = open,
        Side::Bottom => layout_mut(s).bottom = open,
    }
    let to = resolve(layout_of(s), window, rail, want_of(s), content_of(s, s.ui.view), false, min_canvas_w(s));
    drive(s, from, to, via);
    reflect(s);
    save(s);
}

pub fn open_tab(s: &mut State, tab: BottomTab, via: Via) {
    if tab == BottomTab::Autoroute && split::shows(s, View::Board) {
        split::focus(s, View::Board);
    }
    if !tabs_of(s.ui.view).contains(&tab) {
        let detail = if tab == BottomTab::Autoroute { "Autoroute works on the board.".to_owned() } else { format!("{} is not available in this editor.", tab.label()) };
        s.say(Kind::Refusal { near: None }, tab.label(), detail);
        return;
    }
    let window = s.ui.window_size;
    let rail = rail_of(s);
    let from = resolved(s, window, rail);
    s.ui.panels = true;
    let layout = layout_mut(s);
    layout.tab = tab;
    layout.bottom = true;
    let to = resolve(layout_of(s), window, rail, want_of(s), content_of(s, s.ui.view), false, min_canvas_w(s));
    drive(s, from, to, via);
    reflect(s);
    save(s);
}

pub fn toggle_tab(s: &mut State, tab: BottomTab, via: Via) -> bool {
    if !tabs_of(s.ui.view).contains(&tab) {
        s.say(Kind::Refusal { near: None }, tab.label(), format!("{} is not available in this editor.", tab.label()));
        return false;
    }
    let layout = layout_of(s);
    if layout.bottom && layout.tab == tab {
        toggle(s, Side::Bottom, via);
        false
    } else {
        open_tab(s, tab, via);
        true
    }
}

pub fn toggle_focus(s: &mut State, via: Via) {
    let window = s.ui.window_size;
    let rail = rail_of(s);
    let from = resolved(s, window, rail);
    s.ui.panels = !s.ui.panels;
    let to = resolve(layout_of(s), window, rail, want_of(s), content_of(s, s.ui.view), !s.ui.panels, min_canvas_w(s));
    drive(s, from, to, via);
}

pub fn load(s: &mut State, dir: &Path) {
    let section = crate::update_notice::section(dir, "docks");
    for kind in 0..6 {
        if let Some(value) = section.get(kind_name(kind)) {
            s.ui.docks[kind] = Layout::from_value(value, kind);
        }
    }
    s.workspace.split_dock = section.get("split").filter(|v| v.is_object()).map(|v| Layout::from_value(v, 0));
    reflect(s);
}

pub fn save(s: &State) {
    let Some(dir) = kelvin_engine::project::user_settings_dir().filter(|_| !crate::dialogs::session_only()) else { return };
    let key = if split::stored_both(s) { "split" } else { kind_name(kind_of(s.ui.view)) };
    crate::update_notice::remember_in(&dir, "docks", key, layout_of(s).to_value());
}

fn set_width(s: &mut State, side: Side, value: f32, max_bottom: f32) {
    let layout = layout_mut(s);
    match side {
        Side::Left => layout.sidebar_w = value.clamp(SIDEBAR_MIN, SIDEBAR_MAX),
        Side::Right => layout.inspector_w = value.clamp(INSPECTOR_MIN, INSPECTOR_MAX),
        Side::Bottom => layout.bottom_h = value.clamp(BOTTOM_MIN, max_bottom),
    }
}

pub fn splitter(s: &State, side: Side, frame: &Frame) -> El {
    let c = &s.theme.c;
    let kind = kind_of(s.ui.view);
    let defaults = Layout::defaults(kind);
    let bottom_max = bottom_limit(s.ui.window_size[1], rail_of(s));
    let (current, reset, label) = match side {
        Side::Left => (frame.sidebar, defaults.sidebar_w, "Resize sidebar"),
        Side::Right => (frame.inspector, defaults.inspector_w, "Resize inspector"),
        Side::Bottom => (frame.dock, defaults.bottom_h, "Resize bottom panel"),
    };
    let vertical = side != Side::Bottom;
    let line = if vertical { el().w(1.0).grow(1.0).fill(c.rule) } else { el().h(1.0).grow(1.0).fill(c.rule) };
    let body = if vertical { col().items_center().child(line) } else { row().items_center().child(line) };
    let key = match side {
        Side::Left => "sidebar-splitter",
        Side::Right => "inspector-splitter",
        Side::Bottom => "bottom-splitter",
    };
    let mut e = body
        .key(key)
        .role("separator")
        .label(label)
        .help("Drag or use the arrow keys to resize; double-click or press Enter to reset")
        .cursor(if vertical { Cursor::ResizeColumn } else { Cursor::ResizeRow })
        .focusable(true)
        .tab_index(9)
        .focus_ring(crate::theme::step::HALF, 0.0, c.accent)
        .preserve_focus_on_press(true)
        .hover(c.hover)
        .press(c.pressed)
        .motion(motion::FAST)
        .on_key(move |s: &mut State, ev: &rune::KeyEvent, tx: &mut Tx| {
            let step = 16.0;
            let value = match ev.key {
                Key::Enter => reset,
                Key::Text(ref t) if t == " " => reset,
                Key::Left => match side {
                    Side::Left => current - step,
                    Side::Right => current + step,
                    Side::Bottom => return false,
                },
                Key::Right => match side {
                    Side::Left => current + step,
                    Side::Right => current - step,
                    Side::Bottom => return false,
                },
                Key::Up => match side {
                    Side::Bottom => current + step,
                    _ => return false,
                },
                Key::Down => match side {
                    Side::Bottom => current - step,
                    _ => return false,
                },
                _ => return false,
            };
            set_width(s, side, value, bottom_max);
            tx.instant();
            save(s);
            refit_fitted(s);
            true
        })
        .on_drag(move |s: &mut State, d: &mut Drag, tx: &mut Tx| {
            tx.instant();
            if d.phase == Phase::Down {
                d.data = current;
                if d.clicks == 2 {
                    set_width(s, side, reset, bottom_max);
                    save(s);
                    refit_fitted(s);
                    return;
                }
            }
            let delta = match side {
                Side::Left => d.dx,
                Side::Right => -d.dx,
                Side::Bottom => -d.dy,
            };
            set_width(s, side, d.data + delta, bottom_max);
            if d.phase == Phase::Up {
                save(s);
                refit_fitted(s);
            }
        });
    e = match side {
        Side::Left => e.pin(Some(frame.sidebar - 4.0), Some(0.0), None, Some(0.0)).w(8.0),
        Side::Right => e.pin(None, Some(BAR_H), Some(frame.inspector - 4.0), Some(0.0)).w(8.0),
        Side::Bottom => e.pin(Some(frame.sidebar), None, Some(frame.inspector), Some(frame.dock + frame.rail - 4.0)).h(8.0),
    };
    e
}

pub fn splitters(s: &State, frame: &Frame) -> Vec<El> {
    let mut out = Vec::new();
    if frame.sidebar > 0.0 {
        out.push(splitter(s, Side::Left, frame));
    }
    if frame.inspector > 0.0 {
        out.push(splitter(s, Side::Right, frame));
    }
    if frame.dock > 0.0 {
        out.push(splitter(s, Side::Bottom, frame));
    }
    out
}

fn header_row(s: &State, title: &str, action: Action) -> El {
    let c = &s.theme.c;
    super::chrome::pressable(row()
        .key(format!("sidebar-head-{title}"))
        .h(space::ROW_H)
        .px(space::ROW_PAD)
        .gap(8.0)
        .items_center()
        .radius(crate::theme::radius::ROW), c)
        .cursor(Cursor::Pointer)
        .role("button")
        .label(title.to_owned())
        .on_press(move |s: &mut State| s.run(action))
        .child(disclosure(c, false))
        .child(Cut::Tail.text(title.to_owned()).font(ty::LABEL_STRONG).color(c.ink).min_w(0.0))
}

fn schematic_stack(s: &State, width: f32) -> El {
    let sheets = s.sheets.as_ref().expect("the schematic sidebar shows only with sheets");
    let remote = s.remote_panel.as_ref().and_then(|p| crate::remote_panel::view(s, p, width));
    let mut panels: Vec<(String, Option<El>, Option<Action>)> = Vec::new();
    panels.push(("Sheets".to_owned(), Some(hierarchy::view(s, sheets)), None));
    panels.push(("Net navigator".to_owned(), net_navigator::view(s), Some(Action::ToggleNetNavigator)));
    panels.push(("Design Blocks".to_owned(), design_blocks::view(s), Some(Action::ToggleDesignBlocks)));
    panels.push(("Remote symbols".to_owned(), remote, Some(Action::ToggleRemoteSymbols)));
    let expanded = panels.iter().filter(|(_, body, _)| body.is_some()).count();
    let mut stack = col().key("sidebar-stack").gap(8.0).pb(8.0);
    let mut seen = 0usize;
    for (title, body, action) in panels {
        let Some(body) = body else { continue };
        seen += 1;
        if expanded > 2 && seen > 2 {
            if let Some(act) = action {
                stack = stack.child(header_row(s, &title, act));
            }
        } else {
            stack = stack.child(col().shrink().min_h(96.0).child(body));
        }
    }
    stack
}

pub fn left(s: &State, frame: &Frame) -> Option<El> {
    if frame.sidebar <= 0.0 {
        return None;
    }
    let c = &s.theme.c;
    let content_h = frame.free()[3] + frame.dock;
    let width = s.ui.slide.map_or(frame.sidebar, |slide| slide.from.sidebar.max(slide.to.sidebar));
    let body = if let Some(vcs) = crate::vcs::view(s, content_h) {
        col().key("sidebar-vcs").grow(1.0).min_h(96.0).min_w(0.0).child(vcs)
    } else {
        match s.ui.view {
            View::Board => {
                if let Some(blocks) = design_blocks::view(s) {
                    col().grow(1.0).min_h(0.0).min_w(0.0)
                        .child(header_row(s, "Layers", Action::ToggleDesignBlocks))
                        .child(col().grow(1.0).min_h(96.0).min_w(0.0).child(blocks))
                } else {
                    let room = (content_h - space::CONTROL - 3.0 * space::ROW_H).max(space::ROW_H * 3.0);
                    col().grow(1.0).min_h(0.0).min_w(0.0)
                        .child(col().grow(1.0).min_h(96.0).min_w(0.0).child(layers_panel::view(s, room)))
                        .child(layers_panel::foot(s))
                }
            }
            View::Schematic => crate::shell::chrome::scrolled(col().key("sidebar-scroll").grow(1.0).min_h(0.0).min_w(0.0)).child(schematic_stack(s, width)),
            View::Gerber => col().grow(1.0).min_h(96.0).min_w(0.0).child(gerbview::panel(s, content_h)),
            View::Board3d => {
                if s.viewer3d.panel_shown() {
                    viewer3d::appearance::view(s, content_h).map_or_else(|| col(), |appearance| col().grow(1.0).min_h(96.0).min_w(0.0).child(appearance))
                } else {
                    col().child(header_row(s, "Appearance", Action::V3dShowLayersManager))
                }
            }
            View::Footprint => col().grow(1.0).min_h(96.0).min_w(0.0).child(footprint_editor::panel(s, content_h)),
            View::Symbol => col().grow(1.0).min_h(96.0).min_w(0.0).child(symbol_editor::panel(s, content_h)),
        }
    };
    Some(
        el()
            .key("sidebar")
            .pin(Some(0.0), Some(0.0), None, Some(0.0))
            .w(frame.sidebar)
            .fill(c.panel)
            .border_sides([0.0, 0.5, 0.0, 0.0], c.rule)
            .clip_rounded(0.0)
            .child(col().key("sidebar-body").pin(None, Some(0.0), Some(0.0), Some(0.0)).w(width).pt(BAR_H).min_w(0.0).child(body)),
    )
}

pub fn right(s: &State, frame: &Frame) -> Option<El> {
    if frame.inspector <= 0.0 {
        return None;
    }
    let c = &s.theme.c;
    let content_h = frame.free()[3] + frame.dock + frame.rail;
    let body: El = match s.ui.view {
        View::Gerber => gerbview::right(s, content_h),
        View::Symbol => symbol_editor::side(s, content_h),
        View::Schematic if s.simulator.as_ref().is_some_and(|simulator| !simulator.expanded) => crate::simulator::dock(s, frame.inspector, content_h - space::ROW_H).unwrap_or_else(|| inspector_body(s)),
        _ => {
            if let Some(plugin) = super::plugins::panel(s).filter(|_| matches!(s.opening, Opening::Ready) && matches!(s.ui.view, View::Board | View::Schematic)) {
                plugin
            } else {
                inspector_body(s)
            }
        }
    };
    let filter = super::tools::filter::panel(s, s.ui.now);
    let width = s.ui.slide.map_or(frame.inspector, |slide| slide.from.inspector.max(slide.to.inspector));
    let mut column = col().key("inspector-body").pin(Some(0.0), Some(0.0), None, Some(0.0)).w(width).min_w(0.0).child(col().w_full().grow(1.0).min_h(0.0).min_w(0.0).child(body));
    if let Some(filter) = filter {
        column = column.child(filter);
    }
    Some(
        el()
            .key("inspector-dock")
            .pin(None, Some(BAR_H), Some(0.0), Some(0.0))
            .w(frame.inspector)
            .fill(c.panel)
            .border_sides([0.0, 0.0, 0.0, 0.5], c.rule)
            .clip_rounded(0.0)
            .child(column),
    )
}

fn inspector_body(s: &State) -> El {
    match s.doc.selection.as_ref() {
        Some(selection) => inspector::view(s, selection),
        None => inspector::empty(s),
    }
}

fn note(message: &str, c: &crate::theme::Colors) -> El {
    row().px(16.0).py(12.0).child(text(message.to_owned()).font(ty::LABEL).color(c.ink_muted))
}

fn header_of(s: &State, tab: BottomTab) -> Option<El> {
    if matches!(tab, BottomTab::Autoroute) {
        return super::tools::autoroute_dock_header(s);
    }
    let count = match tab {
        BottomTab::Search => s.search_pane.as_ref().map(|pane| format!("{} results", pane.rows.len())),
        BottomTab::NetInspector => s.net_inspector.as_ref().map(|inspector| format!("{} nets", inspector.rows.len())),
        BottomTab::Checks | BottomTab::Autoroute | BottomTab::Console => None,
    };
    count.map(|count| text(count).font(ty::FIGURE).color(s.theme.c.ink_muted).ml(crate::theme::step::S4))
}

fn body_of(s: &State, tab: BottomTab, width: f32) -> El {
    let c = &s.theme.c;
    let body = match tab {
        BottomTab::Checks => checks::dock_body(s, width),
        BottomTab::Autoroute => super::tools::autoroute_dock_body(s).unwrap_or_else(|| note("No autoroute run yet. Choose Autoroute to route the board.", c)),
        BottomTab::Search => search_pane::view(s).unwrap_or_else(|| note("Nothing is being searched.", c)),
        BottomTab::NetInspector => net_inspector::view(s).unwrap_or_else(|| note("No net inspector is open.", c)),
        BottomTab::Console => console_body(s, c),
    };
    col().key("bottom-dock-body").grow(1.0).min_h(0.0).w_full().min_w(0.0).child(body)
}

fn console_body(s: &State, c: &crate::theme::Colors) -> El {
    super::console::view(s).unwrap_or_else(|| note("No console is open.", c))
}

pub fn bottom(s: &State, frame: &Frame) -> Option<El> {
    if frame.dock <= 0.0 {
        return None;
    }
    let tabs = tabs_of(s.ui.view);
    if tabs.is_empty() {
        return None;
    }
    let c = &s.theme.c;
    let layout = layout_of(s);
    let active = if tabs.contains(&layout.tab) { layout.tab } else { tabs[0] };
    let mut header = row().key("bottom-dock-header").h(space::HEADER_H).pl(16.0).pr(8.0).gap(crate::theme::step::S4 + crate::theme::step::HALF).items_center().border_sides([0.0, 0.0, 0.5, 0.0], c.rule);
    for tab in tabs.iter().copied() {
        let selected = tab == active;
        let mut item = super::chrome::pressable(row()
            .key(format!("bottom-tab-{}", tab.id()))
            .h(space::ROW_H)
            .gap(4.0)
            .items_center()
            .radius(crate::theme::radius::ROW), c)
            .cursor(Cursor::Pointer)
            .role("button")
            .label(tab.label().to_owned())
            .on_press_tx(move |s: &mut State, tx| {
                let via = if tx.by_keys() { Via::Key } else { Via::Pointer };
                if selected && tab.on_demand() {
                    toggle(s, Side::Bottom, via);
                } else {
                    let layout = layout_mut(s);
                    layout.tab = tab;
                    layout.bottom = true;
                    reflect(s);
                    save(s);
                    tx.instant();
                }
            })
            .child(text(tab.label().to_owned()).font(if selected { ty::BODY_STRONG } else { ty::BODY }).color(if selected { c.ink } else { c.ink_muted }));
        if selected && tab.on_demand() {
            item = item.child(icon(&rune_kit::glyphs::CLOSE, crate::theme::step::S2H).color(c.ink_muted).a11y_hidden());
        }
        header = header.child(item);
    }
    let checks_header = (active == BottomTab::Checks).then(|| checks::dock_header(s, frame.free()[2]));
    header = header.children(header_of(s, active)).child(spacer()).child(
        icon_button(c, "bottom-dock-hide".into(), &icons::PANEL_HIDE, space::ICON_BUTTON, false)
            .label("Hide bottom panel")
            .help("Hide bottom panel")
            .help_keys(s.keymap.caps(Action::ToggleBottomDock))
            .on_press_tx(|s: &mut State, tx| {
                let via = if tx.by_keys() { Via::Key } else { Via::Pointer };
                toggle(s, Side::Bottom, via);
            }),
    );
    Some(
        el()
            .key("bottom-dock")
            .pin(Some(frame.sidebar), None, Some(frame.inspector), Some(frame.rail))
            .h(frame.dock)
            .fill(c.panel)
            .border_sides([0.5, 0.0, 0.0, 0.0], c.rule)
            .on_key(|s: &mut State, ev: &rune::KeyEvent, tx: &mut Tx| {
                if ev.key == Key::Escape && let Some(canvas) = super::canvas_key(s) {
                    tx.focus(canvas, tx.focus_visible());
                    true
                } else {
                    false
                }
            })
            .child(col().key("bottom-dock-column").h_full().w_full().min_w(0.0).child(header).children(checks_header).child(body_of(s, active, frame.free()[2]))),
    )
}

#[test]
fn narrow_version_control_keeps_the_requested_panel_without_changing_dock_preferences() {
    let mut s = crate::test_ref::pic_board();
    let widths = |s: &State, width| {
        let frame = Frame::of(s, [width, 640.0]);
        (frame.sidebar, frame.free()[2], frame.inspector)
    };
    assert_eq!(widths(&s, 960.0), (0.0, 720.0, 240.0));
    s.vcs_open_section(crate::vcs::Section::Changes);
    assert_eq!(widths(&s, 960.0), (360.0, 600.0, 0.0));
    assert_eq!(widths(&s, 1440.0), (360.0, 808.0, 272.0));
    layout_mut(&mut s).sidebar = false;
    assert_eq!(widths(&s, 960.0), (0.0, 720.0, 240.0));
    layout_mut(&mut s).sidebar = true;
    s.split.on = true;
    assert_eq!(widths(&s, 960.0), (0.0, 720.0, 240.0));
}
