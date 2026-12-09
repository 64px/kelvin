# R1-S7a Detailed routing inside a corridor, and direct emission of the clean paths

| | |
| --- | --- |
| Track | Autorouter, the new core. Stage C (later version: not in the first release) |
| Executor | Sonnet 5.5, with Neon as reviewer of the algorithm; the package is written to the step level when stage C is planned |
| Reviewer | Neon |
| Size | M, about 1,100 lines (spec 10.4) |
| Depends on | R1-S6a (the frozen `GlobalCorridor` interface only, not S6b), R1-S1d (D13: rule boards), R1-S3a (tile cache), R1-S3c (local check), R1-S10a (`ProtectMask` semantics), R1-X1 (Risk 1 acceptance numbers) |
| Blocks | R1-S7b |
| Owns | new `core/pcb_route_fast_emit.rs`, `core/pcb_route_field.rs` (corridor restriction) |
| Shares | not decided: the files named in "Owns" are the spec's; the edits of stages A and B in the same files (`pcb_route_auto.rs`, `pcb_route_field.rs`) land first |

This is a short package: outcome, dependencies and open questions only (owner decision of 2026-12-09, stage C is a later version). Source: spec section 4.7, 10.4, 10.5; the wave: Wave 2 with R1-S6b.

## Outcome

The field search restricted to the corridor (multi-resolution 100 / 25 um, halo 1 then 2 then bounding box), and the direct-emission fast path: a collision-free path is turned into canonical 45 / 90 degree tracks and vias and checked locally in under 0.3 ms, and `LinePlacer`, `DiffPairPlacer` and `Shove` run only on a conflict. This removes the legalisation cliff of 470 to 668 s on 3,000-connection boards (spec 10.5).

- Closes: R13, R32, R28 (speed), the second half of Risk 4.
- Rows: `One-Air-Max` and `CM5_MINIMA_3` finish a whole-board run in 60 s or less; `vme-wren` 15-net legalisation under 1.0 ms per connection (190.9 ms today, 5 ms after R1-S1d); `ProtectMask` copper sha256 unchanged.

## Findings covered

The requirement ids above and the defect ids of the spec's disposition table; no audit finding is covered here that a stage A or B package does not already cover.

## How the code works today

Not written: it depends on the code as it is after stage B. Spec sections 4.7, 10.4, 10.5 describe the target; the files of "Owns" are new or are rewritten.

## Work, in order

To be written when stage C is planned, against the code after stage B. The step list of the spec (section 8, section 10.4) is the starting point; the open questions below must be answered first.

## Proof

`[corpus gate]` the three rows; `[contract guard]` protected copper unchanged. Risk 1's acceptance experiment (R1-X1) decides whether fast emit is the primary or the fallback path: if the conflict acceptance of `LinePlacer` on the corridor paths is under 90 %, emit gridless waypoints to the `PnsNode` and use `Shove` and `Optimizer` as the legaliser (spec Risk 1). Each proving test fails first on the stage B tree, and its author breaks the behaviour once and sees it fail (AGENTS.md "Verification").

## Out of scope

Everything of stage A and B. The other packages of stage C except where "Depends on" names them.

## Owner decisions

None now.

Open questions (for Neon, or for the owner where the question says so):

1. Whether direct emission can reproduce the exact pad-entry geometry of `LinePlacer` (pad stubs, `SMART_PADS`): the acceptance rate in the test against `LinePlacer`'s output is the evidence, not the spec's 0.3 ms.
2. The determinism of emitted ids (R1-S1a `canonical`) when paths are emitted without the placer.

## Dropped

Nothing.
