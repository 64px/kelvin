# 022-fv-lock

Brief: `~/kelvin-build/briefs/022-fv-common.md`, target T5 in `~/kelvin-build/022/fv-targets.md`. Branch `022-fv-lock` from `main` at 992f6d5831. PC seat `seat-ax`. Evidence: `~/kelvin-build/022/fv-lock/`. TLC: `~/kelvin-build/tools/tla2tools.jar` (Java 17 on the Mac).

## State

- 2026-12-21 14:10 started. Read `lockfile.rs`, `ax/claim.rs` (crates/ax, not crates/engine/src/ax), the app's `project_manager::claim`, KiCad `include/lockfile.h` and its callers.

## Facts from reading (not yet run)

1. KiCad's `OverrideLock` is `wxFile::write` open (create, truncate) and a write, with no OS lock. KiCad calls it for a lock of its own user and host only when `!Pgm().SingleInstance()->IsAnotherRunning()` (`common/eda_draw_frame.cpp:295`, `pcbnew/files.cpp:503`, `kicad/kicad_manager_frame.cpp:941`, `:1260`), or after the user answers `AskOverrideLock`. `SingleInstance` is a `wxSingleInstanceChecker` per program and version (`common/pgm_base.cpp:396`), held for the life of the process, so two KiCads started together cannot both pass it. KiCad's takeover is race-free by being global; Kelvin's per-lock probe (`docs/deviations.md` "A lock of this user that a live process holds is not overridden") replaced that rule so that several Kelvin processes can work at once, and the replacement is not atomic. The race is Kelvin's own, not KiCad's.
2. `claim::take` ignores the result of `override_lock`.
