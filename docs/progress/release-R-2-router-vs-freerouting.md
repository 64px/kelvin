# Kelvin and Freerouting 2.6.0, head to head (R1-S2d step 7, 2026-12-10)

Freerouting completes more of every board. Kelvin adds far fewer DRC errors and uses fewer vias (except on pic). This is the router before the stage A and B work that follows R1-S1a.

| Board | Completion Kelvin / FR / FR no pours | New DRC | Via ratio | Length ratio | Wall s |
| --- | --- | --- | --- | --- | --- |
| sonde (small) | 0.958 / 0.979 / 1.000 | 0 / 8 / 7 | 0.333 / 2.000 / 1.667 | 0.756 / 0.934 / 1.173 | 2.8 / 8.4 / 6.6 |
| pic (small) | 0.965 / 0.988 / 1.000 | 0 / 27 / 26 | 0.333 / 0.000 / 0.000 | 0.772 / 0.917 / 1.151 | 12.1 / 32.4 / 20.6 |
| stickhub (medium) | 0.789 / 1.000 / 1.000 | 0 / 23 / 13 | 0.368 / 0.713 / 0.552 | 0.527 / 0.792 / 1.023 | 249.6 / 391.1 / 216.9 |
| mixer (medium) | 0.948 / 0.994 / 1.000 | 2 / 695 / 632 | 0.931 / 1.586 / 1.897 | 0.866 / 1.139 / 1.225 | 42.3 / 85.3 / 10.8 |
| onair (large) | 0.728 / - / 0.988 | 0 / - / 193 | 0.078 / - / 0.427 | 0.369 / - / 1.192 | 604.2 / - / 121.8 |

## Run

- Tree: 6062c23fd (R1-S2d Freerouting containment). Command: `cargo xtask router-vs-freerouting --row <board>`, the release xtask copied to `C:/kelvin-build/bench-s2d`.
- PC, seat shared with other builds: wall times are indicative only.
- Freerouting 2.6.0, Java 25.0.5.1, headless, dead HTTP proxy, settings in the run folder, analytics off.
- Both routers got the same stripped board, filled zones and time limit (900 s per board).

## Read before quoting

- onair with pours kept has no Freerouting result: `board.dsn` was written, no session came back, and the next variant started 15 minutes later, which is the 900 s limit. The runner of this run dropped the error. It now prints it.
- Most of Freerouting's new errors are board setup minimums. On the multichannel mixer the DSN says width 0.2 mm and clearance 0.2 mm (the net class), and the project's board minimums are track width 0.3 mm, clearance 0.3 mm and via diameter 1.5 mm. Kelvin obeys both. The `drc_new` column is not a like-for-like routing quality measure on such boards.
- Not checked: whether KiCad's own DSN export would carry those minimums.

## All axes

### sonde (small)

| Axis | Kelvin | Freerouting | Freerouting, no pours | Verdict |
| --- | --- | --- | --- | --- |
| completion | 0.958 | 0.979 | 1.000 | loss |
| drc_new | 0 | 8 | 7 | win |
| via_ratio | 0.333 | 2.000 | 1.667 | win |
| length_ratio | 0.756 | 0.934 | 1.173 | win |
| hv_share | 0.559 | 0.624 | 0.639 | loss |
| acute_junctions | 2 | 0 | 1 | loss |
| dfm_margin_median | 3.00 | 3.00 | 3.00 | tie |
| pair_skew_mm | - | - | - | - |
| coupled_share | - | - | - | - |
| plane_gap_crossings | 78 | 56 | 0 | loss |
| wall_s | 2.8 | 8.4 | 6.6 | win |
| deterministic | true | true | true | tie |

### pic (small)

| Axis | Kelvin | Freerouting | Freerouting, no pours | Verdict |
| --- | --- | --- | --- | --- |
| completion | 0.965 | 0.988 | 1.000 | loss |
| drc_new | 0 | 27 | 26 | win |
| via_ratio | 0.333 | 0.000 | 0.000 | loss |
| length_ratio | 0.772 | 0.917 | 1.151 | win |
| hv_share | 0.623 | 0.682 | 0.670 | loss |
| acute_junctions | 5 | 1 | 2 | loss |
| dfm_margin_median | 3.00 | 3.00 | 3.00 | tie |
| pair_skew_mm | - | - | - | - |
| coupled_share | - | - | - | - |
| plane_gap_crossings | 193 | 131 | 0 | loss |
| wall_s | 12.1 | 32.4 | 20.6 | win |
| deterministic | true | true | true | tie |

### stickhub (medium)

| Axis | Kelvin | Freerouting | Freerouting, no pours | Verdict |
| --- | --- | --- | --- | --- |
| completion | 0.789 | 1.000 | 1.000 | loss |
| drc_new | 0 | 23 | 13 | win |
| via_ratio | 0.368 | 0.713 | 0.552 | win |
| length_ratio | 0.527 | 0.792 | 1.023 | win |
| hv_share | 0.438 | 0.480 | 0.510 | loss |
| acute_junctions | 20 | 3 | 14 | loss |
| dfm_margin_median | 1.25 | 1.83 | 2.00 | loss |
| pair_skew_mm | 13.91 | 4.68 | 2.42 | loss |
| coupled_share | 0.062 | 0.026 | 0.046 | win |
| plane_gap_crossings | 252 | 247 | 0 | loss |
| wall_s | 249.6 | 391.1 | 216.9 | win |
| deterministic | true | true | true | tie |

### mixer (medium)

| Axis | Kelvin | Freerouting | Freerouting, no pours | Verdict |
| --- | --- | --- | --- | --- |
| completion | 0.948 | 0.994 | 1.000 | loss |
| drc_new | 2 | 695 | 632 | win |
| via_ratio | 0.931 | 1.586 | 1.897 | win |
| length_ratio | 0.866 | 1.139 | 1.225 | win |
| hv_share | 0.696 | 0.770 | 0.786 | loss |
| acute_junctions | 12 | 3 | 2 | loss |
| dfm_margin_median | 2.73 | 2.61 | 3.00 | win |
| pair_skew_mm | - | - | - | - |
| coupled_share | - | - | - | - |
| plane_gap_crossings | 266 | 256 | 0 | loss |
| wall_s | 42.3 | 85.3 | 10.8 | win |
| deterministic | true | true | true | tie |

### onair (large)

| Axis | Kelvin | Freerouting | Freerouting, no pours | Verdict |
| --- | --- | --- | --- | --- |
| completion | 0.728 | - | 0.988 | - |
| drc_new | 0 | - | 193 | - |
| via_ratio | 0.078 | - | 0.427 | - |
| length_ratio | 0.369 | - | 1.192 | - |
| hv_share | 0.620 | - | 0.699 | - |
| acute_junctions | 20 | - | 18 | - |
| dfm_margin_median | 3.00 | - | 3.00 | - |
| pair_skew_mm | 2.36 | - | 1.96 | - |
| coupled_share | 0.000 | - | 0.000 | - |
| plane_gap_crossings | 140 | - | 0 | - |
| wall_s | 604.2 | - | 121.8 | - |
| deterministic | true | - | true | - |
