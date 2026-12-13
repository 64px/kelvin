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
| A9d | Ember, then Astra | A1a, A6b, A6c, A7a, A6f (all in `v02`) | corrected batch 6 ready at `a5f866b0b`, record `done/A9d.md` | `t3/a9d`; task `node:delegated-task:command%3Amcp%3Ac52e17e8-b903-4aba-8fdf-728b1e754eb0%3Adelegate-task%3Aa1-lane-a9d-1` |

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
- The five families passed CLI dry runs. The initial app proof covered launch options alone. The lead held the batch because that run skipped the attach transport and proposals. The StickHub change grader accepted a companion 7 mm away and rejected one 14 mm away (12 mm limit). The mixed plan scheduled one app run and two library runs. The simulation report excluded an unverified seed and counted it as 1/1 after regrading.
- No live runs. Estimated USD per job from `docs/ax/bench-agent.md` are 0.60 for setup, 1.20 for library, 0.30 for sim, 0.40 for fabcheck and 1.50 for app. Three seeds each would cost about 12 USD. Measure pass rates, calls and cost in the approved campaign before changing the nightly plan.

## Batch 6, attached app correction, 2026-12-13

- The private app host opens the work copy before the agent starts. The harness supplies a fresh loopback port and a token through the process environment. Reviews reject proposals and changes accept them. Saves use the app handler. A-3 has the shared file list.
- Seat-eng built all three binaries in 74 s. Restoring standalone MCP broke both new tests (0 passed, 2 failed). With the private port, 7 passed and 0 failed in 6.83 s. The pic_programmer review rejected one proposal in 3 calls. The change accepted one proposal in 4 calls.
- The initial log showed `board.auto_migrate_3d_models` and Git error 128 on a verbatim Windows path. Rune treats `--scene` alone as interactive. The host now requires Rune’s headless mode and uses the ordinary project path for Git. Both problems disappeared in the final run.
- `a5f866b0b` matches PC snapshot `fbf22d2bb` for crates and xtask. `cargo build -p kelvin-app -p kelvin-cli -p xtask --bin kelvin-app --bin kelvin --bin xtask` finished in 3m 31s. The four final checks in `done/A9d.md` passed in 8.56s with zero failures and 117 filtered out. The new transport test measured U1 moving 1 mm after save and refused export to a sibling folder.
- `bench-agent run app --dry` opened and stopped one host each for StickHub change seed 0 and ColdFire review seed 4. Work and seed hashes matched, the source stayed intact and no token appeared in the output or MCP config. A missing sibling host failed before the agent command. No live agent, transcript or GUI.
- Two concurrent pic_programmer hosts refused each other’s tokens. The CLI advertised open, do, render and search. Acceptance alone left files intact. Render to a parent folder failed. After explicit save, only Change/work differed (54 files including local history). Both ports closed. Read-only Git objects blocked Python cleanup, then a scoped cleanup removed the fixtures. Seat returned to root. Windows logs are `C:/kelvin-build/tmp-v02-seat-eng/a9d-attach-{red,green,fix,fixed,dry,isolation}.log`.
- A-3 identified adjacent A7d edits in `shell/attach.rs` and `shell/mod.rs`. The new benchmark module and re-export must stay alongside them. The combined A7d build belongs to integration.
