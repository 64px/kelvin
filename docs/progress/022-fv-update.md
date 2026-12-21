# 022-fv-update

Brief: `~/kelvin-build/briefs/022-fv-common.md`. Target: rank 2 of `~/kelvin-build/022/fv-targets.md` (updater and launcher). Branch `022-fv-update` from `t3/fv-update-crash-model` at 992f6d5831 (same tree as main). PC seat `seat-eng`. Evidence: `~/kelvin-build/022/fv-update/`. TLC: `~/kelvin-build/tools/tla2tools.jar`, Java 17. Area name: `update-launch`.

Promise (from the order): after any crash, power loss or kill at any step of a download, verify, install, swap or tidy, Kelvin starts, on the old version or the new one, never neither; a user's file inside the install folder is never deleted; a version is never installed backwards.

## State

- Started 2026-12-21 14:13.
- Read: `update/{side,journal,swap,bundle,trust,target,mod}.rs`, `launcher/{layout,launch,version}.rs`, `docs/progress/021-updater.md`, the finished example (`022-drc-formal`: `verify-incremental-drc` skill and `docs/formal/incremental-drc/`).

## Decisions

1. Two models. `UpdaterLaunch.tla` is the Windows and Linux side-by-side flow (`side::stage`, `side::install`, `side::tidy`, the launcher's `run_gui`, the apps' marks and presence locks). `MacSwap.tla` is the macOS flow (`bundle::install`, `swap::run`, `bundle::recover_in`). The two flows share only `journal::lock` and the marks.
2. The launcher crate gets no crash injection: it keeps no state between steps except marks and the OS presence locks, and AGENTS.md keeps it unchanged unless it must change. The launcher's steps are in the model (it can die at every step) and the real-code replay uses the engine side of every counterexample.
3. Crash injection in the real code: the existing `failpoint(step)` of `side.rs` (env `KELVIN_UPDATE_CRASH_AT`, three steps) grows to every step of the model; a test-only gate lets a test replay a counterexample as a schedule of named steps across two threads.

## Findings

(none yet)
