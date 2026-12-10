# R1-S1a Same input, same file; a pair breach cannot loop; tuned copper is checked
Lane: group R-2 lead (Sonnet)   Model: Sonnet 5.5   Branch: int/R-2   Commits: 9ab614236 (on v02 with R0a and R0b)
Files changed: 6: pns_kicad_iface/commit.rs, pcb_route_auto.rs, pcb_route_couple.rs, pcb_route_limits.rs, core/mod.rs, route_soundness_tests.rs (new)
Steps done: 1, 2, 3, 4, 5 (by another route, see Deviations), 6, 7.   Steps not done: none.
Anchors that had moved or were gone: R0b added `settle` and `warnings` after the loop and `Entry.narrowed`; `Worlds` now carries the job. Line numbers moved; the defects D1, D3, D11 were all still there.
Ran: seat-router cargo test -p kelvin-engine --lib -- route_ pcb_route tune pns_ -> "173 passed; 1 failed; 23 ignored" (the 1 was the new two-runs test, a fault in its setup: fixed, then "4 passed" for route_soundness)
Ran: mutation pair filter without no_pair -> a_pair_that_no_ban_can_fix_is_routed_as_two_single_nets FAILED
Ran: mutation limit always reports a change -> a_repeated_breach_stops_changing_limits_... FAILED
Ran: mutation no restore in settle_tuned -> a_tuned_pair_that_breaks_a_rule_is_taken_back_and_says_why FAILED
Ran: mutation random ids for tracks -> two_autoroutes_of_the_same_board_write_the_same_file FAILED
Ran: seat-router xtask comments/swallow/dead-pub/dup-fn/test-bar rc=0; cargo check --workspace --all-targets Finished
Ran: file-size rc=1 (shell/mod.rs, palette/menu.rs, scene_table.rs) and kicad-cli-check rc=1 (ax/measure.rs:940): both from v02, files not touched here
Ran: route-bench whole --row sonde|ecc83|pic --determinism --threads 4 with RAYON_NUM_THREADS=1 (perf build) -> deterministic True on all three: sonde 95.8 %, 344,542 bytes; ecc83 100 %, 175,059 bytes; pic 96.5 %, 655,757 bytes; drc_new 0
Ran: route-bench whole --row stickhub (pairs) -> 78.9 %, drc_new 0, errors added 0, 921,127 bytes; the pairs report their unmet skew
Ran: KELVIN_CORPUS_ROOT=<routed outputs> cargo xtask roundtrip -> "byte-identical: 40, legacy format: 0, failed: 0"
Tests added: the four above, each seen failing: yes
Scenes rendered and judged: none (no app or render change)
Deviations from the package: step 5. No canonical renaming pass and no pcb_route_canon.rs. A new track, arc or via takes its id from its own copper (net, layer, width, ends) where the router creates it, with a counter only for a second equal item (`unused_id`). Reason: the kept routing world holds parent ids; renaming after the run would leave it with the old ids, and a later route would then remove an id the board no longer has, or the world would have to be dropped after every autoroute (the world-sharing test of the shove autorouter forbids that). It also covers interactive routing and tuning patterns. The id never reuses one the board holds, so a second run on a routed board cannot collide.
Deviations from the package: the progress-rule test checks `limit`'s answer for a pair and a single connection; it does not drive `route` with a stub breach source. With the pair filter fixed, no pass through `route` can repeat without a new limit, so a route-level test could not fail; no test seam was added to production code.
Deviations from the package: step 4 repeats the check until no pair is restored (not twice): a first pass that reports only placement breaches hides zone cuts of another tuned pair.
Neon questions: (1) termination: each pass adds a ban from a finite set (connections x layers and flags) or refuses a net; `lowered` only lowers the cut point. (2) ids do not depend on how often close_lengths or tune run: they depend on the copper that is left. (3) no fingerprint is used.
Unsure about: a removed item re-created with equal copper gets the same id again; harmless for the file, and not covered by a test.
Lead's verdict: written by the lead; for the orchestrator's review (and Neon, if wanted).
