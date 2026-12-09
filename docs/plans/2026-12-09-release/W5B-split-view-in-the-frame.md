# W5B Split view in the approved frame: the control, the focused half, one set of docks

| | |
| --- | --- |
| Track | The window (split view) |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group W (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5. It decides what follows focus and what stays fixed in a window with two editors; the rules touch every dock and every overlay. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group W (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: orchestrator (opens every picture next to `window-checks.png`) |
| Size | M, about 950 changed lines (about 600 view and rules, 350 tests) |
| Depends on | W5A (the pair model and the half rectangles), W1A (the bar), W3A (docks, `Frame`), W3B (the Checks tab), W3D (the rail) |
| Blocks | W5C |
| Owns | `crates/app/src/shell/titlebar.rs` (the split control and the switch marks), `crates/app/src/shell/hud.rs` (`switch`, `split_button` removed), `crates/app/src/shell/dock.rs` (`right` and `bottom` in a split, the split layout entry), `crates/app/src/shell/frame.rs` (`focus_rect`, `pin_in_focus`), `crates/app/src/shell/board_strip.rs`, `sheet_strip.rs`, `symbol_editor/strip.rs`, `gerbview/strip.rs`, `viewer3d/strip.rs` (their pin calls only), `crates/app/src/shell/find_bar.rs` (pin), `crates/app/src/shell/autoplace.rs` (pin), `crates/app/src/shell/palette/menubar.rs` (View menu rows), `crates/app/src/shell/layout_tests.rs` (split tests) |
| Shares | `shell/titlebar.rs`, `shell/hud.rs` with W1A (done). `shell/dock.rs`, `shell/frame.rs` with W3A (done). `shell/mod.rs` `view()` with W4A (it edits only the notices). `workspace/split.rs` with W5A (done), W5C (next). |

## Outcome

- The split has one control in the title bar, in the right cluster before the search field: it shows whether a split is open, and it opens a small menu: Split with Schematic, Split with Board, Split with 3D Viewer (the entries that are available for the current editor), Swap Sides, Close Split. A press on the icon itself toggles the split with the remembered partner.
- The editor switch shows both halves: the focused editor is the filled segment, the other half's segment has a small dot under its name; pressing the dotted segment moves the focus there; pressing another splittable editor replaces the focused half (W5A's rule).
- There is one set of docks for the window. The sidebar and the inspector show the content of the focused half and do not move or change size when the focus moves. One bottom dock serves the window and follows the focused half. The rail follows the focused half.
- The tool strip centres on the focused half only and never crosses the divider. The find bar, the sync badge, the autoplace panel and the proposal card pin to the focused half.
- When the window is too narrow for two usable halves the docks give way first (sidebar, then inspector), and then the split pauses with a one-line reason in the control's tooltip.

## Findings covered

| Id | Sev | One line | Anchor in the live tree |
| --- | --- | --- | --- |
| (referenced) VET-06, UI-b0-20 | S2 | Counted in W5A. The Checks pill that sat on the divider is gone with the card (W3A, W3B); verified here in the pictures | `hud.rs:76` `split_button` inside the identity pill |
| (L2 KNOWN-63) | S3 | In Board \| 3D the tool strip covers the 3D pane | `docs/plans/2026-12-09-release/L2-human-and-real-machine-checks.md:66` |
| (owner ruling 2026-12-09) | | "u can split screen ... by default" | the whole package |

## What exists today, what moves, what is new

| Element | Today | This package |
| --- | --- | --- |
| Split button | `hud::split_button` (`hud.rs:76`): an icon in the identity pill, shown when `split::possible`; `Action::SplitView` | Moves to the right cluster of the bar as a control with a menu; the identity pill is gone (W1A) |
| Editor switch marks | `switch` (`hud.rs:19`) fills only `ui.view`'s segment | Adds the other half's dot |
| Panels in a split | Left and right columns pinned to the window edges over the other half; the right column shifted by `beside_focused` | One sidebar, one inspector, docked (W3A); content follows `ui.view` |
| Strips in a split | Centred on the window | Centred on the focused half |
| Bottom dock | Checks card at the window's right, the console and search pane at the left | One dock; tabs by the focused editor; Checks follows the focused half's checker (W3C) |
| Rail | `hud::status` for `ui.view` | W3D's rail for `ui.view`, unchanged |

## How the code works today

- `hud::identity` (`hud.rs:62`, moved into `titlebar.rs` by W1A) contains `split_button` (`hud.rs:76`) when `split::possible(s)`; its press runs `Action::SplitView`; `help_keys` from the keymap.
- `Frame` (W1A, W3A) gives `free()`; W5A adds `half_rects(s)`.
- Overlays pinned relative to the shell or the free rectangle: the strips (`board_strip::row_of` and four more), `find_bar::view` (`find_bar.rs:662`), the `sync-row` and `autoplace` rows (`mod.rs:3322-3323`), `agent-bar-row`, the proposal card, `bom-row`, `vertex_pane::overlay`.
- `dock::right`, `dock::left`, `dock::bottom` (W3A) read `s.ui.view` for their content.
- The docks' layouts are per editor kind (`docks: [Layout; 6]`, W3A).

## Work, in order

1. **The split control.** In `titlebar.rs` add `split_control(s) -> El`: a 28 pt icon button keyed `view-split`, `role("switch")` with `checked(active)`, shown whenever `split::possible(s)`; label "Split view"; help "Show two editors side by side" or "Show one editor"; `help_keys(Action::SplitView)`. A press runs `Action::SplitView`. The menu: a secondary press, or a press on a 12 pt chevron attached to its right edge, opens a popover (the `palette::menu` machinery) with rows `Split with Schematic`, `Split with Board`, `Split with 3D Viewer` (one row per view that is `split::available` and not the focused editor), `Swap Sides` (only when active), `Close Split` (only when on); a check mark on the pair that is open. These rows come from one table in `palette/menubar.rs` so the View menu and the palette hold the same entries (W1B's generator reads that table). Place it in the right cluster left of `search`, 4 pt gap. Delete `hud::split_button`. Ladder: the control keeps its place at every width (it is a main function); the search field collapses first (W1A's rule), then the presence chip.
2. **The editor switch marks.** `switch` (moved to `titlebar.rs` by W1A) draws the focused editor with the filled indicator as now, and, when `split::showing_both(s)`, a 4 pt dot in `c.ink` at 50 % under the other half's label. Pressing the dotted segment focuses that half (W5A's rule); pressing a segment that is not a half replaces the focused half; the segments of unsplittable editors leave the split paused. `role("tab")` segments gain the label suffix ", other half" for the dotted one (screen readers).
3. **One set of docks.** `dock::left(s)` and `dock::right(s)` already read `s.ui.view`, the focused half; this package adds the layout rule: when `split::showing_both(s)`, the layout is the seventh entry `docks.split` (a new `Layout` beside the six editor entries; defaults as the focused editor's), so the sidebar width, the inspector width and the bottom height do not change when the focus moves; only content changes, instantly (`tx.instant()`), with no resize of either half. W5C persists the entry. A focused half that has no right content (3D) shows the Inspector of the shared selection when there is one (the footprint picked in 3D) and the empty line "Select an item to see its properties." otherwise; the single 3D view keeps its empty right dock. A focused half that has no sidebar content for the open panels falls back to that editor's default (W3A table).
4. **One bottom dock.** The tabs offered are those of the focused editor (W3A table); the stored `layout.tab` is not rewritten when the focused editor lacks it, the dock shows the first available tab for that frame and returns to the stored one when the focus comes back (so focusing the schematic and back leaves Autoroute selected). The Checks tab shows the focused half's checker (W3C `set_view`). Opening Autoroute from the palette while the schematic has the focus moves the focus to the board half if there is one (`split::focus`), else shows the dock's existing "Autoroute works on the board" line (R0c owns its text).
5. **Narrow windows.** `dock::resolve` (W3A) takes the canvas minimum from the split: 480 pt and 240 pt single, `2 * 320 + 9 = 649` pt and 240 pt when a split is on. The order of giving way is unchanged (sidebar, inspector, bottom dock); when even with all three closed the free width is under 649, `split::active` is false for that frame (the split pauses without turning off) and the control's tooltip says "Too narrow for two editors. Make the window wider." Reason: two canvases under 320 pt each cannot be worked in; pausing keeps the user's choice.
6. **Strips and overlays follow the focused half.** `Frame::focus_rect(s) -> [f32; 4]` is the focused half's rectangle in a split and `free()` otherwise; `Frame::pin_in_focus(el, top, right, bottom, left)` pins inside it. The five strip functions, the find bar, the `free-notices` column of W3A (find bar, sync badge, autoplace), the proposal card, the agent bar and the BOM row use `pin_in_focus`; the strip takes the half's width where it takes the free width (the sheet strip compacts by that width, `sheet_strip.rs:109`). The 3D strip (`viewer3d/strip.rs`) shows when the 3D half is focused. Toasts and the History popover stay on the free rectangle's bottom right (W4A). The sync badge inside the Board pane already follows the pane (W5A step 7).
7. **The focus mark.** The 2 pt accent line at the top of the focused half (W5A) stays; additionally the unfocused half draws its canvas as is (no dimming). Reason: dimming would read as disabled, and the unfocused half is live and clickable.
8. **Windows and Linux.** Identical. The menu popover is Kelvin-drawn.

## Proof

- Pictures at `1440x900`, `1280x720`, `960x640`, each judged against `window-checks.png` (the frame) and `window-focus.png` (docks closed): `workspace-split` (Schematic | Board, the schematic focused: hierarchy and net navigator in the sidebar, the symbol's Inspector on the right, the strip over the schematic half only, Checks in the bar showing ERC counts), `workspace-split-board` (the board focused: Layers in the sidebar, the strip over the board half), `workspace-split-3d-focused`, `workspace-split-model-selected` (Board | 3D with a footprint: the Inspector on the right, nothing over either half), `workspace-split-checks` (new: DRC run with the board focused, the bottom dock open under both halves and spanning both), `split-menu` (new: the control's menu open), `workspace-split` at `960x640` (docks gave way; at the smallest the split is paused and the tooltip is there). What the reviewer must see: no panel or strip over a half it does not belong to; the docks identical in size in the first two pictures (focus changed only their content); one bottom dock across both halves; the rail showing the focused half's fields.
- Tests (each broken once by hand before it is committed):
  - `the_strip_centres_on_the_focused_half_and_never_crosses_the_divider` (guard; hand-computed rectangles for Schematic | Board at 1440x900 with both docks open): the strip's rect lies inside the focused half's rect, centred within 1 pt. Break: centre on the window.
  - `the_docks_keep_their_size_when_the_focus_moves` (pins the rule of step 3; kind: guard): focus the schematic, record the sidebar, inspector and dock rectangles, focus the board, the same rectangles. Break: key the layout by `ui.view`.
  - `the_bottom_dock_keeps_the_stored_tab_while_the_focus_is_elsewhere` (hand-computed): stored `Autoroute`, focus the schematic: the dock shows Checks; focus the board: Autoroute again and `layout.tab` was never written. Break: write the fallback.
  - `a_narrow_window_pauses_the_split_after_the_docks_give_way` (hand-computed widths 1100, 960, 900, 700): which docks are open and whether the split is active. Break: skip the dock order.
  - `the_editor_switch_marks_both_halves` (guard): two segments carry the marks; one the fill. Break: drop the dot.

## Out of scope

- Moves between halves by keyboard, remembering the split and the split layout on disk, cross-probing rules: W5C. The pair model and the divider: W5A. The dock and bar mechanics themselves: W3A, W1A. A split with Gerber, Footprint or Symbol. Per-half docks.

## Owner decisions

- **Docks do not resize when the focus moves between halves.** Recommendation: yes (step 3); the alternative, each editor's own layout, makes both halves jump at every click. Default if no answer: shared layout.
- **The split control sits in the right cluster, not beside the editor switch.** Recommendation: yes; it keeps the switch centred as in the mockup. Default if no answer: right cluster.

## Dropped

None.
