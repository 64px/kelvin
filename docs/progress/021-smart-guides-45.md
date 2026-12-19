# 021-smart-guides-45

Lane brief: ~/kelvin-build/briefs/021-smart-guides-45.md; spec: Lane 3 of docs/plans/2026-12-19-0.2.1-addendum.md. Branch `021-smart-guides-45`, seat `seat-app2`.

## Design (decided, no owner contact)

- Pure geometry in `crates/app/src/canvas/guides.rs`: `solve_slanted` (45 degree lines through the pivot of each nearby target, the axis, the bisector and the midpoint of two pins). Priority: midpoint, then crossing of two lines, then the nearest line. The grid point is projected onto a line, so the move still steps by the grid along it. Candidates that would make courtyards of one side touch are refused. `solve` (no Alt) is the old code path with its body split into `orthogonal` and `finish`.
- Pinning: Alt and a primary click over a part (smallest courtyard under the pointer) pins its pivot; third pin drops the oldest; a second click on a pin releases it. The click does not commit the move.
- Pins live in `Smart` (rebuilt when the board revision, layers or flip change) and are cleared on a move without Alt, drop, cancel and tool switch (the `Move` is dropped).
- Overlay: `crates/app/src/shell/tools/smart_guides/slants.rs`: dashed 45 degree / axis / bisector lines from the reference through the pivot, clipped to the placed extent plus 48 pt; tick at the reference, markers at the pins, diamond at the midpoint, one pill with the facts ("45 deg - 7.07 mm", "Midpoint - x to each", "Equidistant", "A-B angle").
- Scenes: `craft-guides-45`, `craft-guides-pins` (same line as `craft-guides-rows`: scene_table.rs and tools/mod.rs are at their size limit).

## Done (seat-app2, debug build)

- Pure geometry tests in `canvas/guides.rs` (6 new) and board interaction tests in `shell/tools/smart_guides_tests.rs` (3 new) pass; the 14 older tests of both files still pass.
- Break-checks (one changed line each, test failed, line restored): projection scale (bisector test), midpoint divisor 3 (midpoint and bisector tests), courtyard check off (courtyard test), bisector parallel to axis (bisector test), pins kept on Alt release (exit test), Alt-click commits instead of pinning (pin test and exit test), Alt ignored (plain-move test). Log: `~/kelvin-build/021/smart-guides-45/break.log`.
- Jetson (jetson-agx-thor-baseboard, 1125 footprints, 1920x1080 viewport), debug build, 400 moved frames: whole drag frame p50 4.3 / p95 6.8 ms without Alt, p50 4.5 / p95 7.2 ms with Alt; `smart_guides::solve` alone over 2000 raw positions: p95 0.997 ms without Alt, 1.122 ms with Alt (the baseline solve is 1 ms in a debug build; no release build allowed on the seat). Log: `perf-jetson-debug.log` (the timing test itself was removed after the run).
- Snapshots (light, 1920x1080 and 1280x720; dark 1280x720 for the pin scene) in `~/kelvin-build/021/smart-guides-45/`: `craft-guides-45-*.png`, `craft-guides-pins-*.png`, `craft-guides-pins-dark-1280x720.png`.
- Seat runs on the final tree: `cargo check --workspace --all-targets` ok; `cargo test -p kelvin-app shell::tools::` 208 passed, 8 ignored, 0 failed; `canvas::` 28 passed; `scene` 8 passed, 6 ignored.
- Gates on the seat: xtask comments, dead-pub, dup-fn, swallow, test-bar all 0; `021-size-check.py` 0 over.

## Not proven

- No release-build timing (the seat forbids it): the sub-1 ms claim holds only for the cost Alt adds (about 0.1 ms p95 in debug), not for the whole solve in release.
- Zero allocation: the Alt solver (`slanted`, `rays`) allocates nothing (fixed arrays, iterators), but `near()` and the old `lines`/`gaps` still allocate per frame as before; no allocation counter ran.
- The exits Esc, drop and tool switch hold because the `Move` and its `Smart` are dropped; only the Alt-release exit has a break-checked mutation.
- Alt+click over a part pins and does not place (deviation entry says so). No hint text announces it.
- Flipped view: pins are stored in the mirrored space of `Smart` and the angle pill of the A-B axis is not mirrored.
