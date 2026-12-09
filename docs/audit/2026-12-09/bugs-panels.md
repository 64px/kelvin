# Panels and chrome audit (finding prefix PANEL)

Scope: panels and chrome of the Kelvin app (`crates/app/src/shell/`: checks, inspector, layers panel, palette and menu bar, find bar, search pane, net inspector, net navigator, design blocks, agent bar, attach, plugins, console, status bar, toasts).
Worktree: `/Users/hridyaagrawal/Honey/kelvin-wt/audit` (v02 @ 98a8c364c). All paths are relative to `crates/app/src/` unless they start with `crates/` or `vendor/`. Line numbers are from that worktree; function names are given because the live branch moves.
KiCad reference: `~/kelvin-ref/kicad/pcbnew/dialogs/dialog_drc.cpp`, `eeschema/dialogs/dialog_erc.cpp`.
Nothing was run. Everything below was traced through the code; "likely" and "suspected" are marked on each finding.

---

## 1. Layout as built

### 1.1 The frame

`shell::view` (`shell/mod.rs`, `pub fn view(s, cx)`) builds one full-window `shell` element and pins every piece to it. There is no window layout engine, no docking and no splitter. Every panel is a floating "pill" or card (`chrome::surface`, radius 12, shadow) drawn over the canvas. Nothing the user can drag, resize, float or dock. The only user choices are: collapse a panel to a pill, hide all panels (`TogglePanels`), and the 6-segment editor switch.

Constants: `space::EDGE = 12`, `CONTROL = 36`, `ROW_H = 28`, `STATUS_H = 28`, `TOOL_STRIP_TOP = EDGE + 46 = 58` (`theme/mod.rs`). Window minimum is 960x640 (`main.rs`, `AppSpec { min_size: Some((960.0, 640.0)) }`).

| Piece | Anchor | Size | Notes |
|---|---|---|---|
| Top bar, "identity" pill | top-left, x = `max(12, titlebar_inset + 8)`, y = 12 | h 36, content width | hamburger "Menus" button, project tabs, branch pill, 6-segment editor switch (416 px: Board, Schematic, Gerber, 3D, Footprint, Symbol), split button. The tab strip shrinks to fit (`workspace/tab_strip.rs` `room_for_chips`). |
| Search trigger | top-right, x = right 12, y = 12 | h 36; 36 wide below 1280 px, ~280 wide above | `hud::search_trigger`. Opens the command palette. |
| Tool strip | top-centre, y = 58 | 471 wide x 36 | `board_strip::row_of` (board), `sheet_strip`, `gerbview::strip`, `viewer3d::strip`. Below 1103 px window width it would touch the right column, so the right column moves down to y = 102 (`board_strip::crowds_right_column`). |
| Left panel | left 12, y = 56 | 240 wide (Layers), 240 (Hierarchy), 240 (Net navigator) | Board: Layers panel, or a collapsed Layers pill over one of {design blocks, search pane, net inspector}. Schematic: a column of hierarchy + net navigator + search pane + design blocks + remote panel with no height budget (`left()` in `shell/mod.rs`). |
| Right column "right" | top-right, y = 56 (102 when the tool strip crowds it), right 12 | 296 wide | Inspector card on top, Checks card below, or the plugin panel, which forces both to collapse (`right()`). `max_h = room - toasts::lane(s)`. |
| Checks card | bottom of the right column | 296 x (68 compact, or content up to ~12 rows) | Opened by `Action::ToggleChecks` (Alt+C), by Run ERC/DRC (`start_check` sets `checks_open = true`), by clicking a marker. Never a dialog. |
| Find bar | top-centre, y = 102 | 620 wide | `find_bar.rs` `view`, pinned at `board_strip::BOTTOM + 8`. |
| Sync badge, autoplace panel | top-centre, y = 102 | content | same anchor as the find bar. |
| Agent presence / proposal card | top-centre, y = 12 | pill up to 520; proposal card 440 | `top_center`. Added after the top bar, so it draws over it. |
| Agent bar | bottom-centre, 92 px above the window bottom | 640 wide | `agentbar::view`. |
| Console (Python) | bottom-centre, 48 px above the window bottom | fixed `WIDTH` x `HEIGHT` | only in the Board view. |
| History slider, BOM bar | bottom-centre, 40 / 48 px above the bottom | 320 max | |
| Toasts | bottom-right, 84 px above the bottom | 320 wide each | max 3 shown. |
| Status bar | bottom, full width | h 28 | grid, zoom, cursor, layer, "Edited"/"Saved". |
| Dialogs | centred overlays | each `crate::<dialog>::view` gets the window size | Setup, Preferences, Fields table, ... A long chain of `.children(s.<dialog>.as_ref().map(...))` in `view`; later ones draw over earlier ones. |

### 1.2 How the Checks panel opens, where it sits, what it covers

- It is a card in the right column, under the Inspector. Header 36 px (title, ERC/DRC switch, previous/next marker, hide), filter row 32 px (error / warning / exclusion toggles with counts, Run), an "Options" disclosure (28 px, only in the full card), then the body: page tabs (Violations, Unconnected, Parity, Ignored for DRC; Violations, Ignored for ERC), a virtual list of 28 px rows (5 to 12 rows visible), a status block (elapsed time, Save report, Delete all markers), and a lower detail card for the selected marker (rule, message, item descriptions, Exclude, Add comment, Inspect, Delete).
- `FULL_H = 220` is only a threshold. The card the code builds is the full one when `room - natural_height(inspector) - 8 >= 220`, otherwise the compact one (`checks::compact`, 68 px: header and filter row only, no list, no page tabs, no Options, no detail). The full card needs about 360 px (header 36 + filter 32 + options 28 + tabs ~44 + five rows 144 + status ~80) and about 520 with a marker detail open.
- The right column is `max_h(room - toasts::lane(s))` and `lane()` always reserves 110 px even with no toast (PANEL-05). At 1280x720 the column has 514 px (468 when the tool strip crowds it), at 1440x900 it has 694 px. The Inspector's `natural_height` for a footprint is about 650 px (20 visible rows of 28 px plus title and actions). So with a footprint selected the Checks card is compact at 1440x900 and at 1280x720 (the layout test `the_right_column_never_cuts_a_card_at_1440_by_900` asserts exactly this: `("footprint", compact = true)`). Any selection that is not a marker's own item makes the violation list vanish (PANEL-04).
- Clicking a marker selects its items. `violation_owns_selection` then collapses the Inspector to an "Inspector - U1" pill so the Checks card gets the room. So the intended flow is: run, click a marker, read; any other canvas click that selects an item brings the compact card back.
- It covers: the right 296 px of the canvas from y = 56 down to as far as the card goes. It never covers the Layers panel (left). It does not follow the editor (PANEL-14): the ERC/DRC switch is manual and `set_view` does not touch it.
- In the Symbol editor, Footprint editor, 3D viewer and Gerber viewer the card is not drawn at all (`checks_shown` false / early return in `right()`), but Run ERC/DRC is still enabled in those views (`palette/enable.rs`), so a run there only shows a toast (PANEL-17).
- Small window (960x640): right column starts at y = 102 and has 388 px; Checks is compact with any selection; Options are unreachable (they only exist in the full card), as are the page tabs.
- Very wide window: nothing scales. The right column stays 296 px, Layers 240 px, panels stay glued to the edges; the tool strip and find bar stay centred. No problem except that the 1000-px schematic search pane is the only thing that grows.

### 1.3 Other overlaps and fixed-size traps (from the code)

- Search pane in the schematic: 1000 px wide, placed in the left column at x = 12 (`search_pane::panel_width`). At 1280 it ends at 1012, the right column starts at 972, so 40 px are under the Inspector/Checks. At the 960 minimum it ends 52 px beyond the window. In the board view it is 730 px (and the Net inspector is 730 px) and overlaps the right column below 1054 px (PANEL-06).
- Left column in the schematic has no height budget: hierarchy (up to 14 rows = ~430 px) + net navigator (~480 px) + search pane (~530 px) + design blocks stack with `gap(8)` and run off the bottom edge on any real window (PANEL-06).
- Top-centre agent card (y = 12) lies over the editor switch of the top bar (PANEL-12). Find bar, sync badge and autoplace panel share one anchor, so two of them at once overlap (PANEL-18).
- Top bar on macOS: see PANEL-10 and PANEL-11.

### 1.4 Compared with KiCad's DRC and ERC dialogs

KiCad (`DIALOG_DRC`, `DIALOG_ERC`) is a modeless, resizable window: a "Tests Running..." message log with progress, Run, Cancel, "Delete Markers", "Save...", severity toggles with totals, one tree per page with two-line entries (message + each item's description) and the whole width to read them, a right-click menu, double-click to hide the dialog and go to the item, a link "Show design rules" when the custom rules do not compile, per-run exclusions restored (`RecordDRCExclusions`).

What a KiCad user gains in Kelvin: it never leaves the editor, the list is live beside the canvas, Run is cancellable in-place, previous/next marker, bulk exclude with Shift/Cmd selection, an "Inspect" action per marker with a visual diff and clearance trace, comments on exclusions, async run that does not block the UI.

What they lose or find worse:
1. The list is a 296-px column of 28-px one-line rows. The row text is the first item's reference plus the last ~30 characters of the message (`last_words`, `ROW_LETTERS = 30`), head-truncated. The full text appears only in the detail card after a click. KiCad shows the complete message and all items for every entry.
2. The whole list disappears (compact card) as soon as a footprint or similar is selected (PANEL-04), and the Options (refill zones, parity, report-all-track-errors) are only reachable in the full card.
3. No "messages" log: progress is one line of phase text; there is no log of what was tested, and no link to the custom rules when they fail (PANEL-01 is worse: the failure is silent).
4. No resize, no float, no second monitor. The card shares 514 px with the Inspector at 720p.
5. The parity test reads the schematic from disk, not from the open schematic (PANEL-02).
6. After Revert / reload the panel is stale (PANEL-07).

---

## 2. Findings

### PANEL-01 DRC from the Checks panel ignores a broken custom-rules file and reports a clean run
- Severity: S1
- Confidence: confirmed
- Where: `crates/engine/src/core/checks.rs:361` `DrcInput::run`; caller `shell/checks/run.rs` `run_drc`. KiCad parity: `dialog_drc.cpp` `OnRunDRCClick` (the `catch( PARSE_ERROR& )` block).
- Trigger: open a board whose `.kicad_dru` has a syntax error or a rule whose expression does not compile. Press Run DRC in the Checks panel.
- What happens: the run finishes ("Completed in 0.9 s. No errors or warnings." or only the violations of the implicit rules). The user's custom rules (for example a 0.5 mm clearance for a high-voltage net class) are not applied and nothing says so. KiCad refuses the run with "DRC incomplete: could not compile custom design rules. Show design rules." and keeps the results empty. A board can pass DRC in Kelvin that fails it in KiCad.
- Cause: `let (checker, _) = DrcEngine::with_rules_text(&expr, rules.as_deref(), &rules_file);` The second tuple element (`Option<RulesError>`) is dropped. `RulesError` is surfaced only in the report path (`pcb/drc/inspection.rs:79`, `checks.rs:573`); the app never reads it (grep of `crates/app/src` for `RulesError` finds nothing). The `follow("CUSTOM_RULES")` link exists in `checks.rs` but nothing produces it for a run.
- Fix: size M. Make `DrcInput::run` return the rules error (a `Result` or a field in `DrcMarkers`), have `finish_check` show a note card in the panel ("DRC incomplete: could not compile custom design rules", with a button calling `follow("CUSTOM_RULES")`) and store no markers for that run; do the same for the toast.
- Check: put `(rule "x" (constraint clearance (min 0.2mm)) (condition "A.NetClass == 'HV'"` (unbalanced) in a project's `.kicad_dru`, run DRC in the panel: before, a normal result; after, the incomplete note with the "Show design rules" button, and `drc.markers` empty.

### PANEL-02 "Test for parity between PCB and schematic" compares against the schematic file on disk, and silently skips when it cannot read it
- Severity: S1
- Confidence: confirmed
- Where: `crates/engine/src/core/checks.rs:353-358` `DrcInput::run`; `crates/engine/src/pcb/drc/job.rs:314` `schematic_netlist`; app side `shell/checks/run.rs` `run_drc` (never calls `DrcInput::test_parity_with_the_open_schematic`, which only `engine/src/ax/check.rs:301` uses).
- Trigger: change a footprint assignment or a net in the open schematic (unsaved), or open a project whose root sheet is not named like the board, tick "Test for parity..." in Options, Run DRC.
- What happens: the parity page reflects the last saved `<board>.kicad_sch` file, not what is open in the schematic editor. KiCad's dialog asks the open schematic editor for its netlist. With a different root-sheet name or an unreadable file the option is turned off without a message (`Err(_) => options.test_footprints = false`), and the Parity tab then says "not run". The agent path (`check.rs:301`) uses the open schematic, so the panel and the agent disagree.
- Cause: `else if options.test_footprints { match schematic_netlist(&path.with_extension("kicad_sch")) { Ok(netlist) => drc.state.netlist = Some(netlist), Err(_) => options.test_footprints = false, } }`
- Fix: size S to M. In `run_drc`, when the option is on and the engine has a schematic, call `input.test_parity_with_the_open_schematic(engine)` before spawning (it sets `netlist`, and `run` then skips the disk read); on error show a toast with the reason instead of dropping the option.
- Check: open `pic_programmer`, change the footprint of a symbol in the schematic without saving, Run DRC with parity: before, no parity violation; after, one "footprint ... does not match" entry.

### PANEL-03 Revert is "armed" forever and a stray second press discards unsaved work without a prompt
- Severity: S1
- Confidence: confirmed
- Where: `shell/mod.rs:1923` `revert`, `shell/mod.rs:2004` (`run_unflashed`: `if a != Action::Revert { self.revert_armed = false; }`).
- Trigger: File > Revert (nothing else happens but a toast "Revert discards the unsaved changes. Run Revert again to confirm"). Let the 4 s toast expire. Keep editing with the mouse (tools, drags, inspector fields do not go through `State::run(Action)`). Some time later choose File > Revert again.
- What happens: the second use reloads the saved project immediately ("Reverted"), throwing away everything done since. The "confirmation" is a toast that vanishes after 4 s, while the armed state stays until some other keymap action happens. KiCad asks with a modal dialog.
- Cause: `revert_armed` is a `bool` reset only in `run_unflashed` when a different `Action` runs. It has no time limit and pointer edits do not reset it.
- Fix: size S. Store the arming time (`Option<f64>` with `ui.now`) and treat it as armed only for the toast's life (about 4 s); or use the existing `confirm` dialog (`shell/confirm.rs`) that other destructive actions use.
- Check: unit test with `s.run(Action::Revert)`; advance `ui.now` by 10 s; `s.run(Action::Revert)`; the project must still hold its changes and the toast must ask again.

### PANEL-04 The violation list vanishes whenever something is selected (compact Checks card)
- Severity: S2
- Confidence: confirmed (the layout test asserts the compact state)
- Where: `shell/mod.rs:3193` `right()` (the `below` computation); `shell/checks.rs:21-22` `FULL_H`, `COMPACT_H`; `shell/checks.rs` `compact`.
- Trigger: run DRC or ERC, then click a footprint on the canvas (or a symbol on the sheet).
- What happens: the Checks card becomes the 68-px header with the filter row. No list, no page tabs (Unconnected, Parity, Ignored), no status block, no Options, no marker detail. At 1440x900 this is the case for every footprint selection; at 1280x720 for most selections. The user must deselect or click a marker to get the list back. A KiCad user looking at the DRC list while selecting parts to fix them finds the list gone on every click.
- Cause: `room - inspector::natural_height(sel) - GAP >= checks::FULL_H` decides full or compact. `natural_height` for a footprint is about 650 px (20 rows), `room` is 514 to 694. `FULL_H = 220` is also smaller than what the full card needs (about 360), so for `room - natural_height` between 220 and 360 the full card is built and the bottom of it (status block, Save report, Delete all markers) is cut by `clip_rounded`.
- Fix: size M. Give the Checks card priority over the Inspector rows (limit the Inspector with `rows_within` to leave `max(360, ...)` for Checks), or let the user collapse the Inspector without losing its selection, or move the list into a bottom drawer. At minimum set `FULL_H` to the real minimum height and cap the Inspector's rows so that Checks stays full when markers exist.
- Check: layout test at 1440x900 and 1280x720 with a footprint selected and a DRC result present: `checks` card height must be at least 360 and `checks-pages` must be on screen.

### PANEL-05 The right column always gives up 110 px for toasts that are not there
- Severity: S2
- Confidence: confirmed
- Where: `shell/toasts.rs:13,17` `LANE`, `lane`; used in `shell/mod.rs` `right()` (`max_h(room - toasts::lane(s))`, `let room = room - toasts::lane(s)`) and in `view`.
- Trigger: any window, no toast showing.
- What happens: `lane()` returns `LANE` (44 + 24 + 16 + 2 + 16 + 8 = 110 px) as a minimum: `let estimate = LANE + s.ui.toasts.len().saturating_sub(1) as f32 * (...)`, and `laid_out` only applies when toasts exist. So the Inspector and Checks share a column that is 110 px shorter than the window allows at all times. This is what pushes PANEL-04 over the edge on 720p and 900p screens.
- Cause: the estimate is not conditional on `toasts` being non-empty.
- Fix: size S. `if s.ui.toasts.is_empty() { return 0.0 }`, or let toasts overlay (they are bottom-right over the canvas; the column is at the top right and only collides when it is tall).
- Check: layout test at 1280x720 with no toast: `right` height must equal `720 - 56 - 40`.

### PANEL-06 Search pane and Net inspector are 1000 / 730 px wide inside a left column that has neither a width nor a height budget
- Severity: S2
- Confidence: confirmed (widths and stacking read from code; overlap computed)
- Where: `shell/search_pane.rs:36` `panel_width` (1000 schematic, 730 board), `shell/net_inspector.rs:16` `WIDTH = 730`, `shell/mod.rs` `left()` (schematic arm: `col().gap(8).child(sheets).children(net_navigator::view(s)).children(search_pane::view(s)).children(design_blocks::view(s))...`).
- Trigger: schematic editor, window 1280x720 or 960x640: open the search pane (Ctrl+Shift+F) with the hierarchy open (default `hierarchy_open: true`); open the net navigator as well.
- What happens: the search pane is 1000 px wide at x = 12: it runs 40 px under the right column at 1280, 52 px past the window edge at the 960 minimum (the right-most columns and the scrollbar are unreachable). Its height (header, tabs, options, column heads, list 14 rows = 392 px) plus the hierarchy (up to 14 rows) puts it past the bottom edge; the status bar covers the rest. Hierarchy + net navigator + search pane have no `max_h`, so the lowest ones are cut off with no scroll. Board view: net inspector 730 px wide overlaps the right column below 1054 px.
- Cause: panels take fixed `WIDTH`/`LIST_H` and `left()` does not pass `room` to the schematic arm (the `room` argument exists and is used only by Layers, Gerber, 3D and library panels).
- Fix: size M. Clamp each panel to `window_w - 2 * EDGE - right_column_width` and to `room`; share the remaining height between the stacked panels (collapse hierarchy when another is open).
- Check: layout test at 960x640 and 1280x720: every element with key `search-pane`, `net-navigator`, `net-inspector` must lie inside the window and not intersect `right`.

### PANEL-07 Revert and reload leave the Checks panel with old counts and a list of blank rows
- Severity: S2
- Confidence: confirmed (install code read; nothing re-syncs)
- Where: `shell/mod.rs:1012` `install` (does `self.doc = opened.doc;` and never touches `self.checks` or `ui.selected_violation`); `shell/mod.rs:1445` `adopt_document` (keeps `violations` on a normal refresh, so only `install` loses them); `shell/checks.rs` `list_row` (`None => el().h(space::ROW_H)`); `shell/model.rs:378` `Document::from_engine_keeping` (`..Document::default()` gives empty `violations`). Callers of `install` on the same state: `reopen` (Revert, reload after an external change).
- Trigger: run DRC (12 errors). Edit something. Run Revert twice, or accept a reload after another program changed the board.
- What happens: the panel keeps `checks.drc`, so the page tabs and the severity badges still show "12", but `doc.violations` is empty, so every row renders as an empty 28-px gap; F8 is disabled ("The checks panel lists no marker"); the markers drawn on the board are gone (new scene). Exclusions made and not saved are shown as still excluded. Clicking "Violations" tab etc. re-syncs and "fixes" it, which hides the cause.
- Cause: `install` replaces the document but does not reset or re-sync the checks state (`self.checks = Checks::default()` or `self.sync_checks(); self.mark_board()`).
- Fix: size S. At the end of `install`, reset `self.checks` (and `ui.selected_violation`) if the project path changed, otherwise call `sync_check_settings()` then `show_markers()`.
- Check: test: run ERC, `reopen`, `install`; `s.doc.violations.len()` must equal `s.checks.rows` markers count (or `s.checks.erc` must be `None`).

### PANEL-08 Marker identity is the list index; delete, "ignore this test" and re-runs leave selections and bulk picks pointing at other markers
- Severity: S2
- Confidence: confirmed (read `DrcMarkers::delete`, `apply_settings`, `sync_checks`, `press_row`, `marker_menu`)
- Where: `shell/checks/run.rs:563` `sync_checks` (`violation(i as u32 + 1, ...)`), `shell/checks/edit.rs:342` `delete_marker`, `edit.rs` `set_severity`/`each_of`, `edit.rs:566` `press_row`, `run.rs:376` `start_check`; engine `pcb/drc/marker_list.rs:218` `delete`, `:185` `apply_settings` (`markers.retain_mut`).
- Trigger (a): ctrl-click markers 3 and 5 (they highlight), delete marker 3 with the detail card's Delete. Trigger (b): pick markers 2 and 3, press Run DRC again. Trigger (c): pick markers, open the right-click menu on one and choose "Ignore 'Clearance'", which removes every marker of that code.
- What happens: (a) `checks.picked` is not cleared; after the removal the ids 3 and 5 name the old markers 4 and 6. They show the "selected" fill and "Exclude 2 violations" in the context menu acts on them. (b) `start_check` clears `selected_violation` but not `picked`: in the new result rows 2 and 3 are highlighted that nobody picked. (c) `selected_violation` and an open comment edit (`checks.comment.id`) keep an id that now names a different marker; "Save comment" excludes that other marker. Picked ids on other pages or hidden by a severity filter stay in `picked` (it is retained against all violations of the checker, not the visible page), so "Exclude N violations" can exclude markers the user cannot see.
- Cause: ids are positions in `markers`; deletions shift them; `picked` and `comment` are keyed by those ids and only filtered by existence.
- Fix: size M. Give every marker a stable id when it is created in `DrcMarkers`/`ErcMarkers` (a counter), or clear `picked`, `comment`, `selected_violation` in every function that removes or renumbers markers (`delete_marker`, `delete_all`, `set_severity`, `start_check`, `finish_check`, `show_page`, `toggle_severity`, `show_checker`).
- Check: unit test: pick ids [3,5], `delete_marker(3)`; `checks.picked` must be empty or name the same two markers as before.

### PANEL-09 Layer visibility, active layer, opacity and hidden nets are written only by Save; closing or switching project loses them
- Severity: S2
- Confidence: confirmed
- Where: `shell/saving.rs:107` `save_without_waiting` (the only call of `layers_panel::local_settings`); `shell/leaving.rs:87` `left`, `shell/leaving.rs:113` `unsaved_work` (no appearance); `shell/layers_panel.rs` eye `on_press` (changes `doc.layers`, no dirty mark).
- Trigger: open a board, hide the F.Silkscreen and Courtyard layers, change the active layer, close the window or the tab (no other edit).
- What happens: no prompt (nothing is "unsaved") and `<project>.kicad_prl` is not written. Next open: every layer visible again. KiCad writes the local settings (`.kicad_prl`) when a frame closes. The same hold for the opacity sliders, "Hidden nets", high-contrast mode, net colour mode (all in `local_settings`). Layer colours go to the user theme at once (`store_color`) so those persist.
- Cause: persistence lives in the save path only.
- Fix: size S. Call `local_text`/`save_local` from `leaving::left` and from the tab-close path when the computed settings differ (`local_settings` already returns `None` if unchanged).
- Check: hide a layer, run the quit path, read `<project>.kicad_prl`: `visible_layers` must change.

### PANEL-10 Top bar on macOS: traffic lights are not aligned with the bar, and the shell declares no title bar or drag area
- Severity: S2
- Confidence: likely (traced to the code; not observed on screen)
- Where: `main.rs:137` `AppSpec { ... }` (no `.chrome(..)`, no `.titlebar(..)`); `vendor/rune/src/tooling.rs:93` `Chrome::DEFAULT = { full_size_content: true, traffic_lights: None, drag_regions: false }`; `shell/mod.rs` `view` (`let lead = e.max(cx.titlebar_inset() + 8.0);` and the identity pill at y = 12, height 36); `window_drag()` appears only in `project_manager/welcome.rs:389` and `start_wizard/view.rs:140`.
- Trigger: launch on macOS, open a project.
- What happens: the window has full-size content with AppKit's own traffic lights (their centre is about 14 px from the top). The pill's centre is at y = 30, so the lights sit 16 px higher than the bar that starts next to them and look misplaced. The top bar's left edge is moved by `titlebar_inset`, but the right-hand search trigger and everything else is not. No `.window_drag()` region exists in the main editor, so dragging the window depends on the native band behaviour of Rune (`runtime/input/titlebar.rs`: only "presses that hit nothing" in the top 28 px move the window); the top 16 px of the pill and of the search button lie in that band. That makes the first half of the pill a poor drag/press target.
- Cause: nobody told Rune where the bar is: the app uses the default chrome.
- Fix: size S. `AppSpec::titlebar(Titlebar::new(60).traffic_lights(18.0, 12.0 + (36.0 - Chrome::TRAFFIC_LIGHT) / 2.0))`, mark the empty top strip `.window_drag()`, verify `lead` still uses `titlebar_inset`.
- Check: macOS snapshot (mini): the traffic-light centre y equals the pill centre y; double-click on the empty top strip zooms the window.

### PANEL-11 No native macOS menu bar; all menus sit behind one hamburger; Alt/Option tap toggles them
- Severity: S2
- Confidence: confirmed (absence of `standard_menus`/native menu use); the UX judgement is the owner's
- Where: `main.rs:149` (`rune::App::new(spec).modifier_keys()...` without `standard_menus()`), `vendor/rune/src/app.rs:443` `standard_menus`, `shell/hud.rs` `identity` (the "Menus" icon button), `shell/palette/menu.rs:1078` `bar_key` (Alt tap within 800 ms, F10), `shell/palette/menubar.rs` (the KiCad menus as a vertical sheet with 2 nested levels).
- Trigger: macOS.
- What happens: the screen's menu bar shows only AppKit's default application menu. File/Edit/View/Place/Route/Inspect/Tools/Preferences exist only inside the window behind the hamburger, as a vertical list that expands to the right (3 levels). No Cmd+, from the application menu (the key exists in the keymap: `mod+comma`), no Window menu, no Services. Tapping Option alone (800 ms) opens the menu sheet, which interferes with Option as a modifier in routing and drawing tools on a Mac (tools reset `alt_down` only on their own events, `tools/mod.rs:300,386`). The help text says "Alt".
- Cause: Rune's native menu support is not used.
- Fix: size M. Build a native menu from `menubar::BOARD/SCHEMATIC/...` with Rune's native menu API for macOS, keep the in-window sheet for Windows/Linux; gate the Option-tap on non-macOS.
- Check: macOS: `File > Open...` is reachable from the menu bar at the top of the screen; Option tap does nothing.

### PANEL-12 The agent presence pill and proposal card are drawn over the top bar
- Severity: S2
- Confidence: likely
- Where: `shell/mod.rs:3256` `top_center` (row pinned at y = `EDGE`, `justify_center`, pill `max_w(520)`; the `covers` test only checks the left panel `panel_insets()[0]`, not the top bar); `shell/mod.rs` `view` order (`top_center` is added after the identity pill and the strips).
- Trigger: attach an agent (MCP) to a project, window 1280 to 1600 px wide.
- What happens: the top bar's identity pill ends around x = 750 to 900 at these widths; the centred presence pill (name, activity, timer; 200 to 520 px wide) starts at about `(w - width) / 2`. They overlap on y = 12..48, hiding the editor switch (Schematic, Gerber, 3D, ...) behind a non-interactive status pill, or the other way round depending on width. The 440 px proposal card (Accept/Reject) lies over the same bar and the tool strip at y = 58.
- Cause: the horizontal position avoids the left panel only; the top bar has no reserved space.
- Fix: size S. Place the presence pill in the status bar or right of the search trigger; place the proposal card below `BOTTOM + 8` (below the strip) and clamp it to the free space between the identity pill and the search trigger.
- Check: layout test at 1280x720 with a session attached: the `agent` rect must not intersect `identity`, `search`, `view-switch`.

### PANEL-13 The Parity tab's advice loops: "check the option and run again" when the option is already on
- Severity: S2
- Confidence: confirmed
- Where: `shell/checks.rs:540` `empty_page` (`Section::Parity if s.checks.drc... !f.markers.footprint_tests_run`).
- Trigger: tick "Test for parity between PCB and schematic", Run DRC on a project where the schematic cannot be read or has another root-sheet name (see PANEL-02).
- What happens: the Parity tab reads "The parity test did not run. Open Options, check "Test for parity between PCB and schematic" and run DRC again." The box is checked. The user repeats forever; the real reason (the engine switched the option off) is never shown.
- Cause: `footprint_tests_run` is false for two causes and the text knows one.
- Fix: size S. Return the reason from `run` (see PANEL-02) and show it; only show the "check the option" advice when `s.checks.test_footprints` is false.
- Check: with the option on and no `.kicad_sch`, the Parity tab must name the missing/unreadable schematic.

### PANEL-14 The Checks panel does not follow the editor; F8 and Find Next Marker act on the other checker
- Severity: S3
- Confidence: confirmed
- Where: `shell/mod.rs:1692` `set_view` (no `show_checker`); `shell/mod.rs:2063` `Action::ToggleChecks` (syncs only when the panel is opened); `shell/checks/run.rs:637` `step_marker`, `:661` `travel_to_violation_scrolling` (`set_view(Board)`/`set_view(Schematic)`); `dialogs/sch/find.rs:307` `next_marker` (filters `Place::Sheet`); `shell/palette/enable.rs` (`FindNextMarker if s.doc.violations.is_empty()`).
- Trigger: run ERC, switch to the board with the editor switch; press F8. Or: DRC is the shown checker, you are in the schematic, press Ctrl+Shift+F3 (Find Next Marker).
- What happens: F8 jumps to the next ERC marker and switches the editor back to the schematic. Find Next Marker (enabled, because `doc.violations` is not empty) toasts "No matches found." as every marker is a board marker.
- Cause: the shown checker is independent state and several commands read `doc.violations` of whichever checker is shown.
- Fix: size S. Call `show_checker` for the editor's checker in `set_view` when the panel is not running; `FindNextMarker` disabled unless the shown checker is ERC.
- Check: unit test as described.

### PANEL-15 An invalid regular expression in the net navigator filter empties the list with no message
- Severity: S3
- Confidence: confirmed
- Where: `crates/engine/src/core/sch_net_navigator.rs:88` (`RegexBuilder::new(filter)...build().ok()` then `regex.as_ref().is_some_and(...)`); `shell/net_navigator.rs:135` `refresh` (`let Ok(reply) = ... else { return }`).
- Trigger: turn on the `.*` toggle and type `R(1|2` (or any unfinished group).
- What happens: no net matches, the tree is empty, no error text. Typing `R(1|2)` char by char flashes empty trees.
- Cause: the compile error is mapped to "matches nothing".
- Fix: size S. Return the error from the query and show it under the field.
- Check: type `(` in regex mode: an error line shows and the previous tree stays.

### PANEL-16 Integer inspector fields wrap around on overflow
- Severity: S3
- Confidence: confirmed
- Where: `shell/inspector/value.rs:137` `plain` (`t.parse::<i64>().map(|v| Value::Int(v as i32))`, `Uint(v as u32)`).
- Trigger: type `4294967297` into a zone "Priority" (or any Int property), press Enter.
- What happens: the value is stored as `1` (wraps) without error. Out-of-range input should be refused (KiCad uses a validator).
- Fix: size S. `i32::try_from(v).map_err(bad)`.
- Check: parse test: `plain(Int, "4294967297")` is `Err`.

### PANEL-17 ERC/DRC can be started in editors where the Checks card is not shown
- Severity: S3
- Confidence: confirmed
- Where: `shell/palette/enable.rs` (`RunErc`/`RunDrc` only check project and board/schematic presence); `shell/mod.rs` `right()` (early returns for Gerber, Symbol, 3D; `checks_shown` false for Footprint, Symbol).
- Trigger: Symbol editor, Menu > Inspect > Electrical Rules Checker, or palette "Run ERC".
- What happens: the run starts (`start_check` sets `checks_open = true`), the only feedback is a toast "Electrical rules checked: 3 errors, 5 warnings"; the list cannot be seen until the user returns to the schematic.
- Fix: size S. Switch to the checker's editor on run (as `travel_to_violation` does), or disable the command with "Open the schematic editor first."
- Check: in the 3D view, Run DRC: view changes to Board or the item is disabled with a reason.

### PANEL-18 Several overlays share one anchor
- Severity: S3
- Confidence: likely
- Where: `shell/find_bar.rs:662` (`pin(0, BOTTOM + 8, 0)`, centred, 620 wide); `shell/mod.rs` `view` (`sync-row`, `autoplace` rows at the same pin); `shell/console.rs:276` (bottom 48) and `shell/agentbar/mod.rs` (`LIFT`, bottom 92) both bottom-centre, 640 wide.
- Trigger: open Find while the autoplacer runs, or the console and the agent bar together.
- What happens: the cards draw over each other; the lower one's buttons are covered.
- Fix: size S. Stack them in one column (`col().gap(8)`) per anchor.
- Check: layout test with both open: no rect intersection.

---

## 3. Counts by severity

| Severity | Count |
|---|---|
| S0 | 0 |
| S1 | 3 (PANEL-01, 02, 03) |
| S2 | 10 (PANEL-04, 05, 06, 07, 08, 09, 10, 11, 12, 13) |
| S3 | 5 (PANEL-14, 15, 16, 17, 18) |
| Total | 18 |

## 4. The ten findings to fix first

1. PANEL-01 DRC ignores a broken custom-rules file (false clean).
2. PANEL-02 Parity test reads the file on disk (wrong result).
3. PANEL-03 Revert confirmation never expires (unsaved work lost).
4. PANEL-04 Checks list hidden whenever something is selected (the owner's "properly positioned" complaint).
5. PANEL-05 110 px of the right column reserved for absent toasts (cause of 4 on 720p/900p).
6. PANEL-07 Stale, blank Checks list after Revert or reload.
7. PANEL-06 Search pane 1000 px / net inspector 730 px, stacked left column with no budget.
8. PANEL-10 macOS top bar alignment and drag area; PANEL-11 native menu bar.
9. PANEL-08 Marker ids shift, picks and comments point at the wrong marker.
10. PANEL-09 View settings lost on close; PANEL-12 agent card over the top bar.

## 5. Not covered

Files and flows of the area that were not read or only skimmed:
- `shell/checks/inspect.rs` (the Inspect cards and the visual diff), `checks/*_tests.rs`.
- `shell/palette/form.rs`, `form_export.rs`, `form_import.rs`, `form_many.rs`, `form_table.rs`, `form_report.rs`, `form_alternates.rs` (the palette's engine-command forms, 4,000 lines), `palette/hotkeys.rs`, `palette/about.rs`; `palette.rs` fuzzy ranking (only the activate paths and `search` were read); `palette/menu.rs` row building (`rows`, context menu content, `Pick` handlers) and keyboard navigation inside menus; `palette/menubar.rs` item tables beyond the first 120 lines.
- `shell/inspector/choose.rs`, `color.rs`, `scenes.rs`, `symbol.rs` and the `props.rs` property builders; multi-selection editing was read only through `edit.rs` and `value.rs`.
- `shell/layers_panel/nets.rs`, `presets.rs`, `viewports.rs`, `objects.rs`, `layer_menu.rs` (opacity and preset logic), `colors.rs` beyond the function list.
- `shell/search_pane.rs` row/sort logic, `shell/net_inspector.rs` data code, `shell/design_blocks.rs`, `shell/chooser.rs`, `shell/chooser_online.rs`, `shell/chooser_columns.rs`.
- `shell/plugins/*` except the head of `panel.rs`, `shell/plugin_runner.rs` after line 140, `shell/console.rs` logic (only `view` read), `shell/agentbar/agents.rs`, `store.rs`, `view.rs` after line 60, `scenes.rs`, `shell/attach/*` and `attach.rs` after line 420 (the tool surface), `agent.rs` beyond `presence` and `proposal`.
- `theme/*` (colours, contrast, motion) and `shell/status_flash.rs`, `shell/hud.rs` beyond `identity`/`status`.
- Keyboard navigation and focus traps in the Checks list (rows are `focusable(true)`; Tab behaviour in a 500-row virtual list was not traced) and screen-reader labels.
- Everything in this file marked "likely" was not seen on a screen; PANEL-10 and PANEL-12 need a macOS snapshot at 1280x720 and 1440x900 to confirm the geometry.
