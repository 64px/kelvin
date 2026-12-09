# R1-S6a The global grid: capacity of every cell of the board, layer by layer

| | |
| --- | --- |
| Track | Autorouter, the new core. Stage C (later version: not in the first release) |
| Executor | Sonnet 5.5, with Neon as reviewer of the algorithm; the package is written to the step level when stage C is planned |
| Reviewer | Neon |
| Size | M, about 800 lines (spec 10.4) |
| Depends on | R1-S5a (`PlaneMap`, split flags), R1-S4a (roles), R1-S1c (sizes by area), R1-X1 (the legalisation numbers) |
| Blocks | R1-S6b, R1-S7a (programmed against the frozen `GlobalCorridor` interface) |
| Owns | new `core/pcb_route_global/{mod,grid,capacity}.rs` |
| Shares | not decided: the files named in "Owns" are the spec's; the edits of stages A and B in the same files (`pcb_route_auto.rs`, `pcb_route_field.rs`) land first |

This is a short package: outcome, dependencies and open questions only (owner decision of 2026-12-09, stage C is a later version). Source: spec section 4.6 and 5.1 (`GlobalGrid`, `GEdge`), 10.4; the wave: Wave 1 with R1-S7c (disjoint files).

## Outcome

A `GlobalGrid` (cell size `clamp(4 x median pitch, 0.5 mm, 2 mm)`, edges per layer, via edges, `ref_plane_net` from the `PlaneMap`) with static obstacle, cutout and keepout capacity subtracted, silk and hole and courtyard flags, and the frozen `GlobalCorridor` type that S6b writes and S7a reads.

- Closes: R13 (part), R3 (part), the base of R6 to R10.
- Rows: `globalgrid.build_ms <= 50`, `globalgrid.ram_mb <= 4`, `globalgrid.fits_designer >= 0.98` (designer copper on `StickHub`, `One-Air-Max`, `CM5_MINIMA_3` fits within 1.05 x edge capacity on at least 98 % of edges).

## Findings covered

The requirement ids above and the defect ids of the spec's disposition table; no audit finding is covered here that a stage A or B package does not already cover.

## How the code works today

Not written: it depends on the code as it is after stage B. Spec sections 4.6 and 5.1 (`GlobalGrid`, `GEdge`), 10.4 describe the target; the files of "Owns" are new or are rewritten.

## Work, in order

To be written when stage C is planned, against the code after stage B. The step list of the spec (section 8, section 10.4) is the starting point; the open questions below must be answered first.

## Proof

`[hand-computed / property check]` synthetic grid capacity equals the exact geometry; `[corpus gate]` the fit rate above. This is also Risk 2's retiring experiment (spec section 8), run before S6b and S7a start. Each proving test fails first on the stage B tree, and its author breaks the behaviour once and sees it fail (AGENTS.md "Verification").

## Out of scope

Everything of stage A and B. The other packages of stage C except where "Depends on" names them.

## Owner decisions

None now.

Open questions (for Neon, or for the owner where the question says so):

1. Capacity of a cell when widths are mixed (0.12 mm signal against 1.0 mm power): the spec's `ceil((w_net + clr) / pitch_nom)` demand scaling is untested; the experiment calibrates it. If the fit rate is under 98 %, who decides whether stage C continues on this route?
2. Whether `GlobalCorridor` is a per-connection list of cells with layer, or per net: S7a is written against it, so Neon freezes it in the review of this step.

## Dropped

Nothing.
