# U3c Engine words out of the labels, and errors that say what to do

| | |
| --- | --- |
| Track | Screens |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group U-2 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5 builds the name layer and the error presenter and migrates the first four sites; Ember 1.1 migrates the other sites from the table below. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group U-2 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 (opens the pictures) |
| Size | M, about 650 changed lines (names 150, presenter 150, 14 sites 250, glossary rows 40, tests 60) |
| Depends on | W4A, W4B, U3a, U0f |
| Blocks | U3b (glossary), U4g, U4l, U4m, U4n (they call the presenter) |
| Owns | `crates/app/src/shell/names.rs` (new: display names), `shell/explain.rs` (new: the presenter), `shell/palette/form.rs:1725` (the "Engine command" header tag), `shell/agent.rs` (proposal text), `project_manager/jobset.rs` and `jobset_options.rs`, `advanced_config_dialog/view.rs`, the padstack and stackup tables (`setup/`, `pad_table/`), `shell/words.rs` (reads only) |
| Shares | `shell/words.rs` and the toast call sites with W4A and W4B (they own the feedback table and the call sites; this package supplies the text and the recovery action, and goes after both). `viewer3d/studio.rs:444` with U4h. |

## Outcome

- No label, title, table cell or proposal shows an engine id, a command name, a UUID, a snake_case key or a layer code: they show the board's own layer names, KiCad's names for item kinds, and descriptions of jobs and keys.
- An error that reaches the user has a cause in the user's words, a next step (a button where there is one), and the raw text behind "Details" and in the log. The error toasts of the 3D capture, the clone, the jobset log, the plugin panel, the Gerber page and the database settings use it.

## Findings covered

| Id | Sev | Finding | Scene anchor | Theme |
| --- | --- | --- | --- | --- |
| UI-b1-11 | S2 | Import Netlist shows raw UUIDs and a confusing double action | `scene_table.rs:362` `import-netlist` | UIT-09 |
| UI-b1-30 | S1 | Agent proposals print raw engine calls and UUIDs, and duplicate Accept/Reject | `scene_table.rs:580` `proposal` | UIT-09 |
| UI-b1-58 | S2 | Engine-command forms expose raw ids, six-decimal coordinates and truncated help | `scene_table.rs:706` `draw-textbox-form` | UIT-09 |
| UI-b3-31 | S2 | Padstack tables use raw layer codes and clipped headers | `scene_table.rs:1264` `pad-padstack` | UIT-09 |
| UI-b3-46 | S2 | Jobset screens print engine identifiers and clip their own lists | `scene_table.rs:1400` `manager-jobset` | UIT-09 |
| UI-b3-48 | S2 | Errors leak raw engine/git text with no next step | `scene_table.rs:1418` `manager-clone-error` | UIT-29 |
| UI-b4-15 | S2 | Internal vocabulary leaks onto screens | `scene_table.rs:1495` `class-label-form` | UIT-09 |
| UI-b4-28 | S1 | Studio capture error leaks full path and OS error verbatim | `scene_table.rs:1615` `3d-capture` | UIT-29 |
| UI-b5-51 | S2 | Advanced Configuration editor: raw keys, centred booleans, clipped rows, and no Cancel button | `scene_table.rs:1920` `edit-advanced-config` | UIT-09 |
| UI-b7-23 | S2 | Engine ids, wrong spelling and broken grammar reach the screen | `scene_table.rs:2169` `vcs-error` | UIT-09 |

### Screens this package must lift

| Scene | Grade | Rank in the fifty worst | What the screen is for | Other packages that lift it |
| --- | --- | --- | --- | --- |
| `import-netlist` | C | 13 | Import netlist and apply changes | U1a |
| `symbol-export-view` | C | 35 | Export symbol view PNG | U2a, U4b |
| `agent-bar` | C | 48 | Ask agent to check or change design | W3A |
| `agent-bar-waiting` | C | 49 | Review proposal while agent works | W3A |
| `vcs-error` | D | - | Recover from Git error | U0b |

## How the code works today

- The only presenter today: `shell/words.rs` (`command_error` 113, `refusal` 133, `field_note` 137, `io_reason` 144, `save_failure` 164): it turns an engine `CommandError` into a sentence, strips UUIDs and engine names (`is_uuid` 173, `is_engine_name` 177, `clean` 209) and logs the raw text (`eprintln!("kelvin: {command} refused: {error}")`). Other errors are built at the call site from `err.to_string()`: `viewer3d/studio.rs:444` passes the OS message to `toast`; the BOM run (`bom_dialog/`), the clone (`project_manager/repository.rs`), the plugin host and `gerbview/` reload do the same.
- Display names. The layer display name exists in the board (the Layers panel and plots use it, and `preferences/layer_names.rs` edits the names), but the padstack, stackup and jobset layer pickers print the code (`F.Cu` style ids and `F.SilkS` forms: UI-b3-31, UI-b3-46). The "Engine command" text is at `shell/palette/form.rs:1725` as a header tag, and as the palette meta `ENGINE_META` (`shell/palette.rs:34`); the glossary keeps the palette tag on purpose ("ranks below every human command").
- Proposals. `shell/agent.rs` builds the proposal text from the engine call (command and arguments); the Accept/Reject buttons appear twice (agent bar and ghost). Jobs. `project_manager/jobset.rs` shows `kind` ids of the job entries (`OptionField { key, label: label("description"), kind: kind_of(..) }`), and `advanced_config_dialog/view.rs` shows the config keys as written in the file.

## Work, in order

1. **`names.rs`.** `layer_name(&Board, LayerId) -> String` (calls the same function as the Layers panel), `item_kind(&str) -> &'static str` (a `match` over the kinds that appear in forms and proposals (the executor lists them with `grep` of the form and proposal builders): label kinds "Local label", "Global label", "Hierarchical label", "Netclass flag"; wires, buses, junctions; tracks, vias, pads, zones), `job_title(&str) -> &'static str` for the jobset kinds, `key_title(&str) -> Cow<str>` for the advanced config keys (a table for the keys that the dialog lists, unknown keys fall back to the key as written, in the "Details" style). A function that has no row returns the input and the check in step 6 lists it.
2. **Palette forms.** Remove the `text("Engine command")` tag at `form.rs:1725`; the header shows the command's human title only; the palette's meta tag stays per the glossary (owner decision below).
3. **Proposals.** Build the sentence from `item_kind` and the references (`Names::reference`, `words.rs:60`): "Move U2 3.00 mm right"; one Accept/Reject pair (the agent bar's; the ghost only draws).
4. **`explain.rs`.** `pub struct Explained { title: String, cause: String, next: Option<(String, Msg)>, details: String }` and `pub fn explain(kind: ErrorKind, raw: &str, path: Option<&Path>) -> Explained` where `ErrorKind` is a short list: `CannotWrite`, `CannotRead`, `Missing`, `Network`, `Plugin`, `Driver`, `Engine` (the last delegates to `words::command_error`). It uses `io_reason` for OS errors, shows the file name and not the path, logs the raw text with `eprintln!`, and returns the recovery label ("Choose folder…", "Retry", "Open board", "Disable plugin"). W4A's `feedback.rs` routes the result (an error stays until dismissed); the presenter does not call `toast` itself.
5. **Sites** (the 10 findings of this package, plus UI-b0-08, UI-b4-31, UI-b5-41, UI-b5-52 and UI-b5-57, which are owned by U4g, U4l, U4m and U4n and call the presenter): `viewer3d/studio.rs:444` (3d-capture), `project_manager/repository.rs` (clone), `project_manager/jobset.rs` (log; layer and kind names), `shell/plugins/panel.rs` (U4n), `gerbview/` reload (U4g), `database_settings/` (U4n), `preferences/plugin_status.rs` (U4l), `bom_dialog/` (U4m), `shell/netlist.rs`, `shell/board_outputs.rs`. Each site becomes `explain(...)`; the title is the glossary's "Not done" or "Not saved".
6. **Check.** A scan in `words` (U3b): a `.to_string()` or `{err}` of an `io::Error` or `CommandError` as an argument of `toast(` or `text(`; allow list generated, shrinks.
7. **Layer names in tables.** `pad_table`, the stackup page and the jobset layer lists call `layer_name`; headers get tooltips; "Locked" for the lock column (UI-b3-31).
8. **Advanced Configuration** (UI-b5-51): one-line description and type hint per key from `key_title`'s table; Cancel is in the footer through U1b's migration, values left-aligned.

## Proof

- Tests (contracts): `explain(CannotWrite, "Permission denied (os error 13)", Some("/Users/a/x/p-studio.png"))` has the file name `p-studio.png` in `cause`, not `/Users`, and `details` holds the raw text; `item_kind` returns the four label names for the four engine kinds (hand-written). Mutation: return the path in `cause`; the first test fails.
- Pictures: `proposal`, `agent-ghost`, `import-netlist`, `draw-textbox-form`, `long-command-form`, `pad-padstack`, `via-padstack`, `board-setup-stackup`, `manager-jobset`, `manager-jobset-plot`, `manager-clone-error`, `manager-jobset-log`, `3d-capture`, `class-label-form`, `gerber-export-pick`, `gerber-menu`, `3d-menu`, `edit-advanced-config`, `vcs-error`, `symbol-broken`. The reviewer reads each for engine words: none; each error has a cause and a next step.
- `cargo xtask words`: no new entry in the allow list; fewer by the migrated sites.
- Judged against `docs/design-bar.md` section 8 (U0f) where a picture shows the words: the orchestrator opens the scenes listed above; target A.

## Out of scope

- Where an error appears (toast, banner, inline): W4A's table. The panels that show errors (plugin panel layout, database settings fields): U4n, U4l.
- Translating the engine's own refusal texts: U3e does the sentences, `words.rs` stays the translator.
- The palette meta tag "Engine command": stays (glossary).

## Owner decisions

1. Keep the palette's "Engine · …" tag, drop the "Engine command" header in forms? Recommendation: yes. The tag ranks agent-only commands below human ones in the palette (the glossary's reason); inside a form it only names the machinery.

## Dropped

_None._
