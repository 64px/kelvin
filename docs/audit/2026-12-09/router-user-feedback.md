# Autorouter complaints the owner collected from KiCad users (2026-12-09)

Passed on by the owner for the router specification. The first block is a hardware engineer's own words in chat. The rest is an AI search summary of forum threads (KiCad.info, Reddit r/KiCad, Hacker News); treat each item as a lead to verify at its source, not as a fact.

## A hardware engineer, in chat

> I don't really like auto router tbh
> It's a cool thing for basic pcbs and I get the appeal but they can't tell the difference between data lines and how long they have to be e.g
> It kinda just messes my stuff up icl

Read this as the core requirement: **the router must know what each net is for** (clock, data bus member, differential pair, power, analog, reset, strap) and what that demands (length, matching, width, reference plane, order), without the user typing a rule for each net; and **it must never mess up what the user already did**.

## Where autorouters are seen as useful

- Speed on straightforward nets: low-density boards, breakout boards, long batches of non-critical signals.
- Partial or targeted routing: routing one net group or functional block shows tight placement early.
- Newer tools named: KiCadRoutingTools (Rust A* with river and layer-direction awareness), humanizedKicadAutoRouter.

## 1. Trace and layout quality

- Excessive vias ("Swiss cheese"): layer jumps to solve crossings raise cost and perforate ground and power planes.
- Meandering, zigzag paths and awkward corners that waste board space.
- Incomplete routing: on moderately dense boards the router stalls and leaves ratsnest lines in tight areas.
- Cleanup takes longer than routing by hand.

## 2. Electrical, signal and power integrity

- No understanding of circuit intent: a clock, a differential pair or an analog line is treated as a generic trace unless heavily constrained.
- Broken return paths and EMI: tracks and vias that split ground planes.
- Poor power and decoupling handling: decoupling capacitors not kept tight to IC pins, power paths not short and low-inductance.
- Wrong widths or clearances when net classes were not set up in detail: thin power tracks, high-voltage creepage ignored.

## 3. Workflow

- Cannot compensate for bad placement; it produces a tangle.
- Fragile edits: moving one part forces a rip-up of large sections or the whole board.
- High setup overhead: net classes, layer direction biases and rules up front can feel slower than push-and-shove by hand.
- Ground zone conflicts: Freerouting with pours active gives unreachable ground nets or messy routing; users delete fills first and re-pour after.

## 4. Tooling (Freerouting and others)

- No native full-board autorouter in KiCad; DSN export and SES import.
- Java dependency; plugin breakages with KiCad or plugin updates (Freerouting 2.1.0 said to stall on boards that 2.0.1 routed).
- Multicore optimisation artefacts unless forced single-threaded (`-mt 1`).
- Pad geometry mismatches: DSN approximates rounded rectangles as polygons, so tracks land slightly too close or false violations appear.
- Unwanted via types (blind, buried) from misconfigured rules; annular ring faults when the optimiser is interrupted.

## 5. Stability

- Crashes near completion on long runs (fewer than 10 tracks left), sometimes taking KiCad down.
- KiCad Routing Tools freezes at "Building working obstacle map" in KiCad 10 on boards that already hold tracks, vias or filled zones.
- The batch optimiser runs for hours or looks stuck; stopping it early leaves bad vias and DRC violations.

## 6. Specctra import and export

- "Board null" and `.ses` syntax errors from open or overlapping Edge.Cuts, special characters in names, path quirks.
- Modern KiCad features lost in DSN: net ties, custom pad shapes, teardrops, complex stackup rules.
- The optimiser introducing new hole or track clearance violations that the first pass did not have, because Freerouting's own DRC is simpler than KiCad's.

## 7. Advanced routing blind spots

- BGA and fine-pitch fanout: parallel tracks across the exit channels block the escape early.
- No length matching or serpentine tuning for DDR, USB, MIPI.
- Thermal and current: no wider tracks near hot parts, no parallel vias for current, thermal reliefs not preserved.
- Via clusters under silkscreen references and close to mounting holes and connectors.

## 8. Manufacturing

- Acid traps: acute angles where a track meets a pad or another track.
- Via in pad unless forbidden by a rule.
- Tombstoning: a thick track on one pad of a small passive and a thin one on the other.
- Fab limits hugged everywhere: the router runs at minimum track, space and drill-to-copper across the whole board, with no margin.

## 9. Behaviour and usability

- Non-deterministic "slot machine" results: a 0.1 mm nudge or another order gives a different layout.
- No memory of good sections: a re-run destroys what looked decent unless every track and via was locked by hand.
- Cryptic cost parameters (via cost, direction penalty, rip-up limit) with no guidance.
- Weak on cutout-heavy outlines, panels and rigid-flex.

## 10. Platform and ecosystem

- macOS Gatekeeper and Apple Silicon Java mismatches; Linux Wayland and HiDPI glitches in Swing.
- Cloud routers (DeepPCB, Quilter, Flux) need the design uploaded, sit behind paid tiers, and still struggle with analog and RF rules.
- Freerouting cannot be bundled with KiCad: disputed copyright history.
- Many half-maintained alternatives that break when KiCad's API changes.
- "Placement solves 80 % of routing": experienced engineers say reliance on an autorouter stops beginners learning placement.
