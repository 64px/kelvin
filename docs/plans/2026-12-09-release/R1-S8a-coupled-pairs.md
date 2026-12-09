# R1-S8a Differential pairs routed as one object, with symmetric via pairs

| | |
| --- | --- |
| Track | Autorouter, the new core. Stage C (later version: not in the first release) |
| Executor | Sonnet 5.5, with Neon as reviewer of the algorithm; the package is written to the step level when stage C is planned |
| Reviewer | Neon |
| Size | M, about 1,000 lines |
| Depends on | R1-S4a (pair intent), R1-S5a (plane ban for pairs), R1-S7a (detailed router), R1-S1a (D1, D3: pair soundness first) |
| Blocks | R1-S8b, R1-S7b (wiring) |
| Owns | `core/pcb_route_couple.rs`, `core/pcb_route_pair.rs` |
| Shares | not decided: the files named in "Owns" are the spec's; the edits of stages A and B in the same files (`pcb_route_auto.rs`, `pcb_route_field.rs`) land first |

This is a short package: outcome, dependencies and open questions only (owner decision of 2026-12-09, stage C is a later version). Source: spec section 4.7, 5.2 (Algorithm 5), 6 (disposition of `pcb_route_couple.rs`, `pcb_route_pair.rs`); the wave: Wave 3 with R1-S6c and R1-S7b.

## Outcome

Each pair is one object from pad to pad: coupled where it fits, a symmetric via pair at a layer change, and an uncoupled exit only where a pad forces it, with the coupled share and the skew measured by the same definitions as R1-S2b.

- Closes: R7 (coupling part).
- Rows: `StickHub` all eight USB pairs at least 80 % coupled (46 % and 8.85 mm skew today); `vme-wren` DDR4 Byte0 pairs 0 DRC.

## Findings covered

The requirement ids above and the defect ids of the spec's disposition table; no audit finding is covered here that a stage A or B package does not already cover.

## How the code works today

Not written: it depends on the code as it is after stage B. Spec sections 4.7, 5.2 (Algorithm 5), 6 (disposition of `pcb_route_couple.rs`, `pcb_route_pair.rs`) describe the target; the files of "Owns" are new or are rewritten.

## Work, in order

To be written when stage C is planned, against the code after stage B. The step list of the spec (section 8, section 10.4) is the starting point; the open questions below must be answered first.

## Proof

`[pins bug]` the eight USB pairs' coupled share and skew on `StickHub`. Each proving test fails first on the stage B tree, and its author breaks the behaviour once and sees it fail (AGENTS.md "Verification").

## Out of scope

Everything of stage A and B. The other packages of stage C except where "Depends on" names them.

## Owner decisions

None now.

Open questions (for Neon, or for the owner where the question says so):

1. Today's `DiffPairPlacer` is the ported KiCad pair router with `pairs: true` off by default (R0c owner decision): whether the new object replaces it or wraps it.
2. Via pair geometry: the symmetric via of Algorithm 5 needs a rule for pairs that change layers more than once.

## Dropped

Nothing.
