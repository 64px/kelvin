# R1-S8b Length and skew closure in a local copy of the node, inside the verify loop

| | |
| --- | --- |
| Track | Autorouter, the new core. Stage C (later version: not in the first release) |
| Executor | Sonnet 5.5, with Neon as reviewer of the algorithm; the package is written to the step level when stage C is planned |
| Reviewer | Neon |
| Size | M, about 900 lines |
| Depends on | R1-S8a, R1-S3b (checkpoint), R1-S3c (local check), R1-S1a (D3 order: tuned copper is verified) |
| Blocks | the stage C sign-off |
| Owns | `core/pcb_route_tune.rs`, `core/pcb_route_close.rs` (removed, spec section 6) |
| Shares | not decided: the files named in "Owns" are the spec's; the edits of stages A and B in the same files (`pcb_route_auto.rs`, `pcb_route_field.rs`) land first |

This is a short package: outcome, dependencies and open questions only (owner decision of 2026-12-09, stage C is a later version). Source: spec section 4.8, 5.2 (Algorithm 6), 6; the wave: Wave 3 with R1-S6c and R1-S7b.

## Outcome

Meanders and serpentines are built in a local `PnsNode` instead of cloning the whole board and rebuilding the DRC per attempt (D8), `pad_to_die` lengths are counted, and every tuned result is checked before it is kept.

- Closes: R7 (length part), D8, R33 (tuning).
- Rows: `StickHub` eight USB pairs at most 0.15 mm skew; `vme-wren` DDR4 Byte0 9 of 9 length-clean with 0 DRC; tuning under 3 s on `StickHub` and `vme-wren`; 0 DRC regressions after tuning.

## Findings covered

The requirement ids above and the defect ids of the spec's disposition table; no audit finding is covered here that a stage A or B package does not already cover.

## How the code works today

Not written: it depends on the code as it is after stage B. Spec sections 4.8, 5.2 (Algorithm 6), 6 describe the target; the files of "Owns" are new or are rewritten.

## Work, in order

To be written when stage C is planned, against the code after stage B. The step list of the spec (section 8, section 10.4) is the starting point; the open questions below must be answered first.

## Proof

`[pins bug]` the skew rows; `[corpus gate]` the `vme-wren` row. Each proving test fails first on the stage B tree, and its author breaks the behaviour once and sees it fail (AGENTS.md "Verification").

## Out of scope

Everything of stage A and B. The other packages of stage C except where "Depends on" names them.

## Owner decisions

None now.

Open questions (for Neon, or for the owner where the question says so):

1. The order against the DFM passes (R1-S9a skips nets with length rules): the interaction after tuning is unmeasured.
2. Whether to keep `pcb_route_close.rs` until the new closure passes the same corpus tests (the spec says delete).

## Dropped

Nothing.
