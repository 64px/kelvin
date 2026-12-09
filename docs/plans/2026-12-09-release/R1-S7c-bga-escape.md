# R1-S7c BGA and fine-pitch escape: dogbones, outer rings, inner balls by flow

| | |
| --- | --- |
| Track | Autorouter, the new core. Stage C (later version: not in the first release) |
| Executor | Sonnet 5.5, with Neon as reviewer of the algorithm; the package is written to the step level when stage C is planned |
| Reviewer | Neon |
| Size | M, about 1,000 lines (spec 10.4) |
| Depends on | R1-S1c (`Spec::sizes_at` by area), R1-S4a (roles), R1-S5a (`PlaneMap`) |
| Blocks | R1-S7b |
| Owns | new `core/pcb_route_escape.rs` |
| Shares | not decided: the files named in "Owns" are the spec's; the edits of stages A and B in the same files (`pcb_route_auto.rs`, `pcb_route_field.rs`) land first |

This is a short package: outcome, dependencies and open questions only (owner decision of 2026-12-09, stage C is a later version). Source: spec section 4.5, 5.2 (Algorithm 2), 10.4; the wave: Wave 1 with R1-S6a (disjoint files).

## Outcome

A true BGA or QFN detector (`PadProp::Bga` or a grid of 4 x 4 or more, never an SO-8 with a PowerPAD), fanout sized by the region rules of the `.kicad_dru`, quadrant dogbones to the planes for power and ground balls, the outer rings escaped on the surface, and the inner balls escaped by min-cost max-flow over the channel graph.

- Closes: R6.
- Rows: `vme-wren` DDR4 Byte0 escapes and routes 9 of 9 in 15 s or less; `jetson-agx-thor` 32 nets 95 % or more in 30 s or less; no BGA channel choke.

## Findings covered

The requirement ids above and the defect ids of the spec's disposition table; no audit finding is covered here that a stage A or B package does not already cover.

## How the code works today

Not written: it depends on the code as it is after stage B. Spec sections 4.5, 5.2 (Algorithm 2), 10.4 describe the target; the files of "Owns" are new or are rewritten.

## Work, in order

To be written when stage C is planned, against the code after stage B. The step list of the spec (section 8, section 10.4) is the starting point; the open questions below must be answered first.

## Proof

`[pins bug]` an SO-8 with a PowerPAD never triggers BGA escape; `[corpus gate]` the two rows. Each proving test fails first on the stage B tree, and its author breaks the behaviour once and sees it fail (AGENTS.md "Verification").

## Out of scope

Everything of stage A and B. The other packages of stage C except where "Depends on" names them.

## Owner decisions

None now.

Open questions (for Neon, or for the owner where the question says so):

1. The spec's complexity claim (under 20 ms for 400 balls) is not measured; min-cost max-flow on the ring graph is the place to measure first.
2. Via-in-pad and microvia rules: read from `BoardDesignSettings`; the stage B rule (R17) forbids via in pad by default.

## Dropped

Nothing.
