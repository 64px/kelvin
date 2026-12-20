# 021-fabmd: the fab bundle writes FABRICATION.md

Branch `021-fabmd`, PC seat `seat-main`. Owner approved 2026-12-19. Reference for shape and tone: the Open-NVHS-Bridge `fab/FABRICATION.md` (read, not copied).

## Done
- `crates/engine/src/fab/fabrication_md.rs`: `render(&Input) -> String`. Files table, PCB order settings table (setting, value, why), stackup layer table when no house preset matches, order note, CAM check list, assembly table. A section or row with no fact behind it is left out.
- `bundle.rs` writes `<board>-<house>-FABRICATION.md` before the report; `Bundle.fabrication`; the report names it under `fabrication`.
- Reuse: `order_sheet` (layers, thickness, copper weight, finish, impedance flag, board size), `advice::via_pad_hits` (split out of `vias_in_pads`), `assembly::Assembly.rows` (new, filled where the BOM groups are built), `stackup::PRESETS`, `read_tuning_profiles`, `checks::smallest`.
- Plugin / MCP path: `BUNDLE_ENDS`, `rebuild` and `fab` in `crates/plugins/src/export/fab.rs` list the file. CLI prints it.
- Manual page `docs/manual/fabrication.md` names it.

## Decisions
- File name carries the board and house prefix (`<base>-FABRICATION.md`) like every other bundle file, so the plugin's folder guard and two boards in one folder stay safe.
- The corpus holds no board with a non-zero target impedance (checked `qa/data/pcbnew/*.kicad_pro`: all `target_impedance` are 0), so the impedance proof board is a corpus board with the JLCPCB 4-layer preset and a tuning profile written into its project copy.
- Fine pitch: SMD or connector pads of one footprint with different numbers, centre distance 0.2 to 0.5 mm.
- Cutouts and antipads in the CAM list: rule areas that forbid zone fills on copper layers, with their bounding size.

## Evidence (2026-12-19, seat-main, debug)
- `cargo te fab::fabrication_md`: 2 passed. Each test failed once with one changed line (`!controls.is_empty() ||` -> `true ||` fails the plain-board test; `entry.width > 0` -> `> 1000000000` fails the impedance test), both pass again restored.
- `cargo te fab::`: 58 passed before the last edit of my own test (which failed on a CAM line it should allow; fixed, then 2 of 2 pass). `cargo test -p kelvin-ax fab`: passed. `cargo test -p kelvin-plugins fab`: 59 passed.
- Proof boards (`kelvin pcb fab ... --preset jlcpcb --no-drc`): `~/kelvin-build/021/fabmd/pic_programmer-jlcpcb-FABRICATION.md` (2-layer corpus board, no impedance or via-process lines) and `~/kelvin-build/021/fabmd/video-jlcpcb-FABRICATION.md` (4-layer corpus board `demos/video`, `kelvin pcb stackup --preset jlcpcb-4-7628 --target Default=90d`, impedance flag set: 90 ohm differential on L1/L4, 0.3827 mm width, 0.25 mm gap; 13 vias in pads give the filled and capped row).
- `python3 ~/kelvin-build/021-size-check.py`: 0 over.

## Review fixes (2026-12-19)
Copper weight rounds to the nearest half ounce (preset weights when a preset matches), thickness is the house's nominal (preset's when matched), the finish row gives ENIG when fine pitch meets a non-flat finish and names the board's setting in the reason, vias in pads list six and count the rest, file wording fixed. The impedance test pins oz, thickness and finish; each broke once (finish `is_flat` forced true, oz rounding removed) and failed. `cargo te fab::`: 59 passed, 1 ignored on the final tree. A first oz break (rounding step 0.1) did not fail because of the 0.5 clamp; the second break did.

## Remaining
- Not run (per the common brief): workspace check, slop gates, app tests. The orchestrator runs them on main.
- Not covered by a test: the removed-inner-pad note (`remove_unused_layers`), the fine-pitch finish row and the keepout CAM lines; the corpus boards used show fine pitch and via-in-pad only.
