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
