# Thermal holds after tuning: stitch an island, or draw the missing spoke

17 December 2026. Follows [thermal.md](thermal.md). The change is in `crates/plugins/src/prelude.js`, inside `relievePour` and its helpers. `pour` calls it, so `kelvin.build` with `finish` gets it too.

**Result: `opamp2` and `rs485` now save. `blink555` still holds**, and the log names the pads and the next step. With `ldo_usb` from the earlier fix, 3 of 4 default designs pass Kelvin's full DRC (parity and refill) and ERC with no errors, warnings or opens. No KiCad run and no rebuild were done.

## What `pour` does now

It tries tighter gaps and narrower spokes first, as before. If pads are still starved, it tries to add copper and leaves the thermal settings, connection type, clearances and rules alone. What it tries depends on the DRC cause.

| DRC cause | Tried |
|---|---|
| Spokes reach an isolated island | A via (net class size) from that pour piece to the largest piece of the net's pour on another layer. No tracks |
| Fewer spokes than the minimum | A track from the pad through a side that has no fill and no track, ending on the largest pour piece, at spoke width or zone minimum width. Then vias as above |

Each candidate is added on a draft, refilled and checked. It stays only if the starved count of the new zones drops, no DRC rule count rises, no net gains an open, the refill converges, every pour-net pad centre that was covered stays covered, and a via clears every pad of the net by 0.15 mm.

The whole set is kept only if **no** starved pad remains. Otherwise all of it is rolled back.

When pads remain, the log lists each one with its layer and cause, says that nothing was added, and gives the next step. A direct `pour` call also returns `starved_thermal: [{pad, layer, at_mm, cause}]`.

An island does not have to be small. On `opamp2` it was the whole back pour, joined to ground only at J1.6. The via stitches that plane to the front pour, and J1.6 keeps its four spokes. A first version of this change added a fifth spoke track there instead. That passed DRC but left the plane hanging from one pad, so tracks are no longer tried for islands.

## Evidence

Binary: a copy of `~/kelvin-build/tmp-tokens16/island-base`, sha256 `d0e40555…b91e41`. It embeds the old prelude, so each script redefines `pour` from the tree (`prelude.js` sha256 `4c1bf6c0…5ca2fa2`). `HOME`, `TMPDIR` and config were isolated, with `KELVIN_OFFLINE=1`.

Build, route, pour and save, then a second session reading the saved files:

| Design | Before | After | Added |
|---|---|---|---|
| `opamp2` | held, 1 starved | saved, DRC 0/0, ERC 0/0 | 1 via at J1.6 |
| `rs485` | held, 2 starved | saved, DRC 0/0, ERC 0/0 | 2 vias (J2.3, C1.2) |
| `ldo_usb` | saved (tuned) | unchanged | none |
| `blink555` | held, 2 starved | held, 2 starved | none |

The same four designs under six pour options (default, front only, back only, clearance 0.3 mm, explicit 0.5/0.5, gap 1.0 mm), 24 runs:

| | Old `pour` | New `pour` |
|---|---:|---:|
| Full DRC clean | 8 | 18 |
| Still starved | 16 | 6 |

All 6 held runs added and removed no track or via. No run gained an open, and explicit gap and spoke values were kept. `pad_connection: "full"` is not searched.

Guard cases run the tree's functions in node against a stubbed engine: two short pads fixed, one unfixable pad, a new DRC rule, a new open, lost pad coverage, an unconverged refill, a side that already has a track, a via over a pad, and three island cases. All pass. Six mutations (no rule or open check, no refill check, partial keep, no track side check, no via clearance, tracks on islands) each fail at least one.

Scripts are in `~/kelvin-build/tmp-tokens16/islands-evidence/`. They expect the binary at `../bin/kelvin` beside their folder. `guards.js` needs only node.

## Still held

`blink555` C2.2 and J1.2 are one spoke short with other-net tracks around them. The candidate tracks crossed those tracks, and vias add no spoke there. The next step is to move C2 or J1, or reroute the `/THR`, `/DIS` or `/OUT` copper beside the pad, then build again.

A pour on one layer cannot clear an island, because there is no second pour for a via.

## Limits

- **KiCad did not check these boards.** The DRC is Kelvin's port.
- **One `rs485` via works through KiCad's endpoint rule.** A GND track already left C1.2 into the pour, but the rule counts only a track that ends in the fill. The via splits that track. It adds a layer connection and no front copper.
- **Large boards are unmeasured.** Tuning and this search share one 20 s deadline, checked between trials. The search is skipped above 8 starved pads. On these small boards with a debug binary, a `pour` with the search took up to 3.1 s.
- **Explicit thermal values no longer mean no edits.** The values are kept, but a via or track can be added.
- Via spots are within 4 mm of the pad on each axis, at most 8 per pad. A stitch farther away is not tried.
- `done.pour` in the build reply and `kelvin.d.ts` do not mention `starved_thermal`. The finish path reports through the log.
- No Rust test was added: no dedicated pour test exists and builds were left to the root session.

## `thermal.py` needs new expectations

Run on this tree without KiCad, its 8 guard cases and 7 engine cases pass. Four checks fail:

- `opamp2` and `rs485` expect a hold. They now repair.
- "explicit gap and spoke are kept although pads starve" expects starved pads on `ldo_usb`. The values are still kept, and a track now clears the pad.
- "finish saves a board that KiCad passes" failed only because the KiCad call was stubbed out here.
