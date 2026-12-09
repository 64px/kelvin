# S1c App save paths: changes on disk, Save As, symbol save, Revert

| | |
| --- | --- |
| Track | Safety of the user's work |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group S-1 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5. It wires the engine's disk check into the window's save and dialog flow and changes what Save As does to the open document. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group S-1 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: orchestrator |
| Size | M, about 700 changed lines (disk-change dialog and poll 250, schematic Save As 200, symbol save 40, Revert 60, tests and scene 150) |
| Depends on | S1a (needs `Engine::disk_changes`, `accept_disk_changes`, `SaveError::changed_on_disk`), S1b (shares `shell/saving.rs`) |
| Blocks | S1e (shares `crates/app/src/shell/mod.rs`) |
| Owns | `crates/app/src/shell/saving.rs`, `crates/app/src/shell/board_save.rs`, `crates/app/src/shell/workspace/shared.rs`, `crates/app/src/shell/workspace/mod.rs` (`poll` hook only), `crates/app/src/symbol_editor/mod.rs` (`save_symbol_to_schematic`), `crates/app/src/shell/mod.rs` (`revert`, the `revert_armed` field and its reset in `run_unflashed`), `crates/app/src/shell/select_actions_tests.rs` (the Revert test) |
| Shares | `crates/app/src/shell/saving.rs`: after S1b. `crates/app/src/shell/mod.rs`: before S1e (which edits `setup`). `crates/app/src/shell/workspace/mod.rs`: S1e edits `ask_next`, S2b edits `why_busy`; this package edits `poll` only. |

## Outcome

- If another program rewrites or deletes `board.kicad_pcb`, a sheet or the project file while Kelvin has it open, the window says so within about two seconds ("<file> changed on disk", from another program) and offers Reload or Keep this copy. A save that meets such a change shows the same question instead of an error toast or a silent overwrite.
- "Keep this copy" means the next save writes over the outside change, once, with the user's say.
- "Save As" and "Save a Copy" in the schematic view behave as in the board view and as in KiCad: Save As moves the open document to the new file (tab title, `Cmd+S` target); Save a Copy leaves it where it is.
- The symbol editor's "Save to schematic" says "Saved" only when the schematic and its library copy were written, and names the problem otherwise.
- File > Revert always asks in a dialog; no sequence of presses or pauses discards unsaved work without an answer.

## Findings covered

| Id | Sev | One line | Anchor in the live tree |
| --- | --- | --- | --- |
| SHELL-18 | S2 | External changes to project files are never noticed; Save overwrites them | `crates/app/src/shell/workspace/shared.rs` (`ChangedElsewhere`, `spread`, `ask`, `holds_back_save`: only other tabs of this process); `crates/app/src/shell/saving.rs:99 save_without_waiting`; engine guard from S1a |
| SHELL-14 | S2 | Schematic "Save As" writes a copy and keeps editing the old file | `crates/app/src/shell/board_save.rs:24 take_save_board` (the closure calls `s.save_schematic_to(&path)` and ignores `copy`), `:53 save_schematic_to`, versus `:64 save_board_to` and `:101 write_board_to` |
| DLG-09 | S2 | Symbol editor reports "Saved" when the library copy was not written | `crates/app/src/symbol_editor/mod.rs:205 save_symbol_to_schematic` (`copy_saved` is `None` and falls into the success arm) |
| PANEL-03 | S1 | Revert stays "armed" for ever; a stray second press discards unsaved work | `crates/app/src/shell/mod.rs:1923 revert` (`std::mem::replace(&mut self.revert_armed, true)`), `:2004 run_unflashed` resets only on another `Action` |

Re-anchoring: all four hold in the live tree. Two details differ from the audit. First, `shared.rs` already has the whole Reload / Keep dialog (`ask`, `reload`, `save_before_reload`, `forget`); SHELL-18 needs a second source for its list, not a new dialog. Second, `confirm::confirm_revert` (`shell/confirm.rs:382`) already exists with KiCad's wording and button names and is called only from a scene (`confirm.rs:852`); PANEL-03 is a wiring fix.

## How the code works today

**Disk changes.** `Workspace.tabs: Vec<Tab>` can be empty in a one-tab window (`workspace/mod.rs:56 ensure_first` creates the first `Tab` on demand). A `Tab` carries `changed: Vec<ChangedElsewhere { file, by }>` and `quiet: bool`. `shared::spread` (run from `workspace::poll`) fills other tabs' `changed` when this tab saved a file they hold. `shared::ask` (`:147`) builds the dialog from `tab.changed`: title "<file> changed in another tab", buttons Reload (`Reply::Yes`) and "Keep this copy" (`Reply::No`); Reload runs `before_dropping_the_project("reloading", save_before_reload, reload)` and `reload` is `project_manager::open_in_place(s, file, true)`. `holds_back_save` makes `save_without_waiting` return early when a changed file is also unsaved here.

**Save.** `save_without_waiting` (`saving.rs`) calls `engine.save_board_later(editor)` and turns an `Err` into `toast_save_failed(&error.to_string())`. After S1a that `Err` can be a `SaveError` for which `changed_on_disk()` is `Some(files)`; `save_board_later` has already re-marked the documents unsaved (`save.rs:~120`), so nothing is lost.

**Save As.** `take_save_board` opens the file dialog; for the schematic view the callback calls `save_schematic_to(&path)` which calls `Engine::save_schematic_copy` (`crates/engine/src/core/sch_save_as.rs:20`: writes the root sheet, every other sheet with a rewritten destination, and `write_project_copy`) and toasts "Saved a copy". For the board `write_board_to` writes the copy and, unless `copy`, calls `open_in_place(project)` or `switch_project(Some(board))` and `keep_view = Some(View::Board)`. `switch_project` replaces the whole `State` (`shell/mod.rs:3696`).

**Revert.** `revert()` toasts "Run Revert again to confirm" and sets `revert_armed`; a second call reloads.

## Work, in order

1. **Feed external changes into the existing dialog (SHELL-18).**
   - In `shared.rs` add `pub(super) fn external(s: &mut State, files: &[PathBuf])`: call `s.workspace.ensure_first()` (make it `pub(super)`), canonicalise with the existing `canonical()`, and push `ChangedElsewhere { file, by: "another program".into() }` into the active tab's `changed` when not already there, clearing `quiet` as `spread` does. The dialog text then reads "another program saved board.kicad_pcb, which this tab also holds"; check the three message strings in `ask` (`:165-172`) read well with that `by` and change only what does not ("saved" is true for a rewrite; for a deleted file the engine's stamp is `None`: use `by = "another program"` and add a one-line variant "removed" only if the sentence is wrong, keep it to the minimum).
   - Trap: with exactly one tab the window must look as with none. W1A deletes `workspace/tab_strip.rs` (the project menu under the title replaces it and lists `workspace::tabs(s)`, which returns one entry when `tabs.len() < 2`, `workspace/mod.rs:146`); read that condition, and if creating the first `Tab` would add a second row to the project menu or change the chevron dot, instead keep the list in a new `State` field `external_changes: Vec<ChangedElsewhere>` (a `Tab` field in `classified!`; box it if `stack_tests.rs` `State` size limit of 28,864 bytes trips) and make `ask` read both lists. Add a test that a one-tab window shows one project row and no chevron dot after a disk change.
   - `Reply::No` ("Keep this copy") for a change whose `by` is "another program" must call `engine.accept_disk_changes()` (S1a) so the guard stops refusing; for a change from another tab keep today's behaviour. Reload for an external change is the existing `reload`. Both go through the existing `quiet`/`forget` flow.
   - Poll: in `workspace::poll` (`workspace/mod.rs:406`, called every frame from `shell/mod.rs:3085`) every 2 seconds of `now` when `matches!(s.opening, Opening::Ready)`, no dialog is open, no engine command runs (`s.away.is_none()`), and no save is in flight (`s.saving.is_none()`), call `engine.disk_changes()` and `shared::external`. A stat of at most a dozen files per two seconds; do not read files. Do not poll in headless runs (`rune::is_headless()`), so snapshots stay still.
   - Save: in `save_without_waiting`'s `Err(error)` arm, when `error.changed_on_disk()` is `Some(files)` call `shared::external(self, files)` followed by `shared::ask(self)` and return `false`; other errors keep `toast_save_failed`. `save_beside_the_board` and `save_all` (library saves) get the same arm.
   - Reason for the poll plus the guard: the guard (engine) is the safety, the poll is courtesy so the user learns before pressing Save. Rune gives no focus event in this tree (searched `shell/mod.rs`), so time is the trigger.
   - What stays: the in-process tab protocol (`holds_back_save`, `spread`) is unchanged.

2. **Schematic Save As (SHELL-14).** In `take_save_board` pass `copy` through: `s.save_schematic_to(&path, copy)`. In `board_save.rs`:
   - `copy == true`: today's body, unchanged.
   - `copy == false`: run `self.finish_saving()`; if the board (or a library) has unsaved edits, ask the same question the board path asks, with the mirror of `save_beside_the_board`: save everything except the screens first. Add `Engine::save_all_but_schematic` next to `save_all_but_board` in `crates/engine/src/core/board_save_as.rs` (same shape: remove the `DocId::Screen(_)` entries from `modified`, `save()`, mark them again). Then `engine.save_schematic_copy(path)`; if its `kept` list is not empty do not switch: toast the reasons with `warn_of_kept_sheets` and leave the window as it is (the copy is incomplete). Otherwise `self.keep_view = Some(View::Schematic)` and open the new document: `project_manager::open_in_place(self, project, false)` when `written` holds a `.kicad_pro`, else `self.switch_project(Some(root_sheet))`; toast "Saved" with the new root's path. Trap: `switch_project` drops the old `State` including unsaved schematic edits; that is correct here because they were just written into the copy (the same reasoning as the board path); the old files and their autosave copies stay as the last saved state. Read `leaving::before_dropping_the_project` (`leaving.rs:120`) and reuse it as `save_board_to` does for the "unsaved beside" branch; do not invent a second prompt.
   - KiCad reference: `eeschema/files-io.cpp` `SCH_EDIT_FRAME::SaveProject( aSaveAs )` (the port line of `board_save.rs` names it): after Save As the frame's schematic file name is the new one.

3. **Symbol save result (DLG-09).** In `save_symbol_to_schematic` match all three outcomes of `copy_saved`: `Some(Ok(files))` toasts "Saved" as now; `Some(Err(error))` unchanged; `None` toasts "Not saved" with "The schematic's library copy is not loaded; reload the project and try again." and does not call `rebuild_symbol` with the edit cleared. Note `Ok(files)` with an empty list means the copy equals its file, which is a success: keep the detail text `"The schematic equals the symbol."` for it as today. Confirm by reading what `rebuild_symbol(false)` does to `symbol_editor.edited` so the `None` arm leaves `edited` set.

4. **Revert (PANEL-03).** Replace the armed toast with `confirm::confirm_revert(self, &format!("Revert \"{name}\" to the last saved state?"), |s, ok| ...)` where the callback runs the existing body (`keep_view`, `reopen()`, the "Reverted" toast) only when `ok`. `name` is the file name of the opened file (`workspace::opened_file`). Delete `revert_armed` from `State`, from `State::blank` (`shell/mod.rs:662` field, `:963` init) and from `run_unflashed` (`:2004`); a dialog needs no arming. Update `select_actions_tests.rs:114-116` (it asserts the arming) to the new behaviour. Reason: the existing dialog is what every other destructive action uses and the design bar says a one-way action names the object and the consequence. What stays: Revert with nothing unsaved still toasts "Nothing to revert".

## Proof

For each finding: reproduce before, repeat after.

| Finding | Reproduction | Expected after |
| --- | --- | --- |
| SHELL-18 | Open a copy of `pic_programmer` (scene run or the Mac mini window, not this MacBook's screen), `touch` and append a track to the `.kicad_pcb` from a second `Engine` in a test, wait 2 s of `now`, edit, Save. Before: file overwritten, no prompt. | Dialog names `pic_programmer.kicad_pcb`; Reload loads the other change; Keep this copy then Save writes the user's version. Unit test drives `workspace::poll` with a fake `now`. |
| SHELL-14 | Schematic view, Save As to `x.kicad_sch` (test calls `save_schematic_to(path, false)`). Before: tab title unchanged, `Cmd+S` writes the old file. | Window shows `x`; old file unchanged on disk; `save()` writes `x.kicad_sch`. |
| DLG-09 | Remove the `SCHEMATIC_COPY` library from the design, call `save_symbol_to_schematic`. Before: "Saved" toast. | "Not saved" toast; `symbol_editor.edited` still true. |
| PANEL-03 | `s.run(Action::Revert)`, advance `ui.now` by 10 s, `s.run(Action::Revert)`. Before: project reloaded. | The dialog is open; the project holds its changes until `Reply::Ok`. |

New tests (kind, and each seen failing with the named line broken):
- `an_outside_change_to_the_board_is_offered_for_reload_and_blocks_a_silent_overwrite` (`shell/workspace/shared_tests.rs` or `saving.rs` tests): guards a contract, the user's files.
- `keep_this_copy_lets_the_next_save_write_once`: guards a contract.
- `schematic_save_as_switches_the_open_document_and_save_a_copy_does_not`: pins SHELL-14.
- `a_symbol_saved_without_its_library_copy_is_not_reported_saved`: pins DLG-09.
- `revert_never_discards_without_the_dialog_answer`: pins PANEL-03 (replaces the arming test; delete the old one).

Scenes to render with `--snap` for the design bar (judge by eye, name them in the report): the existing `confirm.rs:852` scene `revert`, plus a new scene `disk-changed` showing the dialog with `by` = "another program" (add it beside `scene(s, kind)` at `confirm.rs:846`). The reviewer must see: the file name in the title, the consequence sentence for the unsaved case, "Reload" and "Keep this copy" as the only buttons, no purple or blue wash, focus ring on the default button (Reload when the tab is clean, Keep this copy when it is dirty, as `ask` does today).

## Out of scope

- The engine check itself and the lock: S1a. Quit, close and cancel flows, settings writes: S1e. The in-memory recovery after a panic: S2a.
- A real file watcher. Not added.
- Library files changed outside (stamps exist only after a library is first written): not checked here.
- The "Open Anyway" lock dialog text: unchanged.

## Owner decisions

None. Default taken: poll every 2 s, no watcher; Save As in the schematic view switches documents (KiCad parity).

## Dropped

None. Not verified: the visible-tab-strip condition for a single tab (step 1 trap), the exact `Reply` values the revert dialog hands back through `confirm_revert` (`Reply::Ok` is used there, `confirm.rs:386`), and whether `save_all` (library saves) shows its own failure toast in a way that conflicts with the new arm.
