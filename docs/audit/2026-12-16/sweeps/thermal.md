# Thermal holds from the default pour

16 December 2026. Fix 1 of [round 2 Opus](../round2/opus/README.md), thermal part only. The change is in `crates/plugins/src/prelude.js` (`relievePour`, called by `kelvin.board.pour`, so finish gets it too).

**Result: one of the four round-2 designs is fixed.** `ldo_usb` saves a board that KiCad passes. `opamp2`, `blink555` and `rs485` still hold on `starved_thermal`, because no thermal gap or spoke width inside the limits below clears them. The acceptance test of fix 1 (4 of 4) is not met.

## What `pour` does now

After the fill, if a pad of the new zones is starved:

1. It tries tighter gaps (0.5, 0.35, 0.25 mm from the defaults) and narrower spokes (0.5, 0.35, 0.3 mm), at most 8 pairs, each on a draft that is rolled back.
2. It keeps the first pair where the new zones have no `starved_thermal`, no DRC rule count rises, no net gains an open, the fill converges, and every pour-net pad centre that the default fill covered is still covered.
3. It applies that pair and logs old and new values. Otherwise it keeps the defaults and logs how many pads remain starved.

It edits only the zones it just added. It never changes clearance, minimum width, rules, pad settings, connection type, tracks or vias. It does not tune a gap or spoke width that the caller passed, and does not search with `pad_connection` `full` or `none`.

A repair does change the relief: less gap means less heat isolation, and a narrower spoke carries less current.

## What it cannot fix

Probes on the same designs, both zones edited together unless noted:

| Design | Hold | Thermal-only result |
|---|---|---|
| `ldo_usb` | J1 shield pad, 1 of 2 spokes | gap 0.25 mm with a narrower spoke clears it |
| `opamp2` | J1.6, spokes onto an isolated island | clears only with spokes of 1.5 to 2 mm, which is close to solid on a 1.7 mm pad; not tried by `pour` |
| `blink555` | 2 pads, 1 of 2 spokes | best found leaves 1 |
| `rs485` | 2 pads, islands | best found leaves 1 |

The grids covered gaps of 0.15 to 2 mm and widths of 0.25 to 2 mm, and per-layer pairs up to 1 mm gap and 0.5 mm width. `pad_connection: "full"` clears all four, and stays the caller's choice. A stitching via to the island might clear the two island cases; not tried.

## Limits

- No build ran. The binary is a copy of `~/kelvin-build/target-tokens16/debug/kelvin` (sha256 `e7dd7e95…00ef0`). The test redefines `pour` and `build` from the tree inside each script. The embedded path needs a rebuild and one rerun.
- Verification inside `pour` is Kelvin's DRC on the live design. KiCad checked only the board that saved (`ldo_usb` through finish).
- Pad connection is judged at the pad centre per layer. A pad that keeps one spoke but loses others still counts as covered; the DRC spoke minimum is the guard there.
- Every pour that can be tuned now runs one whole-board DRC. On `blink555` (debug binary, load about 9) a pour with all trials took 1.26 s, against 74 ms with no search. The 20 s limit is checked between trials, so a large board can overrun by one DRC, and the first DRC is not limited.
- The note is in the script logs. `done.pour` in the build reply does not carry it, and `kelvin.d.ts` does not describe the repair; both files were out of scope.
- The `rules_changed` hold from mounting holes is separate and unchanged; the test approves it with `expected_rules`.

## Tests

```sh
python3 -I -B docs/audit/2026-12-16/sweeps/thermal.py KELVIN <new scratch folder>
```

19 of 19 pass, about 100 s. Eight stubbed guard cases run the `relievePour` source in node. Nine broken variants (each guard removed, explicit values ignored, wider spokes, no repair, leading zeros kept) each failed the matching case. The other 11 run on the engine and, for the finish case, on KiCad 10.0.7.

One bug found on the way: DRC handles drop the leading zeros of an id, so a zone id starting with `0` was not matched and a starved pad could pass as repaired. A stubbed case and an engine case cover it.
