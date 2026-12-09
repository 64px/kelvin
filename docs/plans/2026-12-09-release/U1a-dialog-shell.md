# U1a One dialog shell: size, scroll, pinned footer, close, primary that follows validity

| | |
| --- | --- |
| Track | Screens |
| Executor | **Sonnet 5.5**: the lead of group U-1 builds this package itself, before it starts its Ember lanes (staffing ruling of 2026-12-09: this is one of the packages that stay with Sonnet). Sonnet 5.5. It builds the shared component and moves the 77 engine-command dialogs and the confirm dialog onto it; a wrong shape is paid by the 43 dialogs that U1b and U1c migrate. |
| Reviewer | the orchestrator. Before the ruling: Sonnet 5.5 (opens the pictures; the orchestrator reads the component API) |
| Size | L, about 1,500 changed lines (component 450, engine forms 450, titles and subjects 150, report tabs and footer words 150, theme-check budget 60, tests 240) |
| Depends on | U0a (the sweep gate), S5b (it owns `form.rs` and `confirm.rs` lifecycle edits: S5b first), U0f |
| Blocks | U1b, U1c, U1d, U1e, U2e, U4k1, U4k2, U4l, U4m (they build on `dialog_shell`) |
| Owns | `crates/app/src/shell/dialog_shell.rs` (new), `crates/app/src/shell/palette.rs` (`view`, line 783, `DIALOG_CHROME_H`), `crates/app/src/shell/palette/form.rs` (`view` 1717, `footer` 1655, `check` 906, `dialog_fields` 1613), `crates/app/src/shell/palette/form_report.rs` (`report_panel` 142, `summary` 327), `crates/app/src/dialogs/mod.rs` and `dialogs/pcb/*.rs`, `dialogs/sch/*.rs` (the `load` functions that set `Form.subject`), `crates/app/src/shell/confirm.rs` (adoption of the frame only), `xtask/src/theme_scan.rs` (one new budgeted check), `xtask/src/scenes.rs` (the rule `onedialog`), the unit tests of those files |
| Shares | `shell/palette/form.rs` and `shell/confirm.rs` with S5b (S5b first; this package starts from its merge). `xtask/src/scenes.rs` with U0a (U0a first). `shell/palette/form.rs` `footer` with U2b (disabled reasons) and U2c (the switch row): this package goes first, U2b and U2c rebase. |

## Outcome

- Every dialog is drawn by one component: its width is `clamp(ideal, 480, window - 64)`, its height is the content's up to `window - 48`, its body scrolls with the 24 pt edge fade, and its footer is pinned and always on screen at 960x640 and at 1440x900. A tall dialog (Footprint Properties, Reannotate, Update Footprints, the rule editor) can no longer lose its OK button.
- The header has the dialog's name, a second line that names the object being edited ("C1 · 100µF · F.Cu"), and a close button. No "Esc" chip and no "Enter" chip inside a primary button.
- The primary button follows validity: it is disabled, with the reason beside it, while a required field is empty or invalid, or while a dry run reports nothing to do; a risky state relabels it ("Plot anyway"). The footer never says "2 changed" before anything ran: it says "Will change 2 footprints" for a bulk dialog and says nothing for a single-object one.
- An invalid field is marked red with its own sentence from the real validator; the footer repeats the first one.
- The report tabs (All, Errors, Warnings, Actions, Infos) show only the kinds that have items.
- The engine-command dialogs and the confirm dialog use the component; the other 43 hand-built frames move in U1b and U1c (the chooser, the project manager prompts and the start screen keep their own frames: O2a, U1d and U4o decide). A budget in `cargo xtask theme-check` counts the remaining hand-built frames and may only fall.
- Shared parts, from `docs/design-bar.md` section 8 (U0f): the dialog header is the dock header part (40 pt high, 16 pt left padding, a rule below, the title at 13 pt weight 600, the close button on the right; `DIALOG_HEADER_H` 48 becomes `space::HEADER_H` 40); every label and value row in a dialog body is the inspector's label and field row (`parts::field_row(label, control)`: a 76 pt label column or wider where the dialog needs it, 24 pt quiet field, no border, a trailing unit); every list inside a dialog is the list row with one gliding hover (`chrome::glide`, 28 pt rows, 6 pt radius); the footer has one filled near-black primary and quiet buttons beside it. A dialog floats, so it keeps the dialog shadow; its header, body and footer are separated by hairlines, not by shadows or fills.

## Findings covered

| Id | Sev | Finding | Scene anchor | Theme |
| --- | --- | --- | --- | --- |
| UI-X-04 | S3 | Dialog titles never name the object: Footprint Properties for C1, Table Properties, Pad Properties | `ui/findings` scene field (no entry of that name in `scene_table.rs`) | UIT-48 |
| UI-b0-10 | S1 | Run/job buttons contradict the state they sit in | `scene_table.rs:28` `plugin-stitch-preview` | UIT-07 |
| UI-b0-13 | S1 | Edit Grids preferences clipped at both edges | `scene_table.rs:160` `edit-grids` | UIT-01 |
| UI-b0-14 | S1 | Footprint Properties dialog is taller than the window | `scene_table.rs:243` `board-footprint-properties` | UIT-01 |
| UI-b0-22 | S2 | Sheets and dialogs truncate names and hide their footers | `scene_table.rs:17` `workspace-bom` | UIT-01 |
| UI-b0-27 | S2 | Report dialogs are empty beige boxes with pseudo-controls | `scene_table.rs:97` `report-html` | UIT-01 |
| UI-b0-36 | S2 | Bulk-edit dialogs report results before applying and use bare/"OK" actions | `scene_table.rs:207` `edit-text-graphics` | UIT-43 |
| UI-b0-38 | S2 | Zone dialog opens on an empty name for a named zone | `scene_table.rs:220` `zone-properties` | UIT-48 |
| UI-b0-40 | S1 | Parts dialogs: missing footers, huge voids, wrong-state errors | `scene_table.rs:163` `parts-offer` | UIT-01 |
| UI-b1-01 | S2 | Migrate 3D Models primary action enabled with nothing to do | `scene_table.rs:294` `migrate-3d-models` | UIT-07 |
| UI-b1-04 | S1 | Long dialogs clip their middle options under the footer | `scene_table.rs:340` `reannotate` | UIT-01 |
| UI-b1-06 | S3 | Report pill tabs (All / Errors / Warnings / Actions / Infos) are dead weight with zero counts | `scene_table.rs:308` `update-footprints-report` | UIT-49 |
| UI-b1-09 | S3 | Dialogs are uniform width but content columns wander | `scene_table.rs:294` `migrate-3d-models` | UIT-01 |
| UI-b1-14 | S2 | Outset dialog opens only to refuse, with the error in the footer | `scene_table.rs:428` `outset` | UIT-28 |
| UI-b1-15 | S2 | Pinned Library dialog wastes half its width and truncates every path | `scene_table.rs:429` `footprint-pinned-library` | UIT-01 |
| UI-b1-17 | S1 | Properties dialogs run off the bottom of the screen | `scene_table.rs:442` `footprint-properties` | UIT-01 |
| UI-b1-21 | S3 | Outset variants shift rows and show unexplained preset chips | `scene_table.rs:485` `outset-error` | UIT-28 |
| UI-b1-23 | S2 | Annotate family reports by value, clears without a guard, and repeats itself three times | `scene_table.rs:513` `annotate` | UIT-43 |
| UI-b1-24 | S2 | Update/Change Symbols: mode chips are a tall radio list that clips its own fields | `scene_table.rs:515` `update-symbols` | UIT-01 |
| UI-b1-44 | S3 | Increment dialog reports "changed" before anything is applied | `scene_table.rs:573` `increment` | UIT-43 |
| UI-b2-08 | S2 | Offset dialog says "No changes." beside entered values, and a canvas hint is clipped behind it | `scene_table.rs:749` `offset-tool` | UIT-43 |
| UI-b2-29 | S2 | Dialog chrome: stray Esc chip, "OK Enter" black pill, and a KiCad "<<<" token | `scene_table.rs:876` `page-settings-schematic` | UIT-42 |
| UI-b2-36 | S2 | Import Graphics errors: red sentence under File, but the footer blames an unmarked field | `scene_table.rs:900` `draw-import-form` | UIT-28 |
| UI-b2-38 | S3 | DXF-only rows appear without explanation and push the dialog to the window edge | `scene_table.rs:901` `draw-import-dxf` | UIT-01 |
| UI-b2-47 | S2 | Empty table dialog still claims "1 changed" and gives no hint how many rows/columns exist | `scene_table.rs:912` `table-properties-empty` | UIT-43 |
| UI-b2-60 | S1 | Small window (960×640): search pill cut off, dialogs overflow, status text truncated | `scene_table.rs:749` `offset-tool` | UIT-01 |
| UI-b2-83 | S3 | Chooser dialog is half empty void below a two-item list | `scene_table.rs:965` `place-footprint-chooser` | UIT-01 |
| UI-b2-88 | S3 | Rule-area dialog: orphan "Group" chip row and layers list runs past the dialog bottom | `scene_table.rs:974` `draw-rule-area-settings` | UIT-01 |
| UI-b2-96 | S3 | Palette: "Automatic zoom" breaks title case; Esc modelled as a button inside the field | `scene_table.rs:1029` `kicad-keys` | UIT-42 |
| UI-b2-113 | S1 | Offset validation error is factually wrong: "expected an integer" for a millimetre field prefilled with 2.54 | `scene_table.rs:1059` `palette-form-error` | UIT-28 |
| UI-b2-115 | S2 | Failed property lookup: staged nonsense value ("Color of the moon") and the error lands in the footer, not on the field | `scene_table.rs:1061` `palette-form-failed` | UIT-28 |
| UI-b2-116 | S3 | About dialog: version line duplicates the Version tab; text well is half empty | `scene_table.rs:1062` `about` | UIT-01 |
| UI-b2-121 | S3 | Hotkey capture inset covers the list rows it edits and repeats "Esc" three ways | `scene_table.rs:1067` `hotkeys-capture` | UIT-42 |
| UI-b3-12 | S3 | Preferences pages are endless grey lists with dead space | `scene_table.rs:1110` `preferences-symbol-colors` | UIT-01 |
| UI-b3-18 | S3 | Item-colors dialogs are 700 pt tall for nine rows | `scene_table.rs:1147` `item-colors-own` | UIT-01 |
| UI-b3-19 | S2 | Pin Properties: the pin being edited has no name | `scene_table.rs:1152` `pin-properties` | UIT-48 |
| UI-b3-21 | S2 | Update-symbol-fields hides its apply action below the fold | `scene_table.rs:1192` `update-symbol-fields` | UIT-01 |
| UI-b3-39 | S2 | Setup errors are hints, not errors | `scene_table.rs:1317` `board-setup-error` | UIT-28 |
| UI-b4-04 | S2 | Symbol chooser previews clip, overlap and waste a tall box | `scene_table.rs:1449` `sheet-chooser` | UIT-01 |
| UI-b4-06 | S1 | Dialogs are fixed-height: dead space tall, footer lost small | `scene_table.rs:1449` `sheet-chooser` | UIT-01 |
| UI-b4-16 | S1 | Add-sheet form overflows its dialog and leaks an absolute path | `scene_table.rs:1472` `sheet-form` | UIT-01 |
| UI-b5-12 | S2 | "Select Preferred Editor" dialog names no file and offers no editors | `scene_table.rs:1796` `gerber-show-source` | UIT-48 |
| UI-b5-14 | S2 | Preferences dialog is oversized; search results leave it mostly empty | `scene_table.rs:1853` `preferences` | UIT-01 |
| UI-b5-22 | S2 | Preferences content is clipped by the dialog footer — half-rows visible, no scrollbars anywhere | `scene_table.rs:1856` `preferences-mouse` | UIT-01 |
| UI-b5-48 | S3 | Library-table errors keep OK primary-looking; migration Yes/No competes with Cancel/OK | `scene_table.rs:1911` `symbol-libraries-error` | UIT-07 |
| UI-b5-53 | S2 | BOM pre-flight errors: dual primary buttons, unnamed problem sheets, Generate stays enabled | `scene_table.rs:1926` `bom-dialog-duplicate-sheets` | UIT-07 |
| UI-b5-66 | S2 | Small windows: dialogs go edge-to-edge yet toolbars still overflow the window; wide windows leave dialogs stranded at one size | `scene_table.rs:1908` `symbol-libraries` | UIT-01 |
| UI-b6-11 | S2 | Remote symbols: "Esc" chip instead of a close button, and Save enabled while errors show | `scene_table.rs:1980` `remote-symbols` | UIT-42 |
| UI-b6-43 | S2 | Fields add-field: success and duplicate-error shown at once; mandatory field name looks renameable | `scene_table.rs:2043` `symbol-fields-table-field` | UIT-28 |
| UI-b6-49 | S2 | Plot warnings (DRC violations, unsaved, mask) leave Plot enabled without consequence text | `scene_table.rs:2059` `plot-board-drc` | UIT-07 |
| UI-b6-51 | S2 | Import dialogs: no file picker, permanent-loss warning good, but Import enabled over errors | `scene_table.rs:2062` `import-non-kicad` | UIT-07 |
| UI-b6-55 | S2 | Layer mapping dialog overflows the window; combo fields have two affordances; "*" unexplained | `scene_table.rs:2069` `import-non-kicad-board-layers` | UIT-01 |
| UI-b6-64 | S3 | Text-entry confirm: generic title "What is the value?", prefilled "test", required-ness unstated | `scene_table.rs:2093` `confirm-text-entry` | UIT-48 |
| UI-b6-67 | S2 | Design Rule Editor shell: tree clipped at bottom, +/copy/trash icon-only footer, Esc chip, Syntax help floats inside conditions | `scene_table.rs:2098` `rule-editor` | UIT-01 |
| UI-b6-68 | S3 | Rule editor empty state is good prose but leaves 70% of the pane empty with Save greyed and unexplained | `scene_table.rs:2098` `rule-editor` | UIT-01 |
| UI-b6-72 | S2 | Matches/error feedback is strong but Save stays enabled over a red error, and the query field is half-clipped | `scene_table.rs:2105` `rule-editor-matches` | UIT-07 |
| UI-b6-73 | S1 | All new constraints default to 0 (or unchecked) with Save enabled; ± and ranges unexplained | `scene_table.rs:2109` `rule-editor-new-clearance` | UIT-07 |
| UI-b6-75 | S2 | No responsive behaviour: dialogs fixed-size at wide widths, collapsing at small widths | `scene_table.rs:2031` `symbol-fields-table` | UIT-01 |
| UI-b7-03 | S1 | Rule-editor Conditions are clipped by the dialog footer | `scene_table.rs:2128` `rule-editor-overlay-hole-to-hole` | UIT-01 |
| UI-b7-05 | S2 | Rule editor is oversized, mostly empty, illustrations inconsistent | `scene_table.rs:2125` `rule-editor-overlay-spoke-count` | UIT-01 |
| UI-b7-06 | S1 | Symbol Fields Table overflows the window; columns and rows are cut | `scene_table.rs:2210` `symbol-library-fields` | UIT-01 |
| UI-b7-10 | S1 | OK stays enabled with duplicate pads/pins and invalid references | `scene_table.rs:2218` `symbol-library-references-invalid` | UIT-07 |
| UI-b7-17 | S2 | Primary actions stay enabled when there is nothing to do | `scene_table.rs:2146` `rule-editor-menu` | UIT-07 |
| UI-b7-18 | S2 | Table dialogs are half-empty and oversized | `scene_table.rs:2219` `footprint-pad-table` | UIT-01 |
| UI-b7-31 | S2 | Dialog footers and tables reflow when an edit or banner appears | `scene_table.rs:2229` `board-footprint-fields-edited` | UIT-01 |

### Screens this package must lift

| Scene | Grade | Rank in the fifty worst | What the screen is for | Other packages that lift it |
| --- | --- | --- | --- | --- |
| `board-footprint-properties` | D | 1 | Edit footprint properties | U1e |
| `rule-editor-overlay-hole-to-hole` | D | 3 | Set hole-to-hole constraint | U4k2 |
| `reannotate` | C | 4 | Reannotate footprints by position | U2b |
| `update-footprints` | C | 11 | Update footprints from library | - |
| `import-netlist` | C | 13 | Import netlist and apply changes | U3c |
| `migrate-3d-models` | C | 14 | Replace missing 3D model files | U2b |
| `preferences-mouse` | C | 18 | Set pan, zoom and drag gestures | U2c, U2f, U3d, U4l |
| `rule-editor-overlay-silk-to-silk` | D | 19 | Set silk-to-silk constraint | U4k2 |
| `rule-editor-overlay-via-count` | D | 20 | Set via-count constraint | U4k2 |
| `symbol-library-fields-edited` | D | 36 | Edit filtered symbol fields | U2b |
| `symbol-library-fields-grouped` | D | 37 | Group symbols by field | U4e |
| `change-symbols` | C | 40 | Change symbols to a new library id | - |
| `remote-symbols-invalid` | C | 43 | Fix invalid download settings | U2g, U4n |
| `sheet-chooser` | B | 44 | Place a symbol from a library | U2a |
| `table-properties` | C | 45 | edit cell contents and borders | U1e, U3d |
| `table-properties-empty` | C | 46 | fill empty table cells | U1e |
| `update-pcb-report` | C | 47 | Review update PCB dry-run result | W4A |
| `dogbone-corners-no-slots` | D | - | Apply without slots | U0e |
| `footprint-properties` | D | - | Edit footprint reference and attributes | - |
| `footprint-properties-layers` | D | - | Edit footprint layers and visibility | - |
| `parts-imported-dark` | D | - | Use imported part | U0e |
| `repeat-multichannel-layout` | D | - | Repeat multichannel layout | - |
| `report-book` | D | - | Read violation report | - |
| `sheet-form-browse` | D | - | Pick a sheet file | - |
| `symbol-library-fields` | D | - | Edit library symbol fields | - |
| `symbol-library-fields-field` | D | - | Add a library field | - |
| `symbol-library-fields-related` | D | - | Edit related symbols' fields | - |

## How the code works today

- **Two frame systems, none shared.** (1) Engine-command dialogs: `shell/palette.rs:783` `view(s, window_h)` picks the body by state (`about`, `hotkeys`, a `form` with a `dialog` or an `export`, a list) and wraps it in `col().key("palette")` with `w(width)`, `max_w`, `max_h`, `fill(c.raised)`, `radius(radius::SHEET)`, shadow, `role("dialog")`, then `palette-scrim` with `.modal_tx(true, ..)`. The card is `shell/palette/form.rs:1717` `view(s, form, room)`: header row (`space::DIALOG_HEADER_H` = 48) with the title, the text "Engine command" when `engine_form(form)`, a spacer and `caps(c, &["Esc"])`; the fields (`dialog_fields` 1613 scrolls with `max_h(room)` and `scroll_edge_fade(24.0)`); `report_panel`; `footer` (1655, `space::DIALOG_FOOTER_H` = 56). `room` is `window_h - 2 * EDGE - DIALOG_CHROME_H` where `palette.rs:30` `DIALOG_CHROME_H = 140.0` is a guess for header plus footer plus padding; the card is capped to `room` only when `dialog.report` is not empty (`form.rs:1766`). A dialog whose controls do not scroll (a bare `fields` without `max_h` at 1745) therefore runs off a short window. (2) 43 hand-built frames, each in its own `view` (list in U1b and U1c; 48 files hold `.fill(c.scrim)`, counted by `grep -rn '\.scrim' crates/app/src`, five of them are the palette, the confirm dialog, the chooser, the project manager and the start screen): a `const WIDTH`/`HEIGHT`, `w(WIDTH.min(window[0] - 2 * space::EDGE))`, a 48 pt header with `caps(c, &["Esc".into()])` (38 sites), a body, a footer built per dialog (example `library_tables/view.rs:195-238`), and a scrim `el().key("...-scrim").pin(..).fill(c.scrim).modal_tx(false, close).center().child(sheet)`. `rune_kit::Dialog` (`vendor/rune-kit/src/dialog.rs`) has a close icon button and `fit()` but no scroll and a fixed 368 pt height otherwise; no Kelvin dialog uses it except the confirm dialogs of `autosave.rs` and `shell/confirm.rs`.
- **The form's footer.** `form.rs:1655` `footer(s, form)`: it builds `(words, color)` from `form.outcome` (`Outcome::{Missing(names), Preview(diff), Ready(words), Invalid, Failed(message)}`): `Missing` gives "Fill {names} to preview.", `Invalid` gives the constant "Correct the marked field." (red), `Preview(diff)` gives `form_report.rs:327` `summary(diff, form.changed)`, which formats "N added, N removed, N changed" or "No changes." or "{n} symbols changed" in the past tense for a dry run that has not changed anything. `ready` is `matches!(Preview | Ready)` and the primary button is `button_caps(.., ["Enter"], Weight::Primary).on_press(enter).opacity(if ready { 1.0 } else { 0.4 })`: it keeps its press handler and only fades. A `Preview` with an empty diff is `ready`, so "Replace Models" stays black beside "No changes." (UIT-07).
- **Where Invalid comes from.** `form.rs:906` `check(s)`: it clears `field.error`, takes `form.missing()`, then `form.refusal()` which returns `(field index, message)` from the engine's dry run; `Outcome::Invalid` is set where parsing fails without a field error, so the footer says "Correct the marked field." over an unmarked field (UI-b1-14). The wording of a refusal comes from the engine ("expected an integer" for `2.54` in a length field, UI-b1-21); `form.rs:362` `exact_length` / `length_nm` read lengths in the user's unit.
- **Titles.** Engine dialogs are `pub static X: Dialog = Dialog { title: "Footprint Properties", command, controls, args, load, ... }` (73 `title:` values in `dialogs/pcb` and `dialogs/sch`); `Dialog` (`dialogs/mod.rs:126`) has no subject. `Form` is the live state; `Dialog.load: fn(&State, &mut Form)` runs when the dialog opens and is where the selected object is known (`selection: bool`).
- **Report tabs.** `form_report.rs:142` `report_panel` and the tab strip in the same file draw All/Errors/Warnings/Actions/Infos with counts even when all are zero (`snaps/light/update-schematic-from-pcb.png`, opened by this plan's writer: "All 0, Errors 0, Warnings 0, Actions 0, Infos 0" over an empty grey box).
- **No two dialogs.** `shell/mod.rs:3682` `modal_open` lists about 35 `Option` dialog fields; `shell/mod.rs:3353-3377` mounts them. Nothing prevents two from being open; U1d removes the nesting that exists. The rune modal stack (`vendor/rune/src/runtime/input/modal_focus.rs`) already keeps Esc on the top one.
- Pictures opened by this plan's writer: `board-footprint-properties` (D: header, 28 rows, the footer off the window, the scrim over the inspector that shows the same fields), `update-schematic-from-pcb` (the options column of "On" words, the empty report, "Update Schematic" enabled), `produce-pcb`, `hotkeys`, `about-version`, `vcs-changes`, `rule-editor-overlay-hole-to-hole` (conditions clipped under the footer).

## Work, in order

1. **The component** (`shell/dialog_shell.rs`). Decision: one function and three small types, no builder chain.
   `pub struct Spec { pub key: &'static str, pub title: String, pub subject: Option<String>, pub width: Width, pub height_hint: Option<f32>, pub click_outside: bool, pub close: fn(&mut State) }`, `pub enum Width { Fixed(f32), Wide { ideal: f32, max: f32 } }`, `pub enum Body { Scroll(El), Fill(El) }`, `pub struct Footer { pub summary: Option<String>, pub extra: Vec<El>, pub cancel: Option<&'static str>, pub primary: Primary }`, `pub enum Primary { Ready { key: String, label: String, press: fn(&mut State) }, Risky { key: String, label: String, press: fn(&mut State) }, Blocked { label: String, reason: String } }`, and `pub fn dialog(s: &State, window: [f32; 2], spec: Spec, body: Body, footer: Footer) -> El` that returns the scrim and the sheet.
   Why: the 43 existing views already have this shape (scrim, sheet, header, body, footer); a function keeps their code short and the shape is one place. `Width::Wide` is for table dialogs (Library Tables, Fields Table, Pin Table, Preferences): `clamp(window_w * 0.72, ideal, max)`, so a 2200 pt window uses its width (UI-b5-66, UI-b6-75); a form dialog stays `Fixed` because a form does not gain from width.
2. **Size as a pure function** `fn fit(window: [f32; 2], width: &Width, header_h: f32, footer_h: f32) -> (f32 /*width*/, f32 /*body max height*/)`: `width = clamp(ideal, 480.min(window.0 - 64), window.0 - 64)`; `body_max = window.1 - 2 * space::EDGE - header_h - footer_h - 1.0`. `Body::Scroll` is `.max_h(body_max).scroll(..).scroll_edge_fade(24.0)` and sizes to its content; `Body::Fill` gets `h(min(height_hint, body_max))` and must scroll itself (sidebar plus page dialogs). The footer is always one row of `space::DIALOG_FOOTER_H`, outside the scroll, with the summary growing and truncated with its full text as the tooltip; more than two `extra` buttons go into an overflow menu "More" (the strip of `form.rs:1700` with `flex_wrap` is the case that wrapped the footer to two rows). Test `fit` with hand-computed values (kind 2).
3. **Header.** Title in `ty::BODY_STRONG`, `subject` under it in `ty::LABEL` and `c.ink_muted` (one line, truncated, tooltip), and a close icon button at the right with the tooltip "Close (Esc)" (`glyphs::CLOSE` as `rune_kit::Dialog` uses `k.glyph.close`). Decision on the subject (UI-X-04): the title keeps KiCad's text (`docs/polish/glossary.md`: dialog titles are KiCad's Title Case) and the subject names the object on the second line: "C1 · 100µF · F.Cu". Reason: it does not collide with the glossary rule and it works for every object kind.
4. **Primary.** `Ready` and `Risky` are live (`default_button()`, Enter runs it); `Blocked` is a disabled button (`chrome::button_if(.., enabled = false)`, which does not keep a press handler) with its `reason` as the footer summary in `c.ink_muted`. No keycap inside the button. Mapping for the form (put it in one function `fn primary_of(form: &Form) -> Primary` and test it as a table, kind 2): `Missing(names)` gives `Blocked` ("Fill {names}."), `Invalid` gives `Blocked` (the first field error), `Failed(message)` for an export gives `Ready` as a retry, `Preview(diff)` with an empty diff gives `Blocked` ("Nothing would change."), the checked-risk cases of the Plot dialog give `Risky` ("Plot anyway"; read `shell/plot_board.rs` for the DRC state it already knows), everything else `Ready`.
5. **Adopt the shell in the engine forms.** `palette.rs:view` and `form.rs:view` build their card with `dialog_shell::dialog`. Delete `DIALOG_CHROME_H`, the `room` parameter and every `room`-based `max_h` in `form.rs` (`dialog_fields`, `page_preview_height`, `report_panel`): the shell gives the body its height; the report panel lives inside the scrolling body, after the fields (it was a sibling that fought the fields for height: UI-b1-04, UI-b1-17). Remove "Engine command" from the header (UIT-09 / UI-b1-11 is U3c's `display name`; here only the tag is dropped).
6. **Errors at the field** (UIT-28). Every `Outcome::Invalid` must have set at least one `field.error`; add a debug assertion in `check` and fix the places that do not. Message by kind: a length field with a unit uses `length_nm` and says "Enter a length such as 2.54, 100mil or 1.5in." instead of the engine's "expected an integer" (UI-b1-21); the footer summary is the first field's message.
7. **Footer words** (UIT-43). Rewrite `form_report.rs:327` `summary(diff, changed)` in the future tense for a dry run: "Will change 2 footprints", "Will add 3 items, change 2", and "Nothing would change." for an empty diff (that is the `Blocked` reason of step 4). Show it only when `form.ids.len() > 1` or the dialog is a bulk command (it has a `report`); a single-object dialog (`dialog.selection` with one id) shows no summary. Update `summary_tests` in the same file (they assert the old text: change them to the new hand-written expectations).
8. **Report tabs** (UIT-49). In `report_panel` draw a tab only for a kind whose count is above zero; with all counts zero draw one sentence ("Nothing to report.") and no strip.
9. **Subjects.** Add `pub subject: String` to `Form`; set it in the `load` function of the dialogs that edit one object: footprint properties, board footprint properties, pad properties, zone properties, rule area properties, table properties, text item properties, group properties, design block properties, push pad properties, image properties (read each `dialogs/pcb/*.rs` `load`). Format: reference or name, then value, then layer, joined by " · ", empty parts dropped. Dialogs with no subject pass `None`.
10. **The confirm dialog** (`shell/confirm.rs:703` `view`): draw its frame with `dialog_shell::dialog` (`Width::Fixed(480)`, `Body::Scroll`). Its buttons, order and icons are U2e's; this package changes only the frame and removes the Esc chip.
11. **One dialog at a time.** Add the rule `onedialog` to `xtask/src/scenes.rs` (U0a's check): the `--tree` JSON of a scene has at most one element with role `dialog` (the sheet of the shell); a scene that has two fails. It will fail today on the nested dialogs of U1d: list them in `xtask/checks/scene-identical.txt`'s sibling `xtask/checks/scene-two-dialogs.txt` (shrink-only, one line per scene with the package that removes it: U1d or U4x).
12. **The budget.** In `xtask/src/theme_scan.rs` add `dialog_frame_faults`: count files outside `shell/dialog_shell.rs` that contain both `.fill(c.scrim)` and `.modal_tx(`; the budget is today's 48 minus the 2 sites this package moves (the palette and the confirm dialog); U1b and U1c lower it to the few permanent ones (the palette, the chooser, the manager prompts, the start screen; name them in the check).
13. Run `cargo xtask theme-check` and `cargo xtask comments`, and the tests of the touched files.
0. **Shared parts first (U0f section 8).** Create `crates/app/src/shell/parts.rs` with `header_bar(title, trailing)`, `field_row(label, control)` and `section(title, rows)`, extracted from the inspector's own rows (`shell/inspector.rs`) and W3A's dock tab strip; `dialog()` and the engine forms call them, so a dialog row is the inspector row. If W3A has already merged a dock header, `header_bar` wraps it. Replace `space::DIALOG_HEADER_H` by `space::HEADER_H` in the shell and in the 43 frames as they migrate.

## Proof

- **Overflow and footer** (UIT-01: UI-b0-13, -14, -22, -27, -40, UI-b1-04, -09, -15, -17, -24, UI-b3-12, -18, -21, UI-b4-04, -06, -16 and the rest of the 33). Before: render `board-footprint-properties` (footer and OK off the window), `footprint-properties`, `reannotate`, `update-footprints`, `change-symbols`, `migrate-3d-models`; at 1440x900 and with `extra small` (960x640). After: the footer with the primary is on screen in every one, the body scrolls with a fade, no row is cut mid-line, blank area below the content is under 25 percent.
- **Wide and small** (UI-b5-66 dialog part, UI-b6-75): `library-tables`/`symbol-libraries` with `extra wide`: the table grows to 72 percent of the window up to its maximum; `rule-editor`, `change-symbols` with `extra small`: no dialog is edge to edge unless the window is under 544 pt.
- **Primary and reasons** (UIT-07: UI-b0-10, UI-b1-01, UI-b5-48, -53, UI-b6-49, -51, -72, -73, UI-b7-10, -17): render `migrate-3d-models` (empty field), `import-netlist`, `plot-board-drc`, `rule-editor-new-clearance`, `symbol-library-references-invalid`: the primary is disabled with a reason beside it, or relabelled for the risk. Unit test `primary_of` as a table (kind 2) with a hand-written expectation per outcome.
- **Close and chips** (UIT-42: UI-b2-29, -96, -121, UI-b6-11): any dialog shows a close button at the top right and no "Esc" or "Enter" chip.
- **Footer words** (UIT-43): render `edit-text-graphics`, `delete-items`, `swap-layers`, `edit-tracks-vias`, `create-array`, `offset-tool`: "Will change N ..." or nothing; never "N changed" before Apply.
- **Titles** (UIT-48, UI-X-04): render `board-footprint-properties`, `pad-properties`, `table-properties`, `zone-properties`, `text-item-properties-footprint`, `group-properties`: the second line names the object.
- **Errors at the field** (UIT-28: UI-b1-14, -21, UI-b2-36, -113, -115, UI-b3-39, UI-b6-43): render `outset-error`, `palette-form-error`, `draw-import-error`, `offset-tool` with `2.54` typed: the field has a red border and its own sentence.
- **Report tabs** (UIT-49: UI-b1-06): render `update-footprints-report`, `cleanup-graphics`, `import-netlist`: only the tabs with items.
- Break each behaviour once and watch the check fail: set `body_max` to `window.1` (the sweep's `shows` rule for the footer text fails at 960x640), make `primary_of` return `Ready` for an empty diff (the table test fails), make `onedialog` count zero.
- New tests, each of kind 2 or 3: `fit` (hand-computed sizes at 960x640, 1440x900, 2200x1200), `primary_of` (table), `summary` (rewritten expectations), `subject_of_footprint_load` (a hand-written expected line for C1), the `onedialog` rule (two-dialog tree JSON written by hand).
- Orchestrator snapshots against `docs/design-bar.md` section 8 (U0f): `plot`, `board-footprint-properties`, `produce-pcb`, `confirm-unsaved`, `hotkeys`, `about-version`, `update-footprints`, `import-netlist`; target A at 1440 by 900, 960 by 640 and dark; screens that stay below A are listed with the cause.

## Out of scope

- The 44 hand-built frames: U1b and U1c. Dialogs that open over dialogs: U1d. The inspector/dialog duplication: U1e. The order, icons and default of the confirm buttons: U2e. Disabled-control reasons for buttons that are not a dialog primary: U2b. The wording of engine labels and errors ("Engine command", UUIDs, refusal texts): U3c. Check boxes, radios and switches inside the forms: U2c (the `toggle_field` at `form.rs:1343`). Number and unit formatting: U2f. The lifecycle (apply then close, confirm queue): S5b.

## Owner decisions

1. Should a dry run that finds nothing to do disable the primary? Recommendation: yes ("Nothing would change."), because a live button next to "No changes." is the audit's UIT-07. Default if no answer: yes.
2. Should "Esc closes the dialog" ask before discarding typed values? Recommendation: no (the design bar: input is never lost, and values are remembered by the form); default: Esc closes as it does today.

## Dropped

- UI-b3-14 is in U4d, not here.
