# W3D The readout rail: the status bar becomes a 26 pt rail under the canvas

| | |
| --- | --- |
| Track | The window |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group W (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5. A layout with a priority ladder over about fifteen sources of text; the choice of what yields first is a design judgement. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group W (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: orchestrator (opens the pictures next to `window-checks.png`) |
| Size | M, about 600 changed lines (view code about 330, tests about 270) |
| Depends on | W3A (`Frame` gives the centre column) |
| Blocks | W4A (the rail's last-action slot is where a canvas edit and an undo are announced) |
| Owns | `crates/app/src/shell/hud.rs` (`status`, `field`, `live`, `cursor_sizing`, `unsaved` stays), new `crates/app/src/shell/rail.rs`, `crates/app/src/theme/mod.rs` (`STATUS_H` to `RAIL_H` if U0f did not), `crates/app/src/shell/status_flash.rs` (read only) |
| Shares | `shell/hud.rs` with W1A (done first) and W5B (it adds one slot: the focused half's name). `shell/mod.rs` `view()` (the `status` row pin) with W3A and W4A. `shell/history.rs` with W4A (this package reads the last entry; W4A owns the chip behaviour and the popover). |

## Outcome

- The bottom of the centre column is a 26 pt rail, as in `window-checks.png`: grid, zoom, cursor coordinates in mono figures, the active layer, then the last action with who did it and its undo keys, then the save state. It spans the centre column only (the sidebar and the inspector run to the bottom of the window beside it).
- It follows the focused editor (and, in a split view, the focused half): only the fields that editor has are shown (no layer in the schematic, no cursor in 3D).
- It replaces the toast, the History pill and the hint line for routine messages (W4A routes the events into it). This package builds the rail and its last-action slot; the quiet highlight, the Undo and Redo wording and the History popover are W4A.
- Nothing is clipped at any width: the rail drops its least important parts first.

## Findings covered

None of the audit's ids is only this package's; it carries the owner's ruling of 2026-12-09 (the mockup) and removes the places where three surfaces say one thing: UI-b6-39 (History pill overlaps the window footer) is closed together with W4A.

## What exists today, what moves, what is new

| Element in the mockup | Today (`hud::status`, `hud.rs:150`) | This package |
| --- | --- | --- |
| "Grid 0.5000 mm", "Zoom 176%" | `field("Grid", ..)` with the grid menu on secondary press and `live("Zoom", ..)` | Kept as they are, in the mockup's order and weights (label muted, value ink) |
| "X 110.490  Y 78.867 mm" in mono | `text(cursor_sizing(s)).live_text(&s.cursor).font(ty::FIGURE)` after the layer | Moves before the layer; set in the mono face (the one in `theme` for coordinates; if `ty::MONO` is the plugin console's face, use it only here) |
| Layer chip "top_layer" with an 8 pt swatch | the `status-layer` row (10 pt swatch) | Kept; 8 pt swatch, radius 2 |
| Last action "Fill all zones  You  Cmd+Z" | none in the bar; the History pill floats over the canvas (`shell/history.rs:99`, pinned at `mod.rs:3310`) | New slot fed by the last history entry (`history::entries`, label and author) with the Undo key caps |
| "Edited" / "Saved" | right group, muted | Kept at the far right |
| Jobs, update notice, keymap chip, page "Page 1 of 2", 3D status, tool sentence | right group | Kept; priority below |
| Rail width | full window (`status` pinned `(0, None, 0, 0)` at `mod.rs:3327`) | The centre column: `Frame` x = sidebar, width = free width |

## How the code works today

- `hud::status(s)` (`shell/hud.rs:150`) builds a 28 pt row `status`, fill `c.substrate`, a 0.5 pt rule on top, left group (grid, zoom, layer, cursor, `transient(s)` mode flashes), a spacer, right group (`background_jobs::status_item`, the schematic `status_text`, `tools::status(s)` (the long tool sentence), the page "Page n of m", `viewer3d::status`, the keymap chip when the preset is not Kelvin, `update_notice::notice`, "Edited"/"Saved"). It is pinned `(0, None, 0, 0)` in `mod.rs:3327` and hidden on the welcome screen.
- `status_flash` (`shell/status_flash.rs`) lights a field when a mode changes (`mark(field, lit(s, Field::Grid), c)`); keep it.
- The last history entry: `history::entries(s)` (`history.rs:34`, private today: make it `pub(super)`) returns the cached `(Vec<Entry { label, author }>, applied)`; `Author::Human` prints "You", an agent prints its name.
- `Frame` (W1A, W3A): `rail` height and the centre column.

## Work, in order

1. **The rail element.** New `shell/rail.rs` with `pub fn view(s: &State, frame: &Frame) -> El`: a row keyed `rail` (keep the key `status` as an alias in tests that look it up, or update them), `h(RAIL_H)` = 26, `fill(c.panel)`, a 0.5 pt `c.rule` above, padding `0 12 0 16`, gap 18, 12 pt text. Pinned at `(frame.sidebar, None, frame.inspector, 0)`. `hud::status` is reduced to the pieces (`field`, `live`, `cursor_sizing`, `unsaved`) the rail calls; delete the rest of it. Change `STATUS_H` 28 to 26 (name it `RAIL_H` if U0f has not) and fix every use that means the rail (W1A's grep list).
2. **Left to right, by editor.**
   1. Grid (not in 3D), Zoom (when something is drawn), cursor coordinates (when drawn, not in 3D), the active layer chip (board only, `!s.doc.layers.is_empty()`), as today's conditions, in this order: Grid, Zoom, X/Y, layer.
   2. The tool slot: `tools::status(s)` (the sentence of the active tool) in muted 12 pt, after the layer, shown only when room is left; W4A decides when the sentence yields to the pointer hint.
   3. A flexible space.
   4. Jobs (`background_jobs::status_item`), the schematic status text, "Page n of m" (schematic), `viewer3d::status`, the keymap chip, `update_notice::notice`.
   5. The last-action slot: label (ink), author (muted, "You" or the agent's name), the Undo key caps (`s.keymap.caps(Action::Undo)`); one line, `max_w(280)`, truncated with the full text in the tooltip; absent when the history is empty. A press opens what W4A attaches to it (until W4A lands: nothing).
   6. "Edited" or "Saved" (muted), when a project is open.
3. **The ladder.** When the centre column is too narrow, drop in this order: the tool slot, the update notice, the keymap chip, the author in the last action, the Undo key caps, the last-action slot, the page text, the jobs text (the job's dot stays), then Zoom's label (value only). The cursor coordinates, the layer and "Edited" never drop. Compute from the column width and the measured text widths with a pure function `fn fit(widths: &[(Slot, f32)], room: f32) -> Vec<Slot>` so the test can pin it.
4. **Split views.** The rail shows the fields of `s.ui.view`, which is the focused half (W5B); it adds nothing for the other half. If W5B wants the focused half's name on the rail, it adds one slot here.
5. **Windows and Linux.** Identical.

## Proof

- Pictures: `default`, `selection`, `draw-line` (tool sentence), `zone-fill-running` (job), a schematic scene (page text), `gerber-front`, `3d`, `workspace-split` at `1440x900`, `1280x720`, `960x640`, each against `window-checks.png`: the rail is 26 pt, spans only the centre column, the coordinates are mono, the last action reads "Fill all zones  You  Cmd+Z" (stage it by running `zone.fill_all` in the scene), nothing is clipped; at 960 the ladder has dropped the tool slot and the update notice.
- Tests (each broken once by hand before it is committed):
  - `the_rail_spans_the_centre_column` (guard): rect x equals the sidebar width, width equals the free width, height 26, at the three sizes. Break: pin it at the window width.
  - `the_rail_drops_its_least_important_parts_first` (kind: logic, hand-computed widths and expected slot lists for rooms 1200, 900, 700, 500). Break: swap two entries of the order.
  - `the_rail_shows_the_fields_of_the_editor_in_front` (kind: logic): board has layer and cursor, schematic has page and no layer, 3D has neither grid nor cursor. Break: show the layer in every editor.
  - `the_last_action_names_who_did_it` (hand-computed): a human step prints "You", an agent step prints the agent name; the key caps are `Cmd+Z` on macOS. Break: print the label only.

## Out of scope

- The Undo and Redo wording, the 1.2 s highlight of a changed caption, the History popover and scrubber: W4A. The toast and the pointer hint: W4A. The bar: W1A. Any new field the rail does not have today.

## Owner decisions

None.

## Dropped

None.
