# R1-S11c Steering guides, layer bias, advice in the panel, and the stage C blind gate

| | |
| --- | --- |
| Track | Autorouter, the new core. Stage C (later version: not in the first release) |
| Executor | Sonnet 5.5, with Neon as reviewer of the algorithm; the package is written to the step level when stage C is planned |
| Reviewer | Neon |
| Size | S, about 600 lines |
| Depends on | R1-S11b, R1-S6b (guide bias), R1-S6c (advice), R1-S2d (the stage C pack), R1-S7b |
| Blocks | the stage C sign-off |
| Owns | app files of R1-S11b; `crates/app/src/shell/tools/route/autoroute{,_card}.rs` |
| Shares | not decided: the files named in "Owns" are the spec's; the edits of stages A and B in the same files (`pcb_route_auto.rs`, `pcb_route_field.rs`) land first |

This is a short package: outcome, dependencies and open questions only (owner decision of 2026-12-09, stage C is a later version). Source: spec section 7.1, 8 (S11b of the spec), 10.1; the wave: after Wave 3.

## Outcome

A guide drawing tool that biases the global router's corridor, a layer-bias selector, placement advice rows that jump to the part, and the run of the eight-board blind human gate of spec 10.1.

- Closes: R26 (UI half), the proof half of R14.
- Rows: `[contract guard]` a drawn guide changes the corridor of a net; the stage C blind gate of R1-S2d passes (spec 10.1: `Keep + Fix` at least 80 %, `Keep` at least 50 %, `Redo` at most 15 %, Kelvin ahead of Freerouting 2.6.0 on 7 of 8 boards).

## Findings covered

The requirement ids above and the defect ids of the spec's disposition table; no audit finding is covered here that a stage A or B package does not already cover.

## How the code works today

Not written: it depends on the code as it is after stage B. Spec sections 7.1, 8 (S11b of the spec), 10.1 describe the target; the files of "Owns" are new or are rewritten.

## Work, in order

To be written when stage C is planned, against the code after stage B. The step list of the spec (section 8, section 10.4) is the starting point; the open questions below must be answered first.

## Proof

`[corpus gate]` all of T1 to T5, the Freerouting head-to-head, and the blind gate. Each proving test fails first on the stage B tree, and its author breaks the behaviour once and sees it fail (AGENTS.md "Verification").

## Out of scope

Everything of stage A and B. The other packages of stage C except where "Depends on" names them.

## Owner decisions

None now.

Open questions (for Neon, or for the owner where the question says so):

1. The five judges and their cost are an owner decision (R1-S2d).
2. The guide tool's gestures are not designed: it needs `product-design` work (objects and actions) before the controls.

## Dropped

Nothing.
