# S1b Open, recovery and the first-save backup

| | |
| --- | --- |
| Track | Safety of the user's work |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group S-1 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5. It changes how a project opens, how a failed batch unwinds and how the safety-net backup is written; each is a shared mechanism. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group S-1 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: orchestrator |
| Size | L, about 1,200 changed lines (open 250, engine apply and project adoption 150, zip and archiver 350, rules and drawing sheet 80, designators 80, draft and app mark 100, tests 190) |
| Depends on | S1a (same `core/save.rs`; `Engine::disk` exists) |
| Blocks | S1c (shares `crates/app/src/shell/saving.rs`), S2a (shares `crates/engine/src/core/engine_apply.rs`) |
| Owns | `crates/engine/src/project/open.rs`, `crates/engine/src/project/zip.rs`, `crates/engine/src/project/archiver.rs`, `crates/engine/src/project/first_save.rs`, `crates/engine/src/core/engine_open.rs`, `crates/engine/src/core/engine_apply.rs` (`apply_with` only), `crates/engine/src/core/board_project.rs`, `crates/engine/src/core/sch_project.rs`, `crates/engine/src/core/draft.rs` (`take_back`), `crates/engine/src/core/save.rs` (`mark_text_unsaved`, `save_project_into`), `crates/app/src/shell/saving.rs` (`save_failed` only) |
| Shares | `crates/engine/src/core/save.rs`: after S1a. `crates/app/src/shell/saving.rs`: before S1c. `crates/engine/src/core/engine_apply.rs`: before S2a, which edits `run_with` in the same file. |

## Outcome

- A project opens when its `.kicad_prl`, a library table (project, user or stock) or its `.kicad_pro` is empty, truncated or unparseable. The board and schematic open; `load_errors()` names each damaged file and says what was done instead. The damaged file is not rewritten by a later save.
- A batch that contains `project.create` and fails to read the new project file still applies completely, with its undo entry, revision and modified flag, and says so. A first save of a board that creates a project does the same.
- The first-save backup never reports success for a zip that cannot be read: more than 65,535 entries, an entry or offset past 4 GiB, or a file the walk cannot hold returns `BackupFailed`. The backup is streamed to a temporary file, not built in memory.
- A `.kicad_dru` that is not UTF-8 is read with the Latin-1 fallback the board reader uses. A rules file or drawing sheet the project names that is missing, unreadable or unparseable is named in `load_errors()`; DRC and plots do not silently run without it.
- A failed `.kicad_pro` write that happened while a plugin draft was open is still marked unsaved after the draft is aborted or parked, in the engine and in the window.
- `schematic.used_designators` is written back, so a deleted `R3` is not handed out again after a reopen when the project sets "do not reuse designators".

## Findings covered

| Id | Sev | One line | Anchor in the live tree |
| --- | --- | --- | --- |
| ENGL-01 | S1 | One bad sidecar file makes the whole project unopenable | `crates/engine/src/project/open.rs:186 Project::open_with` (`.kicad_pro` parse at `:193`, `.kicad_prl` at `:205-211`, `tables` closure `:220-230`, `?` at `:239-240`); `crates/engine/src/core/engine_open.rs:42 open_early` (`Project::open(...).map_err(OpenError::Project)?`) |
| ENGL-05 | S2 | A failed project adoption leaves an applied edit with no undo, revision or modified flag | `crates/engine/src/core/engine_apply.rs:68 apply_with` (`adopt_created_project(...).map_err(...)?`); `crates/engine/src/core/board_project.rs:165 save_board_project_into`; `crates/engine/src/core/sch_project.rs:126 save_legacy_schematic_project` and `:138 adopt_created_project` |
| ENGL-06 | S2 | The backup zip writer has no zip64 and reads the whole folder into memory | `crates/engine/src/project/zip.rs:91 ZipWriter::add` (`offset as u32`, `name.len() as u16`, `self.count += 1` on `u16` at `:125`), `:128 finish`; `crates/engine/src/project/archiver.rs:103 archive`; `crates/engine/src/project/first_save.rs:142 zip_into` |
| ENGL-07 | S2 | An unreadable rules file or drawing sheet is dropped silently | `crates/engine/src/core/engine_open.rs:140` (`design.drc_rules = ... read_to_string(file).ok()`), `:144` (`read_drawing_sheet(...).unwrap_or_else(...)`), `:193 reload_drawing_sheet`; consumer `crates/engine/src/core/checks.rs:324` |
| ENGL-08 | S3 | An aborted or parked draft resets a failed-save mark on the project text | `crates/engine/src/core/draft.rs:182 take_back` (`self.project_modified = draft.project_modified;`); `crates/engine/src/core/save.rs:182 mark_text_unsaved`; `crates/app/src/shell/saving.rs save_failed` (drops marks when `self.engine` is `None`) |
| ENGL-10 | S3 | `schematic.used_designators` is read and never written | read at `crates/engine/src/core/engine_open.rs:146`; no writer; default at `crates/engine/src/project/project_file/defaults.rs:254`; tracker set at `crates/engine/src/core/commit.rs:362 set_refdes_tracker` |

Re-anchoring: all six still hold. Part of ENGL-01's fix already exists: `LibraryManager` collects table problems separately from `Project` (`crates/engine/src/library/manager.rs:136 problems`, merged into `load_errors` at `engine_open.rs:131`). The audit's "return the problems in a Vec" for tables is therefore not needed; the project only has to stop failing on them. KNOWN-135 and KNOWN-136 of `known-open.md` (a backup that fails at quit reaches stderr only; a backup cut short by a full disk would be copied back by the rollback) touch the same backup code; step 6 below fixes the second by never leaving a partial archive, the first stays open (the window is gone at quit; nothing to show).

## How the code works today

`Engine::open_early` (`engine_open.rs:25`) takes the project branch when `<stem>.kicad_pro` is a file. It calls `Project::open`, which reads and parses the `.kicad_pro`, the `.kicad_prl` and the project, user and stock `sym-lib-table` and `fp-lib-table` with `?`. Any failure is `OpenError::Project` and nothing opens. `project.board_file` and `root_schematics` come from the project, so there is no board without a project in this branch.

`apply_with` (`engine_apply.rs:32`) calls `run_with` (pickers mutate the design), then `design_block::apply(&files)` (writes files, `project.create` among them), then:

```rust
if let Some(project_file) = self.created_project(&files) {
    self.adopt_created_project(&project_file).map_err(|error| refuse(error.to_string()))?;
}
```

and only afterwards `record(&pickers, &diff)` and the undo push. `?` returns with the pickers dropped. `save_board_project_into` (`board_project.rs:135`) and `save_legacy_schematic_project` (`sch_project.rs:114`) write `.kicad_pro` and `.kicad_prl` and then call `adopt_created_project(...)?`; on failure the save reports an error although the files are written, and `board_project_pending` and `self.project` stay stale.

`ZipWriter` (`zip.rs`) appends to a `Vec<u8>` (`bytes`) and a `Vec<u8>` central directory, with `u32` offsets and a `u16` count. `archive()` (`archiver.rs:103`) reads each file whole with `std::fs::read`, adds it, calls `finish()` for the full `Vec` and writes it with `atomic_file::write`. `files_to_archive` walks the folder recursively (KiCad's `project_archiver.cpp` does too). The extension list includes `json`. `zip_into` (`first_save.rs:142`) treats any `Ok` as success; `Engine::backup_before_first_save` turns a `BackupFailed` into a `SaveError` whose text says "Save again to save without a backup, or turn off automatic backup in Preferences", so a loud failure already has a user path.

`take_back` (`draft.rs:182`) restores `modified` as `draft.modified ∪ marked` but sets `project_modified` and `drc_rules_modified` from the snapshot taken at `begin_draft`. `mark_unsaved(doc)` is draft aware; `mark_text_unsaved` is not.

## Work, in order

1. **Lenient `Project::open_with` (ENGL-01).**
   - Add `pub problems: Vec<String>` to `Project`. A `.kicad_prl` that fails to read or parse: use `None` (the engine then creates default local settings on demand, as it does for a missing file) and push `"{path}: {error}. Kelvin uses the default view settings; the file is left as it is."`.
   - In the `tables` closure, a table that fails to load (project, user or stock) is skipped. Do not push a problem for it: `LibraryManager::problems()` already reports the same file (`engine_open.rs:131` merges it into `load_errors`). Verify by test that each bad table is reported exactly once.
   - A `.kicad_pro` that does not parse stays an error of `open_with` (`ProjectError::ProjectFile`); callers that need strictness keep it. Do not change the signature of `Project::open`; the 9 callers (`ax/studio.rs:91`, `ax/cli/pcb_render.rs:199`, `app/shell/export_studio.rs:45`, `first_picture.rs:142`, `plot.rs:167`, `sch_copy_text.rs:138`, `sch_project.rs:139`, `sch/plot/job.rs:126`, `engine_open.rs:42`) read optional extras and use `.ok()` or `?` as they do now.

2. **Open without the project when only the `.kicad_pro` is damaged (ENGL-01).** In `open_early`, when `Project::open(&project_file)` returns `ProjectError::ProjectFile` or an `Io` error on the project file, push `"{project_file}: {error}. Kelvin opened the design files without the project; the project file is left as it is."` to `load_errors` and continue as if no project exists: set `project = None`, resolve the design files as `<stem>.kicad_pcb` and `<stem>.kicad_sch` when they are files (when the asked path is a `.kicad_pcb` or `.kicad_sch`, that file), and return the original error only when neither exists. Reuse the existing no-project branches (`load_fixed`, `load_board`); restructure the `if project_file.is_file() { ... } else if ...` chain into a small function `open_without_project(path, extension, &mut load_errors)` instead of copying the branches. Extend `load_errors` with `project.problems` after `library_manager.problems()`.
   Decision: the damaged `.kicad_pro` is never written. Evidence that nothing rewrites it: `save_board_project_into` creates a project only when `!project_file.exists()` (`board_project.rs:155`), `save_legacy_schematic_project` returns early when it exists (`sch_project.rs:118`), and `created_project` only fires when `self.project.is_none()` and the batch itself wrote the path. State this in a test, not a comment.
   Trap: `board_project_pending` is `project.is_none() && board.is_some()` (`engine_open.rs:98`); with a damaged project it stays true and every save re-checks `exists()`. That is intended. Project settings commands answer "the design has no project file"; add the damaged file's name to that error when `load_errors` holds a project entry (`core/commit.rs:784 no_project`), so the user is not told a file is missing that is in the folder. Keep the change to that one message.

3. **Adoption failure is a warning (ENGL-05).** In `apply_with`, replace the `?` with: on `Err(error)` push `format!("{}: the new project file could not be read: {error}", path)` to `self.load_errors` and go on to `record`. In `save_board_project_into` and `save_legacy_schematic_project` do the same: the files are written, so the save succeeds, `self.project` stays `None`, `board_project_pending` is cleared only when adoption worked (so the next save retries `adopt`, not a rewrite: `exists()` is true, so add `else if self.project.is_none() && project_file.exists()` retry of `adopt_created_project` before `board_project_pending = false`). Reason: the files exist on disk; failing the batch lies about the disk and loses the edit's undo entry. Trap: `adopt_created_project` sets `self.project_modified = false` and `settings_moved = false`; keep that only on success.

4. **Rules file and drawing sheet (ENGL-07).** `design.drc_rules = ...` becomes `crate::richio::read_utf8_text(&file)` (exists at `richio.rs:40`): on `Ok(text)` `Some(text)`, on `NotFound` `None` without a message (a rules file is optional), on any other error `None` plus `load_errors` `"{file}: {error}. DRC runs without its custom rules."`. For the drawing sheet: when `project.schematic_drawing_sheet_file` is `Some(path)` and `read_drawing_sheet` fails, push `"{path}: {error}. Kelvin uses the default drawing sheet for page output."` and keep the default sheet. Same for the board's drawing sheet if it has its own field (`board_drawing_sheet_file`; check how `reload_drawing_sheet` at `:191` is used and apply the same message there; it has no `&mut Vec<String>`, so give it a return value `Option<String>` and let the two callers in `engine_apply.rs:220,223,238` push it to `self.load_errors`).

5. **Draft marks (ENGL-08).** Add `project_marked_in_draft: bool` to `Engine`. `mark_text_unsaved(TextKind::Project)` sets it when `self.drafting.is_some()`. `take_back` restores `self.project_modified = draft.project_modified || std::mem::take(&mut self.project_marked_in_draft)`. In the app, `saving.rs save_failed` (`:~190`) drops marks when `self.engine` is `None` (the engine is away on a command): keep them in a `Vec<(Option<DocId>, Option<TextKind>)>` field of `Saving`'s owner `State` (`pending_unsaved`, a `Tab` field; run the `classified!` list and `stack_tests.rs` size limit check, `State` must stay below 28,864 bytes, so box it if it grows) and apply them in `take_engine_back` (`engine_away.rs`) right after `self.engine = Some(engine)`. Trap: `take_engine_back` is S2a's area; touch one line there and name it in the commit message.

6. **The backup writer (ENGL-06).**
   - Rewrite `ZipWriter` to stream: `ZipWriter<W: Write>` writing local headers and payloads into `W`, keeping only the central directory in memory, tracking the offset as `u64`. `add` returns `Result<(), ZipError>`; new variant `ZipError::TooLarge(String)` for: more than `u16::MAX - 1` entries, an offset or payload or file size above `u32::MAX - 1`, a name longer than `u16::MAX`. `finish` returns `Result<W, ZipError>`. Do not write zip64 records: the first-save backup is a safety net, and a clear refusal ("this folder holds more than 65,535 files of the backed-up kinds") is correct, the user can save without it (the existing message offers that).
   - `archive()` writes through `atomic_file::write_with` (`pub(crate)`, `atomic_file.rs:94`) so a failure leaves no partial archive and the file appears only when whole. One file in memory at a time. Keep the `Report::Error` behaviour for unreadable single files. Keep `files_to_archive` unchanged: the walk is KiCad's, and changing the set of backed-up files is a different decision.
   - `archive` returns `ArchiveError::TooLarge` mapped from `ZipError::TooLarge`; `zip_into` already maps any `ArchiveError` to `BackupFailed`.
   - Existing readers: `zip::entries` and `unarchive` keep working on archives made by the old writer; the byte layout of small archives must not change (the deviations file says "the archive has the same entries and bytes", `docs/deviations.md:790`). Compare old and new output for the existing fixtures in `manager_tests.rs`.
   Deviation entry in `docs/deviations.md` (class "loses or corrupts work"): KiCad's `project_archiver.cpp` relies on wxZip, which fails loudly; Kelvin's hand-written writer used to wrap silently. Leave `Decided:` as `pending: orchestrator`.

7. **`used_designators` (ENGL-10).** Before KiCad writes a schematic project it serialises the tracker (`eeschema/schematic_settings.cpp`, parameter `used_designators` via `m_refDesTracker->Serialize()`); read that file in `D:/kelvin/ref/kicad` to copy the exact rule, including when it writes the empty string. In `save_project_into` (`save.rs:223`), before `project.file.write()`, set `schematic.used_designators` to `self.design.refdes_tracker.serialize()`. At the start of `write_modified`, when a schematic and a project exist and the serialised tracker differs from the value in `project.file`, set `self.project_modified = true`. Reason: a command changes the tracker through `Commit::set_refdes_tracker` (`commit.rs:362`) without a picker, so no existing flag sees it. Trap: the tracker is intentionally not part of undo (KiCad keeps it too); do not add it to pickers.

## Proof

| Finding | Reproduction before | After |
| --- | --- | --- |
| ENGL-01 | In a scratch copy of `D:/kelvin/ref/kicad/demos/pic_programmer`, write a 0-byte `pic_programmer.kicad_pro`; `Engine::open(.../pic_programmer.kicad_pcb)` returns `Err`. Repeat with a `fp-lib-table` containing `(garbage` (project and user folder via the settings-dir override) and a `.kicad_prl` containing `{`. | `Engine::open` succeeds; `load_errors()` names the damaged file once; the damaged file's bytes are unchanged after `save()` of an edit. |
| ENGL-05 | Standalone `.kicad_sch`, global `fp-lib-table` holding `(garbage` (S1b step 1 makes this open fine, so inject the failure with an unreadable `.kicad_pro` permission or a directory in its place), apply `[project.create, a symbol move]`: `can_undo()` is `false`, revision unchanged. | The batch applies, `can_undo()` is true, `modified()` holds the sheet, `load_errors()` names the project file. |
| ENGL-06 | A scratch folder with 70,000 small `*.json` files beside a project; `backup_before_first_save` returns `Ok` and the archive lists the wrong count (debug build: panic on `count += 1`). | Returns `Err(BackupFailed)`; no `.zip` file is left in the backup folder. A normal project's archive equals the old writer's bytes. |
| ENGL-07 | `.kicad_dru` containing byte `0xE9` in a comment: `design().drc_rules` is `None`, `load_errors()` empty. | `drc_rules` holds the text; a `.kicad_dru` that is a directory gives a `load_errors` entry. |
| ENGL-08 | Unit test in `draft.rs`: `begin_draft`, `extend_draft` with any edit, `mark_text_unsaved(Project)`, `abort_draft`: `project_modified()` is false. | true. App half: `save_failed` with `self.engine == None` then `take_engine_back` keeps the mark (test in `saving.rs`). |
| ENGL-10 | `reuse_designators=false`, annotate R1..R3, delete R3, save, reopen, annotate a new resistor: gets R3. | gets R4. |

New tests and their kind (each must be seen failing with the named line broken):
- `a_damaged_prl_table_or_project_file_does_not_stop_the_design_opening` (one test per file kind, `crates/engine/src/core/open_tests.rs` or beside `project::manager_tests`): guards a contract (the user's files, file format case outside the corpus).
- `a_damaged_project_file_is_never_rewritten_by_a_save`: guards a contract.
- `a_batch_whose_project_adoption_fails_is_still_undoable`: pins ENGL-05.
- `a_backup_of_more_than_65535_entries_fails_and_leaves_no_archive` (use a `ZipWriter` over a sink with synthetic entries, not 70,000 files on disk): pins ENGL-06.
- `a_rules_file_in_latin_1_is_read`: pins ENGL-07.
- `a_project_mark_made_while_a_draft_is_open_survives_abort_and_park`: pins ENGL-08.
- `deleted_designators_are_not_reused_after_a_reopen_when_the_project_says_so`: pins ENGL-10 (property over N annotate/delete rounds is welcome).

Gates after the change: `cargo xtask roundtrip` (project files must stay byte identical when nothing sets the tracker; run on the corpus subset that has `.kicad_pro` and `schematic.used_designators` set, expect the written string equal to the read one), `cargo xtask oracle` kinds that read project files, `kelvin-engine` project and save suites.

## Out of scope

- Disk stamps, locks, save refusal: S1a. The window's reaction to `load_errors`: it already shows them; do not restyle.
- Which files the backup walk includes: unchanged (KiCad parity).
- zip64 writing. Not done; see step 6.
- The recovery offer at open (autosave files), cancel handling: S1e.
- Failed `local-history` commit messages (KNOWN-136, first clause) and the missing `.bak` of library tables: not in this track's findings; listed for the orchestrator.

## Owner decisions

None. Defaults taken: loud failure for oversized backups instead of zip64; a damaged `.kicad_pro` opens the design without a project and is never rewritten.

## Dropped

None. Not verified: whether KiCad's `eeschema/schematic_settings.cpp` writes `used_designators` only when `reuse_designators` is false (step 7 tells the executor to read it before coding); that the 70,000-file case panics in a debug build as the audit says (read, not run); how `core/commit.rs:784 no_project` is reached by the app's project settings dialogs.
