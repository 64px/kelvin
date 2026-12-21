# 0.2.2 lane fv-save: formal verification of save, autosave and the recovery offer

Branch `022-fv-save`, seat `seat-app2` (PC), the Mac through `lane-cargo` (Unix-only lock tests). Evidence under `~/kelvin-build/022/fv-save/` (TLC outputs in `tlc-final/` and `tlc-deep/`, test logs `replay3.log`, `replay-app.log`, `fixes1.log`, `breaks1.log`, `mac-lock.log`, mutation sweep in `verify/`). Skill: `.claude/skills/verify-save-recovery/SKILL.md`. Models and the one command: `docs/formal/save-recovery/` (`verify.sh`).

Target: rank 1 of `~/kelvin-build/022/fv-targets.md`: crash-safe save, autosave and recovery offer.

## What is checked

TLA+ with TLC 1.7.4 (Java 17). Two models:

- `RecoveryProtocol.tla`: one session of Kelvin on one project with 2 files, a crash between every pair of writes, one outside writer, Unix and Windows lock behaviour. One model action per code step (names in the file point to the function). Properties: `NoLostWork`, `RestoreKeepsOffer`, `PartialSaveKeepsDrafts`, `DraftNeedsNoMark`, `OfferSound`, `NoClobber`, `KeepsWhatItReplaces`, `RestoreNeverReplacesNewer`, `RestoreCanLock`, `NoFalseSaved`. Seven deliberate breaks, each fails the property it guards. Three fix variants (`detachedbackup`, `atomicdraft`, `keepbase`) hold, alone and together.
- `HistoryLock.tla`: three processes, inodes, flock, a stale lock file, Unix as merged in 6e8571f2da, Windows. Properties: `Exclusion`, `HolderHasFile`, `RemovesOnlyOwn`.

## Bounds and numbers (final run, 2026-12-21)

| Run | Result | Distinct states |
| --- | --- | --- |
| clean NoLostWork, Unix | holds (known classes exempt, see below) | 296,817 |
| clean NoLostWork, Windows | holds | 157,661 |
| NoFalseSaved, Windows | holds | 157,661 |
| KeepsWhatItReplaces, NoClobber, RestoreNeverReplacesNewer (QuietRestore) | hold | 296,817 each |
| fixed (all three fixes) NoLostWork | holds | 311,067 |
| deep: NoLostWork Unix, MaxCrash 2, MaxCommits 7 | holds | 1,610,396 |
| deep: NoLostWork and NoFalseSaved Windows, MaxCrash 2, MaxCommits 7 | hold | 593,658 each |
| deep: all three fixes, MaxTok 3, MaxCommits 7, NoLostWork | holds | 7,266,103 |
| lock, Unix as merged | Exclusion, HolderHasFile and RemovesOnlyOwn violated (finding) | 11,795 / 5,223 / 5,027 at the stop |
| lock, Unix, orphan start | Exclusion violated (finding) | 5,735 at the stop |
| lock, Unix, rules A and B | all three hold | 761,718 |
| lock, Unix, rules A and B, orphan start | hold | 159,068 |
| lock, Windows | Exclusion and HolderHasFile hold | 140,024 |
| lock break variants | `noflock` (code before 6e8571f2da), `v-no-a`, `v-no-b`, `v-no-c`, `winshare` each violated | up to 55,000 |

Every line of `matrix.txt` (42) and `matrix-deep.txt` (4) matched its expected outcome in the last run.

"Known classes exempt": `NoLostWork` exempts three states that are findings with their own property: a restore that stopped after its backup commit (`buried`, bug A), a save commit over a draft (`shadowed`, bug B), a draft with no mark behind it (`unmarked`, bug C). Each has its own property that fails on the unfixed model and holds on the fixed one. A run with all three fixes holds `NoLostWork` with the exemptions in place.

## Findings

| | Finding | Status |
| --- | --- | --- |
| A | `restore-buries-draft`: a restore whose overlay stops after the pre-restore backup commit leaves HEAD on the backup, and the draft is never offered again | fixed, de7c24180c, test `a_restore_that_fails_after_its_backup_commit_leaves_the_draft_offered` |
| B | `partial-save-buries-draft`: a save that leaves a document unsaved marks HEAD over that document's draft; the new draft comes after | **confirmed, not fixed**, test `a_kill_between_the_mark_of_a_library_save_and_the_new_draft_of_the_unsaved_sheet_still_offers_the_sheet` is `#[ignore]` |
| C | `draft-needs-a-mark`: a baseline mark that the lock refused is dropped and the drafts have no mark | fixed, 5b32d28437, test `an_autosave_after_a_baseline_mark_that_the_lock_refused_is_still_offered` |
| L | `lock-race-unix`: two windows in the merged flock lock let two processes both be inside | fixed, c6544c66e0, model only (no deterministic test) |
| D | `restore-blocked-by-lock` (Unix): a crash while holding `.repo.lock` makes Restore and Decline fail with "History repository is locked" for up to 300 s | faithful to KiCad, not changed; the model shows it, Windows does not have it |
| E | `offer-for-saved-work`: a crash between the save commit and its tag plus an outside write shows the warning form of the offer for work that is already saved | low, not changed |
| F | `false-mark-after-lock-failure` (Unix): after a crash between the baseline commit and its tag, a refused baseline mark in the next session makes the save commit hold old content for an unwritten document | removed by the fix of C and its twin in `commit_save` (a refused baseline mark is kept); not separately replayed, no deterministic test (the lock must be busy for the mark and free for the commit) |

Why B is not fixed: the fix the model verifies builds the save commit S and the new draft D' as objects and moves HEAD once to D', tagging S by hash. The commit pipeline (`commit_in_background`, the tag inside `run_registered_savers_and_commit`, `autosave_write`) moves HEAD and tags inside the same function, so the change reaches the engine's commit pipeline, not only the save path in `autosave.rs` (the orchestrator's limit). The test is committed `#[ignore]` with the reason in its attribute.

## Decisions

- The history lock fix is rules A and B of the orchestrator's message (no permanent lock file). Only `WouldBlock` from the holder's own `try_lock` refuses the lock; another error (a file system without flock) leaves the lock to the age rule, as merged. Rule C (remove the path only while holding the flock) is already true: the body of `Drop` runs before the handle closes. The model variant `v-no-c` (unlock first) fails.
- Fix C writes `.history/kelvin-pending-baseline` (first line: the process id; then `blob<TAB>path`). It is read only by the process that wrote it, removed when the mark succeeds, and does not change any commit, message or tag. Same class as `kelvin-save-journal` and `kelvin-disk-under-autosave`. Flagged to the orchestrator; no deviation entry because `autosave_write` is not a port of KiCad behaviour.
- Fix A needs a deviation entry (written, same commit): KiCad's `RestoreCommit` moves HEAD to the backup commit at once.
- The git helper `Git::with_index` and the split of `Repo::commit_index` into `write_commit` and `move_head` serve fix A only.

## Remaining and not covered

See "What this does not cover" in the skill. The one open bug is B.

## Gates

See the section "Gate results" below once run.
