# U2f Numbers, units and net names that read the same everywhere

| | |
| --- | --- |
| Track | Screens |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group U-2 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5 decides the 98 sites by rule and migrates the first folder; Ember 1.1 carries out the rest from the list in the progress file. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group U-2 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 (opens the pictures) |
| Size | M, about 500 changed lines (98 sites, one line each; `display_net` 40; unit-in-field 120; tests 60) |
| Depends on | U2a, U0f |
| Blocks | U4b (canvas), U4c1 to U4c3 (board), U4d, U4l |
| Owns | `crates/app/src/shell/model.rs:490-515` (`length`, `field_length`, `length_text`: read, one added function `angle_text` if KiCad has the form), `shell/names.rs` is U3c's: `display_net` goes in `crates/app/src/shell/net_name.rs` (new, 20 lines), `shell/palette/form.rs:362 exact_length`, `shell/inspector.rs` and `shell/inspector/`, `shell/hud.rs:150`, `generators_dialog/`, `shell/checks/inspect.rs:127`, `shell/palette/form_table.rs:27`, the sites that `grep` lists (shell 41, gerbview 7, viewer3d 3, preferences 3, drawing_sheet_editor 3, vcs, simulator, setup 1 each) |
| Shares | `shell/inspector.rs` with U4c3 (multi-selection); `shell/hud.rs` with U4l (the grid readout). Add your lines only. |

## Outcome

- Every length and angle the user reads or edits goes through KiCad's own formatters that Kelvin already ports: `model::field_length` in fields, `model::length_text` ("value unit") in messages and tables. The same number reads the same on the inspector, in dialogs, in the status bar and in tables, and follows the Units setting (mm, mil, inch).
- The unit sits inside the field at its right edge, not in a header and not as loose text beside it.
- One function, `display_net`, turns an escaped net name into the text the user wrote (`/VPP{slash}MCLR` shows as `/VPP/MCLR`) at every display site; the stored name never changes.
- Shared part: the unit sits in the trailing slot of the inspector's field row (`docs/design-bar.md` section 8 (U0f)), 12 pt muted; numbers use tabular figures; coordinates use the mono face, and no other text does.

## Findings covered

| Id | Sev | Finding | Scene anchor | Theme |
| --- | --- | --- | --- | --- |
| UI-b0-41 | S2 | Tables truncate mid-word and overstate number precision | `scene_table.rs:270` `search-pane` | UIT-40 |
| UI-b0-52 | S3 | Move dialogs default to surprising values and excess precision | `scene_table.rs:190` `move-exact` | UIT-40 |
| UI-b1-62 | S2 | Net names are rendered escaped on the canvas and in panels | `scene_table.rs:613` `old-skool-via-color` | UIT-34 |
| UI-b2-20 | S3 | Corner coordinates use mixed precision and ragged alignment | `scene_table.rs:809` `edit-vertices` | UIT-40 |
| UI-b2-32 | S2 | The page-settings dialog differs between Schematic and Board with no explanation, and custom size has absurd precision | `scene_table.rs:884` `page-settings-board` | UIT-40 |
| UI-b2-73 | S1 | Inspector title shows the raw escaped net name "/VPP{slash}MCLR" | `scene_table.rs:960` `tune-drag` | UIT-34 |
| UI-b4-14 | S2 | Raw numbers: four to six decimals, units missing or mixed | `scene_table.rs:1499` `sheet-tool-next-unit` | UIT-40 |
| UI-b5-28 | S3 | Bare speed numbers have no units, range, or device status | `scene_table.rs:1856` `preferences-mouse` | UIT-40 |
| UI-b5-34 | S3 | "Default line width 0 mils" hides its meaning; neighbouring fields mix units silently | `scene_table.rs:1875` `preferences-symbol-editing` | UIT-40 |



### The unit rows of the copy sweep (this package carries them out)

| Row | Fault | Where | String as written | Replacement |
| --- | --- | --- | --- | --- |
| COPY-0261 | UNIT | `app/src/board_statistics/mod.rs:67` | `if self.doc.cursor.units == Units::Mm { "mm" } else { "in" }` | Pass the user's unit through (`mm`/`mil`/`in`) |
| COPY-0262 | UNIT | `app/src/preferences/view.rs:381` | `X (mm)` | Label the field with the user's unit and convert, like other length fields |
| COPY-0263 | UNIT | `app/src/preferences/view.rs:382` | `Y (mm)` | Same fix as COPY-0262 |
| COPY-0264 | UNIT | `app/src/dialogs/pcb/zone_properties.rs:73` | `A layer name, then x and y in mm, for each layer with an offset: F.Cu 0.5 0.25; B.Cu 0 1.` | State the user's unit or convert the example: `…then x and y in {unit}…` |
| COPY-0265 | UNIT | `app/src/shell/plot.rs:72` | `Minimum line width (mm)` | Formatted in the user's unit like other length fields |
| COPY-0266 | UNIT | `app/src/shell/plot_board.rs:136` | `Track width correction (mm)` | Formatted in the user's unit like other length fields |
| COPY-0267 | UNIT | `app/src/project_manager/welcome.rs:283 (text changed, find by the proposed text)` | `{} × {} mm` | Format with the user's unit |
| COPY-0268 | UNIT | `app/src/render_job/view.rs:122` | `mm` (Pivot triple suffix) | User's unit, converted like the canvas fields |
| COPY-0269 | UNIT | `app/src/render_job/view.rs:123` | `mm` (Pan triple suffix) | User's unit, converted like the canvas fields |
| COPY-0270 | UNIT | `app/src/drawing_sheet_editor/panel.rs:518` | `{} {:.0} x {:.0} mm` | Format with the user's unit |
| COPY-0271 | UNIT | `app/src/shell/ghost_diff.rs:413` | `{label} {moved:.2} mm` | Format with the user's unit |
| COPY-0272 | UNIT | `app/src/shell/ghost_diff.rs:455` | `{} {:.2} mm` | Format with the user's unit |
| COPY-0273 | UNIT | `app/src/shell/palette/form_zone.rs:41 (text changed, find by the proposed text)` | `{:.1} mm² at {:.1}, {:.1}` | `{area} {unit}² at {x} {unit}, {y} {unit}` in the user's unit |

The sweep's decision applies: the user's unit everywhere a length is shown or entered; mm stays only where the format itself is millimetre-denominated (Gerber precision choices, STEP tolerances).

### Screens this package must lift

| Scene | Grade | Rank in the fifty worst | What the screen is for | Other packages that lift it |
| --- | --- | --- | --- | --- |
| `preferences-mouse` | C | 18 | Set pan, zoom and drag gestures | U1a, U2c, U3d, U4l |

## How the code works today

- The formatters exist. `shell/model.rs:490 length(nm, units) -> (String, &str)`, `:501 field_length`, `:512 length_text` call `kelvin_engine::properties::units::{message_text_from_value, string_from_value}` (ports of KiCad's `MessageTextFromValue` and `StringFromValue`). `message_text_from_value` (`crates/engine/src/properties/units.rs:100`) fixes the digits: PCB millimetres 4, schematic millimetres 3, mils 2 (PCB) or 0, inches 4. The audit asks for "mm 3 decimals trimmed"; that would change KiCad's numbers. KiCad's digits stay (porting rule); the audit's fault is the sites that bypass the formatters.
- The sites that bypass. `grep -rnE '\{[a-z_0-9.]*:\.[0-9]\}' crates/app/src` (tests excluded) finds 70 sites with a hand-set number of decimals (shell 41, gerbview 7, viewer3d 3, preferences 3, drawing_sheet_editor 3, one each in vcs, simulator, setup); `grep -rn "1e6\|1_000_000.0"` finds 28 conversions from nm by hand. `shell/palette/form.rs:362 exact_length(nm, units)` is another small formatter of the palette forms. Not every site is a length: counts, percentages, times and frequencies are right as they are.
- Net names. `shell/checks/inspect.rs:127 fn unescape` and `shell/palette/form_table.rs:27 pub fn unescape` both undo `{slash}` and the other escapes; the engine has `font/strings.rs:58 unescape_string` and `sch/common.rs:227 unescape_string` (the KiCad `UnescapeString`). Surfaces without a call show the raw name: `generators_dialog/`, the inspector title (UI-b2-73), the canvas label painter, the ratsnest and tune messages (`old-skool-via-color`, `move-track-ratsnest`, `tune-drag`).

## Work, in order

1. **List the sites.** Write the 70 + 28 hits into `docs/progress/u2f.md` with a decision per line: `LENGTH` (use `field_length` or `length_text`), `ANGLE` (use `message_text_from_value` with `EdaUnits::Degrees`: 3 digits, KiCad's), `KEEP` (not a length: counts, percentages, times, frequencies, zoom).
2. **Replace.** Each `LENGTH` and `ANGLE` site calls the function; `exact_length` calls `field_length` and then it is deleted if nothing else calls it.
3. **Unit inside the field.** `rune_kit::field` takes a suffix; the number fields built for a length (palette form number field, inspector row, setup tables) set it from `Units::short_name`; the unit disappears from the column header or label where the field now shows it (UI-b3-38, UI-b2-20).
4. **`display_net`.** `net_name.rs`: `pub fn display_net(name: &str) -> String` calling `kelvin_engine::font::strings::unescape_string` (the KiCad function) once; delete the two local `unescape` copies and call this. Sites: inspector title and rows, `generators_dialog/`, canvas net labels, ratsnest and tune messages, the net list, check details.
5. **Particular findings.** UI-b2-32 (page settings custom size absurd placeholders): placeholders show the current page size in the user's unit; UI-b5-28 (speed numbers have no unit): the unit and range sit in the field; UI-b5-34 ("Default line width 0 mils"): the field shows the converted value in its own unit, the neighbouring fields use the Units setting; UI-b0-52 (move dialogs default values): the dialog opens with 0 and the user's unit, not a leftover.
6. **Check.** Budgets in `xtask/src/theme_scan.rs`: `ad_hoc_decimals` (the grep of step 1 minus the `KEEP` lines, recorded as an allow list of `file|line-text`, shrink only) and `raw_net_display` (a net name passed to `text(` without `display_net` in the files above).

## Proof

- Hand-computed table for the formatters' use: (1_000_000 nm, Mm, PCB) shows "1" in a field and "1.0000 mm" in a message (the values of the engine's own test at `units.rs:181`); (254_000 nm, Mil) shows "10" and "10.00 mil"; mutation: change a site to `{:.3}`; the budget check fails. `display_net`: the five names `/VPP{slash}MCLR`, `Net-(J701-DAS{slash}~{DSS}{slash}~{LED1})` (`route_world_tests.rs:130`), `GND`, empty, `{slash}` against the written results; mutation: skip one escape.
- Pictures: `search-pane`, `search-pane-zones`, `net-inspector`, `workspace-bom`, `palette-commands`, `generators`, `generators-selected`, `old-skool-via-color`, `move-track-ratsnest`, `tune-drag`, `inspect-track`, `edit-vertices`, `page-settings-board`, `preferences-mouse`, `preferences-symbol-editing`. The reviewer sees one number format per unit in each picture, units inside fields, no `{slash}`.
- `cargo xtask theme-check`: `ad_hoc_decimals` and `raw_net_display` budgets lower than at the start.

## Out of scope

- A new number format (three trimmed decimals): refused, KiCad's digits are the behaviour (see the owner decision).
- The unit choice itself (Preferences): exists. The grid readout and grid editor: U4l.
- Number parsing (what the user may type): unchanged.

## Owner decisions

1. The audit asks for "mm with at most three decimals and no trailing zeros". KiCad's PCB dialogs show four decimals (`0.1524 mm`), and Kelvin ports that. Recommendation: keep KiCad's digits. A KiCad user checks Kelvin against KiCad number by number; a different rounding makes every comparison a question. The fault is the inconsistency, which this package removes.

## Dropped

_None._
