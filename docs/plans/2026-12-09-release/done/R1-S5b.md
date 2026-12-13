# R1-S5b Power and decoupling
Lane: R-2   Model: Astra 6.3   Branch: int/R-2   Commits: 89dd9cbc8, b631f28d0
Files changed: nine, led by power.rs, score/power.rs, pcb_route_connect.rs, pcb_route_intent.rs and pcb_route_auto.rs.
Steps done: 2 to 6 in code. Step 7 benchmark comparison remains open.
Anchors: the ladder enters at field_route. The post-pass edits eligible new copper and reruns the window, whole-board verification and connectivity checks.
Ran: seat-router r2-b6-restored.log passed the power cases. The optimized harness comparison remains open.
Tests added: Neck locality and continuity and two-amp via count. Mutations failed in r2-b6-red.log. Restored cases passed in r2-b6-restored.log at 0e8ee4f7e. The width ladder passed separately in r2-b6-chain.log after the midpoint correction in ca5ccae83.
Scenes: none.
Deviations: score copper paths over track endpoints. Missing paths or plane vias leave the loop unmeasured. Report measured and eligible counts. An empty array denominator stays unmeasured.
Unsure about: coverage on boards with track-to-middle contacts and no plane vias.
Lead's verdict: open.

b8898d50f default ECC83 / Sonde / Pic. Power width compliance unmeasured / 1 / 0.5. No decap loops measured or power vias requiring an array on these rows. Zero ladder time. The separate StickHub J1 netmove used 35 ladder attempts in 8.415 s with DFM disabled. See the X1 baseline for its scope.
e9cbe4e16 follows clarification 74dad63e5. Match designer pin pairs, count both plane legs and the rail separately, and use only jointly complete loops for the comparison. Splits straight segments at interior branch endpoints. Removing the 3 mm supply leg yielded 6 instead of 9 mm in r2-loops-red.log. Restored r2-loops-green.log passed 5/5, including the board with no supply zone. New power rows select GND and main supplies on StickHub and OnAir. Board results pending.
8697a6f0a. Pic 5 matched rails, median designer 35.124205 mm and routed 27.175457 mm. U2.14 to C1.1 regressed from 35.124 to 102.387 mm. Sonde U1.14 to C1.1 is 6.35 mm in both. U2.14 to C1.1 routed 21.479798 mm. The graph missed the designer path through plated pads R2.1 and R5.1. Neither board has a supply plane. Complete loop ratios remain undefined.
4aa182d6f. Include plated through-hole centres as interior contacts between layers. The NPTH mutation lost the hand-calculated 9 mm loop. Restored r2-pth-green.log passed 6/6 including split rails and one missing plane.
4aa182d6f. Plated pads recover both Sonde designer rails. U2.14 to C1.1 now measures 35.124205 mm designer vs 21.479798 routed. U1.14 to C1.1 still 6.35 mm each. Pic matched rail median 34.997205 mm vs 27.175457. Neither has complete loops. Width compliance Sonde 1 and Pic 0.5.
f61552bc5 private power partials. StickHub 45 to 13 open, 1/3 routed rails width compliant, 128 ladder attempts. OnAir 72 to 29 open, 3/3, 8 attempts. Each had 0 new DRC, existing edits and overclaims. Both yielded 0 eligible loops and 0 jumps requiring arrays, so no ratios. OnAir has 648 typed pins but no power_in pin. StickHub has 12 power_in pins. Its four recognized rails did not reach the pairing code, which still used the two-user review heuristic. Correction pending.
09f75cf85 matches capacitors after role resolution, including signal overrides. No change to review's classification. PC 96019 using the original power requirement lost both one-user pairs. 49464 restored 23/23 including signal override, capacitor order, neck and via array. StickHub follow-up pending.
