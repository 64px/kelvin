# R1-S6b Global routing by negotiated congestion: trees per net, layer assignment, no overflow

| | |
| --- | --- |
| Track | Autorouter, the new core. Stage C (later version: not in the first release) |
| Executor | Sonnet 5.5, with Neon as reviewer of the algorithm; the package is written to the step level when stage C is planned |
| Reviewer | Neon |
| Size | M, about 1,100 lines (spec 10.4) |
| Depends on | R1-S6a (grid and corridor type), R1-S4a (tiers, `forbid_plane_split`), R1-S5a (split bans), R1-S2a (rows) |
| Blocks | R1-S7b (pipeline wiring), R1-S6c (congestion data for advice) |
| Owns | new `core/pcb_route_global/{flute,pathfinder}.rs` |
| Shares | not decided: the files named in "Owns" are the spec's; the edits of stages A and B in the same files (`pcb_route_auto.rs`, `pcb_route_field.rs`) land first |

This is a short package: outcome, dependencies and open questions only (owner decision of 2026-12-09, stage C is a later version). Source: spec section 4.6, 5.2 (Algorithm 3 PathFinder), 10.4; the wave: Wave 2 with R1-S7a (disjoint files).

## Outcome

Per-net trees on the global grid (degree 2 to 9 exact lookup, Prim-Dijkstra above 9), 3D PathFinder negotiated congestion with history cost, plane-split ban, bus ribbons and the steering-guide bias, converging to zero overflow.

- Closes: R13 (global part), R9 (the aggressor cost), R3, R11 (via cost model).
- Rows: PathFinder reaches `overflow == 0` in 2 s or less on `One-Air-Max` (4L) and `CM5_MINIMA_3` (6L), 3 s or less on `RoyalBlue54L` (8L), 0 high-speed plane splits; global routing under 3 s across T1 to T4.

## Findings covered

The requirement ids above and the defect ids of the spec's disposition table; no audit finding is covered here that a stage A or B package does not already cover.

## How the code works today

Not written: it depends on the code as it is after stage B. Spec sections 4.6, 5.2 (Algorithm 3 PathFinder), 10.4 describe the target; the files of "Owns" are new or are rewritten.

## Work, in order

To be written when stage C is planned, against the code after stage B. The step list of the spec (section 8, section 10.4) is the starting point; the open questions below must be answered first.

## Proof

`[corpus gate]` the convergence times on the named boards, with the count of high-speed plane splits. Each proving test fails first on the stage B tree, and its author breaks the behaviour once and sees it fail (AGENTS.md "Verification").

## Out of scope

Everything of stage A and B. The other packages of stage C except where "Depends on" names them.

## Owner decisions

None now.

Open questions (for Neon, or for the owner where the question says so):

1. FLUTE is a lookup table of precomputed Steiner topologies (written by Chris Chu's group; I believe it is not freely licensed for all uses, but I did not check): its licence against Kelvin's GPL-3.0-or-later, and the rule that the build reaches no network and no outside code, are not checked. Alternative to settle with Neon: an exact Steiner tree on the Hanan grid (Dreyfus-Wagner) for degree up to 9, written in Rust, with no table. Which?
2. Layer assignment inside the same PathFinder (3D grid) against a separate pass: the spec chose 3D; the memory cap of 4 MB for the grid is the thing to measure.
3. Whether 2 s is reachable on `CM5_MINIMA_3` without parallelism: only measured on the spec's estimate.

## Dropped

Nothing.
