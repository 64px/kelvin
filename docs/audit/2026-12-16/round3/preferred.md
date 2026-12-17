# board.preferred_mm: approximate placement for kelvin.build

Date: 2026-12-17. Owner files: `crates/plugins/src/build.js`, `crates/plugins/src/tests_preferred.rs`, one wiring line in `crates/plugins/src/tests_build.rs`.

## What it does

`board.preferred_mm` is an optional map `{REF: [x, y] | [x, y, angle]}`, in mm, absolute, on the footprint origin like `anchors_mm`. It is a soft target. `board.anchors_mm` stays hard and exact and is placed first. Every new part in `preferred_mm` is then placed by the same courtyard, rule-area and outline checks that auto placement uses, at the nearest clear slot to its point. Old specs (no `preferred_mm`) produce byte-identical placement and reports; this was compared against the build.js from before the change on a connector, regulator, caps, LED and holes spec.

`board.preferred_max_shift_mm` (number above 0, optional, needs `preferred_mm`) caps how far a part may move. Past the cap the build is refused naming the part.

## Rules

| Rule | Behaviour |
| --- | --- |
| Needs `place: "auto"` | Same as `anchors_mm`. Otherwise refused, part `board`. |
| Ref must have a footprint in `parts` | Unknown ref refused, part = the ref. |
| Mounting holes `H1`..`H8` | Refused. Use `anchors_mm`. |
| Ref in both `anchors_mm` and `preferred_mm` | Refused, part = the ref. |
| Point | `[x, y]` inside the outline, optional third value a multiple of 90 from -360 to 360. Bad value refused. |
| Rotation | Applied before the courtyard is read, so the slot search uses the rotated courtyard. |
| Already on the board | Never moved. Reported in `board.preferred.kept` and a `next` line gives the position and the distance from the point. An identical rebuild changes nothing. |
| Search | Candidate centres are the target, the usable edge, and every edge of a held courtyard or keepout (plus the part's own footprint keepout against held courtyards). Sorted by distance. The first that clears courtyards, rule areas and the 2 mm board inset wins. |
| Spacing | Tight slot (courtyards touch) if the point itself is clear. If it must move, the roomy slot (the usual 1.27 mm or thermal channel) wins when it costs at most one channel more. The roomy slot is only used while it respects the shift cap. |
| Order | Anchors, then preferred parts largest courtyard first, then the existing connector, IC, near-IC passive and rest passes. Passives wired to a preferred IC follow it through the existing near-IC pass. |
| Unplaceable | Named refusal (`no clear slot for R1 ...`), whole build rolled back, nothing kept. |

## Report

`board.preferred` appears only when `preferred_mm` is given: `{placed, exact, shifted?: [{ref, wanted_mm, at_mm, shift_mm}], shifted_more?, kept?}`. `shifted` lists the largest eight shifts first.

## Types for root (crates/plugins/kelvin.d.ts and the ax shell guide)

Add to the `board` option type of `build`:

```ts
preferred_mm?: Record<string, [number, number] | [number, number, number]>; preferred_max_shift_mm?: number
```

Add to the result `board` type:

```ts
preferred?: { placed: number; exact: number; shifted?: { ref: string; wanted_mm: [number, number]; at_mm: [number, number]; shift_mm: number }[]; shifted_more?: number; kept?: string[] }
```

Doc sentence for the build comment and `crates/ax/src/ax/shell.rs` near `board.anchors_mm`: "board.preferred_mm: {U1:[122,115]} asks for an approximate origin. The part takes the nearest clear slot and board.preferred reports each shift. board.preferred_max_shift_mm refuses a build that would move a part farther. Parts already on the board never move."

## Tests (proof filter)

`cargo test -p kelvin-plugins preferred` runs `tests_build::preferred::*`:

- `a_clear_preferred_point_is_kept_exactly_with_its_rotation_and_an_old_spec_reports_nothing_new`
- `a_blocked_preferred_point_takes_the_nearest_clear_slot_and_never_moves_the_anchored_part`
- `a_preferred_point_inside_a_keepout_lands_just_outside_it_and_a_repeat_changes_nothing`
- `a_later_build_with_preferred_points_leaves_footprints_already_on_the_board_alone`
- `many_parts_wanting_one_point_ring_around_it_with_no_overlap_and_ics_keep_their_passives_close`
- `bad_conflicting_or_unplaceable_preferred_points_name_the_part_and_keep_nothing` (14 negative controls)
- `the_valid_twin_of_each_refused_preferred_spec_builds`
- `a_shift_limit_picks_the_tighter_slot_when_only_that_one_is_in_reach`
- `a_preferred_point_without_auto_placement_is_refused`

Also run the neighbours that share the placement code: `cargo test -p kelvin-plugins build::` (anchors, keepouts, finish).

Mutation check to run before commit (AGENTS.md): in `build.js` change `settled.push(...)`'s `placeAt(part, slot.x, ...)` to use the target instead of the slot, or drop the `fits(padded)` test in `nearestSlot`; the blocked, keepout and crowd tests must fail. Restore after.

## Offline status

Cargo was not run here (root owns it). The JavaScript was exercised offline through `kelvin plugin run` with `KELVIN_OFFLINE=1` in `~/kelvin-build/tmp-tokens16/preferred`: a harness loads a copy of `build.js` with `(0, eval)` and calls it on a scratch project. Observed:

- clear points exact, blocked point shifted 2.62 mm below the anchored R1 with 0 courtyard overlaps;
- keepout `ANT` pushed R1 below the area (110, 110.05), identical rebuild moved nothing;
- 14 negative controls each returned `error: "spec"` with the named part and kept 0 footprints;
- a crowd of 9 preferred parts on one point: 0 overlaps, none outside, U1 exact, 0.5 s;
- old spec output identical to the pre-change build.js (JSON compared).

## Repeatable example

`harness.py NAME SPEC.js [BUILD_JS]` in `~/kelvin-build/tmp-tokens16/preferred` writes a scratch project, a one-file plugin and runs `kelvin plugin run`. The example (`example.js`), expected result `{"preferred": {"exact": 3, "placed": 3}, "overlaps": 0}` with J1 at [106,115] (anchored), U1 [122,115], D1 [136,106] at 90, R1 [136,112]:

```js
const r = build({
  parts: [
    {ref: "J1", symbol: "Connector:USB_C_Receptacle_PowerOnly_6P", footprint: "Connector_USB:USB_C_Receptacle_GCT_USB4125-xx-x_6P_TopMnt_Horizontal"},
    {ref: "U1", symbol: "Regulator_Linear:AP2112K-3.3"},
    {ref: "C1", pick: "cap 100nF 0603"}, {ref: "C2", pick: "cap 100nF 0603"},
    {ref: "R1", pick: "res 10k 0603"}, {ref: "D1", pick: "led 0603"},
  ],
  nets: {"+5V": ["J1.A9", "J1.B9", "U1.1", "C1.1", "R1.1"], "GND": ["J1.A12", "J1.B12", "U1.2", "C2.2", "D1.K"], "+3V3": ["U1.5", "C2.1", "D1.A"], "EN": ["U1.3", "R1.2"]},
  board: {place: "auto", size_mm: [40, 30],
    anchors_mm: {J1: [106, 115]},
    preferred_mm: {U1: [122, 115], D1: [136, 106, 90], R1: [136, 112]},
    preferred_max_shift_mm: 6},
});
const at = Object.fromEntries([...kelvin.find({kind:"part",fields:["ref","x","y","angle"],limit:50})].map(p=>[p.ref,[p.x,p.y,p.angle]]));
return {preferred: r.board?.preferred, overlaps: r.board?.courtyard_overlaps, error: r.error ? r : undefined, at};
```

Note: the shift cap of 6 in the example is not reached; set `preferred_max_shift_mm: 0.5` and put `R1: [122, 115]` to see the named refusal.

## Not done

- No group object (offsets kept as a block). Groups work through the existing near-IC pass and the largest-first order.
- Mounting holes have no soft point.
- `kelvin.d.ts`, the ax shell guide and the SKILL text are root's edits (above).
