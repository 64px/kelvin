# U5 Dark theme, small windows, wide windows

| | |
| --- | --- |
| Track | Screens |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group U-2 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5 for the token pair and the dimming rule (design); Ember 1.1 for the matrix fixes. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group U-2 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 (opens dark, small and wide pictures; the reviewer opens each picture at 100 percent) |
| Size | M, about 600 changed lines (tokens 80, dimming 120, matrix fixes 400) |
| Depends on | U1a, U2b, U2d, U0a, U0f |
| Blocks | none |
| Owns | `crates/app/src/theme/colors.rs` (dark palette lines 70-100: `primary`, `accent`, `hover`, `active`, canvas colours), `shell/ghost_diff.rs`, `crates/render/src/scene/` (ghost and dim style), `shell/tools/` dimming while a tool is active, `xtask/src/scenes/` matrix tags (with U0a) |
| Shares | `theme/colors.rs` with U2b (U2b defines the state tokens first; this package sets their dark values). `crates/render/src/scene` with U4b. |

## Outcome

- In the dark theme the primary button, the selection and the dialog edges read like the light theme's: a primary button is the strongest filled control on the screen, a selected row is visible at 100 percent, a dialog has an edge. The accent has one hue in both themes.
- A ghosted or dimmed board stays legible: only unselected items dim, by a fixed amount, with a luminance floor so that neither theme shows near-white or near-black mud; the item a menu or tool acts on is never dimmed.
- Every dialog and panel works at 960 by 600 (content scrolls, footer pinned) and at 2560 by 1440 (nothing stretched or lost in a corner); the scene gate renders them.
- The dark theme obeys `docs/design-bar.md` section 8 (U0f) as the light one does: colour only on data, one filled primary (inverted: near-white fill, dark text), the same row, field and header measures. Because colour is not used on chrome, the dark accent hue matters only for data marks.

## Findings covered

| Id | Sev | Finding | Scene anchor | Theme |
| --- | --- | --- | --- | --- |
| UI-b0-35 | S2 | Dark theme changes the accent and dims error icons | `scene_table.rs:37` `plugin-panel-preview-dark` | UIT-12 |
| UI-b1-34 | S3 | Dark-theme Accept button turns pale blue, unlike any light-theme primary | `scene_table.rs:595` `agent-ghost-dark` | UIT-12 |
| UI-b1-61 | S3 | Dark theme turns every primary button pale blue | `scene_table.rs:332` `zone-manager` | UIT-12 |
| UI-b2-61 | S2 | Dark theme: ghosted/selection board becomes near-black mud; via preview renders as a stray line | `scene_table.rs:721` `paste-carry` | UIT-35 |
| UI-b2-106 | S2 | Inspect-empty: board ghosted to near-invisibility while awaiting a first selection, with an unexplained "SH" in mounting holes | `scene_table.rs:1052` `checks-inspect-empty` | UIT-35 |
| UI-b2-123 | S3 | Context menu ghosts the board and hides the very footprint it acts on | `scene_table.rs:1069` `context-menu` | UIT-35 |
| UI-b3-42 | S2 | Dark theme: canvases sink to near-black and dialogs lose their edges | `scene_table.rs:1371` `appearance-dark` | UIT-12 |
| UI-b6-76 | S2 | Dark theme: primary buttons wash to pale blue, selection washes vanish, and content clips differently than light | `scene_table.rs:1982` `remote-symbols-invalid` | UIT-12 |
| UI-b7-21 | S3 | Primary button flips black (light) to light-blue (dark); Enter chip inside buttons | `scene_table.rs:2181` `compare-board-dark` | UIT-12 |

### Screens this package must lift

| Scene | Grade | Rank in the fifty worst | What the screen is for | Other packages that lift it |
| --- | --- | --- | --- | --- |
| `assembly-dark` | D | 22 | Pick assembly parts | U4n |
| `plugin-fab-written-dark` | D | 29 | Write fab output | U4n |
| `compare-board-dark` | D | - | Compare board versions | U0b |
| `compare-board-pins-dark` | D | - | Pin a review note | U0b |
| `compare-board-swipe-dark` | D | - | Swipe between versions | U0b |
| `compare-schematic-dark` | D | - | Compare schematic versions | U0b |

## How the code works today

- Dark palette. `theme/colors.rs` has two palettes: porcelain (light) with `primary` = ink (line 118) and the orange accent (hue 48, line 115), and the cold (dark) palette with `primary` = the accent (line 84, oklch 0.82 / 0.085 / 232, a pale blue) and a sky-blue accent (line 81). So a dark primary button is a pale blue wash where the light one is black; selection washes use the accent at a low alpha (hover 0.06, active 0.1) which vanish on the dark ground (UIT-12, six findings: UI-b0-35, UI-b1-34, UI-b1-61, UI-b3-42, UI-b6-76, UI-b7-21).
- Dimming. The ghost and dim style of the canvas scene is in `crates/render/src/scene` and `shell/ghost_diff.rs`; tools dim the board while active (`shell/tools/`). The dim alpha is applied to everything, including the selection, so paste, via and align previews fade the item that matters (UIT-35: UI-b2-61, UI-b2-106, UI-b2-123).
- Window size. The scene runner takes `--size WxH` and `--scale N` (`vendor/rune/src/tooling/args.rs`); the audit ran one size. U0a adds matrix tags in the contract (`size`, `dark`, `scale`) and runs a subset.
- The scenes of this package are registered in `shell/scene_table.rs` between lines 34 and 2284 (46 entries).

## Work, in order

1. **Primary as a token pair (UIT-12).** In `Colors` replace `primary` with `primary_fill` and `primary_ink`. Light: fill = ink, ink = ground (as today). Dark: fill = the dark palette's ink (near white), ink = the dark ground, so the role (strongest filled control) is the same in both themes. All `c.primary` users change by name (`grep -rn "\.primary\b" crates/app/src`, checked by the compiler). The Enter key cap inside the primary button takes `primary_ink` at 60 percent (UI-b7-21).
2. **One accent hue (UI-b0-35).** The dark accent is the porcelain orange (hue 48) at dark-ground lightness; the sky-blue values at lines 81 and 84 go. Error and warning icons keep their own hues at full strength in dark (they are dimmed today).
3. **Selection and edges in dark (UI-b6-76, UI-b3-42).** Use U2b's `selected_wash`, `selected_bar` and `focus_ring` in dark with values that pass U2b's contrast test; dialog edge = `edge` at 0.14 alpha plus the shadow of the light theme; canvas ground lighter than the page by 4 percent of lightness (so the canvas does not sink to near-black).
4. **Dimming rule (UIT-35).** One `dim(item, selected)` in the scene style: selected and active items at full strength; the others at a fixed 45 percent toward the ground, with a floor so the result differs from the ground by at least 0.12 in lightness in both themes; the context-menu and the inspect-empty states use it (UI-b2-123, UI-b2-106 keeps the board at full contrast and highlights only the selectable class).
5. **Matrix.** With U0a's matrix tags render the 40 scenes of the list below at 960 by 600, 2560 by 1440 and `--scale 2`, in both themes. For each picture a defect (clipped footer, content off-screen, a button row that wraps over the body, a panel stretched to a corner) is fixed in the view that causes it; the fix is U1a's `fit` where the view is a dialog (report it to U1a's owner if the shell is at fault) and a layout fix otherwise.

## Proof

- Pictures (light and dark): `plugin-form`, `plugin-panel-preview-dark`, `agent-ghost-dark`, `agent-bar-dark`, `zone-manager`, `change-symbols`, `appearance-dark`, `appearance-dark-sheet`, `remote-symbols-invalid`, `symbol-viewer`, `simulator-dark`, `compare-board-dark`, `paste-carry`, `draw-via`, `draw-dim-aligned`, `checks-inspect-empty`, `context-menu`, `footprint-context-menu`. The reviewer sees: the primary button the strongest control in both themes; one accent hue; a visible selection; an edge on every dialog; the carried item at full strength over a dimmed board.
- Matrix: the 40 scenes (the 10 largest dialogs, the 10 panels and the 20 editor views that U0a's `matrix` tag names) render at the three sizes with no clipped footer; the reviewer opens 12 of them (4 per size).
- Test (a contract): for both palettes, `primary_fill` against the ground and `primary_ink` against `primary_fill` pass a contrast of 4.5; the dimmed item differs from the ground by at least 0.12 lightness. Mutation: restore the dark `primary` to the accent; the first check fails.

## Out of scope

- The state ladder in light and its tokens (U2b); the dialog frame (U1a); the 3D viewer's glare in dark is U4h's picture and U0c's seed (restrained lighting: the viewer stays matte).
- A third theme or a user colour editor: not in this release.

## Owner decisions

1. Dark primary: inverted ink pair (near-white fill, dark text), or a saturated accent fill with white text? Recommendation: the inverted pair. It is the light theme's rule turned over, so one sentence describes both ("the primary button is the strongest filled control") and no hue is needed for it.
2. The dark accent hue: porcelain orange or the current sky blue? Recommendation: orange in both themes (the audit's UIT-12 asks for one hue). The cold palette is then orange-accented; if the owner wants a blue dark theme, the answer to question 1 changes too.

## Dropped

_None._
