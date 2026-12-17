# R2-02: `finish.pour` laid a track to every ground pad

## Root cause

`finish` routed every open net, the pour net included, and poured afterwards. The router saw no zone, so it joined all ground pads with tracks. The pour then covered copper it had made redundant. Probe lamp board: 27 GND tracks and 2 GND vias.

## Fix

Routing and pouring run as before. When this call routed and `pour` is given, `leaveToPour` in `crates/plugins/src/build.js` then hands ground copper to the pour:

1. Candidates are only the tracks and vias of the pour net that this call added (ids taken before routing). Existing, locked and user copper is never a candidate.
2. They are grouped into runs that end at pads, so a run goes whole and leaves no half track.
3. A group is deleted inside `kelvin.attempt`, the zones are refilled, and the delete is kept only if the refill converged, no zone was refused, the pour net has no open pad, total opens did not rise and `drc.local` errors did not rise (this includes `starved_thermal`).
4. A rejected group is split in two and retried. A run that the pour cannot replace keeps its tracks.

Nothing is assumed about what a pour connects. Every removal is checked against a fresh fill. A failed trial rewinds only itself, so the routed board stays.

The report gains `finish.pour.replaced: {tracks, vias}`, and `finish.route.vias` drops by the vias removed.

The existing incomplete-refill rejection is unchanged.

## Orders that were tried and rejected

Measured on the lamp board with the pinned binary.

| Order | Result |
| --- | --- |
| Signals, then pour, then route GND | 1 GND open on F.Cu: the fill splits into two islands, and the router skips a zone-to-zone gap |
| Pour, then signals, then route GND | 1 signal open: the router refuses to split the pour (`PlaneSplit`) |
| Route all, pour, delete all GND copper | 2 GND opens at 40 x 30 mm |
| Route all, pour, delete in checked groups (chosen) | 0 opens, fewer GND tracks |

## Proof

Offline, `tmp-tokens16/first-checked`, current `build.js` evaluated inside `do {code}`. Each row was refilled again afterwards: 0 opens, no DRC violation.

| Lamp board | GND segments before | after | GND vias before | after |
| --- | --- | --- | --- | --- |
| F.Cu | 27 | 16 | 2 | 0 |
| F.Cu + B.Cu | 27 | 9 | 2 | 2 |
| B.Cu | 27 | 19 | 2 | 2 |
| F.Cu, 4 holes | about 26 | 15 | 2 | 0 |

Larger board (12 LEDs): 62 to 25 GND segments, `finish` took 10.5 s before and 13.1 s after. With 30 LEDs: 86 ground items removed, 22 left, DRC clean.

Also checked: a user GND track and a locked track keep their ids and coordinates; a repeat call changes no copper; a dry run routes and removes nothing.

The binary predates the `refill_converged` field that `core/commands.rs` now returns from `zone.fill`. The harness read a missing field as converged (`=== false`). The shipped code requires `true`, so on the old binary it removes nothing. This needs the current engine.

## Tests and mutations

New in `tests_build.rs`:

- `a_pour_replaces_ground_tracks_but_keeps_those_its_fill_needs`
- `a_pour_never_replaces_ground_copper_the_user_drew`

Not compiled or run as Rust. Their scripts were run through the pinned binary, with these one-line breaks:

| Break | Observed | Test that fails |
| --- | --- | --- |
| Accept every trial | 2 opens after refill | keeps |
| Drop the added-by-this-call filter | user track deleted | user |
| Do not end runs at pads | nothing replaced | keeps |
| Skip the step (`if (false)`) | nothing replaced | keeps |

The expectations of `finish_connects_every_net_in_one_call_and_a_repeat_changes_nothing` still held on the same harness.

## Limits

- The result is not minimal. Groups are tried once in routing order.
- The step is skipped above 400 new items on the pour net, or when the pour net still has an open pad. It stops after 48 trials or the smaller of `max_seconds` and 20 s. The script has a 120 s wall limit that routing shares, and each trial is a full zone fill. A slow single fill can still overrun the estimate.
- Stranded pads that neither the router nor the pour reach are reported in `finish.unconnected`, as before. No second routing pass was added: no case showed that one would succeed.
- A net with one pad has no ratsnest edge, so `opens` cannot say whether a pour reached it.
- A removed run can leave a short stub inside the pour where another run tees into it. It is same-net copper under the fill and DRC does not flag it.

## Follow-ups (outside the owned files)

- `kelvin.d.ts`, the guide and `sweeps/build.md`: add `pour.replaced`.
- The 12 LED board has `starved_thermal` errors on D1.1, with and without this change.
- A B.Cu-only pour on a board with SMD pads on F.Cu keeps most ground tracks. Adding drop vias to the plane before routing would do better.
