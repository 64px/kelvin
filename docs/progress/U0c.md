# U0c progress

Branch t3/U0c from int/U-1 (c1e482fb7). Symlink ~/Honey/kelvin-wt/U0c.

Done:
- Step 1 (ec00f7d6d): xtask/src/scenes/env.rs sets KELVIN_NGSPICE, KICAD_CLI, KICAD10_3DMODEL_DIR, KICAD10_SYMBOL_DIR, KICAD10_FOOTPRINT_DIR from installed KiCad (Mac + Windows candidates, prints set/not-set). needs_met now reads only KELVIN_NGSPICE / KICAD10_3DMODEL_DIR (plus legacy KICAD3DMOD/KISYS3DMOD). Seed guard: render_one calls env::apply_seed per contract seed; unwired seed fails the scene (no seed wired yet; U0b wires git/autosave/recents at merge).
- Reproduction on seat-app2: simulator-tran on pic_programmer renders "0 plotted" with netlist error (line 56), so step 3 adds a fixture instead of keeping pic_programmer.
- Step 3 fixture: xtask/fixtures/sim-rc/ (V1 SIN dc=0 ampl=1 f=1k ac=1, R1 1k, C1 159.155n series to GND; derived from qa rlc schematic, Ls1 branch dropped, loop wire joined). design sim-rc added in runner (DESIGNS + DesignSources).
- Step 2: KNOWN_NGSPICE deleted from simulator/scenes.rs; missing scene path is <design dir>/no-such-ngspice.dll. Contract: simulator-missing has no needs line; all other simulator scenes needs ngspice + design sim-rc.
- user_signal_complete now types a prefix of the first chosen signal (completion row shows). op_pins zooms to V1 pins (sim-rc has no U).
- Step 5 partial: 3d-appearance opens appearance panel with presets expanded; contract alias to 3d-appearance-presets; absent "3D models not found" on 3d-raytraced/-classic/-raytraced-top.

Remaining:
- Seat renders: simulator-tran decision picture, all 33 simulator scenes, 3d-raytraced/-classic/-aa-off/-aa-8x/-appearance/-turned/-grid/-diffuse/-capture. Set differs thresholds and scene-identical.txt removals from measured pictures. AA decision written down (alias if headless path ignores mode).
- Judge pictures, fix scene staging faults found (zoom box, focus, wheel/cursors if still identical).
- PC KiCad 3D folder is partial (after Transformer_THT missing): note in done record what could not render there.
- done/U0c.md in EXECUTION section 7 format.

Simulator renders (seat-app2, U0c-sim): 31 selected + tran before = 32 scenes, 0 skipped; failures only the 5 differs calibrations (tran 4.9, cursors 2.0, cursor-format 2.0, fixed-scale 2.4, zoom 2.3 vs preset 5) and the stale cursors/wheel identical line. All pictures judged: plots drawn in tran/ac/power/user-signal*/measure/signal-menu; failed shows the .bogus reason; missing shows the missing card with the no-such path; dark main has the dark plot panel, dark-dark the full dark theme; focus hides side+console. Contract minima calibrated to measured values with margin; shows added for failed/ac/missing; cursors-wheel line removed.
Fixture fixes after judging: instance cached values now 1k/159.155n (were 1m/100u in the instances block, cutoff was 1.4MHz not 1kHz); .tran directive text added so simulator-run is a finished default run; op-pins zoomed out twice to frame V1 pins.
Remaining: re-render simulator set (final, incl. the open scene via --only simulator), all 3D renders and aa decision, mutation check (unset KELVIN_NGSPICE in runner -> skipped + non-zero without --allow-skip), done/U0c.md.
Seat: seat-app2 shared with U0b/U0d/U0e; exit 76 while they run, retry. PC had a 3-minute drop ~02:30, back since.

Stopped 2026-12-10 on the lead's order: no more renders; the lead renders all lanes in one batch sweep. Waiting pc-sh loops killed by session (none remain). Last code commit 6548de662 compiled on seat-app2 (Finished 40.42s); commits after it are contract data only. done/U0c.md written with the batch (lead) list and every unverified item.
