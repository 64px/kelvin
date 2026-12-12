# A9a A review that shows its evidence and its limits: `kelvin.review()`
Lane: thread:delegated-task:command%3Amcp%3Ac9545b4d-5408-4ee0-b0a6-d9bc948947a0%3Adelegate-task%3Aa1-lane-a9a-1   Model: Ember 1.1   Branch: t3/a9a   Commits: 46c04ec89..15b93c0aa, lead b01495460 and 2063bc440 (int/A-1)
Files changed (excl. this record): 21; review/tests.rs, review/mod.rs, review/rubric.rs (new), plugins facade.rs, review/power.rs
Steps done: 1 ids and shape, 2 evidence, 3 rubric, 4 `kelvin.review` and ids in `check {review}`, 5 fix sentences (no call named), 6 `render {finding}` and the recipe row   Steps not done: none
Anchors that had moved or were gone: none
Ran (mac-seat on int/A-1 at 2063bc440, v02 391dd21ee merged; no agent run):
- test -p kelvin-engine -p kelvin-plugins -p kelvin-ax --lib -- review the_docs_name every_call a_picture_by_finding_id replies_stay detail_stays: ax "6 passed; 0 failed", engine "16 passed; 0 failed; 6 ignored", plugins "6 passed; 0 failed"
- test -p kelvin-engine --lib -- ax::review --include-ignored: "13 passed; 0 failed; 0 ignored"
- test -p kelvin-cli: "76 passed; 0 failed; 6 ignored" and "5 passed; 0 failed"
- xtask comments, dead-pub, file-size, dup-fn, swallow, test-bar, kicad-cli-check: 0 each
- xtask agent-text: "ok, hash cbda7ff9cd0e0d4788e084b1e67bcfd0b61255b4d7c53dc1dc0fb73021ffcdda (tools/list 4398 B, instructions 2499 B), no denied names"
Tests added (all seen failing: yes):
- an_injected_far_capacitor_is_found_with_its_distance: the evidence is the distance on the moved board
- a_finding_keeps_its_id_after_an_unrelated_edit: stable ids
- the_rubric_never_says_checked_for_an_area_without_a_check: no false "checked"
- review_through_the_facade_returns_the_rubric_and_findings: the sandbox verb
- a_picture_by_finding_id_draws_its_box: `render {finding}`
- what_the_review_cannot_judge_is_never_called_not_applicable (lead): a board with no pin types or tracks says "not checked"
- a_crystal_whose_footprint_has_unnumbered_paste_pads_is_still_checked (lead): StickHub's Y1
Scenes rendered and judged: StickHub finding F-6726 through MCP `render {finding}`: labelled box on the finding point, meets; misses: Y1 is on B.Cu and the top view draws the front pour over it (`render` has no back view, `focus` neither).
By-eye reading (lead): `kelvin ax review` on copies of openair-max and stickhub; the two false statements it showed are fixed (below).
Deviations from the package: finding pages are 1536 B, not 3 KB; `items`, `x`, `y`, `detail` left the serialised finding (`what`, `at_mm` replace them); thermal evidence is the count compared with 0; rubric rows gain `not_judged`.
Unsure about: the not-checked list the owner reads before it ships: impedance, return paths, creepage, thermal vias under a hot part, antenna keep-out, silkscreen, assembly. Ids are 16 bits, so two findings can share one and `render {finding}` takes the first. A part with 3 or more pins between a rail and ground and no declared power pin counts as not judged, so a transistor wired that way counts too. `render {finding, changes: true}` draws the changes and ignores the finding.
Lead's verdict: fixed by the lead: (1) the rubric said "not applicable: no active part has a power pin" on openair-max, where 15 powered parts declare no power pin, and dropped unrouted pairs in silence: now "not checked" or `not_judged`; (2) crystals with paste-only pads were never seen, so StickHub said no crystal was wired to a driver; (3) the legacy ten-tool list was 6926 B over its 6900 B test; (4) `kelvin ax` help claimed the review covers silkscreen; (5) this record cut to the format. Accepted in batch 5.
