# U0b Seeds: a Git repository, two revisions, recent projects, an autosave file

| | |
| --- | --- |
| Track | Screens |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group U-1 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Ember 1.1. Many similar seed edits with the end state spelled out in the tables; the mechanism (a private design copy per scene) is built by U0a. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group U-1 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 (opens every picture of the tables) |
| Size | M, about 650 changed lines (xtask seeds 250, scene functions 250, contract lines 150) |
| Depends on | U0a |
| Blocks | U4j (version control and compare), U4o (project manager), U2d (the manager lists), O2b (it reads the `welcome` pictures) |
| Owns | `xtask/src/scenes/seed_git.rs` (new) and `seed_config.rs` (new), `crates/app/src/vcs/scenes.rs`, `crates/app/src/autosave.rs` (the inline `pub mod scenes` at line 684), `crates/app/src/project_manager/` the `scene` functions (`mod.rs:577`, `welcome.rs:186`, `repository.rs:327`), their entries in `shell/scene_table.rs`, `xtask/checks/scene-contract.tsv` and `scene-identical.txt` (its own lines) |
| Shares | `shell/scene_table.rs`, `xtask/checks/scene-contract.tsv` and `scene-identical.txt` with U0a, U0c, U0d, U0e (add and delete only your own lines). `project_manager/welcome.rs` `scene` with O2b step 6 (O2b edits the `design none` rule for `welcome`; this package writes the contract lines; the order is O2b first if both run). |

## Outcome

- Every `vcs-*` scene shows the state its name says, in a real repository: changes listed, staged files ticked, a clean tree, an amend, two branches, a selected snapshot, each remote form (https, ssh, ssh with a missing or encrypted key, a local folder), the preferences section with its bad-interval and own-author states, the repository add and edit forms. `vcs-none` stays the not-in-Git card.
- The 14 `compare-*` scenes show two revisions of the board and of the schematic with a canvas, a change list, a focused change, swipe, before, buried, the menu, the pins, and the dark variants. `vcs-error` shows a push that fails against a remote that does not exist, `vcs-dirty` shows the unsaved banner over a repository.
- `manager` and its 28 siblings show a recent-projects list, a templates list and a writable output folder. `manager-tree-*` are seven different pictures (context menu at a row, inline rename, new folder row, a selected row, the jobs filter, the editor filter). `welcome` shows a returning user with recent projects; `welcome-first-run` shows a first run with an empty configuration and no project open.
- `autosave-recovery` shows the recovery dialog; `recover-unsaved` and `recover-unsaved-newer-files` differ from it.
- No scene writes into a folder that the runner was given.

## Findings covered

| Id | Sev | Finding | Scene anchor | Theme |
| --- | --- | --- | --- | --- |
| UI-b3-35 | S1 | Manager tree states are seven copies of one static picture | `scene_table.rs:1395` `manager-files` | UIT-02 |
| UI-b3-44 | S2 | Manager contradicts itself: "No recent projects" while a project is open | `scene_table.rs:1393` `manager` | UIT-10 |
| UI-b3-45 | ? | (merged into UI-b3-44) | `ui/findings` scene field (no entry of that name in `scene_table.rs`) | UIT-10 |
| UI-b6-48 | S1 | Recovery: autosave scenes stage nothing; recover dialogs good but timestamps raw and file list mismatched | `scene_table.rs:2052` `autosave-recovery` | UIT-02 |
| UI-b7-01 | S1 | Twenty VCS states all show the same not-in-Git card | `scene_table.rs:2147` `vcs-changes` | UIT-02 |
| UI-b7-02 | S1 | Compare shows no canvas, duplicates its error, leaks the absolute path | `scene_table.rs:2171` `compare-board` | UIT-02 |

## How the code works today

- `crates/app/src/vcs/scenes.rs:12` `prepare(s, name, args)` runs an engine command (`vcs_call(Some(&project), name, &args)`) on `s.engine`'s project and prints `kelvin: scene set-up {name}: {error}` on failure, then `s.vcs_refresh()`. `open(s, section)` (line 17) first calls `prepare(s, "vcs.history_snapshot", ...)`. Every scene goes through `open` except `none` (`vcs.remove` with `delete_history: true`, line 77).
- Cause of the 20 identical pictures (UI-b7-01) and its proof: `snaps/light/vcs-changes.png` shows the card "Not under version control. This project is not in a Git repository." That is the state of a project folder that has no `.git`. `prepare` never runs `vcs.init` first. Whether `vcs.history_snapshot` creates the repository itself is not verified in this plan: the first step of the executor is `kelvin-app --scene vcs-changes --snap /tmp/x.png <copy of pic_programmer>` and a read of stderr. `crates/engine/src/core/vcs_tests.rs:30` shows `vcs.init` and `already_exists`.
- Remote scenes: `vcs/scenes.rs:128` `remote_local` types `D:/remotes/programmer-board` (a Windows path of the PC); `vcs/mod.rs:884` shows that the connection kind of such a string depends on `cfg!(windows)`. On a Mac it reads as something else. Use a path under the scene's private folder.
- Compare scenes: `vcs/scenes.rs:195` `compare_board` calls `compared(s, View::Board)` (the compare view of two revisions of the board); the other `compare_*` call `focus_on`, `compare_set_mode` (`Mode::Swipe`, `Mode::Before`). The pictures show one error card (UI-b7-02): there is no second revision to compare.
- Manager scenes: `project_manager/mod.rs:577` `scene(s, name)` calls `start(s)`, sets `pane`, then matches the name. Tree scenes call `scene_files(s)` and need `s.manager.files`; the match arms for the `tree-*` names that the table lists (`scene_table.rs:1396-1406`) must be read in full: the picture proves that each does nothing beyond `scene_files`.
- Welcome: `project_manager/welcome.rs:186` `scene(s, first_run)`. O2b step 6 explains why `welcome` and `welcome-first-run` are the same picture: the audit's runner opens `pic_programmer` behind them, so a project is open. Those scenes need `design none`.
- Autosave: the inline module `autosave.rs:684` `pub mod scenes` (`recovery`, `recovery_none_checked`, `unsaved_after_crash`, `unsaved_over_newer_files`) stage nothing in the audit (UI-b6-48): the file that the dialog finds is not written into the folder the dialog looks in. Read `autosave.rs:252` (`snapshot`) and the places that name the autosave folder.

## Work, in order

1. **The `+git` seed (xtask).** In `seed_git.rs`: given the private copy of the design folder, make a repository with three commits (`Initial design`, `Route the programming header`, `Move the silkscreen`), a second branch `experiment`, a bare remote at `<scratch>/remote.git` named `origin`, then leave the working tree with one modified board file and one modified schematic file unstaged. Use `git` (it is on every machine of this project; `xtask/src/vcs.rs` already drives it: read it first and reuse its helpers) and make the file edits with the product's own CLI so that the files stay valid (`kelvin` from `crates/cli`: read `kelvin --help`; the end state is what counts: one footprint moved, one value changed). Reason: seeds in the runner keep the app free of test-only repository code, and a scene then shows the product path.
2. **The `vcs-*` scenes.** Fill the table below. For each scene write a contract line (`vcs-changes design pic_programmer+git`, plus `differs vcs-none 0,0.05,0.3,0.4 5`). Remove the 19 scene names from `scene-identical.txt`. For `remote_local` read the project folder of `s.engine` and use `<parent>/remote.git`. Where a scene must show an error (`vcs-error`, `vcs-remote-ssh-missing-key`, `vcs-repository-add-problem`), seed the cause (an unreachable remote URL, a key path that does not exist) and keep the real error path: do not write the message into the scene.
3. **The compare scenes.** The `+git` seed must make the second commit change the board (one footprint moved, one track deleted, one via added) and the schematic (one value changed): then `compare_board` and `compare_schematic` have two revisions. The 14 scenes of the table get `differs` rules against `compare-board` or against each other.
4. **The manager and welcome seeds.** `seed_config.rs`: `+recents` writes a recent-projects list of three entries into the private settings folder (two that exist, one missing so that the `error` prompt has a case), `+templates` points the templates folder at the product's stock templates (the KiCad install's `template` folder: `/Applications/KiCad/KiCad.app/Contents/SharedSupport/template` on the Mac), `+output` makes a writable output folder next to the project copy. `welcome`: `design none+recents`; `welcome-first-run`: `design none` with an empty settings folder; `manager*`: `pic_programmer+recents+templates+output`. The seven `manager-tree-*` scenes: read `project_manager/mod.rs:577-700` and stage each state (context menu at a row, an inline rename field, a new folder row, a selected row, the jobs filter, the editor filter) by calling the same functions the UI calls.
5. **The autosave seed.** `+autosave` writes an autosave copy newer than the project into the folder that `autosave.rs` reads (find it by `grep -n "fn .*dir\|autosave_dir" crates/app/src/autosave.rs`). `autosave-recovery` shows the dialog; `autosave-recovery-none` is an alias of `default` (U0a declared it); `recover-unsaved` and `recover-unsaved-newer-files` each get a `differs` rule.
6. Run `cargo xtask scenes --only vcs-`, `compare-`, `manager`, `welcome`, `autosave`, `recover-` and open every picture of the table. For every scene whose picture still does not match the "must show" column, write the scene name and what is missing; do not pass it.
7. Faults that these pictures reveal in the product (the compare error that leaks the absolute path, `vcs.init` in an error line, raw text) are written in the report with scene names and belong to U4j, U4o and U3c; do not fix them here.

| Scene | Must show | Seed | Contract |
| --- | --- | --- | --- |
| `vcs-changes` | Changes list with the two modified files, per-file toggles, an empty commit box | `+git` | differs vs `vcs-none` |
| `vcs-ready` | Both files ticked, message "Move the programming header to the board edge" in the box, Commit enabled | `+git` | differs vs `vcs-changes` |
| `vcs-clean` | No changes, the committed message in history, Commit disabled with its reason | `+git` (all committed by the scene) | differs vs `vcs-changes` |
| `vcs-amend` | Amend on, last commit's message in the box | `+git` | differs vs `vcs-changes` |
| `vcs-branches`, `vcs-branches-chosen` | Two branches listed; in `chosen` the other branch highlighted and named in the field | `+git` | differs vs each other |
| `vcs-history-selected` | A snapshot selected with its detail | `+git` | differs vs `vcs-changes` |
| `vcs-remote`, `-https`, `-https-user-missing`, `-local`, `-ssh`, `-ssh-encrypted`, `-ssh-missing-key` | The remote form of a repository; https shows url, user and a masked password; user-missing marks the user field; ssh shows the key check; encrypted and missing-key show their own sentence | `+git` | differs vs `vcs-remote` pairwise |
| `vcs-prefs`, `-bad-interval`, `-own-author` | The preferences section; bad-interval marks the field; own-author shows the author fields filled | `+git` | differs vs `vcs-prefs` |
| `vcs-repository-add-problem`, `vcs-repository-edit` | The add form with a visible problem; the edit form with the repository's values | none | differs vs `vcs-prefs` |
| `vcs-error` | A failed push as one sentence | `+git` with a dead remote | shows the sentence |
| `vcs-dirty` | The unsaved-changes state over a repository | `+git` | differs vs `vcs-changes` |
| `compare-board`, `-focus`, `-swipe`, `-before`, `-buried`, `-menu`, `-pins`, `-draft`, `-dark`, `-swipe-dark`, `-pins-dark` | The board drawn from two revisions, the change list, the stated mode | `+git` with a board change in commit 2 | differs vs `compare-board`, `-dark` ones use `extra dark` |
| `compare-schematic`, `-focus`, `-dark` | The same for the schematic | `+git` | as above |
| `manager`, `manager-files`, `manager-jobset*`, `manager-clone*`, `manager-template*`, `manager-vcs-menu`, `manager-locked`, `manager-overwrite`, `manager-error` | A recent list with entries, a templates list that is not empty, no "No recent projects" while a project is open | `+recents+templates+output` | `shows` a recent project name |
| `manager-tree-menu`, `-rename`, `-folder`, `-select`, `-jobs`, `-editor` | Each of the six states of the tree (see step 4) | as manager | differs vs `manager-files` |
| `welcome` | Recent projects as cards | `none+recents` | differs vs `welcome-first-run` |
| `welcome-first-run` | The first-run greeting, no project | `none`, empty settings | differs vs `welcome` |
| `autosave-recovery`, `recover-unsaved`, `recover-unsaved-newer-files` | The recovery dialog and its two variants | `+autosave` | differs vs `default` |

## Proof

- For each group, the reproduction is the audit's pictures: `vcs-changes.png` shows the not-in-Git card (opened by this plan's writer). After: `cargo xtask scenes --only vcs-` exits 0 with no `scene-identical.txt` line for the group, and the pictures differ as the table says.
- Mutation check (AGENTS.md "Verification"): in `seed_git.rs` skip the second commit; the compare scenes must then fail their `differs` rules. Restore it.
- Pictures to open and judge against `docs/screen-grades.md`: every scene of the table at 1440x900; in addition `vcs-changes`, `compare-board`, `manager`, `welcome`, `welcome-first-run` at `small` and `dark` (tag them with `extra`). The reviewer must see: a changed-files list in `vcs-changes`; two revisions drawn in `compare-board`; recent projects in `manager` and `welcome`; no "No recent projects" while a project is open; two different pictures for `welcome` and `welcome-first-run`.
- No new unit test: the gate is the proof.

## Out of scope

- Fixing what the new pictures show (U4j, U4o, U3c, U2a).
- The first-run screen itself: O2a. `intro` and `start-wizard*` scenes: O2a owns them.
- Windows-only constants in other scene files that this package does not use: U0c and U0e.
First-run and onboarding screens (the welcome and first-run pictures, `intro`, `start-wizard*`, the blank-project greeting): the orchestrator redesigns onboarding. This package neither grades nor plans them; it only provides the shared components they use (dialog shell, controls, words). `welcome` and `welcome-first-run` keep their seeds (so that the pictures are honest) and the tag `grade skip onboarding`.

## Owner decisions

_None._

## Dropped

_None._
