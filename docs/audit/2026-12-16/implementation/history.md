# History size limit fails on Windows

Branch `v02`, edited in place, not committed. Nothing was built or run. The parent proves the fix on Windows.

## Integration change

Windows deletes a swap lock on handle close. Acquisition now refuses any surviving sibling file without deleting it. The regression test also checks that an unrelated file survives. A trim takes the history lock before cleanup, and Windows locks the swap location before it restores a missing directory.

## Failure

`~/kelvin-build/release-exec/access-1216/engine5.log`: `enforce_size_limit(400_000)` returned `false` at `vcs/tests_savers.rs:293` and `:338`.

## Cause

The uncommitted `HistoryLock` change keeps a handle open on `.history/.repo.lock` for the life of the lock (share mode: read only, delete on close). `enforce_size_limit` renames `.history` to `.history_old` while it holds the lock. Windows does not rename a directory with an open file inside, so the rename fails after its retries and the function returns `false`. The size limit never trimmed on Windows. The earlier lock closed its handle at once, so the rename worked.

Evidence:

- Both tests print `ok` in `release-exec/studio/records/first-run-43bf3a980/suite.log` and `release-exec/o2a-1213/root-65821dd18/full.log` (2026-12-13, the same worktree path, before this change).
- Both failing calls reach that rename with a history over the limit. The calls that return early (limit 0, history under the limit) come before it in the same test and passed.
- The cause is read from the code. It was not reproduced, because this task ran no build and no Windows process.

Path length is not the cause. The longest path of the trim, `C:/kelvin-build/tmp-v02-seat-app1/access16/kelvin-vcs-<pid>-<n>/board/.history_trim/.git/objects/pack/pack-<40 hex>.idx`, is about 150 characters, under the 260 limit.

## Fix

| Where | Change |
| --- | --- |
| `vcs/local_history.rs` `into_swap_guard` | On Windows the swap takes a second lock beside the directory, `<history>_swap.lock`, then releases `.repo.lock`. Elsewhere it keeps `.repo.lock`, as before |
| `vcs/local_history.rs` `acquire` | On Windows, after it takes `.repo.lock`, it refuses while a process holds the swap lock. A swap lock file that no process holds is removed |
| `vcs/history_limit.rs` | Takes the swap lock before the two renames and keeps it until the function returns |
| `vcs/recovery_offer.rs` `is_locked` | Also true while the swap lock exists, so the first save keeps waiting |

Writers stay shut out for the whole swap. The swap lock is taken while `.repo.lock` is held, and each writer checks it after it takes `.repo.lock`. A writer that opens `.repo.lock` in that window closes it at once, and `fs_retry::rename` retries past it. A crash closes both handles, and Windows deletes both files.

The tagged commits, the rebuild, the rollback of a failed rename and the assertions of both failing tests did not change.

## New test

`a_history_being_swapped_can_be_renamed_and_keeps_other_writers_out` in `vcs/tests_history.rs`. It was not run, and its mutations were not tried.

## Proof on Windows

`cargo te vcs`, `cargo check --workspace --all-targets`, `cargo xtask comments`, `cargo xtask file-size`.

| Change (one at a time) | Test that must fail |
| --- | --- |
| Windows `into_swap_guard`: return `Ok(self)` | the new test, and both size limit tests |
| `acquire`: delete the swap lock check | the new test |

## Limits

- A build without this change, or another program that honours only `.repo.lock`, does not see the swap lock. During the rename it can take `.repo.lock`, and a write that ends before a rename retry is lost with the old directory.
- Not changed, older than this fix: `enforce_size_limit` calls `recover_interrupted_swap` before it takes a lock, so a second process can remove `.history_trim` while the first builds it. Outside Windows, the drop of the lock after a swap removes `.history/.repo.lock`, which by then can belong to another process.
