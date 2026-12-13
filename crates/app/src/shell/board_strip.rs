use rune::{El, Icon, el, row};

use super::chrome::{action_button, picture_button, pill, tool_button, tool_chip, underlined};
use super::icons;
use super::keymap::Action;
use super::palette;
use super::tools;
use super::toolbar_config::{self, Slot, ToolbarEditor};
use super::{State, View, frame};
use crate::theme::space;

pub(super) const GROUPS: [&[Action]; 4] = [
    &[Action::RouteSingleTrack, Action::RouteDiffPair],
    &[Action::DrawLine, Action::DrawRectangle, Action::DrawCircle, Action::DrawArc, Action::DrawBezier, Action::DrawPolygon],
    &[Action::DrawZone, Action::DrawRuleArea],
    &[Action::DrawText, Action::Measure],
];

pub(super) const FOOTPRINT_GROUPS: [&[Action]; 3] = [&[Action::PlacePad], GROUPS[1], &[Action::Measure]];

pub(super) const FLYOUT: [(&str, &[&str]); 8] = [
    ("File", &["pcbnew.ModuleEditor.newFootprint", "pcbnew.ModuleEditor.createFootprint", "common.Control.save", "common.Control.print"]),
    ("Edit", &["common.Interactive.undo", "common.Interactive.redo"]),
    ("Zoom", &["common.Control.zoomRedraw", "common.Control.zoomInCenter", "common.Control.zoomOutCenter", "common.Control.zoomFitScreen", "common.Control.zoomTool"]),
    (
        "Transform",
        &["pcbnew.InteractiveEdit.rotateCcw", "pcbnew.InteractiveEdit.rotateCw", "pcbnew.InteractiveEdit.mirrorVertically", "pcbnew.InteractiveEdit.mirrorHoriontally", "common.Interactive.group", "common.Interactive.ungroup"],
    ),
    (
        "Footprint",
        &[
            "pcbnew.ModuleEditor.footprintProperties",
            "pcbnew.ModuleEditor.padTable",
            "pcbnew.PadTool.defaultPadProperties",
            "common.Control.showDatasheet",
            "pcbnew.ModuleEditor.checkFootprint",
            "pcbnew.ModuleEditor.loadFootprintFromBoard",
            "pcbnew.ModuleEditor.saveFootprintToBoard",
        ],
    ),
    (
        "Draw",
        &[
            "pcbnew.InteractiveDrawing.ruleArea",
            "pcbnew.InteractiveDrawing.text",
            "pcbnew.InteractiveDrawing.placeReferenceImage",
            "pcbnew.InteractiveDrawing.textbox",
            "pcbnew.InteractiveDrawing.drawTable",
            "pcbnew.InteractiveDrawing.orthogonalDimension",
            "pcbnew.InteractiveDrawing.alignedDimension",
            "pcbnew.InteractiveDrawing.centerDimension",
            "pcbnew.InteractiveDrawing.radialDimension",
            "pcbnew.InteractiveDrawing.leader",
            "common.Interactive.deleteTool",
            "pcbnew.InteractiveDrawing.placePoint",
            "pcbnew.InteractiveDrawing.setAnchor",
            "common.Control.gridSetOrigin",
            "pcbnew.PointEditor.arcKeepCenter",
            "pcbnew.PointEditor.arcKeepEndpoint",
            "pcbnew.PointEditor.arcKeepRadius",
        ],
    ),
    ("Grid", &["common.Control.toggleGrid", "common.Control.toggleGridOverrides"]),
    (
        "Display",
        &[
            "pcbnew.Control.padDisplayMode",
            "pcbnew.Control.graphicOutlines",
            "pcbnew.Control.textOutlines",
            "common.Control.highContrastMode",
            "common.Control.toggleBoundingBoxes",
            "common.Control.showLibraryTree",
            "pcbnew.Control.showLayersManager",
            "common.Control.showProperties",
        ],
    ),
];

pub(super) const BOARD_FLYOUT: [(&str, &[&str]); 10] = [
    ("File", &["common.Control.new", "common.Control.open", "common.Control.save", "pcbnew.EditorControl.boardSetup", "common.Control.pageSettings", "common.Control.print", "common.Control.plot"]),
    ("Edit", &["common.Interactive.undo", "common.Interactive.redo", "common.Interactive.find"]),
    ("Zoom", &["common.Control.zoomRedraw", "common.Control.zoomInCenter", "common.Control.zoomOutCenter", "common.Control.zoomFitScreen", "common.Control.zoomFitObjects", "common.Control.zoomTool"]),
    (
        "Transform",
        &[
            "pcbnew.InteractiveEdit.rotateCcw",
            "pcbnew.InteractiveEdit.rotateCw",
            "pcbnew.InteractiveEdit.mirrorVertically",
            "pcbnew.InteractiveEdit.mirrorHoriontally",
            "common.Interactive.group",
            "common.Interactive.ungroup",
            "pcbnew.EditorControl.lock",
            "pcbnew.EditorControl.unlock",
        ],
    ),
    ("Select", &["common.Interactive.selectSetRect", "common.Interactive.selectSetLasso", "pcbnew.Control.localRatsnestTool"]),
    (
        "Route",
        &[
            "pcbnew.InteractiveRouter.SelectLayerPair",
            "pcbnew.InteractiveRouter.HighlightMode",
            "pcbnew.InteractiveRouter.ShoveMode",
            "pcbnew.InteractiveRouter.WalkaroundMode",
            "pcbnew.InteractiveRouter.SettingsDialog",
            "pcbnew.LengthTuner.TuneSingleTrack",
            "pcbnew.LengthTuner.TuneDiffPair",
            "pcbnew.LengthTuner.TuneDiffPairSkew",
            "pcbnew.EditorControl.autoTrackWidth",
        ],
    ),
    (
        "Place",
        &[
            "pcbnew.EditorControl.placeFootprint",
            "pcbnew.InteractiveDrawing.via",
            "pcbnew.ZoneFiller.zoneFillAll",
            "pcbnew.ZoneFiller.zoneUnfillAll",
            "pcbnew.Control.zonesManager",
            "pcbnew.InteractiveDrawing.placeReferenceImage",
            "pcbnew.InteractiveDrawing.textbox",
            "pcbnew.InteractiveDrawing.drawTable",
            "pcbnew.InteractiveDrawing.orthogonalDimension",
            "pcbnew.InteractiveDrawing.alignedDimension",
            "pcbnew.InteractiveDrawing.centerDimension",
            "pcbnew.InteractiveDrawing.radialDimension",
            "pcbnew.InteractiveDrawing.leader",
            "pcbnew.InteractiveDrawing.barcode",
            "common.Interactive.deleteTool",
            "common.Control.gridSetOrigin",
            "pcbnew.EditorControl.drillOrigin",
            "pcbnew.InteractiveDrawing.placePoint",
            "pcbnew.PointEditor.arcKeepCenter",
            "pcbnew.PointEditor.arcKeepEndpoint",
            "pcbnew.PointEditor.arcKeepRadius",
        ],
    ),
    (
        "Grid",
        &[
            "common.Control.toggleGrid",
            "common.Control.editGrids",
            "common.Control.editGridOrigin",
            "common.Control.toggleGridOverrides",
            "common.Control.metricUnits",
            "common.Control.imperialUnits",
            "common.Control.mils",
            "common.Control.cursorSmallCrosshairs",
            "common.Control.cursorFullCrosshairs",
            "common.Control.cursor45Crosshairs",
            "pcbnew.EditorControl.lineModeFree",
            "pcbnew.EditorControl.lineModeOrthonal",
            "pcbnew.EditorControl.lineMode45",
        ],
    ),
    (
        "Display",
        &[
            "pcbnew.Control.showRatsnest",
            "pcbnew.Control.ratsnestLineMode",
            "common.Control.highContrastMode",
            "pcbnew.EditorControl.toggleNetHighlight",
            "pcbnew.Control.zoneDisplayEnable",
            "pcbnew.Control.zoneDisplayDisable",
            "pcbnew.Control.zoneDisplayOutlines",
            "pcbnew.Control.zoneDisplayTesselation",
            "pcbnew.Control.padDisplayMode",
            "pcbnew.Control.viaDisplayMode",
            "pcbnew.Control.trackDisplayMode",
            "common.Control.toggleBoundingBoxes",
            "pcbnew.Control.showLayersManager",
            "common.Control.showProperties",
        ],
    ),
    (
        "Editors",
        &[
            "common.Control.showFootprintEditor",
            "common.Control.showFootprintBrowser",
            "common.Control.show3DViewer",
            "common.Control.updatePcbFromSchematic",
            "pcbnew.EditorControl.importNetlist",
            "pcbnew.DRCTool.runDRC",
            "pcbnew.EditorControl.showEeschema",
            "pcbnew.Control.showPythonConsole",
        ],
    ),
];

const MORE: &str = "board-tool-more";

fn glyph(action: Action) -> Option<&'static Icon> {
    match action {
        Action::RouteSingleTrack => Some(&icons::ROUTE),
        Action::RouteDiffPair => Some(&icons::ROUTE_PAIR),
        Action::DrawLine => Some(&icons::LINE),
        Action::DrawRectangle => Some(&icons::RECTANGLE),
        Action::DrawCircle => Some(&icons::CIRCLE),
        Action::DrawArc => Some(&icons::ARC),
        Action::DrawBezier => Some(&icons::BEZIER),
        Action::DrawPolygon => Some(&icons::POLYGON),
        Action::DrawZone => Some(&icons::ZONE),
        Action::DrawRuleArea => Some(&icons::RULE_AREA),
        Action::DrawText => Some(&icons::TEXT),
        Action::PlacePad => Some(&icons::PAD),
        _ => Some(&icons::RULER),
    }
}

fn strip(s: &State, width: f32) -> Option<El> {
    let size = super::chrome::toolbar_button(s);
    let footprint = s.ui.view == View::Footprint && s.footprint_editor.open.is_some();
    if !footprint && (s.ui.view != View::Board || s.engine.as_ref().is_none_or(|engine| engine.design().board.is_none())) {
        return None;
    }
    let c = &s.theme.c;
    let running = tools::board_tool(s);
    let select = tool_button(c, "board-tool-select".into(), &icons::POINTER, size, running.is_none())
        .label("Select")
        .help("Select")
        .help_keys(s.keymap.caps(Action::ClearSelection))
        .on_press(|s: &mut State| tools::selection_tool(s));
    let layer = s.layer_color(s.doc.active_layer);
    let creating = |action: Action| matches!(action, Action::RouteSingleTrack | Action::RouteDiffPair | Action::DrawLine | Action::DrawRectangle | Action::DrawCircle | Action::DrawArc | Action::DrawBezier | Action::DrawPolygon | Action::DrawZone | Action::DrawRuleArea | Action::DrawText | Action::PlacePad);
    let button = |action: Action| {
        let name = s.keymap.binding(action).name.clone();
        let shown = s.action_name(action);
        underlined(action_button(c, format!("board-tool-{name}"), glyph(action), &shown, size, running == Some(action)), layer, running == Some(action) && creating(action))
            .label(shown.clone())
            .help(shown)
            .help_keys(s.keymap.caps(action))
            .on_press(move |s: &mut State| s.run(action))
    };
    let mut items: Vec<El> = Vec::new();
    if running.is_none() {
        items.push(tool_chip(c, "board-tool-chip".into(), "Select"));
    }
    items.push(select);
    let mut chipped = running.is_none();
    let editor = if footprint { ToolbarEditor::Footprint } else { ToolbarEditor::Board };
    let mut room = width - 26.0 - 2.0 * size - if running.is_none() { 60.0 } else { super::chrome::TOOL_CHIP_MAX };
    let (slots, hidden) = super::view_strip::fit_slots(s, toolbar_config::slots(s, editor), &mut room);
    for (i, slot) in slots.into_iter().enumerate() {
        match slot {
            Slot::Gap => items.push(el().key(format!("board-tools-gap-{i}")).w(1.0).h(16.0).mx(3.0).fill(c.edge)),
            Slot::Spacer(width) => items.push(el().key(format!("board-tools-space-{i}")).w(width.max(0) as f32).h(1.0)),
            Slot::Action(action) => {
                if !chipped && running == Some(action) {
                    items.push(tool_chip(c, "board-tool-chip".into(), &s.action_name(action)));
                    chipped = true;
                }
                items.push(button(action));
            }
        }
    }
    if let Some(action) = running
        && !chipped
    {
        items.insert(1, tool_chip(c, "board-tool-chip".into(), &s.action_name(action)));
    }
    let plugins: Vec<_> = if footprint { Vec::new() } else { super::plugin_runner::ordered(&s.plugins.entries, &s.ui.pcbnew.action_plugins).into_iter().filter(|(_, shown)| *shown).map(|(entry, _)| entry).collect() };
    let shown = ((room - 9.0) / (size + 2.0)) as usize;
    let overflow: Vec<_> = plugins.iter().skip(shown).map(|entry| (entry.index, entry.name.clone())).collect();
    if shown > 0 && !plugins.is_empty() {
        items.push(el().key("board-tools-gap-plugins").w(1.0).h(16.0).mx(3.0).fill(c.edge));
    }
    for entry in plugins.into_iter().take(shown) {
        let index = entry.index;
        let key = format!("board-plugin-{index}");
        let face = match s.plugins.icon(&entry.path) {
            Some(picture) => picture_button(c, key, picture, size, false),
            None => tool_button(c, key, &icons::PLUGIN, size, false),
        };
        items.push(face.label(entry.name.clone()).help(entry.name).on_press(move |s: &mut State| s.run_plugin(index)));
    }
    let open = s.palette.menu.as_ref().is_some_and(|menu| menu.anchor == Some(MORE));
    items.push(el().key("board-tools-gap-more").w(1.0).h(16.0).mx(3.0).fill(c.edge));
    let toggle = move |s: &mut State| {
        palette::menu::toggle_flyout_after(s, MORE, &hidden, if footprint { &FLYOUT[..] } else { &BOARD_FLYOUT[..] });
        if let Some(menu) = &mut s.palette.menu {
            menu.rows.extend(overflow.iter().map(|(index, name)| palette::menu::Row::Item {
                label: name.clone(), keys: Vec::new(), pick: palette::menu::Pick::Run(palette::Target::Plugin(*index)), disabled: None, checked: None,
            }));
        }
    };
    items.push(
        tool_button(c, MORE.into(), &icons::MORE, size, open)
            .label("More tools")
            .help("More tools")
            .on_press(toggle.clone())
            .on_secondary_press(move |s: &mut State, _, _| toggle(s)),
    );
    Some(pill(c).key("board-tools").px(4.0).gap(2.0).children(items))
}

pub fn row_of(s: &State, frame: &frame::Frame) -> Option<El> {
    let strip = strip(s, frame.focus_rect(s)[2])?;
    let bar = super::inspector::breadcrumb(s);
    let tools = row().key("board-tools-row").justify_center().child(strip);
    let stack = rune::col().children(bar).child(tools.pt(crate::theme::step::S3));
    Some(frame.pin_in_focus(s, stack, Some(0.0), Some(0.0), None, Some(0.0)))
}

