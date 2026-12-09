# S1a Disk stamps and the project lock

| | |
| --- | --- |
| Track | Safety of the user's work |
| Executor | **Sonnet 5.5**: the lead of group S-1 builds this package itself, before it starts its Ember lanes (staffing ruling of 2026-12-09: this is one of the packages that stay with Sonnet). Sonnet 5.5. It builds two mechanisms that the app, the MCP session and the CLI share, and a wrong shape here is expensive. |
| Reviewer | the orchestrator. Before the ruling: orchestrator |
| Size | L, about 1,100 changed lines (engine 450, ax 250, cli 200, tests 200) |
| Depends on | none |
| Blocks | S1b, S1c, S1e (all three touch `core/save.rs`, `shell/saving.rs` or `project_manager/mod.rs` after this package) |
| Owns | `crates/engine/src/core/disk_stamps.rs` (new), `crates/engine/src/core/save.rs`, `crates/engine/src/ax/saved.rs`, `crates/engine/src/core/engine_open.rs` (only the stamp lines), `crates/engine/src/core/mod.rs` (field, `SaveError` helper), `crates/engine/src/project/lockfile.rs`, `crates/engine/src/core/vcs.rs` (only the `REWRITES` list), `crates/ax/src/ax/mod.rs`, `crates/ax/src/claim.rs` (new), `crates/ax/src/update.rs`, `crates/ax/src/stitch.rs`, `crates/ax/src/stackup.rs` (only its call of `stitch::save`), `crates/ax/src/plugin.rs`, `crates/ax/src/cli/api.rs`, `crates/cli/src/session.rs`, `crates/cli/src/surface.rs`, `crates/app/src/vcs/mod.rs` (only the `REWRITES` import), `crates/app/src/project_manager/mod.rs` (only `claim`) |
| Shares | `crates/engine/src/core/save.rs`: this package first, then S1b. `crates/app/src/project_manager/mod.rs`: this package edits `claim` only; S1e edits `open_in_place` later. `crates/ax/src/stitch.rs`: this package only. |

## Outcome

- A save of a design file that another program changed after Kelvin read it is refused with the file named, on every route: the window, `kelvin mcp` (all tools, also `do {save:true, verify:"none"}`), the legacy `save` tool, `kelvin plugin run`, `kelvin pcb update`, `kelvin pcb stitch`, `kelvin api serve`. Nothing is written when one file of the set is stale.
- A second Kelvin process (CLI, MCP, another window) that finds a live process holding the project's lock file refuses to open it for writing and says to use `kelvin mcp --attach` or close the window. A lock left by a crashed process is still taken over, as KiCad does.
- `kelvin pcb update x.kicad_pro` and `kelvin pcb stitch x.kicad_pro` write the board file, never the project file.
- After `vcs.switch`, `vcs.pull`, `vcs.revert`, `vcs.rebase`, `vcs.reset_to_upstream` or `vcs.history_restore` in a `kelvin mcp --full-tools` session, the session holds the files as they are on disk. The next save cannot undo the restore.
- `open {path}` on the design that is already open and saved returns the digest and keeps the undo history.
- The engine offers the app what S1c needs: `Engine::disk_changes()` and `Engine::accept_disk_changes()`.

## Findings covered

| Id | Sev | One line | Anchor in the live tree |
| --- | --- | --- | --- |
| ENGL-02 | S2 | A normal save overwrites files that another program changed | `crates/engine/src/core/save.rs:113 save_writing_board`, `:130 write_modified`; stamps exist only in `crates/engine/src/ax/saved.rs:152 Seen`, `:177 note_disk`, read only by `:211 checked_save_holds` |
| AX-03 | S1 | `do {save:true, verify:"none"}`, the legacy `save` tool and CLI commands skip the disk guard | `crates/ax/src/do_tool.rs:389 run` (sends `{}` to `save` when no check ran); `crates/ax/src/ax/mod.rs:501 save`; guard only in `checked_save_holds` |
| AX-04 | S1 | `kelvin mcp` and the CLI neither read nor take the project lock | `crates/cli/src/session.rs:306 open`, `:43 serve`; `crates/ax/src/ax/mod.rs:142 open`; lock used only at `crates/app/src/project_manager/mod.rs:222 claim` |
| AX-02 | S1 | `kelvin pcb update` and `kelvin pcb stitch` write board text into whatever file they were given | `crates/ax/src/update.rs:41 run` (open) and `:61` (`write_text(Path::new(board), ...)`); `crates/ax/src/stitch.rs:86 save`, `:91 run`; `crates/ax/src/stackup.rs:240` reaches the same `stitch::save` with `options.output.unwrap_or(board)` |
| ENGL-09 | S2 | `--full-tools` Git commands that rewrite files do not reload the design | `crates/cli/src/session.rs:365 vcs_command`; `crates/engine/src/core/vcs.rs:709 vcs_command(engine: Option<&Engine>, ...)`; app list `crates/app/src/vcs/mod.rs:430 REWRITES` |
| ENG2-12 | S3 | Same fault seen from the session tool list | `crates/cli/src/session.rs:365 vcs_command`, registered at `:291`; `core/vcs.rs:684 history_restore` |
| AX-17 | S3 | `open` on the open design reloads it and drops undo history without saying so | `crates/cli/src/surface.rs:98 open_local` (calls `agent_open` whenever nothing is unsaved); `crates/cli/src/session.rs:35 adopt` |

Re-anchoring result: all seven still hold in the live tree. The audit's line for ENGL-02 (`save.rs:63`) is now `save.rs:113`; the call that matters is still the unconditional `crate::atomic_file::write_text` in `write_document` (`save.rs:48`) and `LaterWrites::write_noting` (`save.rs:314`).

## How the code works today

**Stamps.** `Engine::open_early` ends with `engine.note_design_files()` (`engine_open.rs:185`), which stats the board, every sheet, the project and the rules file and stores `(len, mtime)` in `ax_cache.0.seen`, a `Mutex<BTreeMap<PathBuf, Option<(u64, SystemTime)>>>` defined in `ax/saved.rs:152`. `Engine::save` never reads it. `checked_save_holds` (`ax/saved.rs:211`) reads it for the files that `about_to_write()` (`:196`) lists, but only when the caller passes `checked`. `do_tool.rs:389` passes `checked` only when a check ran, so `verify:"none"` sends `{}`.

`save_writing_board` (`save.rs:113`) calls `write_modified` and then `self.note_disk(&written)` and `self.forget_disk(later.all_files())`. Files in `LaterWrites` (the app's background writes, `save.rs:276`) are written later by `write_noting` (`:314`) on a writer thread, and `forget_disk` removes their stamps. After the first app save nothing is stamped for the board, so a stamp check would be silent from then on. This is the second half of ENGL-02.

**Lock.** `Lockfile` (`crates/engine/src/project/lockfile.rs`) is a port of KiCad's `include/lockfile.h`. `Lockfile::new` does `OpenOptions::create_new` on `~name.lck`, writes `{"hostname","username"}` and drops the file handle. On `AlreadyExists` it reads the owner. `is_locked_by_me()` is true when user and host equal ours. The app's `claim` (`project_manager/mod.rs:222`) overrides such a lock silently:

```rust
if !lock.valid() && (lock.is_locked_by_me() || override_foreign) {
    lock.override_lock(true);
}
```

So two Kelvin processes of one user on one host cannot tell a live holder from a stale file. The CLI, the MCP session and every `Engine::open` caller outside the app never call `Lockfile`.

**CLI.** `cli/session.rs` holds one `Session { engine, opened, views, plugins, .. }`. `adopt()` (`:35`) replaces the engine. `open` (`:306`) is the legacy tool; the v2 `open` is `surface.rs:98 open_local`, which calls `agent_open` (`session.rs:86`) unless unsaved edits exist. `vcs_command` (`:365`) passes `session.engine.as_ref()` to the engine's `vcs_command`, which takes `Option<&Engine>` and cannot reload.

**Write routes that skip the engine.** `ax/update.rs:61` and `ax/stitch.rs:86` render the board and `write_text` it to the path the user typed.

## Work, in order

1. **New file `crates/engine/src/core/disk_stamps.rs`.** Move `Written`, `on_disk`, `Seen`, `note_disk`, `forget_disk` out of `ax/saved.rs`. Name the new types so they do not clash with the existing `core::stamp::Stamp` (revision stamps):
   ```rust
   #[derive(Clone, Copy, PartialEq, Eq, Debug)]
   pub struct DiskStamp { len: u64, modified: SystemTime }   // None in the map = the file was absent
   #[derive(Clone, Default, Debug)]
   pub struct DiskStamps(Arc<Mutex<BTreeMap<PathBuf, Option<DiskStamp>>>>);
   impl DiskStamps {
       pub fn note<'a>(&self, files: impl IntoIterator<Item = &'a Path>);
       pub fn forget<'a>(&self, files: impl IntoIterator<Item = &'a Path>);
       pub fn changed(&self, files: &[PathBuf]) -> Vec<PathBuf>;   // known entry that differs from now
   }
   #[derive(Debug)] pub struct ChangedOnDisk(pub Vec<PathBuf>);   // Display, Error
   ```
   Decision: an `Arc` handle, not a plain field behind `&mut self`. Reason: `LaterWrites` runs on the app's writer thread without the engine and must note each file right after it wrote it. A file with no entry is unknown and never reported (same rule as today).
   `ChangedOnDisk` Display must keep the words the existing test asserts: `"{file} was written on disk after Kelvin read it, and a save would lose that"` (`crates/cli/src/replay.rs:868 attack3_a_track_added_on_disk_by_another_program_is_not_overwritten` matches `"was written on disk"`). With several files list them comma separated.
   Add the field `disk: DiskStamps` to `Engine`. There are three struct literals: `engine_open.rs:182` (`open_early`), `engine_open.rs:250` (`drawing_sheet_engine`) and `core/mod.rs:779` (the empty engine); grep `ax_cache: Default::default()`. Delete the `seen` slot from `ax::Cache` and make `note_design_files`, `note_disk`, `forget_disk` thin methods of `Engine` over `self.disk`.

2. **Stamp before reading.** In `open_early` take `DiskStamps::note` for `path`, `project_file`, and the same-stem `.kicad_pcb` and `.kicad_sch` at the very top, before any read. At the end keep today's `note_design_files()`, but where a file has an earlier stamp that differs from the late one, keep the earlier one (so a change during the load shows up as a conflict at the first save). Reason: the load takes up to seconds on large boards and the stamp taken after it hides an edit made during it. Sub-sheets found only while parsing are stamped at the end only; say so in a comment-free way in the commit message, not in code.

3. **The check at the funnel.** In `save.rs`:
   - Make `about_to_write()` (now in `ax/saved.rs:196`) a `pub(crate) fn files_to_write(&self) -> Vec<PathBuf>` in `save.rs`, unchanged in logic.
   - Add `fn check_disk(&self, files: &[PathBuf]) -> Result<(), SaveError>`. On a difference return `SaveError { path: first, error: io::Error::other(ChangedOnDisk(files)) }`. Add `impl SaveError { pub fn changed_on_disk(&self) -> Option<&[PathBuf]> }` that downcasts `self.error.get_ref()`. Reason: `SaveError { path, error }` is built at 25 sites; a new field would touch all of them.
   - Call `check_disk` first thing in `write_modified` (before `backup_before_first_save`, so a refused save has no side effect), in `save_library` and `save_footprint` for their one target, and in `save_project` for the project path. Do not call it in `save_board_copy` or `save_schematic_copy` (they write new paths).
   - `pub fn disk_changes(&self) -> Vec<PathBuf>` (the files of `files_to_write()` plus the whole design file list that `note_design_files` stamps, so the app can warn before any edit) and `pub fn accept_disk_changes(&self)` (re-stamp every known file as it is now). Document nothing in code; the names carry it.

4. **Stamp after every write, including background writes.** In `save_writing_board` replace `self.note_disk(&written); self.forget_disk(later.all_files());` with `self.disk.note(written)`. Give `LaterWrites` a `stamps: DiskStamps` clone (set in `save_writing_board` when it builds `later`) and call `self.stamps.note([path])` inside `write_noting` right after each successful `atomic_file::write*`. Also note the project file in `adopt_created_project` (`sch_project.rs:138`) and the three files `save_board_project_into` writes (`board_project.rs:163`), because they are written outside `write_modified`. Trap: do not note a file whose write failed; `write_noting` returns at the first failure.

5. **`checked_save_holds`** keeps the revision, identity and "no check covers" tests and loses its own disk comparison (it is now the engine's). Check order stays: the cheap tests first, then `check_disk(&files_to_write())`, so the message text is unchanged for existing callers. `crates/ax/src/ax/mod.rs:501 save` maps a `changed_on_disk()` error to `AxError::new(Fault::Refused, None, "nothing was written: ...", hint)` with the hint `open {path} with discard: true to read the files from disk again, then repeat the change`. There is no `overwrite` argument on `do`, `save` or `plugin run`. Reason: an agent that lost the race should re-read, and the `do` schema is held to a byte budget (`crates/cli/src/session.rs` test `the_agent_tool_list_is_ten_tools_within_6000_bytes` and the v2 budget tests in `surface.rs`). The only override is `Engine::accept_disk_changes()`, used by the window (S1c).

6. **Lock liveness in `lockfile.rs`.** Keep the file format byte for byte (KiCad's `{"hostname","username"}`). Add an OS advisory lock on the lock file's own handle:
   - `Lockfile` gets `handle: Option<std::fs::File>`. After `create_new` succeeds (and after `override_lock` rewrites the file) open or keep the handle and call `File::try_lock()`; ignore `TryLockError::Error` kinds that mean "not supported" (network and cloud volumes): then liveness is unknown and the old KiCad rule applies.
   - On `AlreadyExists`, probe: open the file read-only and `try_lock_shared()`. `WouldBlock` means a live process holds it; success means nobody does (release at once).
   - A process-wide `static HELD: Mutex<BTreeSet<PathBuf>>` of lock paths this process holds. A path in it is "ours", not "another process", so two tabs of one window keep working.
   - `pub fn held_by_other_process(&self) -> bool` and a free `pub fn live_holder(file: &Path) -> Option<(String, String)>` (user, host) that probes without taking the lock.
   - `pub fn project_lock_files(file: &Path) -> Vec<PathBuf>`: the list `claim` builds today (project file, plus `.kicad_sch` and `.kicad_pcb` beside it when they exist; the file itself when it is not a project). Move that expression out of `project_manager/mod.rs:227-229`.
   - In `project_manager::claim` change the override rule to `(lock.is_locked_by_me() && !lock.held_by_other_process()) || override_foreign`. The existing `Prompt::Locked` dialog of the project manager (reached when `claim` returns `None`) still lets the user open anyway with `override_foreign = true`: the user decides. For a live foreign holder that prompt must name the holder; its text today comes from `lock.username` and `lock.hostname`, which are filled in the `AlreadyExists` branch.
   Trap: `std::fs::File::try_lock` holds per open file description. A second `Lockfile::new` in the same process opens a new description and would fail; that is why the `HELD` set is needed. Trap: on `Drop` the existing `unlock_file` removes the file; keep that, and drop the handle after removal.

7. **`crates/ax/src/claim.rs` (new).** `pub struct Claim(Vec<Lockfile>)` and `pub fn take(file: &Path) -> Result<Claim, String>`. For each file of `project_lock_files(file)`: `Lockfile::new`; if `!valid()` and `held_by_other_process()` return the refusal `"{name} is open in Kelvin (locked by {user} on {host}). Use `kelvin mcp --attach` to work in that window, or close it first."`; if `!valid()` and not live, `override_lock(true)` (stale). The app skips locks when `rune::is_headless()` or under `cfg!(test)` (`project_manager/mod.rs:158 session`, `:167 locking`); the CLI has no Rune, so `claim::take` always takes the locks. Tests that open a design twice in one process stay green because of the `HELD` set of step 6.
   Call `claim::take` before `Engine::open` at: `cli/src/session.rs:43 serve` and `:306 open`, `session.rs:86 agent_open` (so v2 `open` takes it), `ax/src/update.rs:41`, `ax/src/stitch.rs:99`, `ax/src/stackup.rs:205`, `ax/src/plugin.rs:82` (only when the run saves, that is not `--preview`), `ax/src/cli/api.rs:47`. Keep the `Claim` in `Session` (new field, replaced on the next successful open) or in the local variable of the one-shot `run`. Read-only openers (`ax/src/models.rs:74`, `ax/src/ax/shell.rs:353`, which serve `kelvin ax summary/find/check/render`) take no claim: they never write, and the stamp guard covers a stray save.
   Order inside `agent_open`: take the new claim, open, and only then drop the old claim; a failed open keeps the old design and its claim.

8. **One reload path for rewritten files (ENGL-09, ENG2-12).** Move the `REWRITES` list from `app/src/vcs/mod.rs:430` to `crates/engine/src/core/vcs.rs` as `pub const REWRITES: &[&str]`; the app imports it. In `cli/session.rs` add `Session::reload(&mut self) -> Result<(), String>` that reopens `self.opened` through the same function as `open` (keeps the claim, resets `views` and `plugins` like `adopt`). In `vcs_command`: when `REWRITES.contains(&def.name)` and the engine has unsaved changes (`modified`, `project_modified`, `drc_rules_modified`), refuse unless the arguments hold `discard: true`; strip `discard` before calling `run_vcs_command`. After a successful rewriting command call `session.reload()` and add `"reloaded": true` to the reply. Trap: `args::schema(def.args)` builds the tool schema from the command's `ArgDef`s; add `discard` to the schema of those six tools in `cli/session.rs`, not to the engine command (the app has its own reload).

9. **AX-02.** `update.rs`: replace the `backup_before_first_save` + `write_text(Path::new(board), ...)` pair with `engine.save()`; print `Saved {path}` for each path in the returned list. `stitch.rs`: `save(engine, path)` becomes `save(engine, output: Option<&Path>)`: with `None` call `engine.save()`; with `Some(path)` require extension `kicad_pcb` (else return an error naming the extension) and then keep today's `backup_before_first_save` + `write_text`, because `-o` is a copy and must not trip the stamp guard. `stackup.rs:240` passes `options.output` (an `Option`) instead of `unwrap_or(board)`. Reason: `Engine::open` accepts `.kicad_pro` and `.kicad_sch`; only the engine knows which file is the board.

10. **AX-17.** `surface.rs:98 open_local`: when `is_open(session, asked)` and no unsaved changes and `args["discard"] != true`, return the digest of the held engine (`local_call(session, "summary", json!({}))`) with the first line `note: this design is already open; undo history is kept; discard: true reads the files again`. Edit the tool description string (`surface.rs:32` neighbourhood; the line that says "Needed only for this digest") to say so. Check the v2 tool-list byte budget test after the edit.

## Proof

Write each test first and watch it fail on the unchanged code. New tests, with kind:

| Test (suggested name) | Where | Kind |
| --- | --- | --- |
| `a_save_refuses_a_design_file_that_changed_on_disk_and_writes_nothing` (two processes simulated by a second `Engine` that saves; first engine saves; assert error names the file and no file changed) | `crates/engine/src/core/save_tests.rs` or the existing save test module | guards a contract: the user's files |
| `a_background_write_leaves_a_stamp_so_the_next_save_is_checked` (save through `save_board_later`, run `LaterWrites::write`, change the file, save again: refused) | same | pins the second half of ENGL-02 |
| `a_file_changed_while_the_design_loaded_is_reported_at_the_first_save` | same | logic no gate reaches |
| `a_lock_held_by_a_live_handle_is_reported_and_a_dead_one_is_not` (hold `File::try_lock` on a lock path in the test; `live_holder` must say yes; drop it; must say no) | `crates/engine/src/project/manager_tests.rs` | guards a contract: lock |
| `kelvin_ax_claim_refuses_a_project_whose_lock_a_live_process_holds_and_names_attach` | `crates/ax/src/claim.rs` tests | guards a contract: CLI/MCP |
| extend `attack3_a_track_added_on_disk_by_another_program_is_not_overwritten` with `verify: "none"` and the legacy `save` | `crates/cli/src/replay.rs` | pins AX-03 |
| `a_history_restore_in_a_full_tools_session_is_not_undone_by_the_next_save` | `crates/cli/src/session.rs` tests | pins ENGL-09 and ENG2-12 |
| `update_and_stitch_given_a_project_file_leave_it_untouched` | `crates/ax/src/update.rs`, `stitch.rs` tests | pins AX-02 |
| `open_of_the_open_design_keeps_the_undo_history` | `crates/cli/src/surface.rs` tests | pins AX-17 |

Before committing each test, break the line it names (remove the `check_disk` call, return `false` from the liveness probe, drop the `reload()` call) and watch it fail; restore.

Reproductions to run by hand before and after, on a copy of `D:/kelvin/ref/kicad/demos/pic_programmer`:
- ENGL-02 / AX-03: open with `kelvin mcp --full-tools`, `touch` the board from a shell and append a track with a second engine, call `save`. Before: file replaced. After: error naming the board, file unchanged.
- AX-04: run `kelvin-app` on the copy (it holds the lock), then `kelvin mcp copy/pic_programmer.kicad_pro` and call `open`. Before: opens. After: refusal that names `--attach`. Do not run the app on this MacBook's screen; the unit test with a held handle is the proof here and the window run is for the Mac mini (AGENTS.md: GUIs on the mini).
- AX-02: `kelvin pcb update copy/pic_programmer.kicad_pro`; `cmp` the `.kicad_pro` before and after.
- ENGL-09: in a `--full-tools` session commit, edit, `save`, `vcs.history_restore` to the earlier commit, `save`, `git diff` must be empty.

Also run: `cargo xtask roundtrip` (saves must stay byte identical) and the existing `kelvin-ax`, `kelvin-cli` and `kelvin-engine` suites for `save`, `lock`, `replay`.

## Out of scope

- Telling the window user about a change on disk, the Reload / Keep dialog and the periodic check: S1c.
- A file watcher. There is none and none is added; S1c polls.
- Stamps for library files that were never written in this session (`save_library`, `save_footprint` check only entries that exist). A symbol or footprint library changed outside is not detected before its first save here.
- Bad sidecar files at open: S1b.
- `.kicad_prl` is not stamped (Kelvin's own view state).

## Owner decisions

None. Defaults taken: no override argument for agents; the lock refuses at open for write-capable CLI routes and is not taken by read-only `kelvin ax` commands.

## Dropped

None. Not verified: whether any CLI test opens one project from two threads at once; the `HELD` set is process wide and treats that as "ours". Not verified: that macOS APFS, the user's iCloud-synced folders and SMB volumes all honour `flock` through `File::try_lock`; the fallback in step 6 covers refusal, not a volume that accepts the lock and ignores it.

Deviation entries to write in `docs/deviations.md` in the same commit (class "loses or corrupts work"; leave `Decided:` as `pending: orchestrator`): (1) a save refuses files changed on disk since they were read (KiCad `pcbnew/files.cpp` and `eeschema/files-io.cpp` write without checking); (2) a lock of this user and host that a live process holds is no longer overridden silently (KiCad `include/lockfile.h` users override it as stale).
