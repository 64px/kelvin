# 021-smart-guides-45

Lane brief: ~/kelvin-build/briefs/021-smart-guides-45.md; spec: Lane 3 of docs/plans/2026-12-19-0.2.1-addendum.md. Branch `021-smart-guides-45`, seat `seat-app2`.

## Design (decided, no owner contact)

- Pure geometry in `crates/app/src/canvas/guides.rs`: `solve_slanted` (45 degree lines through the pivot of each nearby target, the axis, the bisector and the midpoint of two pins). Priority: midpoint, then crossing of two lines, then the nearest line. The grid point is projected onto a line, so the move still steps by the grid along it. Candidates that would make courtyards of one side touch are refused. `solve` (no Alt) is the old code path with its body split into `orthogonal` and `finish`.
- Pinning: Alt and a primary click over a part (smallest courtyard under the pointer) pins its pivot; third pin drops the oldest; a second click on a pin releases it. The click does not commit the move.
- Pins live in `Smart` (rebuilt when the board revision, layers or flip change) and are cleared on a move without Alt, drop, cancel and tool switch (the `Move` is dropped).
- Overlay: `crates/app/src/shell/tools/smart_guides/slants.rs`: dashed 45 degree / axis / bisector lines from the reference through the pivot, clipped to the placed extent plus 48 pt; tick at the reference, markers at the pins, diamond at the midpoint, one pill with the facts ("45 deg - 7.07 mm", "Midpoint - x to each", "Equidistant", "A-B angle").
- Scenes: `craft-guides-45`, `craft-guides-pins` (same line as `craft-guides-rows`: scene_table.rs and tools/mod.rs are at their size limit).

## Done

- see git log

## Remaining / not proven

- see report
