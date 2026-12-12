# Release 0.2.0, group A-2 (Agents: the tool surface)

Lead: thread `thread:delegated-task:command%3Amcp%3Aecd49ecc-e32f-4985-8129-a149e4b0dc7a%3Adelegate-task%3A7e8be061-a575-4f16-ac1d-224b0770659c` (Sonnet 5.5), MacBook.
Integration branch `int/A-2` (worktree link `~/Honey/kelvin-wt/int-A-2`), cut from `v02` at `737c7623b`. Seat: `seat-mac` (`seat-eng` if busy).
Resume from this file, then `docs/plans/2026-12-09-release/LEAD-BRIEF.md` and `EXECUTION.md`.

## Packages

| Package | Builder | Level | After | State | Lane / branch / batch |
| --- | --- | --- | --- | --- | --- |
| A2b | Ember | 1 | none | merged into v02 (batch 1) | `t3/a2b` (`b6defdace`), thread `…command%3Amcp%3A66a814e9-…%3Aa2-lane-a2b-1` |
| A2a | lead | 2 | A1a in v02 | merged into v02 (batch 2) | int/A-2, record `done/A2a.md` |
| A3e | Ember | 2 | A1a in v02 | merged into v02 (batch 2) | `t3/a3e` (`705d3b174`), thread `…command%3Amcp%3Ae2ce3887-…%3Aa2-lane-a3e-1` |
| A3a | Ember | 3 | A2a | merged into v02 (batch 3) | `t3/a3a`, thread `…command%3Amcp%3Ae2ce3887-…%3Aa2-lane-a3a-1` |
| A3d | Ember | 3 | A2a | merged into v02 (batch 4) | `t3/a3d`, thread `…command%3Amcp%3Ae2ce3887-…%3Aa2-lane-a3d-1` |
| A3f | Ember | 3 | A2a | merged into v02 (batch 3) | `t3/a3f`, thread `…command%3Amcp%3Ae2ce3887-…%3Aa2-lane-a3f-1` |
| A8a | Ember | 3 | A2a | merged into v02 (batch 4) | `t3/a8a`, thread `thread:delegated-task:command%3Amcp%3Accc5b0bc-6bfe-43eb-a92a-2abe63184065%3Adelegate-task%3Aa2-lane-a8a-1` |
| A3c | Ember | 4 | A2b, A3a | merged into v02 (batch 6) | `t3/a3c` (step 6 ruled out: unmeasured, does not fit the ceiling) |
| A8b | Ember | 4 | A2a, A8a | merged into v02 (batch 5); step 3 dropped (orchestrator ruling) | `t3/a8b`; deviations.md entry waits for the orchestrator |
| A8d | Ember | 4 | A8a (shares a lane with A6f of A-3 only if convenient) | merged into v02 (batch 5) | `t3/a8d`, thread `…command%3Amcp%3Aaa8bfda1-…%3Aa2-lane-a8d-1` |
| A3b | Ember | 5 | A3a, A3c, A2a | merged into v02 (batch 7); follow-up in batch 8 | `t3/a3b`, record `done/A3b.md` |
| A4a | Ember | 6 | R0b, S3f, S2b | merged into v02 (batch 8) | `t3/a4a`, record `done/A4a.md` |
| A4b | lead | 7 | A4a, R0b, S3f, A2a, S1b | merged into v02 (batch 9; fixes in batch 10) | int/A-2 `126e642f7..419e0ca69`, record `done/A4b.md` |
| A5 | Ember | 8 | A1a, A1b, A2a, A3a to A3f, A4a, A4b | reviewed, fixed, batch 11 handed over | `t3/a5`, record `done/A5.md`; step 6 (measurement) waits on the campaign |
| A8c | Ember | 8 | A3c, A3f, A4b | merged into v02 (batch 10) | `t3/a8c`, record `done/A8c.md` |

`crates/ax/src/do_tool.rs` (15 packages) and `crates/cli/src/surface.rs` (11): lanes on them run one after another.

## Decisions

- Builds go through `~/kelvin-build/mac-seat` (run from the worktree): `lane-cargo seat-mac` from two worktrees mixed their artifacts. The `xtask` gates need git, so run the built `target-seat-mac/debug/xtask <gate>` from the worktree with `KELVIN_KICAD_CONFIG` set.
- Batch 3 carries a fix for the app test A2a broke (`shell::attach::tests::a_project_switch_forgets_...`, found by lead W): `render {violation}` now runs the check, so the test asserts "a new DRC" after the switch. Run app tests with `MAC_SEAT=seat-mac-app`, not only `check`, when the agent surface changes.
- Gate fix `9fd199d16` (file-size, test-bar on batch 1) goes in batch 2.

- A2b started before A2a: its step 5 edits `script_of` in `do_tool.rs` as a minimal change; A2a is built on top of it.
- The audit job folders (`~/kelvin-build/audit/ax-runs/`) are gone: by-hand replays use copies of corpus projects.

## Open

- Every batch that changes agent-read text (tool list, instructions, hints, error text): `cargo xtask agent-text --kelvin <built kelvin> --update` (built `xtask`, from the worktree) and a line with the new hash in `docs/ax/text-changes.md`, same commit. Ceilings in `xtask/checks/agent-text-hash.txt`: tool list 4514 B, with instructions 8322 B; batch 4 stands at 4440 and 8290. Since A4b: tool list 4388 B (ceiling 4514).
- Batch 4 gates: `empty-hint` is new (A8a) and belongs in the merge gate list.
- The seat-mac-app seat is closed since 2026-12-10 03:10: app tests run with `PC_SEAT=seat-app1 ~/kelvin-build/pc-sh int-A-2 ...` (exit 76: busy, retry).

- v02 after S-1 and W batch 1 (reported with batch 3): cli `session::tests::the_agent_tool_list_is_ten_tools_within_6000_bytes` (5656 + 1276 B) and `replay::attack3_a_save_that_fails_halfway_still_says_what_was_applied` fail without any A-2 change; `file-size` fails on `shell/mod.rs` (lower the entry), `palette/menu.rs`, `scene_table.rs`.

- v02, not from this group (reported with batch 2): `core::checks_tests::drc_exclusion_with_comment_undoes_and_saves` and `erc_markers_report_and_exclusion` fail; `file-size` fails on `keymap.rs`, `shell/mod.rs`, `tools/draw.rs`.
- `plugins tests::a_stepped_run_blocks_nothing_and_can_be_cancelled` failed once (left 2, right 1) and passed on the rerun.

- For lead A-1 (from A2b step 12, `bench-agent.md` does not exist yet): `kicad-cli` 10.0.7 on `pic_programmer` gives 41 `lib_footprint_issues` and 44 `footprint_link_issues` with an empty config home, 0 and 0 with the stock global tables; Kelvin gives the same. The audit's library warnings came from the grading environment.

- `plugins tests::a_stepped_run_blocks_nothing_and_can_be_cancelled` is flaky: 2 of 8 runs at batch 7 (`heavy` counts 2, expected 1). Older than this group's packages (first seen at batch 2); reported to the orchestrator.
- Router (for the orchestrator, from A4b): on jetson without copper the autorouter's preparation has no stop point and no count: `phase: working`, a stop lands about 40 s after it is asked, zero connections routed after 60 s.
- A4b added `crates/cli/src/jobs.rs` and `recovery.rs`; `do_tool.rs` is at 1000 lines and `session.rs` near it.
- Batch 10 also fixes A4b: a command running when the sandbox wall passes now hands back its result (batch 9 could discard a routed result when the router's closing check ran more than 15 s past `limit`).
- A5: the legacy ten-tool surface is at 6889 of 6900 B and shares `render` and `search` descriptions with the default one; the default surface is at 4370 of 4500 B tools/list and 2499 of 2500 instruction characters. A new word in the instructions needs a cut.
- All 15 packages of the group are built. After batch 11 is merged: remove the a5 lane worktree; nothing else is startable. Waits on the post-release campaign: A5 step 6 and every live-agent measurement.
- Batch 12: A8b fix, a retried keyed `{create: true}` returns the first result. The flaky plugin test is fixed on v02 (S-2 batch 4).
