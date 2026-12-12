# Release 0.2.0, group A-1 (Agents: the benchmark and review)

Original lead: [A-1 lead](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3Aecd49ecc-e32f-4985-8129-a149e4b0dc7a%3Adelegate-task%3Ac6066488-9a96-44de-a2cb-f189dd3b3a2b) (Sonnet 5.5), MacBook.
Integration branch `int/A-1` (worktree link `~/Honey/kelvin-wt/int-A-1`), cut from `v02` at `737c7623b`. Windows checks use `seat-eng`.
Resume from this file, then `docs/plans/2026-12-09-release/LEAD-BRIEF.md` and `EXECUTION.md`. No paid agent runs.

## Packages

| Package | Builder | After | State | Lane / branch / batch |
| --- | --- | --- | --- | --- |
| A1a | lead | none | merged into v02 | `int/A-1`, record `done/A1a.md` |
| A1b | Ember | A1a (merged) | batch 2 merged into v02 | `t3/a1b`, record `done/A1b.md` |
| A9c | Ember | A1a, A1b (in int/A-1) | batch 3 merged into v02 | `t3/a9c` from `71a6f94a6`; task `node:delegated-task:command%3Amcp%3A53da640c-68f8-484b-a3bb-f29592719674%3Adelegate-task%3Aa1-lane-a9c-1` |
| A9a | Ember | A3d, A3c, A8c | batch 5 merged into v02 | `t3/a9a`, `done/A9a.md` |
| A9b | Ember | A1a, A9a, A3d, A7b, A3f | waits for the campaign (step 0: no traces show the chain), `done/A9b.md` | |
| A9d | Ember, then Astra | A1a, A6b, A6c, A7a, A6f (all in `v02`) | batch 6 ready, code at `7640be8c4`, record `done/A9d.md` | `t3/a9d`; task `node:delegated-task:command%3Amcp%3Ac52e17e8-b903-4aba-8fdf-728b1e754eb0%3Adelegate-task%3Aa1-lane-a9d-1` |

## Decisions

- A1a's deviations are in its record.
- `file-size` and `test-bar` fail on `v02` at `0cb1a2c91` (A-2 batch 1): `crates/plugins/src/tests.rs`, `crates/engine/src/core/pcb_tests.rs` grew; `crates/cli/src/replay.rs::a_plan_where_only_the_second_step_answers_says_which` prints. Not A-1's files; told to the orchestrator.
- A1b started before A2a: its `session.rs` switch may conflict with A2a; the lead resolves it at batch time. Review first the fairness of the arms and the runner's caps (package header).
- A1b review (2026-12-10): sent back for a broken kicad-skill (pin regex matches 0 pins, zone recipe exits 139, no SetNet), a non-inferiority rule weaker than the package's, free timed-out runs, runner faults, and the ipc arm lacking the kicad skill. A second failure means the lead takes it.
- A1b reports phantom `kelvin-ax` compile errors in the shared `seat-mac` target and used a private `target-a1b`. Inferred, not verified: two worktrees share artifact names there. Tell the orchestrator with batch 2.
- Before the campaign: build the `xtask` and `kelvin` binaries from a checkout no other build syncs over. `bench-agent` reads its arm skills from the build checkout at run time (`CARGO_MANIFEST_DIR`); on the shared `seat-mac` another group's sync replaces them (a missing folder fails the run).
- Gates need git, so they cannot run inside `mac-seat`'s copy; run the seat-built `xtask` from the worktree.
- A9c's `agent-text` hash will fail once A2a's new text is merged in: the lead recomputes it after merging `v02` and writes the reason line.
- A9c review: the gate parsed `surface.rs` source and broke on A2a; the stop rule would end a night on three graded failures. A second failure means the lead takes it.
- `agent-text` pins the served text. Every later change of that text (any group) needs `agent-text --update` and a reason line in the same commit, or the daily gate fails.
- Batch 4 (2026-12-10): two design-job tests failed on the PC because KiCad's stock libraries there end lines with CRLF and A1a's symbol check wanted LF; every design job would have failed to generate on Windows. Fixed with a test. `seat-mac` alone does not show Windows faults.
- Blocked: A9a on A8c; A9b on A7b and A9a; A9d on A6b, A6c, A6f, A7a. The orchestrator says when they are in `v02`.
- 2026-12-12: the finished lanes' worktrees (a1b, a9c) were removed; their branches stay. Order from here: A9a, A9b, A9d.
- 2026-12-12, A9a review: two false rubric states found by reading `kelvin ax review` on openair-max and stickhub (decoupling "not applicable" with 15 parts not judged; Y1 invisible to the crystal check because of paste pads). Run `test -p kelvin-cli` on any package that touches a tool schema: the legacy ten-tool surface has its own 6900 B test.
- Open after A9a: `render` draws no back view, so a picture of a finding on a back-side part shows the front copper over it (same for `focus`).

## Batch 6, 2026-12-12

- Recovered at `1704f9ef6`. The Mac passed all 20 benchmark tests with ignored tests included. The first PC run had 116 passes, two failures (sim and the reference test) and one ignored test. The retry stopped before writing a result. The PC has `D:/kelvin/tools/ngspice/bin/ngspice_con.exe` in the Cargo configuration, outside PATH. On seat-eng the 20-seed property test passed with that executable. All eight focused tests passed, including the KiCad reference projects (442.07 s, 0 failures, 0 ignored, 112 filtered out). Code at `7640be8c4`. The wider Mac run had one unrelated PCB oracle failure at `xtask/src/pcb.rs:447` (117 passed, 1 failed, 1 ignored).
- A9b stays conditional. Neither transcript folder in `done/A9b.md` exists here. Panelization, import and impedance still lack a benchmark verb or grader.
- Windows reproduced two false passes. The old grader accepted double copper thickness and a guess listing five layers (`a9d-red.log`, 0 passed, 2 failed). The app launch has no file tool for a review, so the harness saves the two review files from a JSON reply before using the existing review grader.
- The five families passed CLI dry runs. The app check covers the headless launch options. It excludes attach and the proposal card. The StickHub change grader accepted a companion 7 mm away and rejected one 14 mm away (12 mm limit). The mixed plan scheduled one app run and two library runs. The simulation report excluded an unverified seed and counted it as 1/1 after regrading.
- No live runs. Estimated USD per job from `docs/ax/bench-agent.md` are 0.60 for setup, 1.20 for library, 0.30 for sim, 0.40 for fabcheck and 1.50 for app. Three seeds each would cost about 12 USD. Measure pass rates, calls and cost in the approved campaign before changing the nightly plan.
