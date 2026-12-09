# O1 Find and carry over the user's KiCad

| | |
| --- | --- |
| Track | First run |
| Executor | **Sonnet 5.5**: the lead of group O-L builds this package itself, before it starts its Ember lanes (staffing ruling of 2026-12-09: this is one of the packages that stay with Sonnet). Sonnet 5.5: it changes how the user's settings reach Kelvin and adds a deviation from KiCad's migration. A wrong shape loses user files or breaks the port. |
| Reviewer | the orchestrator. Before the ruling: orchestrator (deviation entry, rule 37 of `docs/briefs/lanes.md`) |
| Size | L, about 900 changed lines (engine 550, tests 250, app glue 100) |
| Depends on | none |
| Blocks | O2a, O2b, O3b, O3c |
| Owns | `crates/engine/src/project/carry_over.rs` (new), `crates/engine/src/project/carry_over_tests.rs` (new), `crates/engine/src/project/start_wizard.rs`, `crates/engine/src/project/start_wizard_tests.rs`, `docs/deviations.md` (one new entry), the keymap persistence in `crates/app/src/shell/keymap.rs` and the two lines named in step 6 |
| Shares | `crates/engine/src/project/mod.rs` (add the module line; trivial). `crates/app/src/shell/mod.rs` lines 775 and 2612: O1 edits these first, later packages only read them. `crates/app/src/start_wizard/mod.rs` `finish_all`: O1 changes the three engine calls it makes, O2a then deletes the file's wizard logic. Order: O1 before O2a. |

## Outcome

- Kelvin finds every KiCad settings folder of 6.0 to 10.0 on macOS, Windows and Linux (including the Flatpak and Snap folders) by reading only, and says for each: custom keys, colour themes, own library rows, library rows whose folder is missing, user path variables, recent boards that still exist, and every file it could not read.
- The user can bring over four parts independently (Settings, Keys, Colours, Libraries with their paths). The result is a report that names each part, each file that failed and why, and what stays in KiCad. A failed file no longer stops the rest and is no longer discarded.
- `user.hotkeys` arrives. The KiCad keymap is chosen when keys came over, and the choice is saved and read at every launch (VET-01).
- Everything written is listed in a ledger inside Kelvin's own settings folder, so "Remove what was brought over" and "Bring it over again" work. KiCad's folders are never written; a test proves it by checksum.

## Findings covered

| id | severity | one line | current anchor |
| --- | --- | --- | --- |
| VET-01 | S1 | The KiCad keymap preset is forgotten at every launch and the user's `user.hotkeys` is not read in the Kelvin preset | `crates/app/src/shell/mod.rs:775` `State::blank` (`keymap: Keymap::new(Preset::Kelvin)`); `shell/mod.rs:2612` arm `Action::SwitchKeymap`; `shell/keymap.rs:1564` `Keymap::in_settings_dir`; `start_wizard/view_kicad.rs:133` text only. Still true in the live tree. |
| (research 3.2) | S2 | The copy result is thrown away and the first failed file stops the copy | `crates/engine/src/project/start_wizard.rs:228` `finish_settings` (`let _ = ...migrate_from_previous_version(source)`); `crates/engine/src/settings/settings_manager.rs:335` `copy_settings_tree` returns at the first `?`. Still true. |
| KNOWN-136 (part) | S2 | `finish_libraries` keeps no `.bak` of a library table it rewrites | `start_wizard.rs:127` `finish_libraries`. Covered by the undo ledger of step 4. The other parts of KNOWN-136 stay with L1. |

## How the code works today

**Trigger.** `State::check_start_wizard` (`crates/app/src/start_wizard/mod.rs:179`, called from `shell/mod.rs:714`) builds the wizard only when Kelvin's own settings folder is invalid (`settings_need_user_input`: the folder lacks `kicad_common.json`) or a global library table is missing. After that, never again.

**Finding sources.** `previous_version_paths()` (`engine/src/project/start_wizard.rs:156`) lists KiCad's own folder of this version, then `SettingsManager::get_previous_version_paths` (`settings_manager.rs:267`), which lists `<base>/<x.y>` folders that hold `kicad_common.json` and whose version is at most `SETTINGS_VERSION` (10.0). Platform roots come from `user_config_path` (`settings_manager.rs:35`): macOS `~/Library/Preferences`, Windows `%APPDATA%`, other `$XDG_CONFIG_HOME` or `~/.config`, then `kicad`. Flatpak and Snap are not searched. A folder newer than 10.0 is silently dropped.

**Counting.** `source_contents` (`start_wizard.rs:190`) returns `SourceContents`: own symbol and footprint library rows, whether the standard table is chained, and `recent_projects(path)` (`start_wizard.rs:205`), which reads `kicad.json` `system.file_history` and keeps files that exist. It does not count keys, themes, variables or rows whose folder is missing.

**Copying.** `finish_settings` calls `SettingsManager::migrate_from_previous_version` (`settings_manager.rs:296`), a port of `MIGRATION_TRAVERSER` in KiCad `common/settings/settings_manager.cpp`. `copy_settings_tree` (`settings_manager.rs:335`) copies every top-level file except `installed_packages.json` and `*.hotkeys`, descends only into `colors` and `3d`, uses `fs::copy` (not atomic), and stops at the first error. `kicad.json` is among the copied files, and Kelvin's recent list reads the same file from Kelvin's folder (`ManagerSettings::load`, `engine/src/project/history.rs:38`). So recent boards already arrive with the copy. Do not build a second path for them.

**Libraries.** `finish_libraries` (`start_wizard.rs:127`) with `LibrariesMode::Import` rewrites `${KICADn_SYMBOL_DIR}` style rows to Kelvin's chained stock table (`migrate_built_in_libraries`), then `create_missing_tables`. Failures come back as strings and the app toasts them ("Library tables not written").

**Keys.** `Keymap::in_settings_dir(preset, dir)` reads `<dir>/user.hotkeys` only when `preset == Preset::KiCad` (`shell/keymap.rs:1564`, `kicad_hotkeys` at `:1508`, reader `engine/src/action/hotkeys_basic.rs:386` `read_hot_key_config_into_actions`). `State::blank` starts every run in `Preset::Kelvin`. `Alt+K` swaps in memory only.

**Settings storage for the app.** `crates/app/src/update_notice.rs:25-38` `section` and `remember_in` read and write sections of `kelvin.json` with `atomic_file`. `support.rs` and the appearance choice already use it. Reuse it.

## Work, in order

Run engine tests with the command your lane brief names (rule 6 of `docs/briefs/lanes.md`; on the Mac through the lane-cargo wrapper). The examples say `cargo test -p kelvin-engine <filter>`.

1. **Scan (reads only).** New file `crates/engine/src/project/carry_over.rs`. Add `pub fn scan(platform: Platform, env: &dyn Fn(&str) -> Option<String>) -> Scan`. Decision: `scan` takes the platform and the environment as arguments, as `kicad_user_settings_path` does, so tests on a Mac can check the Windows and Linux layouts. Candidates: the folders `previous_version_paths` returns, plus, on Unix, `~/.var/app/org.kicad.KiCad/config/kicad/<x.y>` and `~/snap/kicad/current/.config/kicad/<x.y>`. Version rule: keep every `x.y` that holds `kicad_common.json` with `x >= 6`. A folder with a version above 10.0 goes to `Scan::too_new` (name only), because Kelvin cannot read a newer format. Return `Found` per folder, newest first, with: `path`, `name` ("KiCad 10.0", from `source_name`), `last_used` (modified time of `kicad.json`, or `None`), `parts: [PartFound; 4]`, `recent: Recent { present: Vec<PathBuf>, gone: usize }`, `problems: Vec<Problem>`. Never write, never create a directory. Trap: do not call `is_settings_path_valid` on a folder you cannot list; a read error is a `Problem::Unreadable { path, error }`, not a missing folder.
   - `PartFound::Keys { custom: usize }`: run the reader of `hotkeys_basic.rs:386` on a copy of `default_bindings()` and count actions whose key pair differs from the default. Names the reader does not know become `Problem::UnknownKeys { count }`. Do not count comment or blank lines.
   - `PartFound::Colours { themes: Vec<String>, chosen: Option<String> }`: file stems of `colors/*.json`; `chosen` is `appearance.color_theme` read from `pcbnew.json` (confirm the key name with `grep -n color_theme crates/engine/src/settings/pcbnew_settings.rs`; if absent read it from `kicad_common.json`).
   - `PartFound::Libraries { symbol: usize, footprint: usize, missing: Vec<MissingLibrary> }`: reuse `source_contents` for the counts. For each own row (not the chained `Table` row, not a row that `migrate_built_in_libraries` will replace) expand the URI with the source's `environment.vars` (from `kicad_common.json`), then the process environment, then the stock defaults, using `project::env_vars::Environment`; if the expanded path does not exist the row is a `MissingLibrary { table, nickname, uri, expanded, because: VariableUnset(name) | NotFound }`. This is where KiCad 10 users get hurt (renamed `.kicad_symdir` folders, per-version variables), so this list is the point of the part.
   - `PartFound::Settings { files: usize, variables: Vec<(String, String)> }`: top-level files by the port's rule, and the user path variables (`environment.vars` minus the 16 names in `settings_manager.rs:316` `LIBRARY_VARIABLES`). Paths are shown with Libraries because a table is useless without its variables; they are not a fifth switch. They live in `kicad_common.json`, so they cannot be split from Settings without editing JSON (see step 2).
   - Change `recent_projects` to return `Recent { present, gone }` and update its callers (`source_contents`, `start_wizard/open_with.rs`). Do not keep the old signature.

2. **Bring over by part.** In the same file add `pub fn bring_over(target: &Path, source: &Path, parts: Parts) -> Report`. `Parts` is four booleans in a struct, no builder. Mapping, copying the port's filters exactly:
   - Settings: every top-level file except the two library tables, `design-block-lib-table`, `installed_packages.json` and `*.hotkeys`; plus the `3d` folder. This includes `kicad_common.json`, which carries the path variables. If Libraries is off, remove the `LIBRARY_VARIABLES` keys from the copied `environment.vars` as `migrate_from_previous_version` does (`settings_manager.rs:302`). Copy `kicad_common.json` last, so a Kelvin folder never looks valid (`settings_directory_valid`) while half full.
   - If Settings is off, still call `apply_settings_defaults(target)` so the folder becomes valid and the first run does not return at the next launch.
   - Colours: the `colors` folder.
   - Libraries: the three table files, then the existing `finish_libraries(target, env, Import, true)` call with its failures folded into the report.
   - Keys: `user.hotkeys` copied byte for byte. This is a deviation from KiCad (its traverser skips `*.hotkeys`: "we don't have a reasonable migration handler for them"; KiCad cannot resolve conflicts between versions, but Kelvin's folder is new and empty, so nothing conflicts). Do it in `bring_over`, not inside `copy_settings_tree`, so the port stays line for line. Skip the pre-6 `eeschema.hotkeys` and `pcbnew.hotkeys` (a different format; `read_legacy_hotkey_config_file` has no caller and stays unused). Copy only when the target has no `user.hotkeys`; in "again" mode step 4 handles replaced files.
   - Use `atomic_file::copy` (`atomic_file.rs:106`) for every file. After an error continue with the next file and record `Failed { path, error }`. Return `Report { brought: Vec<(Part, Vec<PathBuf>)>, failed: Vec<Failed>, left: Vec<&'static str>, library_failures: Vec<String> }`. `left` is fixed text: "Plugins and packages stay in KiCad" (`installed_packages.json`, `3rdparty`), "Custom toolbars stay in KiCad" (`toolbars`), when `user.hotkeys` is absent nothing.
   - Replace `finish_settings`'s `let _ =` by returning the report (delete `finish_settings`; its two callers are `start_wizard/mod.rs:151` and the tests). Keep `apply_settings_defaults` and `apply_library_defaults` for the "Start fresh" path.
   - Delete `LibrariesMode::CreateBlank` and `LibrariesMode::UseDefaults`'s "No libraries yet" caller only if `grep -rn CreateBlank crates` shows no use outside the wizard. The first run no longer asks; Libraries off means the stock tables (`UseDefaults`). If another caller exists, leave the variant.

3. **Equivalence with the port.** A test builds a fixture profile (kicad_common.json with variables, kicad.json with history, pcbnew.json, eeschema.json, `colors/Work.json`, `3d/`, `sym-lib-table`, `fp-lib-table`, `user.hotkeys`, `installed_packages.json`, `eeschema.hotkeys`) and checks that `bring_over` with all four parts on writes the same tree as `migrate_from_previous_version` plus `user.hotkeys` and nothing else, and that with Libraries off the tables are absent and `environment.vars` lost exactly the 16 names.

4. **Ledger and undo.** Same file. Before `bring_over` writes a path that already exists in `target`, move it to `<target>/carry-over-undo/<stamp>/<name>` (stamp from the existing `LocalTime`, as `first_save.rs` does; no new dependency). After the copy write `<target>/carry-over.json` with `{ at, source, source_name, parts, written: [..], replaced: [..], report }` via `atomic_file::write`; `report` is the serialized `Report` plus the `Problem` list (including the `MissingLibrary` rows) of the scan, so that O2a's Report mode can show the result and its "Fix path" buttons days later. `pub fn undo(target: &Path) -> Result<UndoReport, ...>` deletes `written` that still exist, moves `replaced` back, deletes the ledger, and calls `apply_settings_defaults` if `kicad_common.json` is gone. Decision: undo restores to the state before the import, not to factory defaults, because "again" mode (O3c) replaces files a user may have tuned in Kelvin. Trap: the ledger and the undo folder live in Kelvin's folder only; assert in `bring_over` that `target` is not inside `source`'s parent tree named `kicad`.

5. **Deviation entry.** Add to `docs/deviations.md`, in the file's existing format (copy the shape of the entry at line 148): KiCad source `common/settings/settings_manager.cpp`, `MIGRATION_TRAVERSER::OnFile`; KiCad does: skips `*.hotkeys` on migration; Kelvin does: copies `user.hotkeys` into Kelvin's new folder when none exists, outside the port function; why: the user's own keys are their work and KiCad's reason (conflicts with a newer file) cannot arise in a new folder; test: the name of the test of step 3. Rule 37 says the orchestrator decides: put "pending orchestrator ruling" in the PR text, and do not merge the engine change before the ruling (default in Owner decisions).

6. **Persist the keymap (VET-01).** In `shell/keymap.rs` give `Preset` `fn key(self) -> &'static str` ("kicad" or "kelvin") and `fn from_key`. Add `pub fn saved_preset() -> Preset` reading `update_notice::section(dir, "keymap")["preset"]` with `Preset::Kelvin` when absent, when `session_only()` is true (headless runs and tests stay deterministic), or on a bad value. Add `pub fn save_preset(Preset)` using `update_notice::remember_in(dir, "keymap", "preset", ...)`. Edit `State::blank` (`shell/mod.rs:775`) to `Keymap::new(saved_preset())`. Edit the `SwitchKeymap` arm (`shell/mod.rs:2612`) to call `save_preset`. The Hotkey List chips (`shell/palette/hotkeys.rs:126`) must go through `Action::SwitchKeymap` or call the same two lines; read the file and make it one path. After an import that brought `Keys`, the app (O2a) calls `save_preset(Preset::KiCad)` and rebuilds `self.keymap = Keymap::new(Preset::KiCad)` so the new `user.hotkeys` is read, as `preferences/mod.rs:763` does after a hotkey edit. Unchanged: the key tables, VET-02 to VET-13.

7. **Tests,** each under the AGENTS.md bar. After writing a test, change one line of the code it guards (named in the Proof section), watch it fail, restore the line.

## Proof

Before the change, on a fixture profile with 3 custom keys:
- `finish_settings(target, Some(source))` leaves no `user.hotkeys` in `target`. (Run the equivalent assertion against the old code first; it fails.)
- A fixture where `colors/` is a file that cannot be read: today the rest of the settings after it in directory order are missing and the call returns `()`. After: the report names the file and every other file arrived.
- `State::blank()` with `kelvin.json` holding `keymap.preset = "kicad"` starts in `Preset::Kelvin`. After: `Preset::KiCad`, and the board routes on the user's key from `user.hotkeys` (the check text of VET-01: `pcbnew.InteractiveRouter.SingleTrack = Q` routes on `Q` after a restart).

New tests and their kind:
- `carry_over::all_four_parts_write_the_tree_of_the_ported_copy_plus_user_hotkeys` (expectation from the existing port, not from the new code). Break: drop `colors` from the Colours mapping.
- `carry_over::the_source_folder_is_byte_identical_after_scan_and_bring_over` (contract: the user's files; checksums of every file and directory entry). Break: write the ledger into `source`.
- `carry_over::an_unreadable_file_is_reported_and_the_other_files_arrive` (pins the discarded result and the abort at the first error). Break: `break` after the first failure.
- `carry_over::undo_puts_back_the_files_it_replaced_and_removes_the_ones_it_wrote` (contract: no loss of the user's Kelvin settings).
- `carry_over::scan_finds_the_profile_folders_of_each_platform` (hand-computed paths for Windows `%APPDATA%\kicad\9.0`, Linux `~/.config/kicad/8.0`, Flatpak, Snap, macOS `~/Library/Preferences/kicad/10.0`; a `11.0` folder goes to `too_new`).
- `carry_over::keys_are_counted_by_difference_from_the_defaults` (logic no gate reaches; a fixture with 3 changed, 1 unchanged and 1 unknown line gives 3 and one `UnknownKeys`).
- `carry_over::a_library_row_with_an_unset_variable_or_a_missing_folder_is_listed_with_the_reason`.
- app, `shell/keymap.rs`: `the_saved_keymap_is_used_at_start_and_written_by_the_switch` (pins VET-01).

No scene is changed by this package.

## Out of scope

The screen and its copy (O2a). Opening the board and the timing receipt (O2b). Palette words, hints, "Connect an agent" (O3a, O3b, O3c). The Mac keys and the three dead via keys (VET-02, VET-03, VET-09, VET-10 belong to the keymap package). Scroll, double-click and coasting profiles (VET-04, VET-08, VET-13): when those packages add a setting, O2a's "Work like KiCad" row gets one more line; O1 builds no field for them. Toolbars (`toolbars/kicad-toolbars.json`) stay left in KiCad. The race against `kicad-cli` is dropped, see O2b.

## Owner decisions

1. May the app copy `user.hotkeys` although KiCad's own migration skips it? Recommendation: yes, one entry in `docs/deviations.md`. Default if no answer: the orchestrator rules under rule 37; the executor builds it behind the ruling and the rest of the package does not wait.
2. Should anyone who brings over KiCad settings start on KiCad's keymap? Recommendation: yes. The first minute must not cost a veteran their hands (Scarr et al., CHI 2011, item 49 of `onboarding-research.md`). The user can turn it off on the first screen. Default: yes.

## Dropped

- Research 4.4, row "Recent projects: not written into Kelvin's recents; write them". Wrong in the live tree: `ManagerSettings::load` (`engine/src/project/history.rs:38`) reads `system.file_history` from the `kicad.json` of Kelvin's own folder, and the copy puts the file there. No code needed.
- Research 4.2, "macOS asks for access to `~/Library/Preferences`". Not verified and not designed on: that folder is not one of the folders macOS protects for an app outside the sandbox. A read error is handled generically by `Problem::Unreadable`. L2 row 3 asks a person to confirm on a clean Mac.
- Research item 20 (toolbar migration) and item 23 (film as an opt-in): not part of this package; item 20 waits until Kelvin has custom toolbars.

Not verified: I did not run any of this. The `color_theme` key location and the `Environment` expansion API are named from reading and must be confirmed by the executor in step 1.
