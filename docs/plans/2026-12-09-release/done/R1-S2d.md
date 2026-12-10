# R1-S2d Head to head with Freerouting, and a blind pack for a human to judge
Lane: R-2 Ember lane (this thread)   Model: Ember 1.1   Branch: t3/R1-S2d   Commits: 692e8ea12..91080f094, merge 88290de7c, 25d97fc37
Files changed: 11, router_vs_freerouting.rs 651, router_review_pack.rs 474, router-review-protocol.md 69, strip.rs 18, child.rs 4
Steps done: 1-6, 7 in part (runner and pack run today; Freerouting columns n/a, no jar, owner decision 1 default).   Steps not done: 7 with jar (no freerouting jar on Mac or PC; ledger has no vs_freerouting rows to leave n/a).
Anchors that had moved or were gone: board_plot.rs is a kicad-cli export compare, not a PNG renderer; the pack renders through kelvin-render Headless directly. score/strip/child/rows were pub(super); raised to pub(crate). route-bench delegation to router_bench confirmed.
Ran: seat-mac cargo test -p xtask -- both_routers_get_the_same_stripped_board the_pack_hides_which_image_is_whose_and_the_key_reproduces_it -> "2 passed; 0 failed"
Ran: mutation Freerouting copy keeps one track -> "FAILED ... the Freerouting copy still has copper"; restored, passes again.
Ran: mutation source written into PNG name -> "FAILED ... A-kelvin.png names its source"; restored, passes again.
Ran: seat-mac cargo xtask router-vs-freerouting --row sonde -> "the Freerouting jar is not at .../freerouting/freerouting-2.6.0.jar (or KELVIN_FREEROUTING_JAR); ask the owner to put the jar there; the runner never downloads it"
Ran: seat-router cargo xtask router-review-pack --stage B --boards sonde,pic -> "not in the pack: freerouting: the Freerouting jar is not at C:\Users\mukes\kelvin-build/freerouting\freerouting-2.6.0.jar ..."; "pack written to C:/kelvin-build/tmp-v02-seat-router/R1-S2d-pack (2 boards, seed 1 in key.json)", exit 0. The head to head was not run.
Tests added: both_routers_get_the_same_stripped_board (fair inputs contract), seen failing: yes
Tests added: the_pack_hides_which_image_is_whose_and_the_key_reproduces_it (blind contract), seen failing: yes
Scenes rendered and judged: C:/kelvin-build/tmp-v02-seat-router/R1-S2d-pack/sonde/A.png (Kelvin): light theme, sparse top-heavy routing, dangling ends, header 2 unconnected; meets the pack spec, shows today's router losing.
Scenes rendered and judged: sonde/B.png (designer): complete, balanced layers. pic/A.png (Kelvin): nearly all top layer, near-empty bottom, 6 unconnected. pic/B.png (designer): complete, balanced.
Scenes rendered and judged: all 20 PNGs opened (4 mains, 8 zooms, 8 layer images): same crop and scale per board across variants, zooms on the same two areas, layer images per copper layer; copper-layer board texts remain, identical in both variants.
Deviations from the package: unit tests and the jar-error quote ran on seat-mac, not seat-router (seat-router held by sibling and lead batches from 00:02 past 01:39; every KiCad-needing run stayed on seat-router).
Deviations from the package: today's pack renders the counted boards sonde,pic only (--boards); shown boards stickhub,onair render at sign-off with the jar.
Deviations from the package: fixed 1600x1000 over the 300 dpi text (one crop per board, so scale is equal across variants); per-layer images carry no Edge.Cuts, the main image does.
Deviations from the package: xtask gains a kelvin-render dependency; the ax render tool caps size at 1000 and cannot set layers, crop or zone opacity.
Unsure about: the Freerouting rejected-flag retry ladder is untested against a real jar (detection is by stderr wording); Kelvin wall time includes prepare but not the bench child's own merge/fill separately; the densest-cell zoom heuristic may not match what judges call dense.
Step 7 with jar WAITS FOR THE PC: merged int/R-2 (nets by name, copy returns error) and committed 25d97fc37 (JAVA_HOME bin/java, Java 25 floor in java_version, -Djava.awt.headless=true beside --gui.enabled=false). No vs/pack/Java run on the Mac in this continuation.
Step 7 with jar WAITS FOR THE PC: PC offline since about 02:30 by the lead's report; `ssh -o ConnectTimeout=20 win-pc echo ok` answered ok twice at record time, but the seat-router lock is stale from int-R-1 since 02:22 (lock pid dead, orphan cargos present) and the perf exe there (02:26) predates 25d97fc37, so no build or run was started by this lane. Lead restarts this lane for step 7 on the PC.
Ran: Mac seat (MAC_SEAT=seat-mac-eng mac-seat) cargo test -p xtask -- both_routers_get_the_same_stripped_board the_pack_hides_which_image_is_whose_and_the_key_reproduces_it after the merge -> "test result: ok. 2 passed; 0 failed" (compile only; the tests run no Java).
Lead's verdict: pending
