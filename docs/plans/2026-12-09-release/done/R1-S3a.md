# R1-S3a Tile cache: PARTIAL, steps 1 and 2 of 4
Lane: group R-2 lead (Sonnet)   Model: Sonnet 5.5   Branch: int/R-2   Commits: cff194388, 016e78aa9
Files changed: pcb_route_field.rs, pcb_route_field/store.rs, pcb_route_field/tests.rs, pcb_route_connect.rs, router/pns_node/mod.rs, router/router_tool.rs, route_report_tests.rs
Steps done: 1 (hit and miss counts), 2 (tiles are dropped only where copper changed).   Steps not done: 3 (global lattice), 4 (tiles shared between nets). The package's speed rows are NOT green.
Ran (tree 39f0a8939): route tests 193 passed, 0 failed; gates and workspace check as in R1-S1c.
Ran: mutation invalidation reach without the clearance -> a_cached_tile_equals_a_fresh_tile_... FAILED (seed 1 step 37); empty the whole cache on any change -> a_committed_net_far_from_a_tile_does_not_empty_it FAILED
Limit of the proof: shrinking the reach by 1 um or by the 60 um cap alone does not fail a seed. The router's largest clearance (1.0005 mm on the test board) is 700 um over the pair's 0.3 mm, so the reach has that much to spare.
Ran: route-bench whole ecc83|pic|mixer|cm5|stickhub -> result_hash equal before and after

| stickhub whole | before (cff194388) | after (39f0a8939) |
| --- | --- | --- |
| tile hit rate | 19 % (71,520 of 377,428) | 52 % (197,264 of 377,428) |
| stamp seconds | 244 | 201 |
| wall seconds | 459 | 365 |
| completion | 0.7656 | 0.7656 |

The package asks for stickhub stamp at most 3.0 s and a 3x faster run: 201 s and 1.26x. Step 3 is asked "only if the hit rate stays under 50 %"; it is 52 %, and stamping is still 67 times the target.
vme.byte0 and vme.ddr4_24 use no cache at all (0 hits, 0 misses): their rules read positions, so reuse is off. The vme_byte0 stamp row (13.4 s, target 1.5) cannot be reached by steps 2 to 4 as written.
Tests added: the two above, each seen failing: yes
Lead's verdict: safe to merge (same copper, less stamping). The package stays open.
Recovered StickHub peak live allocation of 86,472,110 bytes for the process, hash 06e00083c4bdd267, no new KiCad DRC issues. Byte0 peaked at 1,132,817,370 bytes with the cache disabled.
Step 3's condition is false after step 2. Step 4 requires a step 3 measurement. Neither change ships in batch 5. Step 5 keeps the hit counters and the same copper on the five measured whole boards.

5a5d927bc removes stale entries from both indexes on invalidation and eviction. Shrinking reach by 1 µm left a cached hit 500 nm inside the boundary (1 instead of 0). Restoring reach passed that assertion and 50 seeds × 200 operations × 20 tiles. The seat ran 16 tests in 52.70 s, all passed. Speed remains open.
8697a6f0a Byte0 timing controls. Normal stamp 15.651, 15.004 and 14.731 s. The third record is named vme.rebuild but the temporary S1d environment reader had been removed. All three 0 hits, 0 misses, 3,397 rule border tiles, 122,484,654 cells stamped. Copper 854eddeab6b1ed56 in each. No forced rebuild was exercised. No speed pass.

83e853b76. The cache now distinguishes endpoint pads and the same-net exemption radius. Windows seat-app1, cache-repro-5bf447f75. Holding the radius constant left −300,000 nm against a fresh 60,000 nm after adding a 2 mm track 20 mm away. The restored test compared every cell, checked hits on reuse and rollback, and passed with the two earlier cache properties. The larger key counts toward the byte budget. Throughput and capacity remain open.

Control 8697a6f0a and candidate 22ec7d70c produced identical copper and saved boards on VME Byte0 and StickHub. The experiment stays off v02. Shared-PC sampling did not establish a speed improvement. See [the paired results](../../../progress/router-stamp.md).
