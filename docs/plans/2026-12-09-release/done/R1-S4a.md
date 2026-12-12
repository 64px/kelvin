# R1-S4a Net intent and frozen truth
Lane: R-2   Model: Astra 6.3   Branch: int/R-2   Commits: e5c815fa9, 21aa0d4a3, 8813f4d4a, 358a4b6d2, 0e425e9e7
Files changed: scorer in xtask/src/router_bench/intent_truth.rs and engine in pcb_route_intent.rs, evidence.rs, reply.rs and pcb_route_plan.rs.
Steps done: 1 to 6. Step 7 width retry is in S4b and S5b. Step 8 needs the PC scorer and the paired routing rows.
Anchors: independent labels through a504c6461 merged before inference. No changes to the eighteen TOMLs. Labels unreviewed.
Ran: compared both frozen 150-net samples with the reference JSON. Thor covers 445 of 883 eligible names and VME covers 481 of 1333. Unsampled names outside the explicit or additional labels stay outside the score.
Ran: seat-router r2-resume-red.log. Removing the confidence floor, shared endpoints, nearest capacitor, page limit and override minimum failed the corresponding cases.
Ran: r2-resume-clean.log, 22 passed including all five intent tests and review cases, five ignored, one unrelated window setup failure.
Tests added: name confidence, closest capacitor, pair endpoints, paging, override precedence. Seen failing: yes.
Scenes: none.
Deviations: report pair endpoint disagreements separately from role precision and recall. No release percentages.
Unsure about: frozen split results, inference latency and impact on completion.
Lead's verdict: open.
