# U1b Move the 22 simple hand-built dialogs onto the shell

| | |
| --- | --- |
| Track | Screens |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group U-1 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Ember 1.1. 22 similar edits against a finished component; each row of the table says what to pass. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group U-1 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 (opens the pictures) |
| Size | L, about 1,300 changed lines (about 55 per dialog, mostly deletions) |
| Depends on | U1a, U0f |
| Blocks | U1d, U2e, U4m, U4o |
| Owns | the `view` function and header and footer code of the files in the table, their `scenes.rs`, `xtask/src/theme_scan.rs` (the budget number only) |
| Shares | Each dialog file also appears in a U4 package (the table says which): this package goes first and changes the frame only; the U4 package changes the content afterwards. `xtask/src/theme_scan.rs` with U1a and U1c (only the budget constant; the lower number wins at merge). |

## Outcome

- The 22 dialogs of the table are drawn by `dialog_shell::dialog`: same content, same keys, same sizes where the content needs them, but capped to the window, scrolling their body, with the footer pinned, a close button, no Esc chip and the primary following validity.
- The dialog frame budget of `theme-check` falls by 22 (one for each frame of the table).
- No dialog changes its behaviour: what each button does stays; only the frame, the close affordance and the disabled state of the primary change.
- Every migrated dialog is built from the shared parts of `docs/design-bar.md` section 8 (U0f) through U1a (header bar, field rows, list rows with the gliding hover, one primary). The target is grade A for each; a dialog that cannot reach A is listed with the cause.

## Findings covered

_No finding is assigned to this package alone (see the note below)._

## How the code works today

- The shell is U1a's `shell/dialog_shell.rs` (`dialog`, `Spec`, `Width`, `Body`, `Footer`, `Primary`). Read it and one finished conversion (the first row of the table, which you do first and show in your report) before the others.
- The common shape of a hand-built dialog: `const WIDTH`, optional `const HEIGHT`, `pub fn view(s, state, window) -> El`: `title` row with `caps(c, &["Esc".into()])`, `sheet = col().key(..).w(w).h(h).fill(c.raised).radius(radius::SHEET).border(0.5, c.edge).shadow(24.0, 64.0, c.shadow).clip_rounded(..).role("dialog").label(..).child(title).child(body).child(footer)`, then `el().key("...-scrim").pin(..).fill(c.scrim).modal_tx(false, close).center().child(sheet)`. Example: `library_tables/view.rs:208-238`.
- The footer buttons are `Button::new("OK").variant(ButtonVariant::Submit).on_press_tx(ok).build(&p.kit).key(..).default_button()` or `chrome::button_caps(.., vec!["Enter"], Weight::Primary)`; map them to `Primary::Ready { .. }`. A button that is live while the dialog shows an error or "No changes" becomes `Primary::Blocked` with that sentence as the reason (UIT-07): the rows name the known cases.
- Do not touch dialogs that this package leaves: `shell/palette.rs` (the palette and forms: U1a), `shell/chooser.rs:974` (the chooser: U1d), `shell/confirm.rs:834` (U1a and U2e), `project_manager/view.rs:357` and `start_wizard/view.rs:237` (O2a and U4o), `report_dialog/mod.rs:119` (a one-button report: use the shell with `Primary::Ready("Close")`; it is in the table).

## Work, in order

1. Convert the first row (`database_settings/view.rs`), run its scene, open the picture at 1440x900 and 960x640, and write what you changed. Then do the rest in the order of the table.
2. For each file: replace the frame (title row, sheet, scrim) by `dialog_shell::dialog(s, window, Spec { .. }, Body::Scroll(content), footer)`; delete its `WIDTH.min(window..)` arithmetic and its `caps(.., "Esc")` and the Enter chip; keep the content function untouched. If the old dialog had `HEIGHT` and its content is a list or table that scrolls by itself, pass `Body::Fill(content)` with `height_hint: Some(HEIGHT)`; otherwise `Body::Scroll`.
3. For each primary, write down the condition the old code used (or none) and give a `Blocked` reason for the cases of the "Notes" column.
4. Lower the `theme-check` budget by the sites you moved. Run `cargo xtask theme-check`, `cargo xtask comments` and `cargo test -p kelvin-app <file>` for each file's tests.
5. Re-render each dialog's scenes (column "Scenes") at 1440x900, `extra small`, `extra dark`; the reviewer opens them.

| File and frame line | Dialog | Old size | Scenes | Notes (primary state, content type) | Later package |
| --- | --- | --- | --- | --- | --- |
| `database_settings/view.rs:76` | Database Settings | 560 wide | `database-settings`, `database-settings-unreachable` | Test and Reload are not the primary; primary is Save | U4m |
| `embedded_files/view.rs:112` | Embedded Files | 520 wide | `embedded-files*` | S5b changes its OK: do after S5b | U4m |
| `check_job/view.rs:80` | Check job settings | 520 wide | `job-checks*` | settings form, `Body::Scroll` | U4m |
| `render_job/view.rs:157` | Render job settings | content | `render-job`, `render-job-invalid` | primary `Blocked` while the output file is empty (UI-b5-62) | U4m |
| `job_settings/view.rs:121` | Job settings (copy files and others) | content | `job-copy-files`, `job-*` | dialog per job kind | U4m |
| `destination_dialog/view.rs:71` | Destination folder | content | `destination-folder*` | `Blocked` on error-on-open (UI-b5-60) | U4m |
| `board_statistics/view.rs:103` | Board Statistics | 980x660 | `board-statistics*` | read-only; `Body::Scroll`; primary "Close" | U4c3 |
| `advanced_config_dialog/view.rs:84` | Advanced Configuration | 760x560 | `edit-advanced-config*` | list of rows: `Body::Fill`; add Cancel (UI-b6 redesign 9) | U4l |
| `configure_paths/view.rs:108` | Configure Paths | 920x460 | `configure-paths*` | table: `Body::Fill`; OK relabels to "Save paths" later (U3a) | U4m |
| `syntax_help/view.rs:68` | Syntax Help | 760x640 | `table-properties-syntax-help`, `rule-editor-syntax-help` | opens over another dialog: U1d turns it into a popover; migrate the frame only if U1d keeps it | U1d |
| `symbol_checker/view.rs:69` | Symbol Checker | 640x420 | `symbol-checker*` | list: `Body::Fill` | U4e |
| `remote_symbols/view.rs:151` | Remote Symbols | 580 wide | `remote-symbols*` | primary `Blocked` over an error (UI-b6-10) | U4n |
| `setup/import.rs:189` | Import Settings | 520 wide | `schematic-setup-import` | opens over Setup: U1d | U1d |
| `setup/field_names.rs:206` | Field Name Templates | content | `schematic-setup-field-names*` | | U4k1 |
| `viewer3d/export_dialog.rs:275` | Export 3D View | 460 wide | `3d-export-dialog` | destination field missing (UI-b4-29): U4h adds it | U4h |
| `viewer3d/models_panel.rs:479` | 3D Models | 780 wide | `footprint-3d-models*` | | U4f |
| `viewer3d/select_model.rs:378` | Select 3D Model | 940x640 | `select-3d-model*` | file browser inside | U4f |
| `shell/sheet_pin.rs:233` | Sheet pin form | 520 wide | `sheet-pin-form*` | will become a popover in U4d: migrate the frame only | U4d |
| `shell/sheet_sync.rs:417` | Synchronize Sheet Pins | 720 wide | `sheet-sync*` | table: `Body::Fill` | U4d |
| `calculator/regulator_dialogs.rs:159` | Regulator data dialogs | content | `calculator-regulator*` | | U4o |
| `image_converter/view.rs:229` | Image Converter | 1040x780 | `image-converter*` | two panes: `Body::Fill` | U4m |
| `report_dialog/mod.rs:119` | Report dialog | content | `report-*`, `plugin-*written` | `Primary::Ready("Close")` | U3c |

## Proof

- Before: the pictures of the table's scenes (D and C grades: `report-book` D, `footprint-properties` D, `symbol-checker`...). After: the same scenes at 1440x900 and `extra small` show the footer on screen, a close button, no Esc or Enter chip, a scrolling body with a fade where the content is long.
- `cargo xtask theme-check` prints the dialog-frame budget lower by 22 and passes.
- Mutation check: restore one old frame in one file; the budget check fails by one. Restore the new one.
- No new test (the frame is covered by U1a's tests and the sweep); each file's existing tests must pass unchanged.
- The orchestrator judges the pictures of the migration table against `docs/design-bar.md` section 8 (U0f); target A.

## Out of scope

- The content of each dialog: its U4 package (column "Later package"). The shell itself: U1a. The wide table dialogs and the sidebar dialogs: U1c. Dialog-over-dialog: U1d.

## Owner decisions

_None._

## Dropped

_None._
