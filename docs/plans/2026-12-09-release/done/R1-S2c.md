# R1-S2c Six small boards that each prove one requirement (+ R1-S2a step 9 seed)
Lane: delegated task 1f03433f (lead thread of group R-2)   Model: Ember 1.1   Branch: t3/R1-S2c   Commits: 53a9d96cd..8f71e3310
Files changed: 16, largest xtask/src/router_fixtures.rs (573), xtask/fixtures/router/synth_bga16.kicad_pcb (1304), synth_mixed_analog.kicad_pcb (854), synth_so8_powerpad.kicad_pcb (848), synth_flipped_ic.kicad_pcb (778)
Steps done: S2c 1-8; S2a step 9 (seed) with proof item Seed completeness   Steps not done: none
Anchors that had moved or were gone: volts_of is at crates/engine/src/ax/review/rails.rs:49 (package path lacked the crate); format_board at crates/engine/src/pcb/board.rs:740 present as named
Ran: `cargo run -p xtask -- router-fixtures --out C:/kelvin-build/tmp-v02-seat-router/R1-S2c` (seat-router) -> "synth_hv_creepage spacing: creepage 2.5 mm, clearance Some(1.5) mm at 250 V PD2 IIIa basic"; counts+DRC below
Ran: `cargo test -p xtask --bin xtask -- router_fixtures every_cell` -> "test result: ok. 3 passed; 0 failed"
Ran: `KELVIN_CORPUS_ROOT=<xtask/fixtures/router> cargo xtask roundtrip` -> "byte-identical: 6, legacy format: 0, failed: 0"
Board table (engine pre->after = KiCad unconnected, violations 0 each): synth_hv_creepage 6->4, synth_mixed_analog 9->7, synth_flipped_ic 23->8, synth_1l_planar 4->4, synth_so8_powerpad 8->8, synth_bga16 16->16
Tests added: the_flipped_ic_has_28_ratsnest_crossings_and_the_straight_one_has_none (hand count 28 vs 0, seen failing: yes), every_fixture_roundtrips_byte_identical (seen failing: yes), every_cell_of_the_spec_table_has_a_ledger_row (seen failing: yes); one mutated run showed "0 passed; 3 failed", then restored
Scenes rendered and judged: none (no screen in this package)
Deviations from the package: GND zones sit on F.Cu (plus B.Cu on synth_hv_creepage) not B.Cu only: F.Cu SMD GND pads cannot join a B.Cu pour (engine after-count stayed 6; B.Cu-only also islands as isolated_copper where no THT GND pad reaches it), package counts then hold exactly
Deviations: synth_mixed_analog J1 pad 1.5x1.5 -> 1.5x0.4 (1.5 tall overlaps J1b 0.5 mm away); east /CLK pad U1b (41.2,20.5) 0.5x0.3 -> (41.0,20.5) 0.3x0.3 (overlapped U1 pin 3); east /AIN0 pad TP1 added at (41.2,20) (U1 pin 2 sits at (42.1,19.4), the two extra pads cover the CLK pair only)
Deviations: synth_1l_planar file keeps 2 copper layers in (layers) with a 1-layer F.Cu-only stackup (engine/KiCad parser rejects layer count 1: "1 is not a valid layer count"); synth_so8_powerpad pin rows at +-2.1 mm so the 2.4x3.1 exposed pad clears pin pads; footprint names lib-less (KiCad DRC lib_footprint_issues on an unconfigured library)
Deviations: ledger thor.bga32 stage_a seconds "-" (step 8's "jetson 12 nets <= 2 s" has no 32-net row; v1 30 s sits in stage_b per step 9); tinytapeout/video and whole thor/vme rows omitted (no spec 3.2 cells); byte test normalizes CRLF (Windows writer) against repo LF
Unsure about: the stage_a column for timeout boards (onair/kit_dev/cm5/royalblue) is empty except via/length/plane targets in stage_c — check the lead agrees stage A should not gate their seconds/completion; synth_mixed_analog TP1 reference name is mine, the package names only J1b/U1b
Lead's verdict:
