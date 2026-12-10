# R1-S2b The quality scorer: what a designer would see, counted
Lane: group R-2 lead thread   Model: Sonnet 5.5   Branch: int/R-2   Commits: 5b392ccba..dea16586d
Files changed: 6, score.rs 424, geometry.rs 144, ledger.rs (calibration), router-targets.tsv (definitions), pcb_route_couple.rs 2
Steps done: 1, 2, 3, 4, 6.   Steps not done: 5 (quality rows are appended after R1-S2c's seeding of the same file is merged).
Anchors that had moved or were gone: pitch_at is not used (it needs the router tool); pitch is the net class's pair width plus gap, so only share_of is public.
Ran: cargo test -p xtask router_bench (seat-router) -> 8 passed.
Ran: perf smoke pic -> designer hv_share 0.735 and result 0.617 (audit 73.5 and 61.7); StickHub result 0.431 (audit 40.3), designer 0.446 (audit 50.1).
Ran: StickHub difference: arcs are in `other` here (designer other_share 0.131).
Tests added: a_hand_drawn_board_scores_to_the_numbers_worked_out_on_paper, seen failing: yes (hv `||` to `&&`)
Tests added: a_target_that_the_designer_fails_is_not_a_gate, seen failing: yes (calibration disabled)
Scenes rendered and judged: none (no app or render change)
Deviations from the package: `summary.tsv` and quality.result carry bend_ratio, diag_cross_ratio, via_ratio, length_ratio, worst skew_mm and lowest coupled_share as scalars.
Deviations from the package: DFM margin takes the Default class clearance where the board minimum is 0; plane state is the first filled zone on either adjacent layer.
Deviations from the package: scorer time on vme-wren is read from the baseline's scorer_s field, not yet quoted.
Unsure about: tombstone counts findings (one per pour), not parts; plane_gap_crossings counts every segment that starts in a gap, so a long gap run counts per segment.
Unsure about: courtyard rule counts a 45 degree crossing of an unrelated part (package "Open for Neon").
Lead's verdict: built by the lead; accepted in batch 1 once the baseline quotes the scorer's figures and time
