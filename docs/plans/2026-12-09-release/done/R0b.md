# R0b One result, a phase on screen, a cancel that works

Lane: R-1 lead. Model: claude-sonnet-5-5. Branch: t3/R0b. Commits: ffca5a592 and the `route: R0b` fixes up to 4e33c6e00.

Files changed: `core/job.rs`, new `core/pcb_route_report.rs`, `core/route_report_tests.rs`; `core/pcb_route_auto.rs`, `_close.rs`, `_connect.rs`,
`_couple.rs`, `_field.rs`, `_limits.rs`, `_verify.rs`, `_check.rs`, `_explain.rs`, `pcb/zone_fill/mod.rs`, `pcb/drc/run.rs`, `progress_reporter.rs`;
app `autoroute.rs`, `autoroute_card.rs`, `scenes.rs`, `scene_table.rs`.

Steps done: 1-4, 6-9, and 5 except `Routed.entries` and `Routed.shoved` (R0c is their only reader and adds them).

Differences from the package:
- `not_tried` is the complement of routed and failed, not a `Laid.not_tried` set.
- The ROUTE-04 discard test checks that `discard` cancels the reporters, not a 100 ms bound.
- `max_seconds` is tested with a zero limit only; no 1 s corridor case.
- Full check computes isolated islands (else `isolated_copper` never appeared) and drops the per-run board marker id from violations.
- ROUTE-10 needs SMD pads on both outer layers; through-hole pads are on every layer.
- `Job` hands out a reporter that shows no progress; `run_tests` serialises providers only for reporters that do (else every check ran 1.6x slower).

Added bug (orchestrator, from the R-2 baseline): on `video` with all tracks stripped, `board.merge_autorouted` failed with
"no item has id ..." and the result was lost. Cause: `reroute_around` ripped a connection that a later one was built on (3 times in the run);
`match_lengths` had the same gap. Fix: both use `built_on`; the merge skips a change that names a missing item and lists it in `not_applied`.

Anchors moved: none.

Ran: seat-mac `cargo test -p kelvin-engine -- core::route_ core::pcb_autoroute router::`: "221 passed; 0 failed; 16 ignored".
Cancel on `jetson` (seat-router, perf): hard net 23 s uncancelled; stop returns after 440 ms (reading), 134 ms (routing); discard 406 / 97 ms.
All nets stripped (2855): discard 56 ms in routing, 1.7 s in reading (not interruptible); stop 4.4 s (checks the 183 laid connections).
route-bench medium, best of 3: fast check CM5 2.80 s, multichannel 0.78 s (R0a 2.74, 0.80); default full check 4.22 s, 1.63 s.
Small and medium: completion 1.0, existing_changed 0, no added KiCad DRC type, hashes as R0a.
openair --nets 60 --kicad-drc: KiCad adds `unconnected_items` 6 and no `isolated_copper`; `warnings` is empty. Both 0.
Tests added (9; seen failing: yes, each with its behaviour broken).
Scenes rendered and judged (seat-app1, 1440x900): route-autoroute-running, -checking, -failed: card below the tool strip, no overlap; checking shows no count and an empty bar.
App: `cargo test -p kelvin-app autoroute`: "11 passed; 0 failed; 5 ignored".
Deviations: none from KiCad's behaviour.
Unsure about: the full check is 50% (CM5) to 100% (multichannel) over the fast one; default `full` is the package's choice.
Lead's verdict: accepted; the confirming `video` run with the fix is reported in the group progress file.
