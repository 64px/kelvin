# Engine lifecycle audit (prefix ENGL)

Worktree: `/Users/hridyaagrawal/Honey/kelvin-wt/audit` (commit `98a8c364c`), area `crates/engine/src/core/` document lifecycle, `project/`, `settings/`, `cache/`, `fs_retry.rs`, `atomic_file.rs`.
Method: read the open path (`engine_open.rs`), the commit/undo machinery (`commit.rs`, `engine_apply.rs`, `draft.rs`, `design/swap.rs`, `pcb_commit.rs`), the save path (`save.rs`, `board_project.rs`, `sch_project.rs`, `atomic_file.rs`, `board_save_as.rs`, `sch_save_as.rs`), the job hand-over (`zone_fill_job.rs`, `pcb_route_auto_job.rs`, `stamp.rs`), the project files (`project/open.rs`, `first_save.rs`, `backup.rs`, `archiver.rs`, `zip.rs`, `lockfile.rs`) and the callers in `crates/app/src/shell/saving.rs`, `crates/cli/src/session.rs` where a finding needs them.

What I checked and found sound (so nobody re-audits it): the picker undo/redo model is consistent (reverse-order inversion, `Changed` captured once per item, `recalculate` stores the old net, `revert()` after a failed batch restores the design, a panic in a command is caught, reverted and re-raised); the revision caches and `Lineage` cannot serve a stale table after a draft abort (revisions are never reused except by the draft rollback, and `since()` then returns `Rebuild`); a zone fill or autoroute result is rejected by `Stamp` when the revision moved (`hand_over_filled_board`, `hand_over_autorouted`); `atomic_file::write_with` (temp file beside the target, fsync, rename, symlink resolve, mode copy, read-only refusal) is correct; the settings writer keeps an unreadable file aside (`keep_aside`) instead of overwriting it; a failed background save re-marks the documents unsaved (`State::save_failed`).

---

### ENGL-01 One unparseable sidecar file makes the whole project, and the board or schematic next to it, impossible to open
- Severity: S1
- Confidence: confirmed (whole path read)
- Where: `crates/engine/src/project/open.rs:186` `Project::open_with` (lines 192-193 project file, 205-211 `.kicad_prl`, 220-230 and 239-240 library tables); `crates/engine/src/core/engine_open.rs:39-44` `Engine::open_early`; same function name in `crates/engine/src/core/sch_project.rs:139` `adopt_created_project`
- Trigger: any of these, then open the `.kicad_pro`, or open `x.kicad_pcb` / `x.kicad_sch` that has an `x.kicad_pro` beside it: a 0-byte or truncated `x.kicad_pro` (power loss, a sync tool conflict, a file placeholder), a bad `x.kicad_prl`, a bad project `fp-lib-table` or `sym-lib-table`, or a bad global `fp-lib-table`/`sym-lib-table` in the user settings folder (`~/Library/Preferences/kelvin/10.0/`) or the stock template folder.
- What happens: `Engine::open` returns `OpenError::Project(...)` and the app shows an error. Nothing opens, not even the board alone, because `open_early` takes the project branch as soon as `<stem>.kicad_pro` is a file. A broken global table blocks every project on the machine. KiCad opens the project with defaults, reports the table error, and lets the user repair it in Preferences. Kelvin also has no repair route: the files can only be fixed outside the app. The library manager already collects table problems in `LibraryManager::problems()` and `load_errors`, so the intended behaviour is clearly "open and report", but `Project::open_with` fails first with `?`.
- Cause:
  ```rust
  let local_settings = match existing(local_path.clone()) {
      Some(path) => { let local = LocalSettings::parse(&read_text(&path)?).map_err(|error| ProjectError::LocalSettings { path, error })?; ...
  ...
  symbol_tables: tables("sym-lib-table", LibraryTableType::Symbol)?,
  footprint_tables: tables("fp-lib-table", LibraryTableType::Footprint)?,
  ```
  and `let project = Project::open(&project_file).map_err(OpenError::Project)?;` in `engine_open.rs:42`.
- Fix (M): in `Project::open_with` treat a bad `.kicad_prl` as absent (default local settings) and a bad table as an empty table, and return the problems in a `Vec<String>` that `open_early` pushes to `load_errors`. For a `.kicad_pro` that does not parse, `open_early` should open the design files without a project, add a `load_errors` entry, and keep the damaged file untouched (the first save must not replace it; use the same `keep_aside` as `settings/json_settings.rs`). Keep `ProjectError` for `project.new`-style callers that need strictness.
- Check: write a 0-byte `p.kicad_pro` next to a valid `p.kicad_pcb`; `Engine::open(p.kicad_pcb)` must succeed, `load_errors()` must name `p.kicad_pro`, and a save must not rewrite `p.kicad_pro` without keeping the old bytes. Repeat with a `fp-lib-table` that holds `(garbage` and with a `p.kicad_prl` that holds `{`. Today each returns `Err`.

### ENGL-02 A normal save overwrites files that another program changed on disk, without a warning
- Severity: S2
- Confidence: confirmed (whole path read)
- Where: `crates/engine/src/core/save.rs:63` `Engine::save`, `:113` `save_writing_board`, `:130` `write_modified`; `crates/app/src/shell/saving.rs:~100` `save_without_waiting`; the only disk comparison is `crates/engine/src/ax/saved.rs:211` `checked_save_holds`, which only the agent "checked save" calls (`crates/app/src/shell/attach.rs:347`).
- Trigger: open a board in Kelvin; change the `.kicad_pcb` or `.kicad_sch` from outside (`git checkout`/`git pull` in a terminal, an iCloud/Dropbox/Syncthing update, another Kelvin or KiCad instance, the `kelvin` CLI run by an agent); edit anything in Kelvin; press Save.
- What happens: Kelvin writes its in-memory design over the changed file. The outside change is lost with no prompt, no `.orig`, no diff. `note_disk` records sizes and mtimes of the design files, but only `checked_save_holds` reads them. There is no file watcher (no `notify` dependency), and the lock file (`~name.kicad_pcb.lck`, `project::lockfile`) is taken only by the app's project manager, not by `Engine::open` or the CLI/MCP session, so two Kelvin processes (GUI plus an agent over the CLI) do not see each other. The cross-tab prompt in `workspace/shared.rs` covers tabs of the same app, not other programs. KiCad itself only warns on a newer file in some cases, but Kelvin sells an agent workflow where a second process writing the same project is the normal case.
- Cause: the unconditional write: `crate::atomic_file::write_text(&path, &self.design.render(doc))` in `write_document` (`save.rs:54`) and `LaterWrites::write_noting` (`save.rs:321`), with `seen`/`on_disk` consulted nowhere on that path.
- Fix (M): in `save_writing_board`, before writing, compare each target against the metadata recorded by `note_disk` at open and at the last save (the `Seen` map already exists); on a difference return a typed `SaveError` kind (or a `Conflict` result) that the app turns into "Overwrite / Reload / Save as copy". Record metadata after each background write completes (today `note_disk(&written)` runs before the later writes and `forget_disk` then drops them, so those files are never re-noted). Take the lock file in `Engine::open` for the CLI too, or at least refuse in the CLI when a live lock names another process.
- Check: open a board, `touch` or rewrite the file from a second process with a visible change, edit in Kelvin, save: the file must not be replaced silently. Today the second process's change is gone after the save.

### ENGL-03 Net class data is a snapshot taken at open and never refreshed, so net class properties go stale after any setup edit, undo or redo
- Severity: S2
- Confidence: confirmed (writer and readers read)
- Where: `crates/engine/src/core/engine_open.rs:139` (the only assignment of `design.net_settings`); readers `crates/engine/src/core/design.rs:716` `net_class_names` (used by `item_properties.rs:48` -> `properties/single.rs:40` -> `properties/acc_board.rs:350`, the "Net Class" property of pads, tracks, vias and zones) and `crates/engine/src/core/pcb_microwave.rs:273` (default class track width). Refresh points that forget it: `engine_apply.rs:~215` (`run_with`, after `edited` project), `engine_apply.rs:~232` `put_back` (undo, redo, draft abort), `sch_project.rs:140` `adopt_created_project`; these call `read_project_settings`, which refreshes annotation, drawing, text variables and reuse flag but not `net_settings`.
- Trigger: open a board with a project; in Setup > Net Classes add a class and a pattern assignment (or remove one), or undo/redo such a change; select a track on an affected net and read `item.properties` (the property panel "Net Class").
- What happens: the property still names the old effective class (for a new assignment "Default") until the project is reopened. Microwave shapes pick the old default track width. A newly created project (`adopt_created_project`) leaves `net_settings` at `None`, so every net reports "Default".
- Cause:
  ```rust
  design.net_settings = project.as_ref().map(|project| project.file.net_settings());   // engine_open.rs:139, once
  ```
  `read_project_settings(design, file)` (`engine_open.rs:197`) never sets `design.net_settings`.
- Fix (S): set `design.net_settings = Some(file.net_settings())` inside `read_project_settings` (it already runs on open, on a project edit, on undo/redo of a `Picker::Project`, and from `adopt_created_project`); delete the assignment at `engine_open.rs:139` or keep it as the first call. Better: drop the field and compute from `project.file` where `Engine` has the project (`net_class_names` has no project today, so pass it in).
- Check: `setup.net_classes`-style command that assigns pattern `VCC*` to a new class `Power`, then `item.properties` of a track on `VCC`: `Net Class` must be `Power`; `engine.undo()` must show it back at `Default`. Both fail today.

### ENGL-04 `item.move` can wrap a coordinate around the 32-bit range and silently teleport the item
- Severity: S2
- Confidence: likely (add path read, no range check found on the result)
- Where: `crates/engine/src/core/design.rs:674` `Design::offset` (checks only that the offset fits `i32`), `crates/engine/src/core/commands.rs:766` `item_move`, `crates/engine/src/core/pcb_item.rs:144` `move_item`, `crates/engine/src/geom/vector2d.rs:122` `impl Add for V2`.
- Trigger: `item.move` with `dx` or `dy` of 2,000,000,000 nm (an agent that passes the wrong unit, or a plugin) on an item whose coordinate is above about 147,483,647 nm; also `dx` repeated by a script.
- What happens: `V2 + V2` is `wrapping_add`, so the item lands at a large negative coordinate on the other side of the number range. The command succeeds, the diff reports a normal modification, the saved `.kicad_pcb` holds coordinates around -2 km, and the item can no longer be found by Zoom Fit or selection. KiCad's own GUI rejects such moves; the board file range of KiCad is about +-2.1 m.
- Cause:
  ```rust
  fn add(self, v: V2) -> V2 { V2::new(self.x.wrapping_add(v.x), self.y.wrapping_add(v.y)) }
  ```
  and `offset` converts with `i32::try_from(value / unit)` and nothing checks the sum.
- Fix (M): in `Commit::modify`-based move paths (item.move, array, align, position-relative, rotate) check the moved item's bounding box against a limit (KiCad uses `INT_MAX / 2` style limits in several dialogs, for example about +-1 m) and refuse with `CommandError::argument("dx", "the item would leave the board coordinate range")`. A central check in `Commit::put` on `item.bounding_box()` covers all commands at once.
- Check: board with a track at x = 1,500,000,000 nm; `item.move dx=1,000,000,000`; must be refused and the track must stay. Today the track ends at about -1.79e9.

### ENGL-05 A failure after a batch changed the design leaves the edit applied without undo entry, revision or modified flag
- Severity: S2
- Confidence: confirmed (read); trigger needs a failing project open, which ENGL-01 makes plausible
- Where: `crates/engine/src/core/engine_apply.rs:66-69` `apply_with`; same pattern in saves: `crates/engine/src/core/board_project.rs:163-166` `save_board_project_into` and `crates/engine/src/core/sch_project.rs:124-127` `save_legacy_schematic_project`.
- Trigger: a batch that contains `project.create` (the "create a project for this schematic" step, `sch_project.rs:69`) together with any edit, run while `Project::open` of the just written `.kicad_pro` fails (a broken global library table, see ENGL-01; a full disk between write and read). Second form: first save of a board that has no project file, with the same failure.
- What happens: form 1: `apply_with` has already mutated the design (`run_with` returned the pickers), then `self.adopt_created_project(...).map_err(...)?` returns `Err` and the pickers are dropped. The design keeps the edits, but `record()` never ran: no `revision` bump (so caches and `Stamp`s stay valid for a changed design), `modified` not updated (the edit is not saved by the next save), no undo entry (it cannot be undone), and the two files `project.create` wrote are on disk. Form 2: the board file, `.kicad_pro` and `.kicad_prl` are already written when `adopt_created_project` fails, but the save reports an error; the board was removed from `modified`, `board_project_pending` stays true, `self.project` stays `None`, and later project-settings commands answer "the design has no project file" although the file exists.
- Cause:
  ```rust
  if let Some(project_file) = self.created_project(&files) {
      self.adopt_created_project(&project_file).map_err(|error| refuse(error.to_string()))?;   // pickers not put back
  }
  ```
- Fix (S): in `apply_with`, run `adopt_created_project` after the undo entry is recorded (or call `self.put_back(pickers)` before returning the error). In both save functions make adopt failure a warning that does not fail the save (the files are written), and leave `self.project` consistent.
- Check: engine on a standalone `.kicad_sch`; a global `fp-lib-table` containing `(garbage`; apply `[project.create, a symbol move]`: the batch must either apply completely (undo entry, new revision, `modified` holds the sheet) or change nothing. Today the move stays applied with `engine.can_undo() == false`.

### ENGL-06 The backup zip writer has no zip64: 16-bit entry count and 32-bit offsets wrap, and it reads the whole project folder into memory
- Severity: S2
- Confidence: likely (writer and caller read; not run)
- Where: `crates/engine/src/project/zip.rs:91` `ZipWriter::add` (`offset ... as u32`, `payload.len() as u32`, `name.len() as u16`, `self.count += 1` on a `u16` at `:125`), `:128` `finish`; caller `crates/engine/src/project/archiver.rs:103` `archive` (reads every matching file with `std::fs::read` into one `Vec`), used by the first-save backup (`first_save.rs:146` `zip_into`) and `project.backup`/`project.archive`.
- Trigger: first save of a project whose folder (searched recursively) holds more than 65,535 files with the listed extensions (the list includes `json`, so a project placed inside a repo with `node_modules`, a dataset, or a `.vscode`-style tree counts), or more than 4 GiB of matching data, or one 4 GiB file.
- What happens: in a debug build `count += 1` panics at 65,536 (the save thread dies); in release it wraps, and `finish` writes a central directory with the wrong entry count and wrapped offsets. `zip_into` then reports success, so the user trusts a "backup before Kelvin's first save" that cannot be extracted, which is the one safety net for opening old files in a new tool. Memory use equals the sum of all matched files (plus the compressed copies), so a project folder with a few GB of JSON can exhaust RAM and crash the first save. `entries()` cannot read zip64 archives made by other tools either (returns `NotAZip`).
- Cause:
  ```rust
  let offset = self.bytes.len() as u32;
  ...
  put16(out, name.len() as u16);
  ...
  self.count += 1;
  ```
- Fix (M): limit the backup walk to the project's own files (the project folder's top level plus the sheet and library folders named in the project, and skip well-known tool folders), and return an error from `ZipWriter::add`/`finish` when a limit would be exceeded so `zip_into` fails loudly (`BackupFailed`) instead of writing a corrupt archive. Stream entries to the output file instead of holding the archive in memory. Optionally write zip64 records.
- Check: create a temp project folder with 70,000 small `*.json` files; `backup_before_first_save` must either produce an archive that `unarchive` extracts completely or return `Err`; today it returns `Ok` and the archive lists the wrong count (or panics in debug).

### ENGL-07 A design rules file or custom drawing sheet that cannot be read is dropped silently, and DRC and plots run without it
- Severity: S2
- Confidence: confirmed (read path); frequency low
- Where: `crates/engine/src/core/engine_open.rs:140` (`design.drc_rules = ...read_to_string(file).ok()`), `:144-145` and `:193` (`read_drawing_sheet(...).unwrap_or_else(default_sheet)`); consumer `crates/engine/src/core/checks.rs:324` (`rules: design.drc_rules.clone()`).
- Trigger: a `.kicad_dru` that is not valid UTF-8 (hand edited in a Windows ANSI editor with a non-ASCII name or comment) or unreadable; a `.kicad_wks` referenced by the project that is missing, unreadable or fails to parse.
- What happens: `read_to_string(...).ok()` turns the failure into `None`, so the DRC runs with no custom rules, with no entry in `load_errors()` and no toast, and the check can report "clean" on a board that violates its own rules. The same file is later replaced by the editor save (`save.rs:169`) if the user sets rules again. A drawing sheet failure silently swaps in the default title block, so printed, plotted and exported pages show the wrong sheet. (The board loader uses `richio::utf8_text` with a Latin-1 fallback for exactly this reason; the rules file does not.)
- Cause:
  ```rust
  design.drc_rules = design.drc_rules_file().and_then(|file| std::fs::read_to_string(file).ok());
  design.drawing_sheet = crate::project::read_drawing_sheet(project.schematic_drawing_sheet_file.as_deref())
      .unwrap_or_else(|_| crate::project::drawing_sheet::DrawingSheet::default_sheet());
  ```
- Fix (S): read the rules with `crate::richio::read_utf8_text`, and push a `load_errors` message for each of the three failure kinds (missing file that the project names, unreadable, unparsable). `reload_drawing_sheet` (`:191`) should do the same on reload.
- Check: write a `.kicad_dru` with the byte `0xE9` inside a comment next to a board; `Engine::open` then `design().drc_rules` must hold the rules; with an unreadable file `load_errors()` must say so. Today `drc_rules` is `None` and `load_errors()` is empty.

### ENGL-08 A draft that is aborted or parked resets save-failure marks that were made while it was open
- Severity: S3
- Confidence: likely
- Where: `crates/engine/src/core/draft.rs:182` `take_back` (lines 187-194), `crates/engine/src/core/save.rs:182` `mark_text_unsaved` vs `:106` `mark_unsaved`.
- Trigger: press Save (project text queued as a later write, `project_modified` cleared), start a plugin run (`begin_draft` copies `project_modified = false`), let the background write of `.kicad_pro` fail, then cancel or park the plugin run after it changed the design.
- What happens: `mark_unsaved(doc)` is draft-aware (it also inserts into the `drafting` set that `take_back` merges back), but `mark_text_unsaved` is not: it sets `self.project_modified = true` directly and `take_back` then overwrites it with the draft's old snapshot `false` (same for `drc_rules_modified`). The failed `.kicad_pro` is never retried and the window shows "saved".
- Cause:
  ```rust
  self.project_modified = draft.project_modified;
  self.drc_rules_modified = draft.drc_rules_modified;
  ```
- Fix (S): in `take_back` OR the live flags into the restored ones for the marks that came from `mark_text_unsaved` (keep a `marked_text` set beside `drafting`, like `marked` for documents), and have `mark_text_unsaved` write into it while drafting. `State::save_failed` (`crates/app/src/shell/saving.rs`) additionally drops all re-marks when `self.engine` is `None` because the engine is away on a job; that needs the same "remember and apply when the engine returns" treatment.
- Check: unit test in `draft.rs`: `begin_draft`, `extend_draft` (any edit), `mark_text_unsaved(Project)`, `abort_draft`: `project_modified()` must be true. Today false.

### ENGL-09 With `--full-tools`, a Git command that rewrites the project files does not reload or invalidate the open design
- Severity: S2
- Confidence: likely (read; the default ten-tool surface does not expose it)
- Where: `crates/cli/src/session.rs:~364` `vcs_command` (calls `run_vcs_command(session.engine.as_ref(), ...)`), `crates/engine/src/core/vcs.rs:719` `vcs_command(engine: Option<&Engine>, ...)`; the app handles the same commands with a reload (`crates/app/src/vcs/mod.rs:430` `REWRITES`).
- Trigger: `kelvin mcp --full-tools` (or any host that calls `vcs_command`), run `vcs.switch`, `vcs.pull`, `vcs.revert`, `vcs.rebase`, `vcs.reset_to_upstream` or `vcs.history_restore`, then the `save` tool (or any edit followed by save).
- What happens: the files on disk change; the session's `Engine` keeps the old design, its `modified` set and undo stack. The next save writes the stale in-memory design over the freshly checked-out or restored files, silently undoing the pull/restore. `vcs_command` takes `&Engine`, so it cannot reload.
- Cause: `output(run_vcs_command(session.engine.as_ref(), def.name, &args)...)` with no reopen after commands in the rewrite list.
- Fix (S): in `cli/src/session.rs` reopen the engine at the same path after a command whose name is in a shared `REWRITES` list (move the list from the app into `core::vcs` so both use it), and refuse the command while `engine.modified()` is non-empty unless a `discard: true` flag is given.
- Check: open a project in a session with `--full-tools`; commit; edit the board and save; `vcs.history_restore` an older snapshot; `save` again: the file must hold the restored content. Today the later save restores the stale design.

### ENGL-10 `schematic.used_designators` is read at open and never written back, so "do not reuse designators" forgets what it tracked
- Severity: S3
- Confidence: likely
- Where: read at `crates/engine/src/core/engine_open.rs:146` (`refdes_tracker.deserialize(...)`); no writer anywhere in `crates/engine/src` (`grep used_designators` finds only the open and the defaults entry `project/project_file/defaults.rs:254`); the tracker is changed by `commit.set_refdes_tracker` (`commit.rs:362`) in `sch_annotate.rs:392`, `sch_create.rs:571`, `sch_clipboard.rs:670` with no picker.
- Trigger: project with `schematic.reuse_designators = false`; place and delete symbols, save, reopen.
- What happens: KiCad stores the tracker in the project file, so a deleted `R7` is not handed out again after a reopen. Kelvin always rewrites the old string, so after a reopen the number is reused. Within a session the tracker also survives a failed batch and an undo, because it is not part of the undo state (`set_refdes_tracker` sits outside the picker list).
- Cause: no serialisation on save; `Commit::set_refdes_tracker` assigns the field directly.
- Fix (S): when saving the project, `project.file.set("schematic.used_designators", json!(design.refdes_tracker.serialize()))`, and mark the project modified when the serialised value changed.
- Check: `reuse_designators=false`, annotate R1..R3, delete R3, save, reopen, annotate a new resistor: it must be R4. Today R3.

---

## Counts by severity

| Severity | Count |
| --- | --- |
| S0 | 0 |
| S1 | 1 |
| S2 | 7 |
| S3 | 2 |

## The ten findings I would fix first

1. ENGL-01 unopenable project from any bad sidecar file (blocks the user entirely, and it feeds ENGL-05).
2. ENGL-02 a normal save overwrites external changes (data loss in the agent workflow).
3. ENGL-06 first-save backup can be a corrupt zip and can exhaust memory (the safety net is the thing that fails).
4. ENGL-07 unreadable rules file or drawing sheet dropped silently (wrong DRC result).
5. ENGL-09 `--full-tools` Git rewrite then save reverts the pull or restore.
6. ENGL-05 failed adopt leaves an applied edit with no undo and no revision.
7. ENGL-03 stale net class data after any setup edit or undo.
8. ENGL-04 `item.move` coordinate wrap.
9. ENGL-08 failed project save mark lost after a draft.
10. ENGL-10 used designators never persisted.

## Not covered

Read in full or traced: `core/save.rs`, `core/write_targets.rs`, `core/draft.rs`, `core/commit.rs`, `core/engine_apply.rs`, `core/engine_open.rs`, `core/pcb_commit.rs`, `core/design/swap.rs`, `core/stamp.rs`, `core/job.rs`, `core/revision_cache.rs`, `core/zone_fill_job.rs`, `core/board_project.rs`, `core/sch_project.rs`, `core/board_save_as.rs`, `core/sch_save_as.rs`, `core/compare.rs`, `core/project.rs` (the op table), `core/sync/mod.rs`, `project/open.rs`, `project/first_save.rs`, `project/backup.rs`, `project/archiver.rs`, `project/zip.rs`, `project/lockfile.rs`, `project/create.rs`, `settings/json_settings.rs` (save and load), `cache/mod.rs` (head), `fs_retry.rs`, `atomic_file.rs`, `richio.rs`.

Read in part: `core/mod.rs` (struct, undo/redo, merge_undo_since; the module list only skimmed), `core/design.rs` (lines 1-330, 540-570, 674-745) and `design/libraries.rs` (file/render/save_library_footprint), `core/commands.rs` (only `item_move`, `zone_fill`, `merge_filled`), `core/args.rs` (accessor panics, int parsing), `core/vcs.rs` (lines 560-733), `core/lookup_carry.rs` (Lineage), `core/engine_lookups.rs`, `core/pcb_route_auto_job.rs` (hand-over), `core/sch_back_annotate.rs` (head only), `vcs/recovery_offer.rs` (head), `ax/saved.rs` (all of it, outside the named list but needed for ENGL-02).

Not read: `core/design/index.rs`, `core/design/types.rs`, the rest of `core/design.rs` (index maintenance `board_inserted`, `board_taken`, `relink_sheets`, `update_pins`, `live`, connectivity code), `core/variants.rs`, `core/sch_back_annotate_nets.rs`, `core/sch_back_annotate_swaps.rs`, `core/sync/{audit,board_netlist_updater,check,exchange,exchange_footprints,similarity,updater_*}.rs`, `core/project_import*.rs` (all), `core/project_pcm.rs`, `core/project_ipc2581.rs`, `core/vcs.rs` lines 1-560 (command table and arguments), `vcs/` (local history, savers, remote, merge; only `recovery_offer.rs` head), `project/{template,tree,pcm,pcm_data,pcm_libraries,env_vars,env_paths,paths,history,platform (partial),project_file*,local_settings,library_table,advanced_*,layer_pairs,start_wizard,viewports_3d,wx_file_config,json,embedded_sheet,drawing_sheet/}`, `settings/*` other than `json_settings.rs`, `cache/{ktri,kpic,sweep,writer}.rs`. In particular the zone-fill undo path (`merge_filled` slot reuse), `relink_sheets` after undo of a sheet, hierarchical sheets shared between projects, and the autoroute/update-from-schematic result application beyond `stage_board` were not traced to the item level.
