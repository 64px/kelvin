# R1-S3c Local routing checks
Lane: R-2   Model: Astra 6.3   Branch: int/R-2   Commits: 3728521e6, 690568978
Files changed: four, including pcb_route_verify/window.rs, window/tests.rs, pcb_route_verify.rs and ax/region.rs.
Steps done: 2 and 3 plus the window comparison. Open: area and refill probes, timing gate and downstream trials.
Anchors: reused region membership and the existing board frame. Rules outside a local scope defer to the full check.
Ran: seat-router r2-resume-red.log. Removing the halo lost a clearance on sonde. Removing length from the deferred codes returned an empty list.
Ran: r2-resume-clean.log. Length deferral passed. Pic and sonde each matched 50/50. StickHub lacked the last planted marker. The revised setup selects a marker naming both tracks of one of twelve planted pairs.
Ran: seat-router r2-b6-saved.log matched 50/50 on each of pic, sonde, StickHub and One-Air-Max. The 50 One-Air-Max 10 mm windows took 1038.14 ms at p95 on shared debug PC. The combined test run had three unrelated failures.
Tests added: a_window_check_equals_the_full_check_inside_the_window and a_window_never_answers_clean_for_a_whole_board_code, both seen failing.
Scenes: none.
Deviations: timing on the shared PC cannot establish the quiet Mac release threshold.
Unsure about: whether a quiet optimized build can meet 100 ms.
Lead's verdict: open.

f402e19b8 perf probe on shared PC. Cold then cached AX area check, ms. One-Air-Max 92.906 / 1.3184, VME 1578.9629 / 1.7321. These are two individual calls, not window p95.

a96f84682. Repair now uses whole-board verification before acceptance. Initial conflict detection and manufacturing, power and drop candidates use check_edit. Only the proven placement and size codes run locally. Solder mask and nonlocal rules require the full board. The cropped check starts with propagated nets and retains zone identities. Removing the full fallback lost the sole length violation outside the edit area. Restored on seat-app1 in window-proof-3eab451a2/focused.log.
