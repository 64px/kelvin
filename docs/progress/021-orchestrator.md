# 0.2.1 orchestrator

Plan: `docs/plans/2026-12-18-0.2.1.md`. Common lane brief: `~/kelvin-build/briefs/021-common.md`. Started 2026-12-18 18:55 GMT, 12 lanes (updater added 19:05 on the owner's order: "make sure that there is auto updates, not just checks") on claude-sonnet-5-5, worktrees under `~/.t3/worktrees/kelvin/`, linked as `~/Honey/kelvin-wt/021-<lane>`, builds on the PC through `PC_SEAT=<seat> ~/kelvin-build/pc-sh` (MacBook at 7 GB free, under the 12 GB floor).

| Lane | PC seat | T3 task id suffix |
| --- | --- | --- |
| autopan | seat-app1 | 5cd3eace |
| pns-fix | seat-router | 9c881405 |
| pns-drag | seat-router | 50fb2cd9 |
| pad-entry | seat-router | 32065d1a |
| rotate | seat-app1 | 09920f5a |
| teardrop | seat-eng | fef5947f |
| optimize | seat-eng | dca0e35a |
| hairline | seat-eng | d7bb4c97 |
| autosave | seat-eng | 8b10e628 |
| manual | seat-app1 | 5a3d8535 |
| tour | seat-app2 | ca73487d (effort xhigh) |
| updater | seat-app1 + Mac lane-cargo for the macOS path | c9001974 (effort xhigh) |

Task ids are `node:delegated-task:command%3Amcp%3A8a048e25-a809-423c-9295-05324d0a6ef8%3Adelegate-task%3A<uuid>`.

Tour loop: the lane ends its turn with `CRITIQUE CHECKPOINT <N>: ~/kelvin-build/021/tour/review-<N>/`. The orchestrator starts a new delegate_task on codex `gpt-6.3-astra` (reasoningEffort high or above) for a harsh critique, then sends the findings back to the tour thread. The owner sees the tour only after Astra passes it.

Merge: each lane head into `main` after `cargo check --workspace --all-targets` on the PC. After merges, add the 0.2.1 features to `docs/manual/` (list in `docs/progress/021-manual.md`). The website goes out ahead of the release (owner: yes); no version bump, tag or release until the owner says so.
