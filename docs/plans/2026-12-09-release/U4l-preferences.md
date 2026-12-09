# U4l Preferences pages

| | |
| --- | --- |
| Track | Screens |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group U-3 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Ember 1.1. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group U-3 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 (opens the before and after picture of every finding) |
| Size | L, about 900 changed lines; two commits (page tree and colours first, grids and the rest second) |
| Depends on | U0e, U1a, U2b, U2f, U2d, U0f |
| Blocks | U4o (the language setting) |
| Owns | `crates/app/src/preferences/` (`view.rs` the sidebar and registry, `pages.rs`, `appearance.rs`, `grid_list.rs`, `toolbars.rs`, `action_plugins.rs`, `plugin_status.rs`), `shell/hud.rs:150`, `shell/origin.rs` |
| Shares | `preferences/pages.rs` with U3d (modifier words) and U2a (paths). |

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

- Every finding in the table below is fixed in the picture, not in the code alone: 20 findings (2 of severity S0 or S1) in the Preferences dialog: page tree, colours, grids, toolbars, plugins. The target is grade A (U0a's scale, which now includes the measured bar of U0f) on every screen of this package, not B: the screen sits next to the approved mockup (`docs/design-bar/window-checks.png`) without apology.
- Screens that cannot reach A, and why: none known. The executor writes every screen that stays under A, with the cause (KiCad parity, a machine limit, a missing feature, an owner choice), into `docs/progress/u4l/below-a.md`; the orchestrator decides each.
- Shared parts: the screens use the dock header, the inspector's label and field rows and the list row with one gliding hover (U0f, section 8); where a screen of this package draws its own version, the decision column says to replace it.
- The decisions of the table are the design; where the examiners offered two ways, one is chosen here (the Decision column). Shared causes are not fixed here: the dialog frame is U1a, controls U2, words U3, dark and small U5.

## Findings covered

| Id | Sev | Finding | Scene anchor | Theme |
| --- | --- | --- | --- | --- |
| UI-b2-118 | S2 | Hotkey List: ten buttons in two rows, two "defaults" actions, descriptions truncated and ungrammatical | `scene_table.rs:1065` `hotkeys` | single |
| UI-b2-122 | S3 | Changed-binding asterisk "*" has no legend | `scene_table.rs:1068` `hotkeys-changed` | single |
| UI-b3-23 | S2 | Grid and origin settings are scattered across four surfaces | `scene_table.rs:1208` `context-grid` | UIT-36 |
| UI-b3-25 | ? | (see UI-b3-23 for display-origin placement; kept as cross-reference stub in ids only) | `ui/findings` scene field (no entry of that name in `scene_table.rs`) | UIT-36 |
| UI-b5-15 | S2 | Preferences sidebar repeats names and is clipped at the bottom with no scroll cue | `scene_table.rs:1853` `preferences` | UIT-20 |
| UI-b5-27 | S3 | Footprint field defaults bury the choice in three 18-chip layer grids with cryptic patterns | `scene_table.rs:1863` `preferences-footprint-field-defaults` | single |
| UI-b5-30 | S3 | Field-name rows are edited by four unlabeled icon glyphs (+ ↑ ↓ trash) | `scene_table.rs:1870` `preferences-field-names` | single |
| UI-b5-31 | S2 | Data Sources page shows sample-like entries in an oversized empty grey box and offers no controls | `scene_table.rs:1871` `preferences-data-sources` | single |
| UI-b5-32 | S2 | Sheet border/background "colors" are blank white squares that look broken | `scene_table.rs:1873` `preferences-editing` | single |
| UI-b5-33 | S3 | "Default font" is a text field with no picker, and "OP voltages" is unexplained jargon | `scene_table.rs:1872` `preferences-display` | single |
| UI-b5-36 | S2 | The "Simulator" preferences page is a touchpad-gesture matrix (mouse settings under a simulator name) | `scene_table.rs:1877` `preferences-simulator` | UIT-20 |
| UI-b5-38 | S3 | "Library nickname prefix PCM_" and the two update checks are never explained | `scene_table.rs:1878` `preferences-packages` | single |
| UI-b5-39 | S1 | Grids pages contradict the status bar's grid and draw the same values twice | `scene_table.rs:1886` `preferences-pcb-grids` | UIT-36 |
| UI-b5-40 | S2 | Color-theme pages are inconsistent across editors: previews vary or vanish, theme option sets differ, pale swatches look empty | `scene_table.rs:1890` `preferences-pcb-colors` | UIT-20 |
| UI-b5-41 | S2 | Action Plugins dumps a raw Python traceback into Preferences with no human sentence or recovery | `scene_table.rs:1891` `preferences-action-plugins` | UIT-29 |
| UI-b5-42 | S3 | Footprint "Origin & Axes" page has no origin control | `scene_table.rs:1888` `preferences-footprint-origin` | UIT-20 |
| UI-b5-43 | S1 | Grids edit page shows three different "selected/current" grids at once | `scene_table.rs:1897` `preferences-grid-list` | UIT-36 |
| UI-b5-44 | S2 | Footprint and Drawing Sheet "Display Options" pages are identical and never name their editor | `scene_table.rs:1900` `preferences-footprint-display` | UIT-20 |
| UI-b5-45 | S3 | KiCad API page says plugins are unavailable while Action Plugins shows them loaded | `scene_table.rs:1902` `preferences-plugins` | UIT-20 |
| UI-b5-49 | S3 | 3D color/lighting controls are lone swatches and unexplained angles; the swatch scene shows no picker at all | `scene_table.rs:1907` `preferences-3d-swatch` | single |

### Decision per finding

| Id | Sev | Decision (the one design to build) | Size |
| --- | --- | --- | --- |
| UI-b2-118 | S2 | one primary row (Undo Changes, Restore Defaults, Cancel, Save) + a "More" menu for Import/Export/Clear-alternate; wrap descriptions to two lines; fix KiCad strings at display time. | M |
| UI-b2-122 | S3 | Footer legend "* changed from default" and the same asterisk in the Modified filter; no new column. | S |
| UI-b3-23 | S2 | One home: display origin in Preferences with a one-line effect description, mirrored read-only in the status bar; grid step shown in the status bar next to Zoom. | M |
| UI-b3-25 | ? |  | S |
| UI-b5-15 | S2 | Indent leaves under headers, suffix repeated leaves ("PCB Editor · Display"), add a visible scrollbar/fade, and keep the selected item scrolled into view. | M |
| UI-b5-27 | S3 | Replace chip walls with one dropdown/searchable list per field using display layer names (F.Silkscreen/Fab…), explain "REF**" with an example, and keep Add/Delete paired. | M |
| UI-b5-30 | S3 | Use labelled buttons ("Add", "Move up", "Move down", "Delete") at ≥28pt height like the toolbar pages. | S |
| UI-b5-31 | S2 | Render real rows (name, version, repository, enabled check) sized to content with a real empty state ("No data sources installed — Install… in the Plugin and Content Manager"); drop the caption. | M |
| UI-b5-32 | S2 | Fill the swatches with the actual colours, add a "Choose…" affordance and show the hex on hover and in the field. | S |
| UI-b5-33 | S3 | Make the font a real picker (name + preview, Choose… button); rename to "Show operating-point voltages". | S |
| UI-b5-36 | S2 | Move this matrix to Mouse and Touchpad (one home per setting), restore Simulator to simulator settings, label pan directions with arrows (←→), and group the seven pills into two labelled rows (Pan / Zoom). | L |
| UI-b5-38 | S3 | One-line hints under each ("Prefix added to library nicknames when a package installs, e.g. PCM_MyLib"; "Kelvin update checks the app itself; package updates check PCM contents"). | S |
| UI-b5-39 | S1 | One list with a "current" marker synced to the editor grid (verify 0.5 mm selection), drop the pill wall, trim precision to the unit's sensible digits (25.4 mm / 1000 mils), enable-state buttons in normal black. | M |
| UI-b5-40 | S2 | One Colors page pattern for all editors: same preview size and place, one theme control with identical options and one shared "follows PCB Editor" line, swatch next to its label with hex text. | L |
| UI-b5-41 | S2 | Row-level error badge "Could not load — missing Python package numpy" with buttons "Disable plugin" / "Show details" (traceback behind details, in the log). | M |
| UI-b5-42 | S3 | Read KiCad's footprint editor "Origin & Axes" page (`ref/kicad/pcbnew/dialogs/panel_fp_editor_defaults`); if it has no origin control, state the convention in one line; if it has, add the control as on the PCB page. | S |
| UI-b5-43 | S1 | One selection model: list row = current (synced to editor), Edit form bound to that row, Y disabled with "same as X" while Linked; drop pill wall and inner OK/Cancel (use footer). | M |
| UI-b5-44 | S2 | Header each page with its editor ("Footprint Editor — Display Options") and, if settings are shared, merge the leaves into one "Editors — Grid & Cursor" page. | S |
| UI-b5-45 | S3 | Gate the Action Plugins page on API state ("Enable the KiCad API to use Python plugins" empty state), grey the interpreter controls while off. | S |
| UI-b5-49 | S3 | Swatch + hex + Choose… button everywhere; restage the swatch scene with the picker open; add a tiny compass/elevation diagram next to light angles. | S |

### Screens this package must lift

| Scene | Grade | Rank in the fifty worst | What the screen is for | Other packages that lift it |
| --- | --- | --- | --- | --- |
| `preferences-grid-list` | C | 17 | Edit the selected PCB grid | U1d |
| `preferences-mouse` | C | 18 | Set pan, zoom and drag gestures | U1a, U2c, U2f, U3d |

## How the code works today

- The page registry and sidebar are in `preferences/view.rs`; pages in `pages.rs` (which has the hotkey rows and the modifier pickers), `appearance.rs`, `grid_list.rs`, `toolbars.rs`. UIT-20: pages are misfiled and duplicated (the same editor's colours on three pages); UIT-36: grid and origin settings live in the status bar, `origin.rs`, the grids pages and a display-origin dialog and contradict each other.
- KiCad's Preferences tree is the reference for names and order (KiCad-first): pages move only to where KiCad has them.
- The scenes of this package are registered in `shell/scene_table.rs` between lines 1065 and 1907 (36 entries).

## Work, in order

1. **Before pictures.** With the scene gate of U0a merged, render the 36 scenes of this package (list under Proof) into `docs/progress/u4l/before/` and keep them; the reviewer compares against these.
2. **Shared parts first.** Check that U1a, and the U2 and U3 packages named under "Depends on", are merged. Findings in the table whose cause is one of them are marked "by U1/U2/U3" in the progress file and are verified, not re-fixed.
3. **Apply the decision table**, severity S0 and S1 first, then S2, then S3. One commit per five findings. For each finding the executor: opens its scene, finds the drawing or view code from the scene function (`scene_table.rs` line in the findings table, then the function it calls), makes the change the Decision column states, re-renders the scene, opens the picture and writes one line in the progress file: finding, commit, "seen: <what the picture shows>".
4. **KiCad first.** Where a decision says to read KiCad (`D:/kelvin/ref/kicad`), the executor reads that source before editing and writes the file and line in the progress file. Where KiCad's behaviour is the reason for the fault, the fault is kept and the finding is written down as "KiCad parity" in the progress file for the owner (no silent skip).

5. **Page tree (UIT-20).** Rebuild the registry once against KiCad's tree (`ref/kicad/common/dialogs/dialog_configure_paths`, `eeschema/dialogs/panel_eeschema_*`, `pcbnew/dialogs/panel_pcbnew_*`): one name per page with the editor in the heading, one colour-page layout (UI-b5-40 in the table).
6. **Grid model (UIT-36).** One grid model per editor; the editor is Preferences (the grids pages); the status bar shows a read-only readout and opens the page on click; the display-origin dialog and `origin.rs` read the same value. The context menu's grid list is U2h's.

## Proof

- For each finding the reviewer opens the before and the after picture and ticks the decision in the table. Scenes to re-render and open: `hotkeys`, `hotkeys-conflict`, `hotkeys-capture`, `hotkeys-changed`, `context-grid`, `footprint-dialog-display-origin`, `footprint-editor-display-origin`, `inspect-via-display-origin`, `preferences`, `preferences-hotkey-options`, `preferences-dimming`, `preferences-footprint-field-defaults`, `preferences-field-names`, `preferences-data-sources`, `preferences-editing`, `preferences-display`, `preferences-simulator`, `preferences-packages`, `preferences-pcb-grids`, `preferences-footprint-grids`, `preferences-pcb-colors`, `preferences-schematic-colors`, `preferences-footprint-colors`, `preferences-gerber-colors`, `preferences-sheet-colors`, `preferences-action-plugins`, `preferences-footprint-origin`, `preferences-pcb-origin`, `preferences-grid-list`, `preferences-sheet-grids`, `preferences-footprint-display`, `preferences-drawing-sheet-display`, `preferences-plugins`, `preferences-3d-swatch`, `preferences-3d-opengl`, `preferences-3d-lights`.
- Snapshots that the orchestrator judges against the bar (`docs/design-bar.md` section 8): `hotkeys`, `hotkeys-conflict`, `hotkeys-capture`, `hotkeys-changed`, `context-grid`, `footprint-dialog-display-origin`, `footprint-editor-display-origin`, `inspect-via-display-origin`, `preferences`, `preferences-hotkey-options`, `preferences-dimming`, `preferences-footprint-field-defaults`; each at 1440 by 900 light, at 960 by 640, and dark; target A; the screens that stay below A are listed in `below-a.md` with the cause.
- The screens of the next section are the ones the reviewer judges first; each must reach the grade it names in the progress file (U0a's scale), with the grade of the other packages' work in the same picture counted.
- `cargo check --workspace --all-targets`, `cargo xtask theme-check` and `cargo xtask scenes` (U0a) pass; the numbers go in the report. No new unit test unless a finding is a logic fault (the decision column says so).

## Out of scope

- Hotkey words (U3d); path fields (U2a); the language note (U4o).

## Owner decisions

_None._

## Dropped

_None._
