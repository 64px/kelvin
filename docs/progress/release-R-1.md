# R-1: autorouter fixes, results, panel, agent contract

Lead thread: t3 worktree `int/R-1`. Orchestrator: thread 7251b570-c231-4f37-b982-72f0ccc27bd5.

| Package | Builder | State | Branch | Batch |
| --- | --- | --- | --- | --- |
| R0a | lead | merged into v02 | int/R-1 | 1 |
| R0b | lead | merged into v02 (with the `video` merge fix) | int/R-1 | 2 |
| R0d | Ember | lead starts it after R0c (its second run and the notes describe the shipping router; R-2 holds the baseline) | | |
| R0e | Ember, fixes by lead | merged into v02 (batch 3) | int/R-1 | 3 |
| R0c | Ember (muse-ember-1.1) | first pass merged into int/R-1 (not accepted), sent back 12-12 with 14 faults, running in its thread "R0c autoroute panel" | t3/R0c (`~/Honey/kelvin-wt/R0c`) | 4 |
| R1-S10a, S10b | lead | wait on R0e, R0c steps 1-2, R1-S1a, R1-S4a (R-2) | | |
| R1-S10c, S11a, S11b | Ember | not started | | |

## Decisions

- R0b step 5: `Routed.entries` and `Routed.shoved` are left to R0c, their only reader. The R0c brief must name this.
- R0a went to `v02` with batch 1.
- R0c's brief must add `Routed.entries` and `Routed.shoved`, and show `not_applied` and `warnings`.
- Seats: engine and router work on seat-router or seat-eng; app tests and renders on seat-app1 or seat-app2.

## R0a numbers (seat-router, 12-10)

| Board | Completion | Vias | Time (s) | Note |
| --- | --- | --- | --- | --- |
| probe pic_programmer from nothing (debug) | 80/86 to 83/86 | 0 to 2 | 69 | JP1.2 narrowed to 0.35 mm |

route-bench `--router auto --kicad-drc` (perf), before (v02 router) to after: existing_changed unchanged, other_nets_cut 0, no new DRC type.

| Board | Completion | Vias | Time (s) | Peak MB | result_hash |
| --- | --- | --- | --- | --- | --- |
| ecc83 | 1.0 | 0 | 0.46 to 0.12 | 3.9 | same |
| pic_programmer | 1.0 | 1 | 1.40 to 1.17 | 33.7 | same |
| multichannel_mixer | 1.0 | 0 | 0.87 to 0.79 | 26.7 | same |
| CM5_MINIMA_3 | 1.0 | 11 | 2.99 to 3.12 | 101.2 to 106.3 | changed (a3f2e820 to 0802df75) |
| vme-wren (ddr4) | 0.111 | 0 | 77 to 82 | 783 | same; 8 unconnected, existing_changed 4352 before and after |

## Open

- `video` with all tracks stripped, R0b fix (seat-eng, perf): merge ok, 1209 of 1345 routed, nothing in `not_applied`; 1,899 s, of which routing 1,108 s and three re-routes about 700 s.
- Remove the `~/Honey/kelvin-wt/r1-r0b` worktree after batch 2 is merged.

- Router preparation on stripped jetson, dev profile: Plan::read 0.25 s, read_spec 23.1 s, build_world 0.29 s. The stop point and count go into Spec::read (R0e lane told).

## Resume here

On R0c's return: merge t3/R0c into int/R-1, run `scratchpad`-style batch (app `autoroute plugin keymap`, engine route sets + `merge`, `cargo xtask scenes --only route-autoroute` on a PC seat), open the 13 pictures, run the source checks, hand over batch 4. Then R0d. R1-S10a and S10b wait on R1-S4a (R-2).
