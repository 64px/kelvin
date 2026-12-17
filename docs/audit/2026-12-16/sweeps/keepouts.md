# kelvin.build keepouts and refused board keys

Status: proven on a pinned `kelvin` binary with the new `build.js` evaluated inside `do` scripts. No cargo or Blaze build ran. The Rust tests in `crates/plugins/src/tests_keepouts.rs` are unrun.

## Problem

`kelvin.build` accepted any key under `board` and ignored the ones it did not know. On the pinned binary a spec with `board.keepouts` returned success, created no rule area, and put R1 and R2 inside the box.

## Interface

```ts
board?: {
  place?: "auto";
  size_mm?: [number, number];
  holes?: number;
  anchors_mm?: Record<string, [number, number] | [number, number, number]>;
  keepouts?: {
    name: string;
    box_mm: [number, number, number, number]; // left, top, right, bottom in absolute board mm
    layers: string[];                         // copper layers of the board
    forbids: ("tracks" | "vias" | "pads" | "copperpour" | "footprints")[];
  }[];
}
// build report
board.keepouts?: {added: string[]; kept: string[]};
```

`forbids` and `box_mm` use the words of `kelvin.lib.footprint(id).keepouts`. All four keys are required. `kelvin.d.ts` is not updated here.

```js
kelvin.build({parts: [...], board: {place: "auto", size_mm: [40, 30], keepouts: [
  {name: "ANT", box_mm: [100, 100, 140, 108], layers: ["F.Cu", "B.Cu"], forbids: ["tracks", "vias", "copperpour"]},
]}})
```

## Behaviour

| Case | Result |
| --- | --- |
| New name | `board.add_rule_area` with exactly these flags, before placement and routing |
| Rule area of this name with the same rectangle, layers and flags | kept, nothing added |
| Same name, anything different | refused |
| Two or more rule areas of this name | refused as ambiguous |
| Box wholly outside the outline | refused (usually board-relative numbers) |
| New area forbidding footprints or pads over a footprint already on the board | refused |
| Anchored part or hole inside an area forbidding footprints or pads | refused |
| Default hole corner inside such an area | another of the 8 positions, else refused |
| Auto-placed part | stays out of areas forbidding footprints, pads or tracks |

The last row applies to the new keepouts, to rule areas already on the board and to footprint keepouts (module antennas), with or without `board.keepouts`. A moved footprint's own keepout must not cover another part.

Refusals return `{error: "spec", problems}` and keep nothing. Board builds now run inside `kelvin.attempt` for this; one undo still reverts a build. Nothing changes in the save gate: a new rule area still holds the save as `rules_changed`.

## Other refusals and notes

- Any other `board.*` key is refused, with the right spelling where one is known (`width` to `size_mm`, `keepout` to `keepouts`, `anchors` to `anchors_mm`, `pour` to `finish.pour`).
- Top-level `keepouts` is refused.
- `size_mm` or `holes` without `place: "auto"` is refused. Both did nothing before.
- `size_mm` that differs from an existing outline, and an anchor that differs for a part already on the board, are still not applied. `next` now says so.

## Not supported

- Shapes other than one axis-aligned rectangle per entry, more than 32 entries, non-copper layers, editing or deleting an area.
- Blocking uses bounding boxes: the part's courtyard, and the area's box when an existing area is not rectangular. A pads-only area therefore rejects a courtyard that overlaps it even when no pad does.
- Placement puts parts on the front. An area on other copper layers only affects parts with through-hole or back pads.
- Areas forbidding only vias or copper pour do not move parts.
- Existing tracks, vias and zones inside a new area are not checked. DRC reports them.
- Without `place: "auto"`, new footprints land where `board.update_from_schematic` puts them and are not checked.
- Unknown keys at the top level of the spec (other than `keepouts`) and inside `parts[]` are still ignored.
- A keepout that leaves too little room shows as `outside_outline`, as before; with `finish` nothing is kept.

## Proof

Setup: a copy of `~/kelvin-build/tmp-tokens16/island-base` (sha256 starts `d0e4055513ac69b5`), stock KiCad libraries, a throwaway HOME, config and TMPDIR per project, `KELVIN_OFFLINE=1`. The client is `opus-journeys/harness.py`.

31 checks passed:

- Control: the embedded old build ignores the keepout.
- 7 unknown board keys, top-level `keepouts`, `size_mm`/`holes` without auto placement and 19 bad keepout inputs are refused with nothing changed.
- `dry_run` keeps nothing. The created area has the given layers, flags and corners; DRC reports no `items_not_allowed`. A repeat changes nothing, also with layers and flags reordered.
- A changed box, layer set or flag set under the same name, and a duplicated name, are refused.
- Anchors inside a new, existing or module keepout are refused, including with `dry_run` and `finish`.
- Holes move to free corners, or the build is refused.
- ESP32-WROOM-32E antenna keepout: no auto-placed part or hole inside, on the first and on a later build. DRC clean.
- `finish` routes 3 of 3 around a no-track strip. The checked save is still held with `rules_changed`.
- Without keepouts, the new and old builds give identical positions for a USB regulator board and the ESP32 board.

Also measured:

- A shelf-rotated footprint with its own keepout (custom library, 90 degrees): no part inside the rotated area, DRC clean.
- Dry run of one new part on a board with 600 footprints: 0.87 s new, 1.27 s old (old ran first, so it also paid first-load cost). No visible overhead from reading each footprint.

One defect was found by the proof and fixed: with only footprint and pad areas blocking, an LED was placed inside a no-track strip and routing finished 1 of 3 connections.

Break-it check on the harness (one line of `build.js` changed each time):

| Break | Caught by |
| --- | --- |
| no track-area avoidance | the tracks-only placement |
| no placement clash check | both placement checks |
| no anchor refusal | the anchor check |

## For the parent

1. Add the types above to `kelvin.d.ts` and one guide line.
2. Run `tests_keepouts` (included from `tests_build.rs`) and the existing `tests_build`. The `build.js` break-it check above was done on the harness, not on these Rust tests.
