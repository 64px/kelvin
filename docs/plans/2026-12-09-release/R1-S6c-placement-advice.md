# R1-S6c Placement advice: which part to rotate or shift so the board routes

| | |
| --- | --- |
| Track | Autorouter, the new core. Stage C (later version: not in the first release) |
| Executor | Sonnet 5.5, with Neon as reviewer of the algorithm; the package is written to the step level when stage C is planned |
| Reviewer | Neon |
| Size | S, about 500 lines (spec 10.4) |
| Depends on | R1-S6b (congestion and crossing data), R1-S10c (failure kinds and `blocker`) |
| Blocks | R1-S11c (the jump-to-part UI) |
| Owns | new `core/pcb_route_global/advice.rs`, `core/pcb_route_explain.rs` (advice field) |
| Shares | not decided: the files named in "Owns" are the spec's; the edits of stages A and B in the same files (`pcb_route_auto.rs`, `pcb_route_field.rs`) land first |

This is a short package: outcome, dependencies and open questions only (owner decision of 2026-12-09, stage C is a later version). Source: spec section 4.9 item 3, 10.4; the wave: Wave 3 with R1-S7b and R1-S8a.

## Outcome

After a run with failures or a congested global route, up to five suggestions: rotate or shift an unlocked part by a stated amount, with the predicted drop in ratsnest crossings and in overflow, computed on the ratsnest and the global congestion model in under 5 ms per part.

- Closes: R26.
- Rows: `synth_flipped_ic`: the flipped IC is recommended to rotate 180 degrees with at least 50 % predicted crossing drop in under 100 ms (R1-S2c builds the board); advice reply inside its byte budget (R1-S11a).

## Findings covered

The requirement ids above and the defect ids of the spec's disposition table; no audit finding is covered here that a stage A or B package does not already cover.

## How the code works today

Not written: it depends on the code as it is after stage B. Spec sections 4.9 item 3, 10.4 describe the target; the files of "Owns" are new or are rewritten.

## Work, in order

To be written when stage C is planned, against the code after stage B. The step list of the spec (section 8, section 10.4) is the starting point; the open questions below must be answered first.

## Proof

`[hand-computed / property check]` on `synth_flipped_ic`, whose answer is known by construction (28 crossings, 0 after rotation). Each proving test fails first on the stage B tree, and its author breaks the behaviour once and sees it fail (AGENTS.md "Verification").

## Out of scope

Everything of stage A and B. The other packages of stage C except where "Depends on" names them.

## Owner decisions

None now.

Open questions (for Neon, or for the owner where the question says so):

1. The spec's trigger thresholds (overflow 1.5 x cut capacity, crossing density 2.5 x pad count) are not calibrated on any board.
2. Whether advice may move parts the user has not locked, or only suggest: suggest only, recommended; applying it is the interactive preview of S15 (v2).

## Dropped

Nothing.
