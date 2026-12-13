# R0d Autorouter measurements and release notes
Lane: [Kelvin R-1 · autoroute panel, results and repair](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3A076b063d-5b76-4761-98ed-cc7fd88d1624). Model: Astra 6.3. Branch: int/R-1. Commit: f8197beaf plus this evidence.
Files changed: 4. release-R-1.md, 0.2.0-router.md, router.md and this record.
Steps done: 1 to 6 in R1-S2a under the one-harness ruling. 7 (baseline), 8 (feature and scope text), 9.
Steps not done: 7 and 8 need the stage B sign-off record for the release table. EXECUTION §6 reserves that run for the orchestrator.
Anchors that moved: xtask/src/router_bench owns the schema and compare command. The retained board is pic/0/routed/pic_programmer.kicad_pcb.
Ran: Python checked the progress table against router-bench-baseline.jsonl. 25 groups, 39 records, 36 measured, 0 overclaim, 1/6 pairs within limit on all 3 runs, 0 hidden comments.
Ran: private kcli pcb drc --format json --severity-all --refill-zones on a scratch copy. "Found 63 violations", "Found 6 unconnected items". Both record and oracle give 0 errors and 63 lib_footprint_issues warnings. User settings unchanged.
Tests added: none. Harness tests belong to R1-S2a.
Scenes rendered and judged: none. Documentation only.
Deviations from the package: the baseline measured stop at 0.5, 2 and 5 seconds on onair and cm5. No one-second Jetson measurement. No new baseline.
Unsure about: the retained pic board comes from ae43bdfcf and matches the baseline geometry hash. The shipping code and the stage B measurements must be checked together before publication.
Lead's verdict: baseline and text ready in batch 5. The orchestrator reviews the final figures at stage B.

13 December. Removed three pre-release routing figures from the main notes. They lacked measurements on the release build and mixed full and partial runs. Corrected the area-size and pair-skew limits against pcb_route_spec, pcb_route_connect and pcb_route_couple. Final stage B records and review of the figures remain open.
