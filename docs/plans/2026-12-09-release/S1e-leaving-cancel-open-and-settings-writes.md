# S1e Leaving a project, cancelling an open, and settings writes

| | |
| --- | --- |
| Track | Safety of the user's work |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group S-1 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5. The quit and close flow, the recovery copy and the shared `kelvin.json` writer are shared mechanisms; a wrong order here loses work after a crash. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group S-1 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: orchestrator |
| Size | L, about 900 changed lines (quit flow 150, cancel open 80, view settings on close 120, preferences, paths and calculator writes 250, `kelvin.json` writer 200, helper launches 60, tests 200) |
| Depends on | S1a (`project_manager::claim`), S1c (`shell/mod.rs`, `saving.rs`) |
| Blocks | S2b (shares `shell/workspace/mod.rs`) |
| Owns | `crates/app/src/shell/leaving.rs`, `crates/app/src/shell/workspace/mod.rs` (`ask_next`, `left`), `crates/app/src/autosave.rs` (`open_project`), `crates/app/src/project_manager/mod.rs` (`open_in_place`, `close_current` callers), `crates/app/src/shell/stage.rs` (one string), `crates/app/src/shell/layers_panel/appearance.rs`, `crates/app/src/preferences/*.rs`, `crates/app/src/configure_paths/mod.rs`, `crates/app/src/calculator/mod.rs`, `crates/app/src/kelvin_json.rs` (new), `crates/app/src/update_notice.rs`, `crates/app/src/support.rs`, `crates/app/src/viewer3d/studio.rs`, `crates/app/src/viewer3d/parts.rs`, `crates/app/src/preferences/adapter.rs`, `crates/app/src/preferences/appearance.rs`, `crates/app/src/preferences/wires.rs`, `crates/app/src/shell/mod.rs` (`init` and `setup` only), `crates/app/src/main.rs` (module line) |
| Shares | `crates/app/src/shell/mod.rs`: after S1c. `crates/app/src/project_manager/mod.rs`: after S1a. `crates/app/src/shell/workspace/mod.rs`: before S2b. |

## Outcome

- Quit with two unsaved tabs: "Discard" on tab A then "Cancel" on tab B leaves A exactly as it was, with its recovery copy still on disk and autosave still running. Recovery copies are removed only when the quit goes ahead.
- Opening project B from the project manager and answering "Cancel Open" in the auto-save recovery dialog ends on the welcome screen, with no lock held on B and no "start Kelvin from the command line" text anywhere.
- Hiding layers, changing the active layer, opacity, hidden nets, contrast mode or net colour mode, then closing the window, the tab or the project, writes `<project>.kicad_prl`; the next open shows the same view. A project that was only looked at and has default view settings gets no new `.kicad_prl`.
- Preferences, Configure Paths and the PCB calculator tell the user when their settings could not be written. The Preferences and Configure Paths dialogs stay open with the values, naming the file and the cause. A rejected Python interpreter path is named.
- Opening the drawing sheet editor, the calculator or a Gerber set from the project manager does not count as an app start, does not check for updates and does not listen on the attach port. Two processes that save `kelvin.json` at once keep both changes.

## Findings covered

| Id | Sev | One line | Anchor in the live tree |
| --- | --- | --- | --- |
| SHELL-09 | S2 | A quit cancelled on a later tab has already deleted an earlier tab's recovery copy | `crates/app/src/shell/leaving.rs:121 before_dropping_the_project` (the `leave` closure runs `forget_work_beside_the_frame` and `close_autosave(false)` before `then`); `crates/app/src/shell/workspace/mod.rs:377 ask_next` (calls `before_leaving_the_project(move \|s\| ask_next(s, quit))`) |
| SHELL-15 | S2 | "Cancel Open" in the recovery dialog leaves no project and a command-line instruction | `crates/app/src/autosave.rs:601 open_project` (`if !cancelled { s.opening = open::spawn(...) }`), `crates/app/src/project_manager/mod.rs:300 open_in_place` (closes the old project first), `crates/app/src/shell/stage.rs:651` (`Opening::Empty` text) |
| PANEL-09 | S2 | Layer visibility, active layer, opacity and hidden nets are written only by Save | `crates/app/src/shell/saving.rs:99 save_without_waiting` is the only caller of `layers_panel::local_settings` (`layers_panel/appearance.rs:204`); `crates/app/src/shell/leaving.rs:87 left` and `workspace/mod.rs:396 left` never call it |
| DLG-01 | S1 | Preferences, Configure Paths and Calculator close and apply even when the settings write fails | `crates/app/src/preferences/mod.rs:698 preferences_ok` (eight `save_to_file(Some(&dir), false)` calls, result dropped), `crates/app/src/configure_paths/mod.rs:127 configure_paths_ok`, `crates/app/src/calculator/mod.rs:102 store`; `crates/engine/src/settings/json_settings.rs:296 save_to_file` is `try_save_to_file(..).unwrap_or(false)` |
| SHELL-20 | S3 | Helper processes count as app starts and race on `kelvin.json` | `crates/app/src/shell/mod.rs:972 setup` (`count_start_for_support`, `update_notice::start`, `attach::listen`), `crates/app/src/update_notice.rs:29 remember_in`; five more read-modify-write copies in `preferences/adapter.rs:54`, `preferences/appearance.rs:61`, `preferences/wires.rs:14`, `viewer3d/studio.rs:58`, `viewer3d/parts.rs:45` |

Re-anchoring: all five hold. Two details differ from the audit. SHELL-09: the final quit closure already removes every tab's recovery copy (`leaving::left` uses `keep = unsaved_work() && !leaving.discarded`, `workspace::left` uses `!tab.asked`), so the per-tab `close_autosave(false)` in `leave` is redundant for a quit and harmful when the quit is cancelled; the fix is to not run it in the quit path. SHELL-20: the helper processes also call `attach::listen` (`shell/mod.rs:975`), which prints "agents cannot attach on port" for each helper.

## How the code works today

**Quit.** `leaving::asked` calls `ask`, which calls `workspace::ask_before_quit(s, quit)`; that marks every tab `asked = false` and calls `ask_next`. For each tab with unsaved work `before_leaving_the_project(then)` runs `before_dropping_the_project("closing", save, then)`, which opens the unsaved-changes dialog and on Save, Discard or a clean tab runs `leave`:

```rust
let leave = move |s: &mut State| {
    s.forget_work_beside_the_frame();
    s.close_autosave(false);
    then(s);
};
```

`then` is `ask_next`, which may end in a refusal or a Cancel from a later tab. The same function serves project switches and reload, where closing the autosave is right.

**Open and Cancel.** `autosave::open_project` runs `check_autosave`; the dialog `check_autosave_files` calls `then(s, answer.reply == Reply::Cancel)`. `project_manager::open_in_place` has already run `close_current` (releases the old project's locks and history) and `claim` (takes the new project's locks) before `switch_project(Some(file))` replaced the whole `State` with `State::blank()` and queued `open_project`. A cancelled open therefore ends in a blank `State` whose `opening` is `Opening::Empty`.

**View settings.** `layers_panel::local_settings(engine, appearance, layers, active)` mutates `project.local_settings` and returns `Some((path, LocalSettings))` when the board view settings differ (or the file did not exist). Only `save_without_waiting` calls it. `Engine::settings_modified()` knows nothing of the view, so `unsaved_work()` is false after hiding a layer.

**Settings files.** `json_settings::try_save_to_file` returns `Result<bool, SettingsError>` (`Ok(false)` = nothing to write). `preferences_ok` takes the dialog (`self.preferences.take()`), writes up to eight files, then `apply_preferences`.

**`kelvin.json`.** Six modules each do `read` (lenient or strict), set one section and `atomic_file::write` the whole file. Two processes interleave and lose a section. The viewer3d ones refuse an unparseable file (test at `viewer3d/studio.rs:630`); the others replace it with defaults.

## Work, in order

1. **Quit flow (SHELL-09).** In `leaving.rs` split `before_dropping_the_project` into the part that asks (`ask_to_save(doing, save, leave)`) and two thin callers. `before_dropping_the_project` keeps today's `leave`. New `before_quitting_the_tab(then)` uses `leave = then` with no `forget_work_beside_the_frame` and no `close_autosave`. `workspace::ask_next` calls `before_quitting_the_tab`. Reason: every tab already gets its recovery copy removed by `leaving::left` and `workspace::left` when the quit goes ahead, and a running fill or check keeps `a_command_is_not_done` true so the quit waits for it. Verify that claim before editing: read `left` (`leaving.rs:87`), `workspace::left` (`workspace/mod.rs:396`) and `ask_before_quit`; the discard flag path `s.leaving.discarded = true` is set in the final closure (`leaving.rs:80`). What stays: project switch, new project, reload and tab close keep calling `before_dropping_the_project`.
   Trap: `Tab.asked` is set per tab before its dialog; a Cancel leaves `asked = true` on tabs that answered. `ask_before_quit` resets all flags at its start, so the next quit asks again. Add a test for exactly this (two Cancel rounds).

2. **Cancel Open (SHELL-15).** In `autosave::open_project` replace the `if !cancelled { ... }` with:
   ```rust
   if cancelled {
       crate::project_manager::close_current(s);
       crate::project_manager::launch(s);
   } else {
       s.opening = open::spawn(path, s.look(), waker);
   }
   ```
   `launch` (`project_manager/mod.rs:206`) loads templates and shows the welcome pane, as at app start without a project; `close_current` drops the locks that `open_in_place` took for B. Check by test that `s.manager.locks` is empty afterwards and `s.manager.shown` is true. Also change `stage.rs:651` text: title "No project is open", detail "Open one with {open}.", where `{open}` is the first cap of `Action::OpenProject` from the keymap (`s.keymap.caps(Action::OpenProject)` as `autosave.rs:468` does for Save). Clean-copy rule: no "kelvin-app path" in a GUI sentence.
   Trap: `open_project` is also the launch path with a project argument; the same branch fixes "launch with a project argument and Cancel". Test both entry points.

3. **View settings on close (PANEL-09).** Add `impl State { pub(crate) fn write_view_settings(&mut self) }` in `layers_panel/appearance.rs` (or `leaving.rs`): skip when `crate::dialogs::session_only()`; take `engine`, call `local_settings(engine, &self.appearance, &self.doc.layers, i32::from(self.doc.active_layer.0))`; on `Ok(Some((path, local)))` write with `atomic_file::write`; on any error `eprintln!` and a `toast` where a window still exists (not at quit). Decision on "no new file for an untouched project": `local_settings` returns `Some` whenever the file did not exist; add the rule that when `!existed` the result is used only if `saved != LocalSettings::new_default(&file_name).board()`; implement that inside `local_settings` as a new early return so `save_without_waiting` gets the same rule (that changes Save's behaviour for a project without `.kicad_prl`: it then writes none until the view differs; confirm with the existing test `save_local_error_keeps_board_modified` in `saving.rs` and adjust only if it relies on creation; if it does, keep creation on Save and apply the rule on close only).
   Call it: in `leaving::left` before `close_autosave`; in `workspace::left` for each parked tab (`parked.write_view_settings()`); in `before_dropping_the_project`'s `leave` before `close_autosave(false)` (project switch, tab close). Reason: KiCad writes the local settings when a frame closes (`SaveProjectLocalSettings` in the frame's close path); parity. Not on Discard: the view settings are not "changes" and KiCad writes them either way.
   What stays: layer colours already persist at once (`store_color`).

4. **Settings writes that fail (DLG-01).**
   - Add `Preferences::write_all(&mut self, dir) -> Vec<String>` that calls `try_save_to_file` for each touched file and returns `"{file}: {error}"` for each `Err`. `save_hotkeys` returns `bool`; change it to `Result<bool, String>` (the callers: `preferences_ok`, tests) so a failed `user.hotkeys` is reported too.
   - `preferences_ok`: do the file writes first; if the list is not empty, `self.preferences = Some(preferences)` (dialog stays open with the user's values) and toast "Preferences not saved" with the first file and cause and "Fix the folder or press Cancel"; return before `apply_preferences`, `interpreter_changed` and the keymap rebuild, which today run before or after the writes (move the `interpreter_changed` call after a successful write). The graphics adapter, appearance and wires writes keep their toasts; route them through step 6's writer.
   - The rejected interpreter (`preferences/mod.rs:707-714`): when `interpreter_valid` is false, keep the dialog open and toast "Python interpreter not changed: {path} is not a usable Python 3". Reason: closing while silently reverting a field is the bug.
   - `configure_paths_ok` (`configure_paths/mod.rs:127`): same pattern, same toast, dialog stays open when `common.try_save_to_file` fails.
   - Calculator `store()` (called on page change and each button): return `Result<(), String>`; `calc(s).store()` callers (`calculator/mod.rs:133,144,245`) toast "Calculator settings not saved" at most once per session (a `reported: bool` on `Calculator`).
   - Design-bar rule: the error names the file, the cause and one way out; do not put "Error" in the title.

5. **Helper launches (SHELL-20).** In `shell::init` (`mod.rs:690`) compute `helper = new_drawing_sheet || calculator.is_some() || gerbview::is_gerber_set(&paths)` from the values already computed there, store it in a `Window` field `helper_launch: bool` (check `classified!`; mind the `State` size test, `stack_tests.rs`, 28,864 bytes), and in `setup` skip `update_notice::start`, `count_start_for_support` and `attach::listen` when it is set. Test: `State` with the flag set leaves `kelvin.json` untouched.

6. **One writer for `kelvin.json` (SHELL-20).** New `crates/app/src/kelvin_json.rs`: `pub fn update(dir: &Path, change: impl FnOnce(&mut Value)) -> Result<(), String>`: `create_dir_all(dir)`; open `<dir>/kelvin.json.lock` and `File::lock()` (exclusive, released on drop); read `kelvin.json`; a missing file or an empty one is `{}`; an unparseable file or one that is not an object returns `Err("{path}: not valid JSON; Kelvin left it as it is")` without writing (this is the strict behaviour `viewer3d/studio.rs` and `parts.rs` already have, now shared); apply `change`; `atomic_file::write`. Also `pub fn read(dir) -> Value` (lenient, for reading at start). Replace the six read-modify-write bodies with calls: `update_notice::remember_in`, `adapter::save`, `appearance::store`, `wires::save`, `studio::save`, `parts::save`. Keep each function's public signature and error type (map the `String` to `io::Error::other` where the caller returns `io::Result`). Trap: the lock file is a new file in the user's settings folder; add it to what `protect_user_settings` or the `.gitignore` logic expects, if either lists files (search `protect_user_settings` (`shell/mod.rs:684`, engine `project::protect_user_settings`)). Trap: `File::lock` blocks; a dead process does not hold it (the OS releases it), so there is no stale-lock case.
   Behaviour change to state in the commit message: the lenient writers no longer overwrite an unparseable `kelvin.json` with defaults.

## Proof

| Finding | Reproduction before | After |
| --- | --- | --- |
| SHELL-09 | Two tabs with unsaved edits and an autosave file each (`autosave` test helpers: `finish_autosave_for_test`, `_autosave-*` files). `ask_before_quit`; answer Discard on A, Cancel on B. A's `_autosave-*` file is gone. | Still there; `autosave_tick` writes A again after an edit. |
| SHELL-15 | Scene `recovery` (`autosave.rs:687`) plus an open of another project: answer "Cancel Open". Before: stage shows "No project is open / Start Kelvin with a project: kelvin-app ...". | Welcome pane, `manager.locks` empty. |
| PANEL-09 | Hide `F.Silkscreen` and `F.CrtYd`, change the active layer, run the quit path, read `<project>.kicad_prl`: `visible_layers` unchanged. | Changed; reopen shows the layers hidden. A project opened and closed untouched gains no `.kicad_prl`. |
| DLG-01 | Point the settings dir at a read-only folder in a test, `preferences_ok()`. Before: `self.preferences` is `None`, no toast. | `self.preferences.is_some()`, toast names the file; after making the folder writable OK closes. Same for Configure Paths; Calculator toasts once. |
| SHELL-20 | Start the drawing sheet editor 6 times (tests call `init` with the flag); `support.opens` is 6. | stays 0; two threads calling `kelvin_json::update` with different sections keep both (100 rounds). |

New tests (kind; each seen failing with the named line broken):
- `a_quit_cancelled_on_a_later_tab_keeps_the_recovery_copy_of_an_earlier_discard` (`workspace` tests): pins SHELL-09.
- `cancel_open_ends_on_the_welcome_screen_with_no_lock_held` (`autosave/tests.rs`): pins SHELL-15.
- `closing_a_project_writes_the_layer_view` and `an_untouched_project_gets_no_local_settings_file`: pin PANEL-09; the second guards a contract (no stray files in user projects).
- `preferences_stay_open_when_a_settings_file_cannot_be_written`, same for paths: pins DLG-01.
- `concurrent_updates_of_kelvin_json_keep_every_section` (property over 100 interleavings with two threads) and `an_unparseable_kelvin_json_is_left_as_it_is`: guard a contract.
- `a_helper_launch_does_not_count_as_a_start`: pins SHELL-20.

Scenes to render with `--snap` (design bar; judge by eye): `welcome` after a cancelled open (new scene name `cancel-open`), `preferences` with the failure toast (new scene `preferences-not-saved`). The reviewer must see: the toast names the file and cause, the dialog is still open with the changed value visible, no wash or glow, copy without "Error" and without a command line.

## Out of scope

- The disk-change dialog and Save As: S1c. The panic dialog and recovery after a crash: S2a.
- The check that refuses opening a locked project: S1a.
- KNOWN-135 (backup failure at quit reaches stderr only): the window is gone; leave.
- A pre-existing bug seen in passing: `switch_project` replaces the `State` and drops `manager.locks` set just before it (`project_manager/mod.rs:300-310`); `hand_app_to` may hand the manager over, not verified; the executor of step 2 reads it and reports to the orchestrator, no fix here.

## Owner decisions

None. Defaults taken: view settings are written on close even after Discard (KiCad parity); a never-changed view creates no file; unparseable `kelvin.json` is never overwritten.

## Dropped

None. Not verified: that `leaving::left` is the only place where the final quit removes autosave copies for the active tab (step 1 says to read it first); that `LocalSettings::new_default(..).board()` exists under that name (`layers_panel/appearance.rs:211` uses `LocalSettings::new_default(&file_name)` and `local.board()`).
