# 021-pns-fix

Lane `pns-fix` of Kelvin 0.2.1. Branch `021-pns-fix`, PC seat `seat-router`.

Ports three router fixes from robbederks/kicad-source: #4 (walkaround i32 overflow), #8 (ArcHull undercut), #9 (via pushout hole clearance).

## Done

- Confirmed each bug on the unfixed code with `cargo te pns_fork_fixes` (4 tests, all FAILED before the fixes):
  - #4: routed end x = 10089884 where the cursor is at x = 30000000 (cursor y = -182000).
  - #8: first arc (r 0.5 mm, 20 deg) hull is 397403 nm from the track centre, limit 400000.
  - #9: drag finds no position and the placed via stops short at the sets where the hole decides (copper 0.09 mm); the set where copper decides passes before the fix, as it should.
- Fixes: `pns_line/walkaround.rs` (`last_dst`, `d` as i64), `pns_utils.rs` (`arc_hull` polyline at `default_accuracy_for_pcb()`), `pns_via.rs` (`pushout_force_from` pushes the hole with its own clearance, larger force wins).
- After the fixes: `cargo te pns_fork_fixes` 4 passed, 0 failed (3185 filtered out).
- Tests (`crates/engine/src/router/tests/pns_fork_fixes.rs`): the break step is the run on the unfixed code (the same code with the fix reverted); the expectations are the ones of the fork PRs' own qa tests.
- `docs/deviations.md`: section "Lane 021-pns-fix (0.2.1)" with three entries.

## Remaining

- `cargo te router` (whole router suite) and the gates: `cargo check --workspace --all-targets`, `cargo xtask comments`, `file-size`, `dead-pub`, `dup-fn`, `swallow`.

## Blocked: disk floor

2026-12-18: `pc-sh` exit 75, "disk floor (C 7969 MB of 10000)". Builds stopped. `df` on the PC shows C: with 7538 MB free.
