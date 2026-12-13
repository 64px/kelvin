# R1-S5a Filled copper and pad drops
Lane: R-2   Model: Astra 6.3   Branch: int/R-2   Commits: 54b361f45, ad1d424ac, 99b769576, 1b20b2f6e
Files changed: 12 in the initial change, led by planes.rs, drops.rs, pcb_route_auto.rs, pcb_route_verify.rs and pcb_route_connect.rs.
Steps done: 2 to 5 in code. Steps open: 1 focused proof, 6 paired experiment and 7 ledger evidence.
Anchors: isolated pours can be absent from the ratsnest. The router supplies an edge for a lone pad above its own filled pour. Existing same-layer skipped connections retain their zone names.
Ran: seat-router r2-b6-first.log failed E0505 in pours_of. Fixed by owning the touched tracks. See r2-b6-saved.log for the next run.
Tests added: Lone pad drop, obstructed drop, split reference lookup, forbidden clock crossing and zone cut. Mutations failed in r2-b6-red.log. Restored cases passed in r2-b6-restored.log at 0e8ee4f7e. The width ladder passed separately in r2-b6-chain.log after the midpoint correction in ca5ccae83.
Scenes: none.
Deviations: the original zone-cut test supplies the refill-count check. IDs derive from copper geometry and the board inventory.
Unsure about: full-board island prevention, cross-layer return changes and the extra cost of preparing an unfilled plane.
Lead's verdict: open.

f402e19b8 perf refill probe, seed 1, 20 samples per board, shared PC. One-Air-Max 34 zones, median 17.5854 ms, p95 80.3831, max 405.8438. RoyalBlue 267 zones, median 13.8977 ms, p95 16.6843, max 93.8384. Local footprint groups R16/U1 521.18/357.03 ms and C4/U5 378.66/371.92 ms. Probe records in ~/kelvin-build/release-exec/intent/f402e19b8.
fd9b88c8f PC 34444, private KiCad. Same project SHA-256 per pair. On then off. Sonde B.Cu plane, 2/2 GND cuts, 21/21 refills, 1106/1155 ms refill, 46/48 closed both. StickHub F.Cu and B.Cu planes, 34/69 cuts, 170/318 refills, 16192/30438 ms refill, 104/96 of 128 closed. Off had 64 GND and 5 +1V8 cuts. On had 34 GND cuts.
No new isolated copper, starved thermals, DRC, existing changes or overclaims in these four records. Cuts fell 0% and 50.72%, both below 95%. Counts include repeated checkpoint detections. A reference-layer crossing cost cannot prevent every same-layer GND pour cut or via disruption. No tuning. OnAir, CM5 and RoyalBlue controls pending.
fd9b88c8f 2892 private KiCad, on then off. Same project hashes for OnAir and CM5. OnAir timed out both, retained 217/316 and 229/316. Cuts 155/166 including GND 54/68, PGND 34/36. Refills 419/474, 164673/189193 ms. CM5 timed out on, completed off. Both kept 168/208. Cuts 53/75 including GND 50/72. Refills 212/335, 93121/143777 ms.
RoyalBlue timed out both, kept 68/146 and 79/146. GND cuts 90/99, refills 224/263, 36700/46271 ms. Stripped board digests differ (2a6a4dd1de vs 610014c5ce), withhold paired interpretation pending comparison. All six runs zero added DRC, isolated copper, starved thermals, overclaims and existing changes. Timed stops have unequal exposure. No evidence for 95% prevention.
Separate observations from repair. All ten controls recorded zero fill-issue bisection time. Raw cuts minus all bisections gives a lower bound on cuts found without repair attribution. On/off Sonde 0/0, StickHub 20/44, OnAir 111/117, CM5 36/46, RoyalBlue 74/79. These include checkpoints, power and DFM checks. They cannot establish distinct physical cuts, consecutive checkpoint repeats or the causal layer. Counters for those scopes need a separate proof.
