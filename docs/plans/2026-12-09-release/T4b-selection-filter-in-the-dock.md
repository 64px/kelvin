# T4b The Selection Filter lives in the right dock, where a KiCad hand looks for it

| | |
| --- | --- |
| Track | Tools and the hand |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group T-C (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5: it adds a panel to the dock system that W3A builds and changes how an existing overlay is skinned and persisted. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group T-C (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: orchestrator (opens the pictures) |
| Size | S, about 280 changed lines including tests and scenes |
| Depends on | W3A (the right dock, `dock::right`, the `docks` section of `kelvin.json`, `chrome::panel`) |
| Blocks | none |
| Owns | `crates/app/src/shell/tools/filter.rs` (`view` and a new `panel`), `shell/tools/mod.rs` (`toggle_filter`, `layer`, the `filter_open` handling), `shell/dock.rs` (one added entry in the right dock list), new test file `shell/tools/filter_dock_tests.rs`, scene entries for the filter in `shell/scene_table.rs` (append) |
| Shares | `shell/dock.rs` and `shell/scene_table.rs` with W3A, W3B (they add entries; append, do not reorder). `shell/tools/mod.rs` with T1a (different functions). |

## Outcome

- The Selection Filter is a panel of the right dock in the board, footprint, schematic and symbol editors, under Properties and Appearance, as in KiCad. It shows its title and one line ("All items") when collapsed and the checkbox list when open. It no longer floats over the canvas.
- `Alt+F` and the palette command still toggle it (open or closed). The state is remembered per editor, with the other dock states.
- The veteran who looks in the right dock for it finds it; the break "the selection filter is reached by `Alt+F` and may not be a docked panel" is closed.
- The toolbar break (no vertical tool column) is answered by a check, not a change: see Dropped.

## Findings covered

| Id | Class | One line | Anchor in the live tree |
| --- | --- | --- | --- |
| Break 14 | S3 | The selection filter is a hidden overlay reached by `Alt+F`; the veteran looks in the right dock | `shell/tools/filter.rs:172` `view` (pinned `Some(space::EDGE + space::CONTROL + 8.0)` from the top, `Some(space::EDGE)` from the right; `.key("selection-filter")`), `shell/tools/mod.rs:1230` `toggle_filter` (`s.tools.select.filter_open = !..`), `shell/tools/mod.rs:1354` `layer` (pushes `filter::view` when `filter_open`) |
| Veteran section 3, row 25 | S3 | "Suspected no: a veteran looks for the dock" | same |
| Break 22 | S3 | The floating strip replaces KiCad's left and right toolbars; "where is Route / Place Via" | checked, see Dropped |

## How the code works today

`s.tools.select.filter_open` (`tools/select.rs:116`) controls an overlay: `tools::layer(s)` (`tools/mod.rs:1354`) pushes `filter::view(s, now)` into the canvas layer list when it is true. `filter::view` builds a `chrome::surface` card (`FILTER_W` wide) with the group label "Selection Filter", an "All items" check row and one check row per `filter_rows()` entry of the active editor (`editor(s).filter_rows()`), pinned to the top right of the canvas. The filter state itself (`s.tools.select.filter`, `filter::Filters`, `is_off(canvas, row)`) is separate and stays. `toggle_filter` is the arm `Action::SelectionFilter => tools::toggle_filter(self)` (`shell/mod.rs:2212`, row `keymap.rs:1040`, `alt+f`). Panels such as the Inspector and Appearance are floating cards today; W3A (`W3A-docked-panels.md`) turns them into docks: `shell/dock.rs` with `Side { Left, Right, Bottom }`, `dock::right(s, room) -> El` (a column of panels with flex heights), `chrome::panel(c)` as the skin, and a `docks` section in `kelvin.json` for sizes and open states per editor kind. The selection filter is not in W3A's list of panels.

KiCad reference (from the report, not re-read): the PCB and schematic editors show the Selection Filter as a panel of the right dock (`pcbnew/widgets/panel_selection_filter.cpp`, `eeschema/widgets/panel_sch_selection_filter.cpp`), always visible, under the Properties panel.

## Work, in order

1. **A panel function.** In `filter.rs` write `pub fn panel(s: &State, now: f64) -> Option<El>` that returns `None` in views without a filter (`editor(s).filter_rows()` empty or the Gerber, 3D and manager views) and otherwise the same rows as `view`, in the dock skin (`chrome::panel` header with the title and a chevron; no fixed width: the dock gives the width; rows keep `check_row`). Collapsed (`!filter_open`): the header and one muted line "All items" or "N of M kinds" (count the rows that are on). Open: the header, then the rows. Reason: the collapsed line keeps the filter's state visible without taking height.
2. **Place it.** In `dock::right` add the panel after the Inspector and the Appearance panel, pinned at the foot of the right dock's column as in the approved mockup (`window-checks.png`: one line "Selection Filter  All items  >"; W3A draws that one line, calling `Action::SelectionFilter`, until this package fills it) (read W3A's merged `dock.rs` for the list and its flex rules; the filter takes `shrink` height, no scroll). Remove the overlay: `tools::layer` no longer pushes `filter::view`; delete `view` once `panel` has the same rows (keep `check_row` and `FILTER_W` only if still used). Trap: the scenes `selection-filter*` and the tests that look for the key `"selection-filter"` (grep `rg "selection-filter" crates/app`) must find the key on the panel root.
3. **State.** `filter_open` now means "expanded". Persist it with the other dock states: W3A's `docks` section per editor kind (read `dock.rs` for the setter; add one boolean `filter_open` per editor, default `false`). `toggle_filter` also writes it. `Alt+F` when the right dock is hidden opens the dock and expands the panel (one action), so the key never appears to do nothing.
4. **Flash of rejected clicks.** `s.tools.select.filter.flash(..)` shows which kinds a click was rejected by; it draws on the filter rows today (`marked` in `view`). Keep it in the panel; when the panel is collapsed expand it for the length of the flash only if the dock is visible (read `flash`'s `until` field; do not change the stored state).
5. **Scenes.** Update the existing scenes that show the filter (`rg "filter_open" crates/app/src/shell/scene_table.rs`) and add `selection-filter-docked` (board, panel expanded) and `selection-filter-collapsed`.

No comments in code. Strings: "Selection Filter", "All items" are KiCad's; the count line is sentence case.

## Proof

| Test | What it checks | Kind |
| --- | --- | --- |
| `filter_dock_tests.rs`: `the_selection_filter_is_a_panel_of_the_right_dock_in_the_board` | `dock::right` of the board contains the key `selection-filter`; `tools::layer` does not | pins break 14 |
| same: `alt_f_expands_the_panel_and_opens_a_hidden_dock` | right dock hidden, `Action::SelectionFilter`: dock visible and `filter_open` | pins step 3 |
| same: `the_filter_state_survives_a_restart` | write `docks` settings, reload: `filter_open` equal per editor | guards the user's settings file |
| same: `a_click_the_filter_rejects_flashes_its_row_in_the_panel` | the existing `flash` test, retargeted at the panel | regression |
| same: `the_collapsed_line_counts_the_rows_that_are_on` | switch two kinds off: "N of M kinds" with hand-computed N | checks logic no gate reaches |

Scenes to render with `--snap` and judge: `selection-filter-docked`, `selection-filter-collapsed`, and `default` / `selection` of the board at 1440x900 and 960x640. The reviewer checks: the filter is under the Inspector, aligned to the dock's left edge, with no card shadow or radius (W3A's skin), rows do not truncate at the dock's minimum width, the collapsed line is readable, and nothing floats over the board in the top right any more. Commands: `cargo test -p kelvin-app filter`, `cargo xtask comments`.

## Out of scope

- The dock system itself, its sizes and the splitter (W3A); the bottom dock (W3B).
- The filter's rows and logic (`filter::Filters`).
- A KiCad-style vertical tool column (see Dropped).

## Owner decisions

None.

## Dropped

Break 22 "no vertical tool column on the right; where is Route / Place Via is a flyout hunt". The tools are not missing: `shell/board_strip.rs:94-160` `BOARD_FLYOUT` holds "Route" (layer pair, modes, router settings, the three tuners), "Place" (`pcbnew.EditorControl.placeFootprint`, `pcbnew.InteractiveDrawing.via`, zone fill and unfill, tables, dimensions, delete tool, origins) and "Select" (rectangle, lasso, local ratsnest). The remaining problem is findability, which the palette answers (O3a: KiCad's words with the menu path and key) and the tooltips show with the key. A column or two more strip buttons would also widen a strip (`board_strip.rs:12` `WIDTH = 471.0`) that has to fit over a canvas of at least 480 pt once W3A's docks exist. Not changed. Not verified on screen: the flyout hover timing and the long-press (report, "Not covered").
