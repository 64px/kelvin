# U2g Long work shows progress, and active modes are named

| | |
| --- | --- |
| Track | Screens |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group U-2 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5 builds the two components; Ember 1.1 wires the five jobs and eight modes. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group U-2 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 (opens the pictures) |
| Size | M, about 600 changed lines (progress row 120, mode chip 120, five jobs 200, eight modes 160) |
| Depends on | U2b, U0f |
| Blocks | U4g (Gerber modes), U4c1 (zone display), U4m (remote symbols) |
| Owns | `crates/app/src/shell/progress.rs` (new), `shell/mode_chip.rs` (new), `shell/autoplace.rs`, `shell/job_run.rs`, `remote_symbols/view.rs`, `remote_panel/`, `shell/net_navigator.rs`, `gerbview/panel.rs:139`, `shell/board_display.rs` |
| Shares | `shell/job_run.rs` with R0b (the route job card: R0b owns the route-specific parts, UI-b1-53, and uses this package's row); `gerbview/panel.rs` with U4g. |

## Ruling of 2026-12-09: words changed by the window revision

This package was written before the window track was revised to the approved layout. Read it with these changes; nothing else in it changes.

- "Status bar" means the readout rail (W3D): 26 pt, at the bottom of the window between the side panels.
- "Checks card" and "Checks panel" mean the Checks tab of the bottom dock (W3B).
- The History pill is on the rail (W4A).
- A mode chip sits on the rail, left of the last action (W3D).
- The footprint editor's toolbar is docked in the title bar band like the board's tool strip, not in a row of its own (W1A).
- Scene names of the split view are those that W5A registers; the old names stay as aliases.
- There is no second window per editor (W2A to W2C are deleted); a scene that showed one is replaced by a split-view scene.

## Outcome

- Every job that takes longer than a second draws one progress row: what it does, a count or a bar, the elapsed time and a Cancel button that works. The five jobs: autoplace, autoroute (the route text is R0b's), remote symbol search and fetch, the board fill, the checks run.
- Every mode that changes what the canvas shows names itself near the canvas corner with its way out ("Highlight VCC · Esc clears"): net highlight, Gerber highlight, XOR, sketch, flip, opacity, zone mesh display, ghost, probe.
- Shared part: the progress row is a dock-header-style row (40 pt, hairline) in the bottom dock or the 26 pt status rail (`docs/design-bar.md` section 8 (U0f)); the mode chip is a neutral key-cap-style chip (no colour; colour is for data).

## Findings covered

| Id | Sev | Finding | Scene anchor | Theme |
| --- | --- | --- | --- | --- |
| UI-b2-27 | S2 | Rule area hatch fills the viewport with no legend or feedback | `scene_table.rs:858` `footprint-rule-area` | UIT-17 |
| UI-b2-51 | S3 | Autoplace progress: no count or percentage, and candidate placements litter the board edges | `scene_table.rs:928` `autoplace-progress` | UIT-31 |
| UI-b4-01 | S2 | Highlighted net has no name, legend or members list | `scene_table.rs:1441` `sheet-net-probe` | UIT-17 |
| UI-b4-32 | S2 | Gerber display states look alike and go unnamed | `scene_table.rs:1697` `gerber-ghost` | UIT-17 |
| UI-b5-01 | S2 | Triangulated zone mesh covers the whole board with no legend or toggle visible | `scene_table.rs:1768` `board-zone-triangulated` | UIT-17 |
| UI-b5-03 | S2 | Gerber display mode (sketch lines/flashed/polygons, D-code text, flip) is never named on screen | `scene_table.rs:1772` `gerber-sketch-lines` | UIT-17 |
| UI-b5-20 | S2 | Gerber opacity applies to everything with no visible value or scope | `scene_table.rs:1847` `gerber-opacity` | UIT-17 |
| UI-b5-65 | S2 | Remote symbols panel: the "showing" state is a placeholder sentence; preparing has no spinner or cancel; failure names no cause | `scene_table.rs:1967` `remote-panel-showing` | UIT-31 |
| UI-b6-12 | S2 | Remote symbols failure states: error with no cause, no retry emphasis, sign-in has no cancel | `scene_table.rs:1983` `remote-symbols-failed` | UIT-31 |

### Screens this package must lift

| Scene | Grade | Rank in the fifty worst | What the screen is for | Other packages that lift it |
| --- | --- | --- | --- | --- |
| `gerber-sketch-all` | D | 42 | Inspect every Gerber layer at once | U4g, W1A |
| `remote-symbols-invalid` | C | 43 | Fix invalid download settings | U1a, U4n |
| `gerber-page-zoom` | D | - | Zoom to fit the whole page | U4b |

## How the code works today

- Jobs. `shell/job_run.rs` runs engine jobs on a worker and reports at the end; `shell/autoplace.rs` has its own counter text for `autoplace-progress`; the remote views (`remote_symbols/view.rs`, `remote_panel/`) draw a "Preparing" line for `remote-panel-preparing`; none shows a count or a Cancel. The command core (`crates/engine/src/core`) exposes cancellation for the long commands (`checks`, `fill`); where it does not, the executor writes the job into the progress file with the reason.
- Modes. Mode state lives in `State` fields (net highlight in `shell/net_navigator.rs`, Gerber display modes in `gerbview/panel.rs:139`, zone display in `shell/board_display.rs`); each mode shows its own hint inside its panel or none. The audit found no chip in `sheet-net-highlight`, `gerber-highlight`, `gerber-ghost`, `gerber-high-contrast`, `gerber-dcode`, `footprint-rule-area`.
- UI-b5-50 has no finding text: `ui/findings/b5.md` lists it in the screen tables of 40 Gerber screens (lines 9-92) but contains no `### UI-b5-50` section. It cannot be planned; it is dropped below.

## Work, in order

1. **`progress.rs`.** `progress_row(c, what: &str, done: Option<(u64, u64)>, started: Instant, cancel: Option<Msg>) -> El`: a thin bar (indeterminate when `done` is `None`), the text "what · 12 of 40 · 8 s", a Cancel text button. One place for the layout; it sits at the top of the panel or dialog that started the job, and in the status bar for background jobs.
2. **Wire the five jobs.** Autoplace (count of footprints placed), autoroute (the row only: R0b's card remains), remote symbols (providers answered of providers asked), fill (zones done of zones), checks (rules done of rules). Where the engine does not report a count, the row is indeterminate and shows the elapsed time; where it does not cancel, Cancel is not drawn (no dead button).
3. **`mode_chip.rs`.** `mode_chip(c, name: &str, exit: &str) -> El` pinned to the canvas top-right corner below the toolbar, one chip per active mode, each with its exit key. A mode lists itself by a method on `State`: `active_modes(&self) -> Vec<(String, String)>`, the one list the chip, the status bar and the audit read.
4. **Wire the modes.** Net highlight ("Highlight GND", Esc), Gerber highlight, ghost, high contrast, D-code, XOR, sketch, flip, opacity, the zone mesh display, probe. Names are the user's, not the flag names (U3c's glossary).
5. **Scenes.** Re-render the eight scenes of "Proof"; the contract of U0a gets `shows` rules for the chip texts.

## Proof

- Pictures: `autoplace-progress`, `route-autoroute-running`, `remote-panel-preparing`, `remote-panel-showing`, `remote-symbols`, `sheet-net-highlight`, `gerber-highlight`, `gerber-ghost`, `gerber-high-contrast`, `gerber-dcode`, `footprint-rule-area`. The reviewer sees: a count and a Cancel in each progress scene; a named chip with its exit key in each mode scene.
- Test: `active_modes` for a state with a highlighted net and Gerber ghost returns exactly two named entries (hand-written expectation); mutation: forget to clear on Esc; fails.

## Out of scope

- The route job card, its failure reasons and the "why did it stop" text: R0b.
- Making the engine commands cancellable: only reported.

## Owner decisions

_None._

## Dropped

- UI-b5-50: the id appears in the screen index of `b5.md` for the Gerber screens and has no finding text anywhere in `ui/findings/` (grep finds only the index rows). Dropped: nothing to fix is stated. If the examiners meant the Gerber display state (UI-b4-32, UI-b5-03) or the opacity (UI-b5-20), those are in this package.
