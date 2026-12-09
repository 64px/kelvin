# U2a Text that is cut and paths that are typed: one `cut` rule and one path field

| | |
| --- | --- |
| Track | Screens |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group U-2 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5 builds `cut` and the path field and migrates the first three dialogs; Ember 1.1 carries out the sweep in U2i. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group U-2 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 (opens the pictures) |
| Size | M, about 450 changed lines (helper 90, path field 160, six dialogs 150, theme-check budget 30, xtask words 20) |
| Depends on | U1a, U0f |
| Blocks | U2i (the truncation sweep), U4m (export dialogs), U4o (project manager), U4l (preferences paths) |
| Owns | `crates/app/src/shell/chrome.rs` (the `cut` helper next to `keycaps`), `crates/app/src/shell/path_field.rs` (new), `crates/app/src/shell/home.rs` (new, 25 lines), `xtask/src/theme_scan.rs` (two budgets), the output-field and path-field code of `shell/palette/form_export.rs:580`, `gerbview/print.rs`, `bom_dialog/view.rs`, `destination_dialog/`, `project_manager/new.rs`, `library_tables/view.rs` |
| Shares | `crates/app/src/shell/palette/form_export.rs` with U1a (U1a changes the frame; this package changes only `output_field`). The path field with U4m, which only uses it. |

## Outcome

- One helper, `cut(el, text, how)`, in `shell/chrome.rs`. It sets the right Rune truncation (`truncate()` for a sentence tail, `truncate_middle()` for a name or a path, `truncate_head()` for a path where the end matters) and always attaches the full text through `help_when_truncated` (`vendor/rune/src/el/help.rs:38`), so a cut line has a tooltip with the whole text and nothing else changes when the text fits.
- One path field, `path_field(...)`: the path as the user would say it (`~/Projects/board` under the home folder, otherwise the last two components after an ellipsis), the full path on hover, a Browse button that opens the system picker, an inline message when the folder does not exist or is not writable. The title of a dialog never contains a path.
- Every place that reads a path in a field or a label uses the path field or `cut(.., Middle)`; the files and folders that Kelvin writes name a folder the user chose, never "../../tmp".
- Shared part: the path field is the inspector's field row (`docs/design-bar.md` section 8 (U0f)): a 24 pt quiet field with the unit or Browse icon button (28 pt) at the right end, `~` display when not focused. No bordered input anywhere.

## Findings covered

| Id | Sev | Finding | Scene anchor | Theme |
| --- | --- | --- | --- | --- |
| UI-b0-09 | S2 | Plugin card descriptions are cut mid-sentence | `scene_table.rs:24` `plugin-aligned` | UIT-05 |
| UI-b0-51 | S2 | 3D-model dialogs contradict themselves and leak paths | `scene_table.rs:279` `footprint-3d-models` | UIT-06 |
| UI-b1-32 | S2 | No-agent card leaks the staging scratch path to the user | `scene_table.rs:582` `agent-bar-empty` | UIT-06 |
| UI-b2-34 | S2 | Inline file browser exposes the absolute home path and lists project files as candidates | `scene_table.rs:892` `microwave-polygon-file` | UIT-06 |
| UI-b2-49 | S2 | Footprint library names are middle-truncated into unreadability; inspector enums truncated too | `scene_table.rs:913` `footprint-context-menu` | UIT-05 |
| UI-b2-80 | S3 | Chooser results truncate descriptions and print a raw source URL in the preview | `scene_table.rs:965` `place-footprint-chooser` | UIT-05 |
| UI-b2-114 | S2 | Set-property form: description truncates mid-word; "Fill … to preview" footer promises a preview that never appears | `scene_table.rs:1060` `palette-form-missing` | UIT-05 |
| UI-b3-04 | S2 | Library and object lists truncate names with no recovery | `scene_table.rs:1082` `edit-symbol-copy` | UIT-05 |
| UI-b3-20 | S2 | Truncated values are the norm, not the exception | `scene_table.rs:1192` `update-symbol-fields` | UIT-05 |
| UI-b3-50 | S2 | Project creation: destination path truncated twice, Create floats away from the form | `scene_table.rs:1409` `manager-error` | UIT-06 |
| UI-b4-05 | S2 | Text truncates everywhere with no tooltip or wrap | `scene_table.rs:1456` `sheet-chooser-many` | UIT-05 |
| UI-b4-33 | S2 | Gerber export/print panels truncate every filename | `scene_table.rs:1744` `gerber-export` | UIT-05 |
| UI-b5-16 | S3 | Helper-application fields are empty boxes with no placeholder, browse button, or current value | `scene_table.rs:1853` `preferences` | UIT-06 |
| UI-b5-46 | S2 | Library tables present 224 stock rows as editable fields, truncate path/description, and leak this machine's absolute paths | `scene_table.rs:1908` `symbol-libraries` | UIT-06 |
| UI-b5-46x | S3 | (extends UI-b5-46) Configure Paths edits a table the note says the system overrides anyway | `scene_table.rs:1918` `configure-paths` | UIT-06 |
| UI-b5-56 | S3 | Board Statistics: report path is a clipped absolute-path field with no picker; preview numbers are ragged | `scene_table.rs:1936` `board-statistics` | UIT-06 |
| UI-b6-15 | S3 | Viewer list columns truncate names with no tooltip cue and inconsistent counts column | `scene_table.rs:1985` `footprint-viewer` | UIT-05 |
| UI-b6-17 | S2 | Symbol viewer: title is a raw filesystem path; preview labels overlap the symbol | `scene_table.rs:1988` `symbol-viewer` | UIT-06 |
| UI-b6-19 | S3 | Assign Footprints filter line is truncated mid-count and explains keywords with raw glob syntax | `scene_table.rs:1991` `footprint-assignment` | UIT-05 |
| UI-b6-21 | S3 | Equivalence files panel: paths truncated, Up/Down state unclear, danger buttons beside list actions | `scene_table.rs:1993` `footprint-assignment-equ` | UIT-05 |
| UI-b6-31 | S3 | Missing-library error line is good, but the path field accepts a Windows path on macOS with no Browse… | `scene_table.rs:2015` `simulator-missing` | UIT-06 |
| UI-b6-44 | S2 | Plot/Print/BOM/Import dialogs: absolute typed paths, no Browse…, Esc chip + Enter chip in the primary button | `scene_table.rs:2046` `plot-schematic` | UIT-06 |
| UI-b6-58 | S2 | Export Networklist: three formats, one dialog, plugin path is a typed fake path with no picker | `scene_table.rs:2079` `export-netlist` | UIT-06 |
| UI-b7-19 | S2 | Truncation everywhere, with nothing on hover promised | `scene_table.rs:2198` `footprint-open` | UIT-05 |

### Screens this package must lift

| Scene | Grade | Rank in the fifty worst | What the screen is for | Other packages that lift it |
| --- | --- | --- | --- | --- |
| `gerber-print` | C | 9 | Print Gerber layers | - |
| `footprint-context-menu` | C | 10 | choose footprint context action | U2h |
| `plugin-fab-written` | D | 28 | Write fab output | U4n |
| `plugin-panel-written` | D | 30 | Write panel output | U4n |
| `symbol-export-view` | C | 35 | Export symbol view PNG | U3c, U4b |
| `sheet-chooser` | B | 44 | Place a symbol from a library | U1a |

## How the code works today

- Truncation today. `grep -rn` for `.truncate()`, `.truncate_middle()` and `.truncate_head()` in `crates/app/src` counts 283 sites (270 of them `.truncate()`); `help_when_truncated` appears 32 times; `.help(` 385. Rune already has the three modes (`vendor/rune/src/el/text.rs:306 truncate`, `:320 truncate_middle`, `truncate_head`) and the tooltip that appears only when the text is cut (`el/help.rs:38`). The audit's "276 calls in 112 files" matches within a few; its "no shared helper" is right for the app (each site chooses alone and at most 32 of 283 attach the tooltip); the fix is a thin helper plus a check, not a Rune change.
- Paths today. `grep -rl FileDialogOptions crates/app/src` finds 36 files that open the system picker (the audit says "one use at `library_tables/view.rs:5`", which does not hold). The plot, print and export dialogs have no Browse button: `shell/palette/form_export.rs:580 output_field` draws a text field and a hint only. There is no home-folder helper anywhere in the app or the engine (`grep -rn "home_dir\|HOME" crates/app/src` finds environment reads for KiCad paths only), so every absolute path is shown whole, for example `/Users/<name>/...` in titles of `manager-error`, `manager-template`, `draw-import-browse`, `microwave-polygon-file`.
- Theme budgets. `xtask/src/theme_scan.rs` already has counted-and-shrinking budgets (`dialog_faults`, `button_faults`, `ellipsis_faults`); `cargo xtask theme-check` is a merge-gate check. This package adds two budgets of the same kind: `bare_truncate` (a `.truncate()` without a tooltip) and `path_text` (a path built into a label).

## Work, in order

1. **`cut`.** Add `pub fn cut(label: El, text: &str, how: Cut) -> El` with `enum Cut { Tail, Middle, Head }` in `shell/chrome.rs`. It applies the Rune truncation and `help_when_truncated(text)`. No other option: wrap is the default of `text(..).wrap()` and needs no helper.
2. **Home folder.** Add `shell/home.rs` with `shown(path: &Path) -> String`: `~/rest` when the path is under `std::env::var_os("HOME")` (or `USERPROFILE` on the PC), else the path. It is a display function; the stored value stays absolute. No dependency.
3. **`path_field`.** Signature `path_field(c, key, value: &str, kind: PathKind, set: Msg) -> El` with `PathKind::{File(ext_list), Folder, Save(name)}`. It draws the text field (editable; the user can still type), the `~` form when not focused, the Browse button with `FileDialogOptions` for its kind, a message line from the existing path checks (`Path::exists`, parent writable). Read the three existing users first (`library_tables/view.rs:5`, `shell/datasheet.rs`, `sim_model_dialog/view.rs`) and take their picker call as the reference.
4. **Migrate the output fields.** `form_export.rs:580 output_field` calls `path_field`: this gives Browse to every plot, print, export and report dialog at once. Then `gerbview/print.rs`, `bom_dialog/view.rs`, `destination_dialog/`, `project_manager/new.rs` (the project folder), `library_tables/view.rs`.
5. **Titles and toasts.** Search `title(`, `toast(` and `format!("{}", path` in the files of step 4 and in `shell/plugins/panel.rs`, `shell/checks/edit.rs`: a path in a title becomes the file name only, the folder goes in a subline using `shown`.
6. **Check.** Extend `xtask/src/theme_scan.rs` with `bare_truncate` (count `.truncate()` and `.truncate_middle()` not followed within the same statement by `cut(` or `help_when_truncated`): the budget starts at today's count (251, to be recounted) and U2i brings it to 0; and `path_text` (a `Path::display()` or `.to_string_lossy()` inside `text(` outside `shown(`). Budgets shrink only, as the file states.

## Proof

- Mutation check for the helper: remove the `help_when_truncated` call in `cut`; the unit test that renders a 40-character name in a 60 pt box and asks the element tree for a tooltip (`--tree out.json` shows `help`) fails; restore it. This is the one test of the package (it checks a contract that no gate reaches).
- Mutation check for `shown`: a hand-computed table of five paths (`/Users/a/b`, `/Users/a`, `/Users/ab/x` with HOME `/Users/a`, a path equal to HOME, an empty HOME) against the function; break the prefix test (`starts_with` to `contains`) and see the third row fail.
- Pictures to open before and after: `manager-error`, `manager-template`, `draw-import-browse`, `microwave-polygon-file`, `plot`, `gerber-print`, `bom-dialog`, `footprint-3d-models`, `select-3d-model`, `agent-bar-empty`. The reviewer must see: a Browse button in each export dialog; no `/Users/...` in any title; a tooltip with the full text in `--tree` for every cut line of those scenes; a message when the output folder does not exist.
- `cargo xtask theme-check` prints `bare_truncate` and `path_text` with their budgets; the numbers go in the report.

## Out of scope

- Cutting the other 250 sites: U2i (a plain sweep once this package is merged).
- Escaped net names (U2f), numbers (U2f), disabled reasons (U2b).
- The native picker on the PC and the headless runner: the picker is not drawn by the scene runner; the Browse button is drawn and its click is not driven.

## Owner decisions

1. Home form in the field: `~/x` or the full path? Recommendation: `~/x` when not focused, full path when focused and on hover. A user who works across several users or a shared machine sees the real path as soon as they click.

## Dropped

_None._
