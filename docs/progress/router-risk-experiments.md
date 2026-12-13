# Router risk measurements

The release lead owns the decision. Keep the 90% first-placement and 25% wall-time thresholds. The deciding StickHub pair and Byte0 repeats remain open. The rows below are diagnostics.

Windows seat-router, 32 logical CPUs, 64 GB, shared load, perf profile. Executable from f402e19b8361d5fe61ba8b894635299400a4705f, SHA-256 1756623d2f9d2c899ebc4efaa10158a53a2cba8a17add3dd51ff4f6ea803e505. The 2 mm nudge records identify the later checkout 6abc61e26. The executable hash matched before running them. Raw records in ~/kelvin-build/release-exec/rows-f402e19b8.

## Placement

Run `xtask route-bench --set jetson --router auto --kicad-drc` and `xtask route-bench partial --row vme.ddr4_24`. Counts include retries. Neither row attempted pairs. Search time includes stamping. The sum column follows the literal X1 formula and double-counts stamping. Use wall time for the decision. The 3,000 projection multiplies the measured median by 3,000 and omits all other work.

| Row | Single first / accepted / found | Placement ms median / p95 / max | Total placement s / wall s | Search + stamp s | 3,000 estimate s |
| --- | --- | --- | --- | --- | --- |
| Jetson 8 | 14 / 18 / 57 | 3.904 / 2057.920 / 2057.920 | 7.012 / 235.269 | 99.309 | 11.712 |
| VME DDR4_24 | 20 / 20 / 21 | 25.991 / 41.001 / 83.175 | 0.562 / 253.262 | 125.282 | 77.974 |

Jetson recorded 111 trims missing the endpoint and 10 plane splits. Six of eight connections closed. Two routes would sever +1V8. Private KiCad added only two unconnected items against the designer. The raw existing-change count was 466 and needs a refill control. Six bisections cost 62.281 s. VME accepted 20 first placements and retained none after verification. Placement acceptance alone cannot predict board completion.

## Full rerun after moving one part

Run `xtask route-bench whole --row pic.nudge` with the default private KiCad checks. This S2a baseline strips all copper after a 2 mm move. X1 net-scoped movement and rotation use separate rows.

| Row | Seconds | Open before / after | New DRC | Unrelated copper changed |
| --- | --- | --- | --- | --- |
| Pic U5 | 32.204 | 86 / 1 | 0 | 100% |
| StickHub J1 | 323.118 | 128 / 23 | 0 | 99.798% |

The Jetson no-routing control used the same eight nets and deleted their copper, then called only zone.fill. All 466 changed vias differed solely in zone-layer overrides. Two changed a forced flash the writer would serialize. The remaining 464 differences were internal. This control cannot identify the changed UUIDs on the original routed board because the legacy harness deleted it after scoring. The raw count remains 466.

## Scoped move and rotation

Run `xtask route-bench whole --row NAME --args '{"dfm":false}'`. Clean b8898d50f3347053553b0ebf6423129501641181, perf SHA-256 f37d6aabcf9078240b42c3d6e5ca72c56b9788c1c6cfccd9f158685596bcd933. Private KiCad reported zero new DRC issues and zero overclaims on all seven rows. Every scoped row had zero changed existing items and zero unrelated copper changes. Sonde's full 2 mm rerun changed 100% of unrelated copper. Files in ~/kelvin-build/release-exec/rows-b8898d50f.

| Row | Part | Seconds | Open before / after |
| --- | --- | --- | --- |
| sonde.nudge | U1 | 7.809 | 48 / 2 |
| sonde.netmove | U1 | 5.359 | 27 / 2 |
| pic.netmove | U5 | 16.187 | 25 / 1 |
| stickhub.netmove | J1 | 33.695 | 12 / 6 |
| sonde.netrotate | U1 | 14.262 | 27 / 4 |
| pic.netrotate | U5 | 8.928 | 25 / 0 |
| stickhub.netrotate | J1 | 83.013 | 12 / 9 |

The netmove baseline translates by 0.5 mm. Netrotate adds 90 degrees. Both reroute only the named nets on the part. Neither is the S10b repair implementation.

## Placement repeats on ba8e8312c

Shared PC, optimized executable SHA-256 0d6f750f8c86422060de9de9ec97aa051bbb7c8c2f1841c7988fd611efafe580. Private KiCad. Records in ~/kelvin-build/release-exec/rows-ba8e8312c. Use route-bench whole --row vme.byte0 --repeat 3. Lay cost includes failed attempts. The two projections below use the median for the requested count and for 3,000 connections. The sum still counts stamping twice on this executable. Commit 64fe6cb65 separates the two timers for future builds.

| Row | First / accepted / found | Placement ms median / p95 / max | Lay s / wall s | Wall share | Search + stamp s | Lay / sum | Projected row / 3,000 s |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Byte0 1 | 9 / 9 / 9 | 31.551 / 62.554 / 62.554 | 0.303 / 133.589 | 0.227% | 42.722 | 0.709% | 0.284 / 94.653 |
| Byte0 2 | 9 / 9 / 9 | 42.128 / 58.338 / 58.338 | 0.340 / 138.673 | 0.245% | 47.044 | 0.723% | 0.379 / 126.385 |
| Byte0 3 | 9 / 9 / 9 | 45.459 / 88.816 / 88.816 | 0.451 / 157.767 | 0.286% | 58.957 | 0.766% | 0.409 / 136.377 |

Byte0 supports retaining the single-track placer on these thresholds. No pairs attempted. The 27 first-try placements are repeats of nine paths. Final verification kept only one connection each time. KiCad found eight open and zero new DRC. No overclaims or changed existing copper. The 6/9 target stays open. DQ7 exceeded 30.5 mm at 33.036 mm and DQ1 reached 37.2334 mm.

All three copper hashes equal 854eddeab6b1ed56. File determinism failed. A comparison of repeat 0 with 1 and 2 showed 32 UUID replacements and no other differences on each stripped and each routed board. The source contains hidden fp_text user records with UUIDs. pcb/text.rs assigns a random UUID when converting each to a property. No hash normalization applied.

### StickHub with pairs

Same executable, whole --row stickhub --repeat 3. Each repeat yielded the same file SHA-256 08027860c436926c1251d88f7fe748f55739dbb793b1ebd7aebce37953163087. KiCad counted 128 initial and 23 remaining opens, 105 closed and zero new DRC or overclaims. The planner requested 124 connections before skipped items. Use 124 for the row projection.

| Repeat | First / accepted / found | Placement ms median / p95 / max | Lay s / wall s | Wall share | Search + stamp s | Lay / sum | Projected row / 3,000 s |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 791 / 804 / 1,062 | 1.877 / 15.249 / 150.581 | 3.341 / 445.884 | 0.749% | 632.416 | 0.528% | 0.233 / 5.631 |
| 2 | 791 / 804 / 1,062 | 1.760 / 15.344 / 102.648 | 3.219 / 410.944 | 0.783% | 569.445 | 0.565% | 0.218 / 5.280 |
| 3 | 791 / 804 / 1,062 | 1.990 / 16.542 / 101.673 | 3.689 / 460.764 | 0.801% | 625.159 | 0.590% | 0.247 / 5.971 |

All three trials found the same 13 pair paths and accepted 5. The pair placer takes one attempt per path. Per positive net, /D+ 0/1, /U1D+ 1/2, /U2D+ 1/2, /U4D+ 1/4, /U6D+ 1/2, /U7D+ 1/2. No found path for /U3D+ or /U5D+. Singles first 786/1,049, any 799/1,049. Of 771 trim failures per run, 733 missed the endpoint, 22 hit a plane split and 16 ended without a matching item or collided with a pad. These counts include retries.

Recommendation for the lead under the 90% rule is to test exact waypoints and legalise the resulting pair with Shove and Optimizer in S7a. Acceptance fails on StickHub pairs despite Byte0 accepting every single placement. Neither row reaches 25% of wall time in placement. Neither justifies skipping the local check or parallel legalisation for cost. Shared load, two pair names without found paths and the pending CM5 and OnAir trials limit generalisation.

### Shove control and decision

StickHub --shove-first --no-kicad-drc on ba8e8312c. Snapping with Shove accepted the same 5 of 13 pair paths on the same six names. Singles first 579/1,025 and any 779/1,025. Combined first 584/1,038 and any 784/1,038. Kelvin reported 105 retained in 423.578 s. No private DRC on this timing control. Placement took 4.757 s, 1.123% of wall, median 2.181 ms, p95 17.192 ms, maximum 140.734 ms.

Neon's 02:30 UTC advice and the release lead's ruling on 2026-12-13 leave the production placer unchanged. Conditional go for exact pair waypoints with Shove and Optimizer in Stage C only. Hold singles. Keep the 90% first-try rule separate for singles and pairs, exclude search misses and distinguish repeated attempts from distinct connections. The control did not rescue the pair failures.

No cost bypass. Keep the 25% wall-time threshold. Neon also recommends requiring material absolute cost on a quiet post-cache run, with median lay above 5 ms or projected lay above 30 s for 3,000 connections. Current shared timings do not clear rule-board risk. CM5, OnAir, rebuild controls and the distinction between endpoint misses and expensive discarded commits remain open.

### Repeat input control

8697a6f0a on seat-router. ECC83 twice with the private oracle reproduced the literal file from ba8e8312c. A child given an incorrect digest refused to route. Both Byte0 timing repeats read project SHA-256 54bcee63e529c5960c92f2e90f1cd62bcb8984b70e6df4151599abcf3543eae4 and board SHA-256 9e16051fe783d1cb7ae28bdee0b85400a5126b7d7afb049dee96a32422b82b7c. Both saved 24f9e3fc0d9e61c26b569de52b2f23c8da2bd6acb846db68f316354b13bd6eaa and copper 854eddeab6b1ed56. Both placed 9/9 first and retained 1. Wall 131.054 and 133.440 s, placement 0.343 and 0.287 s. These two runs omit KiCad and cannot replace the private checks.

### Two-minute Finish controls on 8697a6f0a

Three repeats per board, no KiCad. Each set used one stripped fixture. There were no pair attempts. Search failures are excluded from placement denominators. Distinct counts collapse repeated endpoints across rounds.

- OnAir singles first 343/375, 235/250, 324/352. After trims 350, 237, 329. Distinct first 273/282, 222/227, 273/282. Searches with no path 176, 74, 162. Discards 9, 0, 9 in 60.846, 0, 77.571 ms. Median lay 0.601, 0.428, 0.510 ms. Wall share 0.574%, 0.326%, 0.542%. Retained 32/298 each, identical copper and files.
- CM5 singles first 193/229 twice then 199/243. After trims 197, 197, 203. Distinct first 178/194 twice then 178/198. Searches with no path 23, 23, 26. Seven discards each in 64.517, 60.384, 62.924 ms. Median lay 0.959, 1.008, 0.864 ms. Wall share 0.840%, 0.875%, 0.876%. Retained 32, 32, 38 of 198. File and copper repeat failed on the third timed stop. These observations cannot establish fixed-work determinism.

OnAir clears 90% on all attempts. CM5 misses, even though distinct endpoints clear 90% on two trials. Neither approaches 25% of wall time. Keep singles on hold and the pair experiment in Stage C under the existing decision. Raw records in ~/kelvin-build/release-exec/rows-8697a6f0a.

Correction to the 8697a6f0a control. The file named vme.rebuild.jsonl is a third ordinary sample. R1-S1d removed its temporary environment reader after the original measurements. It provides no evidence about forced rebuild cost. Only a run with the explicit --force-rebuild argument and a positive field.forced_rebuilds count can establish that comparison.

## Forced rebuild comparison on f61552bc5

PC 55690 used one optimized executable. The normal and forced trial for each row read the same stripped project. Both saved boards matched byte for byte. No private DRC on these timing trials. See R1-X1 for counts. SHA-verified JSONL files under ~/kelvin-build/release-exec/rows-f61552bc5.

| Row | Stripped project SHA-256 | Saved file SHA-256 | Copper |
| --- | --- | --- | --- |
| byte.rebuild | a03d3c1906da64d676946315ff485f0d34316d14c7b177208aa398a3d1025b0c | f249f3e3a54d47923a132d07efde45edc6593a62cbed131813ea0e53b961a241 | 854eddeab6b1ed56 |
| jetson.rebuild | 7d769a1f6b9cc71ae826c8f8cfd21ea692960108668e6eed76bd626de435e4cb | 5853ee29a4cbbe7ec47ae98ba83665bb92445502e2a88455f57e6b8fd5a1ce38 | d6380cae18e92e6e |

Jetson had 3235 designer vias, 3225 stripped and 3236 after routing. Both trials retained every stripped via. The initial strip and refill removed In5.Cu from zone_layer_connections for 140fad35-78e7-4e2a-b386-789edea3cdd2 and ccb35fda-faa6-47cd-b225-36b2ab307e84. Neither route changed any retained via flash list or existing item. The old legacy run still lacks individual UUIDs.

Byte0 is above the 90% first-placement threshold. Jetson falls below on both attempt and distinct counts. Keep the single-net placer pending a separate decision on Jetson's endpoint failures. Even forced placement cost under 6% of wall time on both boards. Neither row supports a 25% cost bypass. No pair observations here change the earlier conditional Stage C decision.

## Direction and turn sweep on f61552bc5

One private KiCad trial per setting, DFM disabled. StickHub uses the J1 reroute after the 0.5 mm move. The seconds column records routing on a shared PC. A missing via ratio means zero designer vias.

| Board | Axis | Turn | H/V share | Bends | Via ratio | Closed | Seconds | New DRC |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| ecc83 | 1.0 | 1.0 | 0.712 | 27 | n/a | 14/14 | 0.761 | 0 |
| ecc83 | 1.0 | 1.25 | 0.711 | 26 | n/a | 14/14 | 0.623 | 0 |
| ecc83 | 1.15 | 1.0 | 0.704 | 29 | n/a | 14/14 | 0.702 | 0 |
| ecc83 | 1.15 | 1.25 | 0.704 | 29 | n/a | 14/14 | 0.753 | 0 |
| ecc83 | 1.3 | 1.0 | 0.704 | 29 | n/a | 14/14 | 0.759 | 0 |
| ecc83 | 1.3 | 1.25 | 0.704 | 29 | n/a | 14/14 | 0.816 | 0 |
| ecc83 | 1.5 | 1.0 | 0.680 | 27 | n/a | 14/14 | 0.933 | 0 |
| ecc83 | 1.5 | 1.25 | 0.680 | 27 | n/a | 14/14 | 0.953 | 0 |
| sonde | 1.0 | 1.0 | 0.559 | 99 | 0.333 | 46/48 | 7.338 | 0 |
| sonde | 1.0 | 1.25 | 0.559 | 99 | 0.333 | 46/48 | 7.060 | 0 |
| sonde | 1.15 | 1.0 | 0.559 | 105 | 0.333 | 46/48 | 7.914 | 0 |
| sonde | 1.15 | 1.25 | 0.559 | 105 | 0.333 | 46/48 | 8.441 | 0 |
| sonde | 1.3 | 1.0 | 0.559 | 105 | 0.333 | 46/48 | 8.639 | 0 |
| sonde | 1.3 | 1.25 | 0.559 | 105 | 0.333 | 46/48 | 7.651 | 0 |
| sonde | 1.5 | 1.0 | 0.542 | 106 | 0.333 | 46/48 | 7.097 | 0 |
| sonde | 1.5 | 1.25 | 0.542 | 106 | 0.333 | 46/48 | 7.737 | 0 |
| pic | 1.0 | 1.0 | 0.582 | 235 | 0.000 | 85/86 | 27.560 | 0 |
| pic | 1.0 | 1.25 | 0.582 | 235 | 0.000 | 85/86 | 26.600 | 0 |
| pic | 1.15 | 1.0 | 0.582 | 235 | 0.000 | 85/86 | 29.673 | 0 |
| pic | 1.15 | 1.25 | 0.582 | 235 | 0.000 | 85/86 | 29.973 | 0 |
| pic | 1.3 | 1.0 | 0.582 | 235 | 0.000 | 85/86 | 30.606 | 0 |
| pic | 1.3 | 1.25 | 0.582 | 235 | 0.000 | 85/86 | 31.017 | 0 |
| pic | 1.5 | 1.0 | 0.536 | 254 | 0.000 | 86/86 | 30.886 | 0 |
| pic | 1.5 | 1.25 | 0.536 | 254 | 0.000 | 86/86 | 29.024 | 0 |
| stickhub.netmove | 1.0 | 1.0 | 0.482 | 35 | 0.093 | 6/12 | 28.972 | 0 |
| stickhub.netmove | 1.0 | 1.25 | 0.482 | 33 | 0.093 | 6/12 | 29.630 | 0 |
| stickhub.netmove | 1.15 | 1.0 | 0.582 | 26 | 0.093 | 5/12 | 56.375 | 0 |
| stickhub.netmove | 1.15 | 1.25 | 0.582 | 26 | 0.093 | 5/12 | 48.396 | 0 |
| stickhub.netmove | 1.3 | 1.0 | 0.497 | 27 | 0.074 | 5/12 | 24.190 | 0 |
| stickhub.netmove | 1.3 | 1.25 | 0.497 | 27 | 0.074 | 5/12 | 24.941 | 0 |
| stickhub.netmove | 1.5 | 1.0 | 0.417 | 30 | 0.074 | 5/12 | 25.331 | 0 |
| stickhub.netmove | 1.5 | 1.25 | 0.417 | 30 | 0.074 | 5/12 | 26.642 | 0 |

Each board used one stripped project digest across all eight settings. No existing edits or overclaims. Keep axis and turn at 1.0. Higher axis penalties lost one StickHub connection at every setting. Axis 1.5 closed one extra Pic connection but increased total bends to 417. Turn 1.25 alone cut 396 bends to 393, a 0.76% reduction against the 10% threshold.
