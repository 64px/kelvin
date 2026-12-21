# 022-fv-lock

Brief: `~/kelvin-build/briefs/022-fv-common.md`, target T5 in `~/kelvin-build/022/fv-targets.md`. Branch `022-fv-lock` from `main` at 992f6d5831. PC seat `seat-ax`. Evidence: `~/kelvin-build/022/fv-lock/`. TLC: `~/kelvin-build/tools/tla2tools.jar` (Java 17 on the Mac).

## State

- 2026-12-21 14:10 started. Read `lockfile.rs`, `ax/claim.rs` (crates/ax, not crates/engine/src/ax), the app's `project_manager::claim`, KiCad `include/lockfile.h` and its callers.

## Facts from reading (not yet run)

1. KiCad's `OverrideLock` is `wxFile::write` open (create, truncate) and a write, with no OS lock. KiCad calls it for a lock of its own user and host only when `!Pgm().SingleInstance()->IsAnotherRunning()` (`common/eda_draw_frame.cpp:295`, `pcbnew/files.cpp:503`, `kicad/kicad_manager_frame.cpp:941`, `:1260`), or after the user answers `AskOverrideLock`. `SingleInstance` is a `wxSingleInstanceChecker` per program and version (`common/pgm_base.cpp:396`), held for the life of the process, so two KiCads started together cannot both pass it. KiCad's takeover is race-free by being global; Kelvin's per-lock probe (`docs/deviations.md` "A lock of this user that a live process holds is not overridden") replaced that rule so that several Kelvin processes can work at once, and the replacement is not atomic. The race is Kelvin's own, not KiCad's.
2. `claim::take` ignores the result of `override_lock`.
3. 2026-12-21 14:50, BUG (b) confirmed on real code (PC seat-ax, Windows): `lock_race_tests::two_claimants_that_both_passed_the_probe_do_not_both_take_a_dead_owners_lock` fails on 992f6d5831 ("the first process also owns the lock the second one holds"); reported to the orchestrator. Log `~/kelvin-build/022/fv-lock/bug-b-prefix.log`.
4. 2026-12-21 15:10, BUG (c) confirmed on real code, found by the model first (creator vs takeover: `Lockfile::new` between `create_new` and `Hold::new`): `processes_that_claim_one_project_lock_at_the_same_instant_never_both_own_it` (two long-lived claimant processes, 1500 rounds, a common start time they spin to) on 992f6d5831: both own the lock in 627 and 677 of 1500 rounds; from no lock file 20 and 27 of 750, from a dead owner's lock 607 and 650 of 750 (`bug-c-prefix2.log`). With the fix: 0 of 1500 (`fix-2.log`).
5. TLC (`docs/formal/project-lock/`): current protocol breaks MutualExclusion (108 distinct states, stale start; 91, no lock file) and HoldsOsLock (a claimant's transient exclusive probe makes another claimant's `Hold::new` shared lock fail, and the failure is ignored, so a valid claimant has no OS lock and the next claimant takes the lock over); the fixed protocol holds all five properties in every case of `matrix.txt`. Mandatory-lock (Windows) variant also breaks HoldIsVisible: a claim stands without a file of its own (`borrowed`).
