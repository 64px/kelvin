# R1-S7b Bounded rip-up, and the whole pipeline wired: global, escape, detailed, verify

| | |
| --- | --- |
| Track | Autorouter, the new core. Stage C (later version: not in the first release) |
| Executor | Sonnet 5.5, with Neon as reviewer of the algorithm; the package is written to the step level when stage C is planned |
| Reviewer | Neon |
| Size | M, about 700 lines (spec 10.4) |
| Depends on | R1-S6b, R1-S7a, R1-S7c, R1-S10a (protect), R1-S3b (checkpoint) |
| Blocks | R1-S11c, the stage C sign-off |
| Owns | new `core/pcb_route_ripup.rs`, `core/pcb_route_limits.rs`, `core/pcb_route_auto.rs` (top-level wiring) |
| Shares | not decided: the files named in "Owns" are the spec's; the edits of stages A and B in the same files (`pcb_route_auto.rs`, `pcb_route_field.rs`) land first |

This is a short package: outcome, dependencies and open questions only (owner decision of 2026-12-09, stage C is a later version). Source: spec section 4.7, 10.4; the wave: Wave 3 with R1-S6c and R1-S8a.

## Outcome

A minimum-crossing finder of at most four unlocked blockers (never protected copper), negotiated rip-up history, atomic swap and rollback, and the top-level route function that runs intent, planes, escape, global router, corridor detail, verify, tune and DFM in order.

- Closes: R13, R14 (with the blind gate), R32.
- Rows: `StickHub` and `multichannel_mixer` 98 % or more; `One-Air-Max` 97 % or more in 45 s; `CM5_MINIMA_3` 96 % in 60 s; `RoyalBlue54L-Feather` 95 % in 45 s; 0 KiCad DRC errors on all.

## Findings covered

The requirement ids above and the defect ids of the spec's disposition table; no audit finding is covered here that a stage A or B package does not already cover.

## How the code works today

Not written: it depends on the code as it is after stage B. Spec sections 4.7, 10.4 describe the target; the files of "Owns" are new or are rewritten.

## Work, in order

To be written when stage C is planned, against the code after stage B. The step list of the spec (section 8, section 10.4) is the starting point; the open questions below must be answered first.

## Proof

`[corpus gate]` the completion and time rows above, measured on the named machine (R1-gate). Each proving test fails first on the stage B tree, and its author breaks the behaviour once and sees it fail (AGENTS.md "Verification").

## Out of scope

Everything of stage A and B. The other packages of stage C except where "Depends on" names them.

## Owner decisions

None now.

Open questions (for Neon, or for the owner where the question says so):

1. Whether `RIPS_PER_NECK = 2` and `RIP_REACH` of today's `reroute_around` carry over or are replaced by the global router's blockers.
2. The wiring conflicts with the stage A and B edits in `pcb_route_auto.rs`: the package must be written against the file as it is after stage B, not as it is today.

## Dropped

Nothing.
