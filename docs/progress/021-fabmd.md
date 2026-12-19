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

## Remaining
See the last message of the lane.
