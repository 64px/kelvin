# U2b Control states you can tell apart: selected, hover, disabled, read-only, edited, focus

| | |
| --- | --- |
| Track | Screens |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group U-2 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5 defines the tokens and the shared components; Ember 1.1 carries out the call-site migration listed by the check. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group U-2 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 (opens the gallery and ten screens before and after) |
| Size | M, about 700 changed lines (tokens 80, three components 200, `control-states` gallery 120, call sites 250, check 50) |
| Depends on | U0a, U1a, U0f |
| Blocks | U2c, U2e, U4e, U4k1, U5 (dark values of the same tokens) |
| Owns | `crates/app/src/theme/colors.rs` (state tokens, both palettes), `crates/app/src/shell/chrome.rs` (row, well and pill state helpers), `vendor/rune-kit/src/field.rs` only if the read-only look needs it, the scene `control-states` (`scene_table.rs`), `xtask/src/theme_scan.rs` (budget `disabled_opacity`, `muted_value`), the call sites that the budgets list |
| Shares | `theme/colors.rs` with U5 (U5 changes the dark values after this package fixed the names). `shell/chrome.rs` with U2a, U2h (add only your own helpers). |

## Outcome

- Six states that look different at 100 percent zoom, in both themes, from one table of tokens: **rest, hover, selected, pressed, disabled, read-only**, and two marks that sit on top of them: **edited** and **focused**.
- Colour is for data only (U0f), so the ladder is neutral. The washes keep the approved values (hover ink 0.04, active 0.07, pressed 0.09). Hover is the one gliding highlight and exists only under the pointer; selected is the active fill with the name at weight 500 (rows), a 2 pt ink bar under the label (tabs and segmented buttons), a filled mark (checks and radios); pressed is momentary and scales 0.97. Disabled is the ink at 45 percent with no fill. Read-only is a value with no fill; editable is the quiet field fill. Edited is a 6 pt muted dot at the field's right edge. The focus ring is a 2 pt ink ring with a 2 pt gap, never a wash and never a colour.
- A disabled control tells why it is disabled: a tooltip and, for a button, a caption line where the control has room. The reason comes from the same function that the palette uses (`shell/palette/enable.rs:16 disabled`), so a command has one reason on every surface.
- `ink_muted` is for labels only; values, results and counts are full ink.
- Shared part: list rows and field rows of `docs/design-bar.md` section 8 (U0f); the ladder is implemented once in `row_state` and `field_state` and the dock, inspector, dialogs, menus and popovers use them.

## Findings covered

| Id | Sev | Finding | Scene anchor | Theme |
| --- | --- | --- | --- | --- |
| UI-b0-18 | S2 | Control states cannot be told apart | `scene_table.rs:151` `control-states` | UIT-11 |
| UI-b1-08 | S3 | Grey section labels and grey field labels compete with real content | `scene_table.rs:294` `migrate-3d-models` | UIT-50 |
| UI-b1-16 | S3 | Push Pad Properties is a wall of grey checkboxes with grey values | `scene_table.rs:435` `push-pad-properties` | UIT-50 |
| UI-b1-43 | S3 | Pin Alternates dialog: selected state is a faint grey chip | `scene_table.rs:566` `pin-alternates` | UIT-11 |
| UI-b2-35 | S3 | Microwave dialog: required File field looks disabled; disabled controls are grey text that still reads as labels | `scene_table.rs:892` `microwave-polygon-file` | UIT-11 |
| UI-b2-55 | S3 | Syntax Help result column is low-contrast grey; examples use invented boards | `scene_table.rs:934` `table-properties-syntax-help` | UIT-50 |
| UI-b2-77 | S2 | Tuning settings fields all look disabled (beige) yet are editable; symbols (A)/(s)/(r) unexplained | `scene_table.rs:962` `tune-settings` | UIT-11 |
| UI-b2-84 | S2 | Unselected chooser: a selected library row is indistinguishable from a selected footprint | `scene_table.rs:970` `place-footprint-chooser-unselected` | UIT-11 |
| UI-b2-111 | S3 | Disabled palette rows are highlighted as if selectable | `scene_table.rs:1057` `palette-disabled` | UIT-11 |
| UI-b2-112 | S2 | Engine-command forms: free-text item entry, internal units in prose, and beige fields that look disabled | `scene_table.rs:1058` `palette-form` | UIT-11 |
| UI-b3-07 | S3 | Disabled menu items give no reason | `scene_table.rs:1084` `symbol-context-menu` | UIT-44 |
| UI-b3-17 | S2 | Disabled primaries everywhere, reasons nowhere | `scene_table.rs:1129` `select-connection-pins` | UIT-44 |
| UI-b3-40 | S2 | Empty rule/constraint pages disable their own remedy | `scene_table.rs:1340` `board-setup-rules` | UIT-44 |
| UI-b4-09 | S2 | Disabled controls do not say why | `scene_table.rs:1451` `sheet-design-blocks` | UIT-44 |
| UI-b4-27 | S3 | 3D hover and selection share a colour; µF spelled two ways | `scene_table.rs:1662` `3d-hover-model` | UIT-11 |
| UI-b5-18 | S3 | Disabled palette command shows its reason but looks half-enabled | `scene_table.rs:1831` `gerber-page-needs-sheet` | UIT-44 |
| UI-b5-25 | S2 | Dependent controls look fully enabled while their parent switch is off or on "use defaults" | `scene_table.rs:1857` `preferences-version-control` | UIT-11 |
| UI-b5-30x | S2 | (extends UI-b5-25) Toolbar-customize pages show live controls under an off switch, in both editors | `scene_table.rs:1868` `preferences-toolbars` | UIT-11 |
| UI-b5-37 | S2 | Maintenance resets: danger looks disabled, and the inline confirmation puts its buttons at the far right with no emphasis split | `scene_table.rs:1879` `preferences-maintenance` | UIT-11 |
| UI-b6-20 | S3 | Loading state is good but blocks the header actions it claims stay usable | `scene_table.rs:1992` `footprint-assignment-loading` | UIT-44 |
| UI-b6-45 | S3 | Plot/Print Schematic segmented controls and toggles: selection fills are near-invisible | `scene_table.rs:2046` `plot-schematic` | UIT-11 |
| UI-b6-50 | S3 | Generate BOM: delimiter editors look disabled; output is a full typed file path | `scene_table.rs:2061` `generate-bom` | UIT-11 |
| UI-b6-63 | S3 | Select/list confirms are the calmest dialogs; list rows are radio-less plain text with selection wash only | `scene_table.rs:2092` `confirm-select` | UIT-11 |
| UI-b7-09 | S1 | Selection turns the symbol grey, like a disabled item | `scene_table.rs:2258` `symbol-selected` | UIT-11 |
| UI-b7-20 | S2 | Orange means four things at once | `scene_table.rs:2212` `symbol-library-fields-edited` | UIT-11 |

### Screens this package must lift

| Scene | Grade | Rank in the fifty worst | What the screen is for | Other packages that lift it |
| --- | --- | --- | --- | --- |
| `reannotate` | C | 4 | Reannotate footprints by position | U1a |
| `migrate-3d-models` | C | 14 | Replace missing 3D model files | U1a |
| `draw-zone-settings` | C | 23 | set zone name/net/fill | U4c1 |
| `sheet-design-blocks` | C | 33 | Save or place a design block | U4d, W4B |
| `symbol-library-fields-edited` | D | 36 | Edit filtered symbol fields | U1a |
| `symbol-selected-field` | D | 38 | Select the reference field | U4b |
| `board-design-blocks` | C | 39 | Save or place a board block | W1A, W4B |
| `symbol-selected` | D | - | Select one pin | - |

## How the code works today

- Tokens. `crates/app/src/theme/colors.rs` `Colors` is one struct per palette. Porcelain (light, from line 100): `hover` is the ink at 0.04, `active` 0.07, `pressed` 0.09, `accent_wash` = `ink.alpha(0.07)`, which is equal to `active`; `primary` = ink; `accent` orange hue 48. The cold (dark) palette has `hover` 0.06, `active` 0.1, `primary` = the accent, hue 232. So *selected, active and a wash are the same colour at 0.07* in the light theme and rows, pills and wells use them for three meanings (this is the audit's UIT-11 finding, read in the live file).
- Disabled. The audit says `.opacity(0.4)` at each call site. In the live tree `grep -rn "opacity(0.4)" crates/app/src` finds only two sites; the primary button in `shell/chrome.rs` and the dialog footers use `.disabled(true)` and the palette `with_reason` (`shell/palette.rs:164`). The disabled look is therefore decided per helper, not per call site, and fixing the helpers fixes most of the screens.
- Reasons. `shell/palette/enable.rs:16 pub fn disabled(s: &State, target: &Target) -> Option<&'static str>` returns the reason string for a command target; the palette shows it. Menus (`shell/palette/menu.rs`) and toolbars do not call it. The same function is the source for the menu reason in U2h.
- The gallery. The scene `control-states` (`scene_table.rs`) is the picture of the audit's finding UI-b0-18 ("Control states cannot be told apart"); it draws a column of controls in four states. The examiners could not tell the rows apart; the scene is the proof for this package and is rebuilt here.
- Muted ink. `grep -rn ink_muted crates/app/src | wc -l` = 905 sites. Most are labels (correct). The value sites are the fault of UIT-50 (`migrate-3d-models-rows`, `reannotate`, `update-footprints-report`, `zone-manager`).

## Work, in order

1. **Tokens.** In `Colors` add `selected_wash`, `selected_bar`, `disabled_ink`, `read_only_ink`, `edited_bar`, `focus_ring`. Porcelain values: `selected_wash` = `active` (ink at 0.07, the approved value), `selected_bar` = ink, `disabled_ink` = ink at 0.45 over the surface (no fill), `focus_ring` = ink, 2 pt, 2 pt offset, `edited_dot` = muted. `hover` stays 0.04 and `pressed` 0.09. Dark palette: the same names with values chosen on the screen (U5). The measurable rule written in the test: a selected row differs from the ground by at least 0.06 lightness, a hovered row by at least 0.03, and the pressed state by more than selected; the focus ring contrasts with the surface at 3:1.
2. **Helpers.** In `shell/chrome.rs`: `row_state(row, state)` (adds wash, bar), `field_state(field, ReadOnly | Editable | Edited)`, `disabled_with(control, reason: Option<&'static str>)` (adds `.help(reason)` and the 45 percent ink). Replace the bodies of the existing row, well and pill helpers (`grep -n "fn .*row\|fn pill\|fn well" shell/chrome.rs`) to use them; do not add a second family.
3. **Reasons from one source.** Add `pub fn reason_for_action(s, action) -> Option<&'static str>` that calls `palette::enable::disabled` with the action's `Target`; menus (`menu.rs` row builder), the toolbar strips and dialog footers use it for their `disabled_with`. A dialog button that is disabled for a form reason (a missing field) takes the reason from `form_report` (U1a's footer already receives `Outcome::Missing` and its text).
4. **Empty pages.** An empty list page (`board-setup-rules`, `schematic-setup-textvars`, `new-symbol`) gets one enabled primary button ("Add rule", "Add variable") in place of a disabled one with no reason; the page's own copy comes from U3a's table.
5. **Muted ink.** Add the budget `muted_value` to `xtask/src/theme_scan.rs`: `ink_muted` on a `text(..)` whose argument is a `format!` of a number, a name or a result. The executor lists today's hits, migrates the eight scenes of UIT-50 and the ones the list shows, and lowers the budget.
6. **Rebuild `control-states`.** One column per state (rest, hover, selected, pressed, disabled with reason, read-only, edited, focused), one row per family (button, icon button, list row, tab, pill, field, check, radio, switch, menu row), drawn with forced states (the scene sets `hovered` and `focused` keys the way `--at` does for hover). This is the picture the reviewer judges the package by.
7. **Budget.** `xtask/src/theme_scan.rs` budget `disabled_opacity`: a `.opacity(` literal under 0.6 on a control; today 2 sites; to 0.

## Proof

- Hand-computed test of the ladder: for both palettes the five contrast pairs (hover vs rest, selected vs hover, pressed vs selected, disabled ink vs rest ink, focus ring vs selected bar) pass the measured thresholds of step 1. Mutation: set `selected_wash` back to `ink.alpha(0.07)`; the test fails; restore. (A test that checks a contract no gate reaches.)
- Pictures: the rebuilt `control-states` light and dark, `palette-disabled`, `symbol-context-menu`, `route-menu`, `draw-menu`, `select-connection-pins`, `import-symbols`, `board-setup-rules`, `schematic-setup-textvars`, `new-symbol`, `place-footprint-chooser-unselected`, `draw-zone-settings`, `migrate-3d-models-rows`, `reannotate`. The reviewer, with the pictures at 100 percent, names for each row of `control-states` which state it is; if one name is wrong the package fails. Disabled menu rows show their reason in the tree (`--tree`).
- `cargo xtask theme-check`: `disabled_opacity = 0`, `muted_value` below the starting number by the count of the migrated scenes.

## Out of scope

- Checkbox, radio and switch looks: U2c (they use these tokens afterwards).
- The dark values of `primary` and the accent hue: U5.
- Motion of the states (the 120 ms feel): not in this release.

## Owner decisions

1. The audit calls the three washes (0.04, 0.07, 0.09) inseparable; the approved mockup uses exactly those values and no accent on chrome. This plan keeps the owner's values and separates the states by weight, structure and the single gliding highlight, with no hue. Recommendation: keep. If the owner finds selection too quiet in the real app, raise `active` to 0.09 and `pressed` to 0.12 (two token values), not a colour.

## Dropped

_None._
