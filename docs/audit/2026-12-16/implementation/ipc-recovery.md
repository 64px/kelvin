# S-IPC-04: the recovery copy and Restore leave the frame thread

The Windows build passed the three recovery tests and the theme scan. The variables restore test uses the synchronous fallback. The live app path remains unverified. See [integration results](../README.md).

## Original handoff

Status: written on the Mac. **Not compiled, not run, no gate run.** `rustfmt` parses both files. No build, GUI, git write or network use.

The Windows theme-check reported two new frame-thread places: the project file read in `keep_project_file` (`autosave.rs`) and `apply_batch` in `restore_discarded` (`api_host.rs`). No budget or scan rule changed.

## Change

| Work | Before | Now |
| --- | --- | --- |
| Recovery copy (board, sheets, project file) | frame thread | history worker, `State::recovery_copy` returns `Poll<bool>` |
| Project file read | `std::fs::read` in the app | the history saver reads `source_path` itself |
| `RevertDocument`, `SetTextVariables` replace | handled after a blocking copy | the request stays at the head of `ApiHost::waiting` until the copy is stored |
| Restore of a design | blocking copy, then swap | `Autosave::restoring` polls the copy, then swaps |
| Restore of text variables | `apply_batch` on the frame thread | `engine_send_checked` (engine-away path), then `save_project` |

## Guarantees

- A destructive step starts only after its copy reports success. A failed copy refuses, as before.
- A copy counts only for the same `engine_nonce` and revision. An edit made meanwhile starts a new copy.
- No copy starts and no held step runs while the engine is away or a save is running.
- A request whose client already got the busy reply (30 s) is dropped and changes nothing.
- Later requests wait behind a held one, so their order is kept. They also wait while a Restore is pending.
- The connection's project binding is checked again when a held request resumes.
- The copy is the autosave's `writing` job, so `close_autosave` and a save wait for it.
- A restore stays on the stack until its copy is stored. A failed variables restore goes back on the stack.
- A poll that handles nothing leaves selection, view and canvas alone.

## Behaviour that differs

- Both kinds of request now answer a few frames later.
- Restore of a design with unsaved edits finishes a few frames after the click. With none, it is immediate.
- Restore of text variables now goes through the normal command path, so the usual applied-command notice can show before "Restored".
- A Restore pending on a tab that is put behind another finishes when that tab is in front again.

## Still on the frame thread

`autosave_snapshot` (as in the timed autosave), `disk_changes` before a design swap, and `save_project` after a variables restore (the IPC handler writes the same file the same way).

## Proof for the parent (Windows)

```sh
cargo check --workspace --all-targets
cargo test -p kelvin-app api_host
cargo test -p kelvin-app autosave
cargo xtask theme-check
cargo xtask comments
cargo xtask swallow
cargo xtask dup-fn
cargo xtask file-size
cargo xtask dead-pub
cargo xtask test-bar
```

Static counts on the Mac: `autosave.rs` file 5, wait 6, settings 3 (equal to the budget); `api_host.rs` outside tests has no scanned place.

| Test | Change that must make it fail (not run) |
| --- | --- |
| `contract_a_recovery_copy_of_a_design_edited_while_it_was_written_does_not_count` | `autosave.rs` `recovery_copy`: replace `!kept \|\| copy.of == of` with `true` |
| `restore_brings_back_what_a_client_s_revert_discarded_…` (existing) | `document.rs`: drop `self.reverted = Some(previous)` |
| `restore_brings_back_the_text_variables_…` (existing) | `api_host.rs` `save_restored_variables`: skip `save_project` |

No test covers: a refused copy, an abandoned held request, a Restore pending while requests arrive, or the engine-away path of the variables restore (the tests take the synchronous fallback).

This replaces the line "The recovery write runs on the interface thread" in `ipc-state.md`.
