# R0b One result, a phase on screen, a cancel that works

Lane: R-1 lead. Model: claude-sonnet-5-5. Branch: t3/R0b. Commits: PENDING.

Files changed: `core/job.rs`, new `core/pcb_route_report.rs`, `core/route_report_tests.rs`; `core/pcb_route_auto.rs`, `_connect.rs`,
`_field.rs`, `_verify.rs`, `_check.rs`, `_explain.rs`, `pcb/zone_fill/mod.rs`; app `autoroute.rs`, `autoroute_card.rs`, `scenes.rs`, `scene_table.rs`.

Steps done: 1-4, 6-9, and 5 except `Routed.entries` and `Routed.shoved`.
Not done: those two fields. R0c is their only reader and adds them.

Differences from the package:
- `not_tried` is the complement of routed and failed, not a `Laid.not_tried` set.
- The ROUTE-04 discard test checks that `discard` cancels the reporters, not a 100 ms bound.
- `max_seconds` is tested with a zero limit only; no 1 s corridor case.
- Full check: the run now computes isolated islands (without this `isolated_copper` never appeared) and drops the per-run board marker id from violations (it made `invalid_outline` look new on every run).
- ROUTE-10 happens with SMD pads on both outer layers; through-hole pads are on every layer, so the package's through-hole case cannot happen.

Anchors moved: none.

Ran: seat-mac router tests: "test result: ok. 216 passed; 0 failed; 17 ignored".
App tests, scenes, route-bench, cancel latency, DRC cost, ROUTE-11 openair count: PENDING (seat-router, seat-app1).
Tests added (7; seen failing: yes, each with its behaviour broken).
Scenes rendered and judged: PENDING.
Deviations: none from KiCad's behaviour.
Unsure about: PENDING.
Lead's verdict: PENDING.
