use std::path::Path;

use super::keymap::Action;
use super::palette::menu::{Pick, Row, target_of};
use super::palette::{Target, disabled};
use super::{State, View, open};

use crate::test_ref::pic_project as pic_path;

const TABLE_SELECTION_IDS: [&str; 3] = [
    "common.InteractiveSelection.SelectColumns",
    "common.InteractiveSelection.Rows",
    "common.InteractiveSelection.SelectTable",
];

fn command_target(s: &State, id: &str) -> Target {
    target_of(s, id).unwrap_or_else(|| panic!("{id} has no target"))
}

fn collect_picks(rows: &[Row], picks: &mut Vec<Target>) {
    for row in rows {
        match row {
            Row::Item {
                pick: Pick::Run(target),
                ..
            } => picks.push(target.clone()),
            Row::Submenu { rows, .. } => collect_picks(rows, picks),
            _ => {}
        }
    }
}

#[test]
fn zoom_in_of_the_view_menu_zooms_in_every_editor() {
    for view in [
        View::Board,
        View::Schematic,
        View::Symbol,
        View::Footprint,
        View::Gerber,
    ] {
        let mut s = State::blank();
        s.ui.view = view;
        let canvas = s.ui.view.canvas();
        s.canvases[canvas].set_viewport([1000.0, 800.0]);
        let (_, before) = s.canvases[canvas].destination();
        let factor_in = s.zoom_step_factor(true);
        let Target::Command(action) = command_target(&s, "common.Control.zoomInCenter") else {
            panic!("{view:?}: Zoom In of the View menu resolves to no command")
        };
        s.run(action);
        let (_, after) = s.canvases[canvas].destination();
        assert!(
            (after - before * factor_in).abs() <= before * factor_in * 1e-9,
            "{view:?}: Zoom In grows the zoom by one step: {before} -> {after}"
        );
        let factor_out = s.zoom_step_factor(false);
        let Target::Command(action) = command_target(&s, "common.Control.zoomOutCenter") else {
            panic!("{view:?}: Zoom Out of the View menu resolves to no command")
        };
        s.run(action);
        let (_, out) = s.canvases[canvas].destination();
        assert!(
            (out - after * factor_out).abs() <= after * factor_out * 1e-9,
            "{view:?}: Zoom Out shrinks the zoom by one step: {after} -> {out}"
        );
    }
    let mut s = State::blank();
    s.ui.view = View::Board3d;
    let zoom_before = s.viewer3d.camera.zoom;
    s.run(Action::V3dZoomInCenter);
    assert!(
        s.viewer3d.camera.zoom > zoom_before,
        "the 3D viewer still zooms"
    );
}

#[test]
fn zoom_in_of_the_menu_keeps_the_view_centre() {
    let mut s = State::blank();
    s.ui.view = View::Board;
    let canvas = s.ui.view.canvas();
    s.canvases[canvas].set_viewport([1000.0, 800.0]);
    s.ui.pointer = Some([200.0, 150.0]);
    for center_on_zoom in [false, true] {
        s.ui.common.input_center_on_zoom = center_on_zoom;
        let (centre, _) = s.canvases[canvas].destination();
        s.run(Action::V3dZoomInCenter);
        s.run(Action::V3dZoomOutCenter);
        let (moved, _) = s.canvases[canvas].destination();
        assert_eq!(
            moved, centre,
            "zooming about the centre keeps the centre (input_center_on_zoom={center_on_zoom})"
        );
        assert_eq!(
            s.pointer_warp, None,
            "the centre zoom never warps the pointer"
        );
    }
}

#[test]
fn refresh_in_the_3d_viewer_rebuilds_the_model() {
    let mut s = State::blank();
    s.ui.view = View::Board3d;
    s.viewer3d.stale = false;
    s.run(Action::ZoomRedraw);
    assert!(s.viewer3d.stale, "Refresh marks the 3D model for a rebuild");
}

#[test]
fn a_command_with_no_effect_in_a_view_says_why() {
    let mut s = State::blank();
    s.ui.view = View::Board3d;
    assert_eq!(
        disabled(&s, &Target::Command(Action::ZoomSelection)),
        Some("The 3D viewer has no selection.")
    );
    s.ui.view = View::Gerber;
    assert_eq!(
        disabled(&s, &Target::Command(Action::ZoomSelection)),
        Some("The Gerber viewer has no selection.")
    );
    s.ui.view = View::Board;
    assert_eq!(
        disabled(&s, &Target::Command(Action::FootprintExportView)),
        Some("Open a footprint in the footprint editor first.")
    );
}

#[test]
fn the_table_selection_commands_have_a_target() {
    let mut s = State::blank();
    for view in [View::Board, View::Schematic] {
        s.ui.view = view;
        for id in TABLE_SELECTION_IDS {
            assert_eq!(
                command_target(&s, id),
                Target::Command(Action::Command(id)),
                "{view:?}: {id}"
            );
        }
    }
    let mut s = State::blank();
    s.install(open::open(Path::new(pic_path()), s.look(), None).unwrap());
    s.set_view(View::Board);
    super::tools::table_cells_scene(&mut s);
    let cell = s
        .engine
        .as_ref()
        .unwrap()
        .design()
        .pcb()
        .drawings
        .iter()
        .rev()
        .find_map(|drawing| match drawing {
            kelvin_engine::pcb::item::Drawing::Table(table) => {
                table.cells.first().map(|cell| cell.textbox.uuid)
            }
            _ => None,
        })
        .expect("the scene adds a table");
    s.set_selection([cell].into_iter().collect());
    let mut picks = Vec::new();
    collect_picks(&super::palette::menu::rows(&s), &mut picks);
    for id in TABLE_SELECTION_IDS {
        assert!(
            picks.contains(&Target::Command(Action::Command(id))),
            "the context menu of a selected cell lists {id}"
        );
    }
}

#[test]
fn rescue_says_what_kelvin_does() {
    let s = State::blank();
    assert_eq!(
        disabled(&s, &Target::Menu("pcbnew.EditorControl.rescueAutosave")),
        Some("Kelvin offers to recover a newer autosave when you open the project.")
    );
}
