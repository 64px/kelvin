# T3a Command repairs: zoom, the 3D viewer, Gerber viewer, table selection, Rescue

| | |
| --- | --- |
| Track | Tools and the hand |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group T-C (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Ember 1.1: each row below has its exact fix and its proof; the rows are independent. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group T-C (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 |
| Size | S, about 260 changed lines including tests |
| Depends on | none |
| Blocks | T3b, T3c, T3d (all four append arms to `palette/enable.rs`; this one goes first) |
| Owns | `crates/app/src/shell/keymap.rs` (the rows named below), `shell/mod.rs` (the `Action::ZoomIn \| Action::ZoomOut` arm at 2392 only), `crates/app/src/viewer3d/mod.rs` (`run_3d`, line 668-717), `shell/palette/enable.rs` (append), new test file `shell/command_repairs_tests.rs` |
| Shares | `shell/keymap.rs` with O1, T2a, W1B, T2b (row lines only; no overlap with the rows named here). `shell/palette/enable.rs` with T3b, T3c, T3d (append only, in the order T3a, T3b, T3c, T3d). `shell/mod.rs` with T1a, T2c (different arms). |

## Outcome

- View > Zoom In and Zoom Out work in the board, schematic, symbol, footprint and Gerber editors, from the menu, the palette and the toolbar flyout. Today they do nothing outside the 3D viewer.
- The 3D viewer's first toolbar button (Refresh) reloads the 3D model of the board. Today it does nothing.
- A command that cannot apply in a view says why in the palette and the menu instead of doing nothing: Zoom to Selected Objects and Select All and Delete in the 3D viewer and the Gerber viewer, Export View as PNG outside the footprint editor.
- Select Row(s), Select Column(s) and Select Table appear in the context menu of a selected table cell in the board and the schematic.
- The disabled File > Rescue entry says what Kelvin does instead.

## Findings covered

| Id | Class | One line | Anchor in the live tree |
| --- | --- | --- | --- |
| CMD-0370, CMD-0371 and (b) rows for them in 5 views | PARTIAL | Zoom In and Zoom Out of the menus resolve to a 3D-only row and do nothing elsewhere | `shell/keymap.rs:1231-1232` `Row(Action::V3dZoomInCenter, "common.Control.zoomInCenter", .., Scope::Viewer3d, "")` and the Out row; menu entries `palette/menubar.rs:156,405,592,686,863,935` (`A("common.Control.zoomInCenter")`); no arm in `shell/mod.rs` |
| CMD-0372 | PARTIAL | Refresh does nothing in the 3D viewer, and the 3D toolbar's first button is Refresh | `viewer3d/mod.rs:716` (`Action::ZoomSelection \| Action::SelectAll \| Action::Delete \| Action::ZoomRedraw => {}`), `viewer3d/strip.rs:11,26` |
| CMD-0073 | PARTIAL | Zoom to Selected Objects does nothing in the 3D viewer | same line |
| CMD-0636 | PARTIAL | Export View as PNG outside the footprint editor ends in a toast | `shell/mod.rs:2379-2380` `Action::FootprintExportView` |
| CMD-0695, CMD-0696, CMD-0697 | DEAD | Select Row(s), Column(s), Table are in the context menus but the row is dropped | `shell/palette/menu/board_tools.rs:170-172`, `menu/sch_tools.rs:482-484`; `palette/menu.rs:402` `target_of` returns `None`; handler exists at `shell/kicad_action.rs:234` `select_table_cells` |
| CMD-0693 | STUB | File > Rescue is disabled with "Kelvin does not have this command yet." | `palette/menubar.rs:59`, `palette/enable.rs:21` (`Target::Menu(_)`), `menu_reach_tests.rs:9` (`EXCEPTIONS`) |

## How the code works today

**Zoom In/Out.** KiCad has two actions: `common.Control.zoomIn` (Zoom In at Cursor, key `Cmd++`) and `common.Control.zoomInCenter` (the View menu entry, no key). Kelvin's `ROWS` binds the first to `Action::ZoomIn` (Everywhere) and the second only to `Action::V3dZoomInCenter` with `Scope::Viewer3d`. The menu resolves an entry through `target_of(s, id)` (`palette/menu.rs:402`): the first bind of that id whose scope applies in the current view, else (the last `or_else`) any bind of that id. In the board the only bind is the 3D one, so the entry becomes `Target::Command(Action::V3dZoomInCenter)`. `State::run_unflashed` has no arm for that variant outside the 3D view (`run_3d` takes it only when `self.ui.view == View::Board3d`, line 2025), so it falls through the whole `match` and nothing happens. The palette does not list it either, because palette rows are filtered by scope.

The existing arm for `Action::ZoomIn | Action::ZoomOut` (`mod.rs:2392`) zooms about the pointer when it is over the canvas (`canvas.zoom_target(inside, factor, center_on_zoom)`); with `inside = None` it zooms about the view centre.

**Enable reasons.** `palette/enable.rs::disabled(s, target)` returns `Some(reason)` for an action that cannot run; the palette and the menus grey the entry and show the reason. Its first rows (lines 33-38) already cover `Action::SelectAll | Action::Delete if !has_elements(s)`: `has_elements` is false in the Gerber and 3D views (its final `_ => false`), so Select All and Delete are already disabled there with "The document has no items." (see Dropped).

**3D Refresh.** `ViewerState::board_changed()` (`viewer3d/mod.rs:276`) is what `refresh_parts` calls after an edit (`shell/mod.rs:~1394`, `self.viewer3d.board_changed()`); it marks the 3D model for rebuild. KiCad's 3D viewer "Reload board" button does the same (from the report, not re-read).

**Table selection rows.** `kicad_action::run_kicad_action` handles the three ids (`kicad_action.rs:234`) and `kicad_action::disabled` has a table branch (line 46), but `target_of` finds neither a bind in `ROWS` nor an engine command for them (`COMMANDS[..].kicad_actions`), so `command_item` (`menu.rs:464`) drops the row. Other KiCad ids that run through `kicad_action` have a row like `Row(Action::Command("pcbnew.PointEditor.addCorner"), "pcbnew.PointEditor.addCorner", "", "Edit", Scope::Board, "insert")`.

**Rescue.** KiCad binds `pcbnew.EditorControl.rescueAutosave` to no handler either (`api_actions.rs:35`; `menu_reach_tests.rs:9` records it as an exception). Kelvin's recovery runs by itself when a project with a newer autosave is opened (`autosave.rs` `check_autosave`, port of `CheckForAutosaveFiles`).

## Work, in order

1. **Zoom In/Out.** In `keymap.rs:1231-1232` change `Scope::Viewer3d` to `Scope::Everywhere` for the two rows. In `mod.rs` extend the zoom arm: `Action::ZoomIn | Action::ZoomOut | Action::V3dZoomInCenter | Action::V3dZoomOutCenter => { let zoom_in = matches!(a, Action::ZoomIn | Action::V3dZoomInCenter); let at_pointer = matches!(a, Action::ZoomIn | Action::ZoomOut); ... }` and pass `None` for `inside` when `!at_pointer`. Reason: one arm, KiCad's "zoom about the centre" is the pointer-free branch of the same function. The 3D view still handles both variants first through `run_3d`. Trap: the existing arm warps the pointer when `input_center_on_zoom` is on; keep that only for the pointer variants. Check `no_two_rows_of_one_view_share_a_key`: the rows have empty keys, so no clash.
2. **3D Refresh and no-op rows.** In `run_3d` split the arm: `Action::ZoomRedraw => self.viewer3d.board_changed()` (the borrow `viewer` at the top of the function is a mutable borrow of the same field; call it before `let viewer = ...` or restructure with the field path). Decision: `ZoomRedraw` reloads the model because the toolbar labels the button Refresh and KiCad's equivalent button reloads the board. Leave `ZoomSelection | SelectAll | Delete` as the swallowing arm (it stops the board's Delete from acting behind the 3D view), and add the reasons in `enable.rs`: `Action::ZoomSelection if s.ui.view == View::Board3d => Some("The 3D viewer has no selection.")`, `Action::ZoomSelection if s.ui.view == View::Gerber => Some("The Gerber viewer has no selection.")`.
3. **Export View as PNG.** `enable.rs`: `Action::FootprintExportView if s.ui.view != View::Footprint => Some("Open a footprint in the footprint editor first.")` and `Action::FootprintExportView if s.footprint_editor.open.is_none() => Some("Open a footprint first.")`. Keep the toast arm in `mod.rs` for the key path.
4. **Table selection rows.** In `keymap.rs` add three rows after `pcbnew.PointEditor.addCorner`'s: `Row(Action::Command("common.InteractiveSelection.SelectColumns"), "common.InteractiveSelection.SelectColumns", "", "Select", Scope::Everywhere, "")`, same for `.Rows` and `.SelectTable`, with empty keys (KiCad gives them none). If `Scope::Everywhere` makes `no_two_rows..` or the Hotkey List noisy, use `Board` and `Sheet` rows instead (two rows per id). Confirm that `Action::Command` takes `&'static str` ids as the neighbouring rows do. Trap: the group string `"Select"` must be one the Hotkey List already groups by; read the neighbours' group names.
5. **Rescue reason.** In `enable.rs` before `Target::Menu(_) => return Some("Kelvin does not have this command yet.")` add `Target::Menu("pcbnew.EditorControl.rescueAutosave") => return Some("Kelvin offers to recover a newer autosave when you open the project.")`. Keep the menu entry (it is KiCad's File menu layout). Update the `EXCEPTIONS` comment string in `menu_reach_tests.rs:9` only if the test needs it (it compares ids, not text).

No comments in code.

## Proof

New file `shell/command_repairs_tests.rs` (declare it with the other `*_tests` modules in `shell/mod.rs`; one `mod` line). Fixtures as in `view_control_tests.rs` (`s.run(Action::ZoomIn)`) and `menu_reach_tests.rs`. Break each fix first (revert the line) and see the test fail.

| Test | What it checks | Kind |
| --- | --- | --- |
| `zoom_in_of_the_view_menu_zooms_in_every_editor` | for `View::{Board, Schematic, Symbol, Footprint, Gerber}`, resolve `menubar` entry `common.Control.zoomInCenter` through `target_of`, run it: `canvas.points_per_nm` grows by `zoom_step_factor`; Zoom Out shrinks it. The 3D viewer still zooms | pins CMD-0370/0371 |
| `zoom_in_of_the_menu_keeps_the_view_centre` | `target_of` result run twice: the canvas centre is unchanged (hand-checked: zoom about the centre) | checks logic no gate reaches |
| `refresh_in_the_3d_viewer_rebuilds_the_model` | `run(Action::ZoomRedraw)` in `View::Board3d`: the viewer reports a pending rebuild (use the same flag `board_changed` sets) | pins CMD-0372 |
| `a_command_with_no_effect_in_a_view_says_why` | `disabled(ZoomSelection)` in 3D and Gerber, `disabled(FootprintExportView)` in the board: each `Some` with the sentences above | pins CMD-0073, CMD-0636 |
| `the_table_selection_commands_have_a_target` | `target_of(s, "common.InteractiveSelection.Rows")` is `Some` in Board and Schematic; the context menu of a selected cell lists the three entries (use `board_tools` `table_cell_selection` fixture) | pins the three DEAD rows |
| `rescue_says_what_kelvin_does` | `disabled(Target::Menu("pcbnew.EditorControl.rescueAutosave"))` is the new sentence | pins CMD-0693 |

Commands: `cargo test -p kelvin-app command_repairs`, `cargo test -p kelvin-app menu_reach`, `cargo test -p kelvin-app keymap`, `cargo xtask comments`. By hand with `--snap`: the View menu of the board and of the Gerber viewer (the scene that renders `menubar` for a view; `rg "menu" crates/app/src/shell/scene_table.rs`): Zoom In and Zoom Out are enabled; in the 3D viewer scene the toolbar's Refresh button is not greyed.

## Out of scope

- Select All and Delete in other editors, the line-width and posture commands of the drawing tools (T3b), schematic commands (T3c).
- Label differences between menu and palette (T3d).
- A real "Rescue" flow (recover a chosen autosave file): not in KiCad either.

## Owner decisions

None.

## Dropped

| Row | Evidence |
| --- | --- |
| CMD-0048 Select All and CMD-0064 Delete "consumed silently in gerbview and 3D" | `palette/enable.rs:36` disables `SelectAll \| Delete` when `!has_elements(s)`, and `has_elements` (line 7-14) is false for the Gerber and 3D views, so the palette and menus show them disabled ("The document has no items."). The Gerber and 3D menu bars do not list them (`menubar.rs:857-960`). The swallowing arms only stop a Delete key from reaching the board behind. |
| CMD-0694 Draw Microwave Polygonal Shapes "STUB" | `engine/src/core/pcb_microwave.rs:77-90` defines `board.add_microwave_polygon` with `kicad_actions: &["pcbnew.MicrowaveTool.createFunctionShape"]` and `commands.rs:479` registers it; `target_of` therefore resolves the menu entry to `Target::Engine` and the form opens. The inventory predates the command. |
| CMD-0188 Measure Tool "missing in the Gerber menu" ((b) list) | `keymap.rs:1164` `Row(Action::GerbMeasure, "common.Interactive.measureTool", .., Scope::Gerber, "mod+shift+m")` exists and `target_of` matches binds by id and scope (`menu.rs:402-410`), so the Gerber entry resolves. The inventory compared by action variant. T3c re-checks it in the running scene. |
