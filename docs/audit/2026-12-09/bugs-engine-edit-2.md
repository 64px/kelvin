# Audit: engine editing commands, second pass (prefix ENG2)

Worktree `/Users/hridyaagrawal/Honey/kelvin-wt/audit` (commit `98a8c364c`). Read-only; nothing built or run. This pass covers what `bugs-engine-edit.md` (ENGE) skipped, plus the v0.2 additions (`fab/`, `parts/`, `ax/review`, `ax/diff.rs`, `stitch_vias`, `circuit*`, `design_block`, `impedance_targets`, 3D export). Work in progress: findings are added as they are traced.

---

### ENG2-01 Router, via DRC, autoplace, tuning and courtyard conflicts read `<board>.kicad_dru` from disk, so an unsaved `drc_rules.set` is ignored
- Severity: S2
- Confidence: confirmed
- Where: `crates/engine/src/core/pcb_route.rs:157` `RouterInputs::of`; `pcb_via.rs:295` (via placement, `violates_drc`); `pcb_autoplace.rs:48` `pad_clearances`; `pcb_generators.rs:116` `router_settings`; `pcb_route_tune.rs:190` `measure`; `pcb_route_spec.rs:394`; `pcb_courtyard_conflicts.rs:236` `moving_conflicts` and `:252` `moving_conflicts_if_built`; (ENGE-05 already names `pcb_place_near.rs:390` `spot`)
- Trigger: `drc_rules.set` with a new clearance or length rule (not saved: its description says "Save writes the file"), then `board.route` / `via.place` / `board.autoplace_selected` / `board.place_tuning_pattern` on the same board. Or edit rules in the app, do not save, drag a footprint.
- What happens: `drc_rules.set` only replaces `design.drc_rules` (`commit.rs:560` `set_drc_rules`). `checks.rs:324` `DrcInput` uses it, so `drc.markers` applies the new rules. The seven sites above call `rules.is_file()` on the file beside the board and pass that path (or none) to the router and the DRC engine, so they work with the old saved rules. A track routed or a via placed "clear of rules" is flagged by the next `drc.markers`; a length-tuning pattern is tuned to the old target. After a save the results change. The same command gives different answers before and after a save.
- Cause: `let rules_path = commit.design().file(DocId::Board).with_extension("kicad_dru"); ... rules_path.is_file().then_some(rules_path.as_path())` repeated at each site; `DrcEngine::with_rules_text(&expr, design.drc_rules.as_deref(), &rules_file)` is only used by `checks.rs`.
- Fix: M. One helper on `Design` that returns the effective rules (`drc_rules` text when `Some`, else the file's text) and give the router (`RouterInputs`, its cache stamp `rules`), `violates_drc`, `pad_clearances`, `Sheet { rules }` and `courtyard_conflicts::rules_stamp` the text instead of a path. The cache keys (`RouterInputs.rules`, `courtyard_cache`) must hash the text, or a stale cache survives the next `drc_rules.set`.
- Check: set `drc_rules.set` with a rule `(constraint clearance (min 2mm))`, no save; `via.place` next to another net's track at 1 mm must be refused as a DRC violation (today it is placed and `drc.markers` then reports it).

### ENG2-02 Zone edit validates hatch width and gap on a clamped value and stores the unclamped `as i32` cast
- Severity: S2
- Confidence: confirmed
- Where: `crates/engine/src/core/pcb_zone_edit.rs:140` `edit_zones` (check) and `:183` / `:186` / `:189` / `:209` (store); same cast on `smoothing_level`, `thermal_gap`
- Trigger: `board.edit_zone {"selection":[<hatched zone>], "hatch_width":4294967297}` (also `hatch_gap`, `thermal_gap`, `smoothing_level` above 2^31, or negative `thermal_gap`).
- What happens: the check is `args.opt_int(argument).map_or(held, |value| value.clamp(0, i64::from(i32::MAX)) as i32) < minimum`; 4294967297 clamps to `i32::MAX`, so the check passes. The store is `zone.hatch_thickness = width as i32` and gives 1 nm. The hatch fill then runs with a 1 nm line, or with 0 or a negative value for other inputs, and the call reports success. KiCad's dialog rejects such a value (`m_gridStyleThickness.Validate(minThickness, INT_MAX)`, `panel_zone_properties.cpp:369`); here every other argument of the command goes through `within()`, which refuses. `smoothing_level` is documented "0 to 3" and `smoothing_value` "0 to 1" and neither is checked; `thermal_gap` has no range at all.
- Cause: `if let Some(width) = args.opt_int("hatch_width") { zone.hatch_thickness = width as i32; }` next to the clamping check; the hatch values are not passed through `within(..)` like `clearance` and `min_width`.
- Fix: S. Compute `hatch_width`, `hatch_gap`, `thermal_gap` with `within(name, value, 0, i32::MAX, ..)` once before the loop (check against `minimum` for hatched zones), store the checked values; add `within` for `smoothing_level` 0..=3 and a range test for `smoothing_value`.
- Check: the four calls with 2^32+1 must return an argument error and leave the zone unchanged.

### ENG2-03 A library footprint renamed or saved under a name that differs only in case is deleted on save (macOS)
- Severity: S1
- Confidence: likely (code path read in full; the file system behaviour of APFS case-insensitive volumes is assumed)
- Where: `crates/engine/src/core/design/libraries.rs:172` `save_library_footprint` (`same_file`, `same`, `claimed` use `cfg!(windows)` only); `core/footprint_edit/library.rs:305` `make_room` / `:325` `rename` / `save_as`; `footprint_exists`
- Trigger: on macOS (default APFS is case-insensitive): `footprint.rename {"footprint":"Lib:R_0402","name":"r_0402","overwrite":true}`, or `footprint.save_as` of an open footprint to the same name in another case with `overwrite:true`, then Save.
- What happens: `footprint_exists` sees `r_0402.kicad_mod` because `Path::is_file` finds `R_0402.kicad_mod`. Without `overwrite` the rename is refused with "Footprint 'r_0402' already exists" (wrong; it is the same footprint). With `overwrite`, `make_room` loads the same file as a second document and `leave_library`s it. At save, `save_library_footprint` writes the renamed footprint to `.../r_0402.kicad_mod`, then for the old file `keep` is false (`file == target` compares paths case-sensitively), `file.is_file()` is true (same inode) and `claimed` finds nobody, so `std::fs::remove_file(file)` deletes the file just written. The second document does the same. The footprint disappears from the library and the call said it was saved. On Windows the code lowercases both paths, which is exactly this case, so the author knew; macOS was left out.
- Cause: `let same_file = |file: &Path| file == target || (cfg!(windows) && file.to_string_lossy().to_lowercase() == target.to_string_lossy().to_lowercase());`
- Fix: S. Test case-insensitive equality on macOS as well (`cfg!(any(windows, target_os = "macos"))`), or better compare `std::fs::canonicalize`/inode of the two paths. Make `footprint_exists`/`make_room` treat a name equal ignoring case on those platforms as the same footprint (`rename` then renames in place).
- Check: on a case-insensitive volume, rename `Foo` to `foo` with and without `overwrite`: the library must hold one `foo.kicad_mod` with the footprint's content after Save.

### ENG2-04 `design_block.set_properties` with a case-only rename and `overwrite` deletes the block (macOS)
- Severity: S2
- Confidence: likely
- Where: `crates/engine/src/core/design_block.rs:280` `set_properties`; `crates/engine/src/design_block/mod.rs:147` `save`, `:179` `delete`, `:113` `exists`
- Trigger: macOS, `design_block.set_properties {"block":"Lib:LDO","name":"ldo","overwrite":true}`.
- What happens: the ops are `[CreateDir(ldo.kicad_block), Write ..., Write ldo.json, RemoveDir(LDO.kicad_block)]`. On a case-insensitive volume the two folders are one folder, so the last op removes the block that was just written. Without `overwrite`, `io::exists` is true and the rename is refused as "already exists". Either way a case fix of a block name is impossible and with `overwrite` the block is lost.
- Cause: `ops.extend(io::save(&library.path, &block, None, None)?); ops.push(io::delete(&library.path, &id.item_name)?);` with `block.name() != id.item_name` compared case-sensitively.
- Fix: S. When the two names are equal ignoring case, rename through a temporary name or skip the `delete` op when `block_dir(new)` and `block_dir(old)` are the same directory (compare `canonicalize`).
- Check: rename `LDO` to `ldo` on APFS with `overwrite:true`; `design_block.list` must still hold `ldo` with schematic and board files.

### ENG2-05 `table.add` has no limit on the number of cells
- Severity: S2
- Confidence: confirmed
- Where: `crates/engine/src/core/sch_place.rs:100` `table_add` (`col_count`, `row_count`); `sch_create.rs:247` `to_iu`
- Trigger: `table.add {"document":"x.kicad_sch","start":[0,0],"end":[20000000000,20000000000]}` (an agent that meant mm and wrote nm: 20 m).
- What happens: `to_iu` accepts every value up to ±214 m. `col_count = requested.x / (font_size * 15)` and `row_count = requested.y / (font_size * 2)`; for 20 m (200,000,000 IU) that is 1,049 columns and 7,874 rows: 8.2 million `TextBox` cells are built in a loop inside one commit. The engine thread stops responding and memory grows to several GB. A start/end pair that differ by more than `i32::MAX` also wraps in `end - start` (V2 subtraction) and gives a negative size, which turns into one cell with `cell_size.x` of the wrong sign.
- Cause: `let col_count = (requested.x / (font_size * 15)).max(1); let row_count = (requested.y / (font_size * 2)).max(1);` and nested `for row in 0..row_count { for col in 0..col_count { ... table.cells.push(cell) } }` with no cap.
- Fix: S. Refuse `col_count * row_count` above a documented cap (KiCad's table dialog allows 99 x 99; use 10,000 cells) with an argument error naming the computed rows and columns. Also compute `requested` in `i64`.
- Check: the trigger returns an argument error in under a second, and the schematic and undo depth are unchanged.


### ENG2-06 `symbol.lib_item_paste` never range-checks `unit` and `body_style`
- Severity: S2
- Confidence: confirmed
- Where: `crates/engine/src/core/symbol_edit/clipboard.rs:111` `lib_item_paste`; compare `symbol_edit/draw.rs:303` `unit_arg`
- Trigger: `symbol.lib_item_paste {"unit":7,"body_style":3,...}` on a one-unit, one-body-style symbol, or `unit:-4`, or `unit:4294967297` (the `as i32` cast wraps it to 1).
- What happens: the pasted draw items get `set_unit(7)` and `set_body_style(3)`. The symbol has no such unit, so the items are invisible in every unit view and the editor's unit list does not show them. They still count in `symbol.save`, and the written library file holds graphics that belong to a unit that does not exist. A negative value gives a negative unit in the file. The call returns success. Every other symbol-edit draw command checks the value through `unit_arg` (0..=count) and refuses.
- Cause: `let (unit, body_style) = (args.int("unit") as i32, args.int("body_style") as i32);` then `item.set_unit(if item.unit() != 0 { unit } else { 0 });`
- Fix: S. Use `unit_arg(args, "unit", unit_count)` and the body style equivalent, as `draw.rs` does.
- Check: the trigger returns an argument error naming `unit`, and the symbol and undo depth stay unchanged.

### ENG2-07 The fab preflight checks tracks, vias and pad drills only, so copper zones, copper graphics and silkscreen under the house minimum pass
- Severity: S2
- Confidence: likely (checks.rs and house_rules.rs read in full; no case outside them was found)
- Where: `crates/engine/src/fab/checks.rs` `board_checks`; `fab/house_rules.rs`
- Trigger: a board with a zone `min_thickness` of 0.1 mm or a copper-layer graphic line of 0.1 mm, or silkscreen text of 0.5 mm height and 0.05 mm stroke, run through `fab {"house":"jlcpcb"}` (the preflight that gates `fab.bundle`).
- What happens: `board_checks` walks tracks, vias and pad drills against `House` minima (track width, via drill and annulus, hole size). The `.kicad_dru` rules that `house_rules` writes cover spacing, edge and hole checks. Nothing reads zone `min_thickness` or the fill island width, `gr_line`/`gr_poly` widths on copper layers, silkscreen stroke width and text height, or the mask web. The preflight reports pass and `fab.bundle` writes the files; the fab house rejects them (JLCPCB: silk stroke 0.15 mm, text height 1 mm, copper 0.127 mm minimum) or silently drops thin silk.
- Cause: `board_checks` only iterates `board.tracks`, `board.vias` and `board.footprints[..].pads` for widths and drills; no pass over `board.zones`, `board.graphics` or `board.texts`.
- Fix: M. Add the checks per house: zone `min_thickness`, copper graphic width, silk stroke and height from `House`. Report each as a failure with the item and its position, same shape as the track check.
- Check: the trigger lists each item; a board without them still passes.

### ENG2-08 Stackup presets set a board thickness that the same tool's house check calls "not a listed thickness"
- Severity: S3
- Confidence: confirmed (arithmetic from the preset tables)
- Where: `crates/engine/src/fab/stackup/mod.rs` presets (`jlcpcb-6-3313`, `pcbway-4`, `pcbway-6`, `oshpark-2`, `oshpark-4`); `core/stackup_preset.rs`; check in `fab/house.rs` (±0.02 mm of a listed thickness)
- Trigger: `stackup.apply_preset {"preset":"oshpark-2"}` then `fab {"house":"oshpark"}`.
- What happens: the preset sets `board_thickness` to the sum of its layers: 1.5689 mm (jlcpcb-6-3313), 1.541 (pcbway-4), 1.484 (pcbway-6), 1.6256 (oshpark-2, 0.0256 mm from 1.6), 1.5422 (oshpark-4). The house check accepts ±0.02 mm of a listed thickness, so the preflight warns "Board thickness ... is not a listed thickness" on a board that the tool's own preset built. The unit test `every_preset_adds_up_to_about_1_6_mm` accepts 1.45..1.66, so nothing pins it.
- Cause: the test range is wider than the house check's tolerance; the presets copy the house's manufactured thickness, the check compares with the nominal one.
- Fix: S. Compare the house check to the manufactured thickness the presets use, or tighten the test to the house's tolerance and adjust the preset dielectrics.
- Check: for each preset, `stackup.apply_preset` then the preflight shows no thickness warning.

### ENG2-09 `sch.annotate` `start_number` is unbounded; `start_number + 1` overflows in `i32`
- Severity: S3
- Confidence: likely
- Where: `crates/engine/src/core/sch_annotate.rs:278`; `crates/engine/src/sch/annotate.rs:574` and `:583`
- Trigger: `sch.annotate {"start_number": 2147483647}` or a negative value such as `-5`.
- What happens: `i32::try_from` passes the value. `start_number + 1` is `i32::MAX + 1`, which panics in a debug build and wraps to `i32::MIN` in release. Every part then gets a reference like `R-2147483648`. A negative start gives `R-4`. KiCad's dialog restricts the start number to non-negative.
- Cause: `let mut min_ref_id = if use_sheet_num { ... } else { start_number + 1 };`
- Fix: S. Refuse `start_number` outside `0..=999_999` in `sch_annotate.rs` and use `checked_add` in the port.
- Check: both values return an argument error; the schematic is unchanged.

### ENG2-10 Panel `tooling_drill` and `bite_drill` are unbounded and overflow `i32`
- Severity: S3
- Confidence: likely
- Where: `crates/engine/src/fab/panel/mod.rs:188` `checked`, `:295` (`spec.bite_drill + settings[0].hole_to_hole_min + 50_000`), `:332` `marks` (`spec.tooling_drill + mm_to_iu(1.0)`); arguments in `crates/plugins/src/panel.rs` `PanelArgs`
- Trigger: `panel.build {"bite_drill_mm": 2147, "tooling_drill_mm": 2147}`.
- What happens: `checked` rejects `bite_drill <= 0` but sets no upper limit. `bite_drill + hole_to_hole_min + 50_000` and `tooling_drill + mm_to_iu(1.0)` pass `i32::MAX`: a panic in debug, a wrapped negative pitch in release. A negative pitch then reaches the tab layout and the mouse-bite loop, which divides by it. The panel is built wrongly or the engine thread dies.
- Cause: `let pitch = spec.bite_pitch.max(spec.bite_drill + settings[0].hole_to_hole_min + 50_000);`
- Fix: S. In `checked`, refuse drills above 10 mm (a panel never needs more) and use `saturating_add` for the sums.
- Check: the trigger returns a clear refusal; a normal panel is unchanged.

### ENG2-11 `symbol.export_svg` casts `unit` and `body_style` with `as i32`
- Severity: S3
- Confidence: confirmed
- Where: `crates/engine/src/core/symbol_edit/files.rs:312`
- Trigger: `symbol.export_svg {"file":"x.svg","unit":4294967297}`.
- What happens: `4294967297 as i32` wraps to 1, so the export silently writes unit 1 and reports success for a unit that was asked for. A negative or too large unit gives an empty plot with success, not an error.
- Cause: `run_symbol_unit_svg(&job, args.int("unit") as i32, args.int("body_style") as i32, file)`
- Fix: S. Use `unit_arg` as the draw commands do.
- Check: unit 0, 9 and 4294967297 on a one-unit symbol return an argument error.

### ENG2-12 MCP session `vcs.*` commands that rewrite files never reload the open design
- Severity: S3
- Confidence: suspected (the tools are registered in the full tool list at `cli/src/session.rs:291`; whether a default surface exposes them was not found: `surface::attached()` has `open`, `do`, `render`, `search` only)
- Where: `crates/cli/src/session.rs:365` `vcs_command`; `crates/engine/src/core/vcs.rs:684` `history_restore`, and `vcs.pull`, `vcs.switch`, `vcs.revert`, `vcs.reset_to_upstream`, `vcs.rebase`
- Trigger: in a session with a design open, run `vcs.history_restore` (or `vcs.switch` to a branch that changes the board), then `save`.
- What happens: the command rewrites `.kicad_pcb`/`.kicad_sch` on disk and returns `{head}`. The session engine keeps the old in-memory design, and the next `save` writes it back over the restored or pulled files. The app avoids this with its `REWRITES` list and `After::Reload` in `app/src/vcs/mod.rs`; `vcs_command` in the session has no such step.
- Cause: `output(run_vcs_command(session.engine.as_ref(), def.name, &args).map_err(|error| error.to_string())?)`
- Fix: S. After a command in the rewrite list, reopen the engine from `session.opened` (as `open` does), or refuse while the design has unsaved changes and reload after.
- Check: open a design, `vcs.history_restore` to an older commit, `summary` shows the restored content, `save` leaves the files as restored.

---

## Counts by severity

| Severity | Count | Findings |
| --- | --- | --- |
| S0 | 0 | |
| S1 | 1 | ENG2-03 |
| S2 | 6 | ENG2-01, ENG2-02, ENG2-04, ENG2-05, ENG2-06, ENG2-07 |
| S3 | 5 | ENG2-08, ENG2-09, ENG2-10, ENG2-11, ENG2-12 |

## The ten findings to fix first

1. ENG2-03: a case-only footprint rename or save-as deletes the library file on macOS (S1).
2. ENG2-07: fab preflight passes boards whose zones, copper graphics or silkscreen break the house minimums (S2).
3. ENG2-01: seven commands read `.kicad_dru` from disk and ignore the in-memory `drc_rules.set` (S2).
4. ENG2-04: a case-only design block rename with `overwrite` deletes the block (S2).
5. ENG2-06: `symbol.lib_item_paste` puts items on a unit that does not exist (S2).
6. ENG2-02: zone `hatch_width` and `hatch_gap` are validated on a clamped value and stored truncated (S2).
7. ENG2-05: `table.add` builds millions of cells from one wrong unit (S2).
8. ENG2-12: session `vcs.*` rewrites are overwritten by the next save (S3, suspected).
9. ENG2-08: stackup presets fail the house thickness check (S3).
10. ENG2-10: panel drill sizes overflow `i32` (S3).

## Not covered

Read in full or near full with no finding: `fab/bundle.rs`, `fab/preflight.rs`, `fab/rotations.rs`, `fab/house.rs`, `fab/ibom/*`, `fab/stitch/*`, `core/stitch_vias.rs`, `fab/panel/{mod,build,tabs,features}.rs`, `parts/{import,easyeda,footprint,symbol,check,jlc}.rs`, `parts/create/*`, `core/circuit.rs`, `core/circuit_routing.rs`, `core/design_block.rs` (except ENG2-04), `core/impedance_targets.rs`, `core/stackup_preset.rs`, `ax/review/{mod,pins}.rs`, `ax/diff.rs`, `crates/ax/src/cli/export3d.rs`, `render/src/export/{gltf,mod,board_mesh,mesh,sanitize}.rs`, `core/sch_sheet.rs`, `core/pcb_zone_edit.rs`, `pcb_zone_damage.rs`, `vcs/review.rs`, `core/compare.rs`.

Read only in part: `core/pcb_generators.rs` (first 200 lines), `core/pcb_multichannel.rs` (second half), `core/sch_create.rs`, `core/sch_clipboard.rs`, `core/sch_annotate.rs` (lines 100 to 420), `core/footprint_edit/library.rs` (150 to 470), `core/vcs.rs`, `fab/panel/rules.rs`.

Not read: `core/sch_wire` (second half), `sch_bus`, `sch_drag`, `pcb_teardrops`, `pcb_cleanup_tracks`, `pcb_multichannel_{copy,generate,areas}`, `pcb_clipboard`, `core/sync.rs` (no file at that path), `fab/panel/{outline,check}.rs`, `parts/{klc,model,step_marks,stock,pin_types}.rs`, `parts/datasheet/*`, `render/src/export/{pcb3d,components,textures,raster}.rs`, and the drag, place and symbol-edit commands other than the ones named above. The fab output formats were judged from the code that builds them; no file was produced and compared with a fab house's reader.
