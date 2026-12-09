# T3c Command repairs: schematic, symbol editor, plugins, and the unsure rows

| | |
| --- | --- |
| Track | Tools and the hand |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group T-C (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Ember 1.1: each row has its guard, its row edit and its test; the unsure rows are already traced below. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group T-C (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 |
| Size | S, about 200 changed lines including tests |
| Depends on | T3b (appends to the same `match` in `palette/enable.rs`) |
| Blocks | T3d |
| Owns | `crates/app/src/shell/palette/enable.rs` (append), `crates/app/src/shell/keymap.rs` (two rows: `RefreshPlugins`, `DrawBezier`), `shell/command_repairs_tests.rs` (append) |
| Shares | `enable.rs` with T3a, T3b, T3d (append only, in that order); `keymap.rs` rows with O1, T2a, W1B, T2b (different lines). |

## Outcome

- Autoplace Fields, Properties, Compare Symbol with Library, and the sheet drawing commands (Delete Last Point, Close Outline, Switch Segment Posture) say why they cannot run instead of doing nothing.
- Tools > Refresh Plugins is offered in the schematic palette, and Draw Bezier in the symbol editor palette (both are in those menu bars but not in their palettes).
- The nine rows the inventory could not trace are closed: seven are traced below and work; two need the check named in the table.

## Findings covered

| Id | Class | One line | Anchor in the live tree |
| --- | --- | --- | --- |
| CMD-0199 | PARTIAL | Autoplace Fields with nothing selected ends silently | `shell/tools/edit_keys.rs:42` `run_schematic` (`if ids.is_empty() { return }`; `ids` already selects under the pointer), row `keymap.rs:1025` `Row(Action::BoardEdit(Edit::AutoplaceFields), .., Scope::Sheet, "o")` |
| CMD-0458 | PARTIAL | Properties with nothing selected ends silently | `shell/mod.rs:2053` arm `Action::Properties`; T2c makes it act on the hovered item |
| CMD-0595, CMD-0596, CMD-0597 | PARTIAL | Switch Segment Posture, Delete Last Point, Close Outline do nothing outside the shapes they fit | `shell/tools/sheet_draw.rs:1428-1456` `sheet_draw::action` (rule-area arm 1428-1440, posture arm 1452), empty fallback `shell/mod.rs:2264`; guard `enable.rs` (`SheetUndoSegment \| SheetPosture \| SheetDeleteLastPoint \| SheetCloseOutline if !sheet_drawing(s)`) |
| (f) CMD-0183 | always enabled | Compare Symbol with Library with nothing selected | `shell/mod.rs:2644` `Action::DiffSymbol => self.diff_selected_symbol()` |
| (b) CMD-0455 | missing from the palette | Refresh Plugins is in the SCHEMATIC Tools menu, bound only for the board | `keymap.rs:1090` `Row(Action::RefreshPlugins, "common.API.pluginsReload", .., Scope::Board, "")`; `menubar.rs` SCHEMATIC `Tools` |
| (b) CMD-0578 | missing from the palette | Draw Bezier Curve is in the SYMBOL Place menu, bound only for the schematic | `keymap.rs:1354` `Row(Action::DrawBezier, "eeschema.InteractiveDrawing.drawBezier", .., Scope::Sheet, "")`; symbol editor draws Bezier through `symbol_draw::Kind::Bezier` (`symbol_draw.rs:28,43`) |
| UNSURE: CMD-1095, 1097, 1098, 1099, 1111, 1118, 1124, 1126, 1129 | traced | Dialog-local buttons the inventory did not follow | see the table in "Work" step 6 |

## How the code works today

Same `enable.rs` as in T3b. Sheet drawing state: `tools::sheet_drawing(s)` (`tools/mod.rs:981`, true while a `SheetDraw` tool has started a shape) and `tools::sheet_drawing_kind(s) -> Option<SheetDrawKind>` (line 985). In `sheet_draw::action` the rule-area tool (`Kind::RuleArea`) takes `SheetUndoSegment`, `SheetDeleteLastPoint`, `Delete` and `Undo` as `corners.pop()` and `SheetCloseOutline` as `finish_polygon(s)`. Every other kind takes `SheetUndoSegment`/`Delete` (undo the last wire segment), `Undo` when more than two segments exist, and `SheetPosture` (switch the corner posture) while drawing. `SheetDeleteLastPoint` and `SheetCloseOutline` therefore only act in a rule-area tool; the existing enable arm already says "Start the wire tool first." when no shape is started, which is wrong for those two in a wire tool (the wire tool is the tool that is started).

`menu::target_of(s, id)` (`palette/menu.rs:402`) picks the first bind of an id whose `Scope` applies in the view; `Scope` has `Everywhere, Board, BoardOrGerber, Schematic, Sheet, Symbol, Manager, Gerber, DrawingSheet, Viewer3d` (`keymap.rs:648`). A menu entry whose id has only an out-of-scope bind still runs (the fallback), but the palette lists only rows whose scope applies.

## Work, in order

1. **Autoplace Fields.** `enable.rs`: `Action::BoardEdit(Edit::AutoplaceFields) if s.ui.view == View::Schematic && s.shown_selection().is_empty() && s.ui.pointer.is_none() => Some("Select a symbol, sheet or label first.")`. (The key path selects under the pointer through `edit_keys::ids`; the guard asks for a pointer so the hotkey case is not blocked.) Import `Edit` as the neighbouring arms do.
2. **Properties.** `Action::Properties if s.shown_selection().is_empty() && s.ui.pointer.is_none() => Some("Select an item first.")`. Put it after T3a's arms; the Symbol-view Properties arm of `mod.rs:2048` also needs a selection, so the same guard serves.
3. **Compare Symbol.** `Action::DiffSymbol if s.selected_library_symbol().is_none() => Some("Select a symbol first.")`. Read `diff_selected_symbol` first and use the helper it uses (`selected_library_symbol` is what `EditWithSymbolEditor` uses at `enable.rs`, same sentence). If it reads a different selection, use that one.
4. **Sheet drawing commands.** Replace the sentences, not the guard: after the existing `!sheet_drawing(s)` arm add `Action::SheetDeleteLastPoint | Action::SheetCloseOutline if !matches!(tools::sheet_drawing_kind(s), Some(SheetDrawKind::RuleArea)) => Some("The rule area tool has points to delete and an outline to close.")`. Write `SheetDrawKind::RuleArea` after checking the enum's real variant name (`tools/sheet_draw.rs:33`). Posture works for every started shape, nothing to add. The existing sentence "Start the wire tool first." stays for the not-started case.
5. **Palette scope of two rows.** `keymap.rs:1090`: change `Scope::Board` to `Scope::Everywhere` for `RefreshPlugins` (`Action::RefreshPlugins` runs `self.refresh_plugins()` in every view; read the arm at `mod.rs` to confirm). `keymap.rs:1354`: keep the Sheet row and add `Row(Action::DrawBezier, "eeschema.InteractiveDrawing.drawBezier", "", "Draw", Scope::Symbol, "")` right after it. Trap: `binding(action)` returns the first row of an action; the Sheet row stays first so existing caps lookups do not change. In the Symbol view `Action::DrawBezier` must start the Bezier tool of the symbol editor: confirm `symbol_draw.rs:43` maps `Kind::Bezier` to `Action::DrawBezier` and that the symbol view's key path calls `symbol_draw::start(s, Kind::Bezier)` for it (read `shell/mod.rs` where `Action::SymbolCircle` is handled and copy the shape). If no arm exists for the Symbol view, add one; that is the only code change outside the two rows.
6. **The nine unsure rows.** Traced by reading at `7ea6faf8f`; the executor re-reads each handler once and writes the line "verified" or the defect into `docs/progress/` under the package id:

| Row | Handler | Result |
| --- | --- | --- |
| CMD-1095 Simulator analysis dialog: Cancel | `simulator/analysis.rs:248` sets `sim(self).analysis = None` | works (closes the dialog, no state kept) |
| CMD-1097 Simulator format dialog: Cancel | `simulator/format.rs:113` sets `format_form = None` | works |
| CMD-1098 Use this path | `simulator/mod.rs:319`: stores the path, writes the ngspice path file, toasts on write failure, then `simulator_check_ngspice()` | works |
| CMD-1099 Close simulator | `simulator/mod.rs:330`: stops the run, drops the simulator, clears the operating points | works |
| CMD-1111 PCM Close / Keep Open | `pcm_dialog/mod.rs:308,323`: close refuses while a transfer runs, asks when changes are pending, `pcm_keep_open` clears the confirm | works |
| CMD-1118 3D export dialog: Cancel | `viewer3d/export_dialog.rs:169` clears `export_dialog` | works |
| CMD-1124 Project manager: Create | `project_manager/new.rs:108` `create_button` -> `create(s, false)` | works (wired; the creation itself is the project-manager track's) |
| CMD-1126 Jobset: Save | `project_manager/jobset.rs:544` -> `save(s)` | works (wired) |
| CMD-1129 Calculator keys and panels | `calculator/mod.rs:130` `pressed` -> `dispatch(Event::Press)` -> `store()` | wired; the arithmetic of each panel is not traced here. Run `cargo test -p kelvin-app calculator`, record the pass count, and list every panel without a test in the progress file; no fix is planned |

7. Re-check CMD-0188 (Gerber Measure Tool; dropped in T3a): in the test below `menubar::groups` for the Gerber view contains an entry whose `Target` is `Command(GerbMeasure)`.

## Proof

Append to `shell/command_repairs_tests.rs`. Break each guard first.

| Test | What it checks | Kind |
| --- | --- | --- |
| `autoplace_fields_without_a_selection_or_pointer_says_why` | schematic fixture, nothing selected, `ui.pointer = None`: `Some`; with a symbol selected: `None` | pins CMD-0199 |
| `the_rule_area_commands_are_disabled_in_the_wire_tool` | start the wire tool and a segment: `SheetCloseOutline` and `SheetDeleteLastPoint` `Some`, `SheetPosture` `None`; rule-area tool with two corners: all three `None` | pins CMD-0595..0597 |
| `diff_symbol_without_a_selection_says_why` | | pins (f) CMD-0183 |
| `refresh_plugins_and_draw_bezier_appear_in_the_palette_of_their_menus` | the palette results for "Refresh Plugins" in the schematic and "Bezier" in the symbol editor contain the command, enabled | pins (b) CMD-0455, CMD-0578 |
| `draw_bezier_in_the_symbol_editor_starts_the_bezier_tool` | `s.run(Action::DrawBezier)` in `View::Symbol`: `tools::drawing(s) == Some(SymbolDrawKind::Bezier)` | pins CMD-0578 |
| `the_gerber_menu_measure_tool_resolves_to_the_gerber_row` | step 7 | verifies the dropped row |

Commands: `cargo test -p kelvin-app command_repairs`, `cargo test -p kelvin-app calculator`, `cargo test -p kelvin-app simulator`, `cargo xtask comments`.

## Out of scope

- Hover rule for `E` and `Delete` (T2c), board commands (T3b), zoom and 3D (T3a), label differences (T3d).
- The calculator's panel arithmetic and the simulator's own audit.

## Owner decisions

None.

## Dropped

None. The inventory's note for CMD-0595 to CMD-0597 ("works only while a sheet/rule-area drawing tool runs") is more precise than the enable arm; step 4 closes the gap. CMD-0458 is also covered by T2c for the hover case; this package adds the reason for the palette case only.
