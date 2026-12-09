# Audit: engine editing commands (prefix ENGE)

Worktree `/Users/hridyaagrawal/Honey/kelvin-wt/audit` (commit `98a8c364c`), directory `crates/engine/src/core/` plus `crates/engine/src/fab/` and `crates/engine/src/parts/`. Read-only audit; nothing was built or run.

Method note: most `pcb_*` / `sch_*` command files are line-by-line ports of KiCad tools and are careful (typed `Args` parse, `hierarchy`/`refuse_locked` gates, one `Commit` per call, `Commit::revert` on error, undo through `Picker` stack, `BTreeMap`/`BTreeSet` for ordered output). The defects below sit where Kelvin adds its own layer: argument ranges that `ArgKind::Integer`/`Point` do not bound (they hand `i64` to code that needs `i32`), the agent-facing wrappers, reads of files on disk instead of the open design, and the v0.2 helpers.

Systemic cause for ENGE-01..03: `Args::parse` (`args.rs:parse_value`) checks only that an integer is an `i64` and a number is finite. Every command must bound its own values, and many do not. `V2` addition wraps (`geom/vector2d.rs:124` `wrapping_add`), and the release profile (`Cargo.toml:58`) has overflow checks off, so an out-of-range value gives silently wrong coordinates in a release build and a panic in a debug build.

---

### ENGE-01 Create Array has no size limit and overflows its own arithmetic
- Severity: S1
- Confidence: confirmed
- Where: `crates/engine/src/core/pcb_array.rs:281` `options` (count/nx/ny checks), `:127` `ArrayOptions::transform`, `:162` `item_pos_relative_to_item0`, `:346` `create_array`
- Trigger: `board_item.create_array {"ids":[<footprint>], "kind":"circular", "centre":[0,0], "count":2000000000}` or `{"nx":40000,"ny":40000}`; or a grid with `{"nx":5000,"dx":1000000000}`.
- What happens: `count`, `nx`, `ny` only have to be `>= 1` and fit `i32` (`nx*ny` fits `i32` too, so 40000x40000 passes). `create_array` then loops `for pt_n in (0..array_size).rev()` and adds a deep copy of every selected item per place inside one commit: memory grows without bound and the engine thread hangs (the agent server and the app share the engine). A typo of one extra zero is enough. Separately, `transform` computes `(nx - 1) * delta.x + (ny - 1) * offset.x` and `x * delta.x + y * offset.x` in `i32`: any product above 2.1e9 nm (2.1 m) panics in a debug build (the panic is rethrown by `run_with` via `resume_unwind`, which takes the session down) and wraps in a release build, putting copies at nonsense coordinates while the command reports success.
- Cause: `nx.checked_mul(ny).ok_or_else(|| ... "the array is too large")?;` is the only bound; there is no cap on `array_size()` and the position arithmetic is plain `i32` (`let extent_x = (nx - 1) * delta.x + (ny - 1) * offset.x;`).
- Fix: S. Reject `array_size() > 10_000` (KiCad's dialog uses small numbers; pick one documented cap) with a `CommandError::argument`, and compute positions in `i64` and refuse when a place leaves `i32` (reuse the `coordinate()`-style check from `pcb_create.rs`).
- Check: apply the three triggers on a one-footprint board; today they hang/panic/produce wrapped coordinates, after the fix they return an argument error and the board and undo depth are unchanged.

### ENGE-02 Offsets that leave the board coordinate range wrap silently (move exactly, duplicate, array, pack, paste at)
- Severity: S2
- Confidence: confirmed
- Where: `crates/engine/src/core/design.rs:674` `Design::offset` (bounds the offset only, not the result); consumers `pcb_edit.rs:item_move_exact`, `pcb_edit.rs:item_duplicate`, `pcb_pack.rs:pack_footprints`, `pcb_clipboard.rs:paste`; `pcb_item.rs:144` `move_item` (`pos += delta`); `geom/vector2d.rs:122` (`wrapping_add`)
- Trigger: `board_item.move_exact {"ids":[<via at x=1.5e9>], "dx":1000000000}`; `board_item.duplicate` with the same `dx`.
- What happens: `offset()` accepts any `i64` that divides into an `i32`; the sum `x + dx` is then done with `wrapping_add`, so the item lands at a large negative coordinate (about -1.79e9 nm) instead of being refused. No error, one undo step, board extents become huge, `board_edges_bbox`, zone fills and the renderer then work on a 4 m board. KiCad has no check either (kicad-parity), but KiCad's UI cannot type such numbers; the agent API can.
- Cause: `i32::try_from(value / unit)` is the only check in `offset`; `V2 + V2` is `wrapping_add`.
- Fix: S. Add a checked translate used by `move_item` callers that refuse when the result of any point leaves `+-i32::MAX/2` (KiCad's own working limit is `INT_MAX/2`, see `packed_target` in `pcb_pack.rs:78` which already uses it), returning `CommandError::argument`.
- Check: the trigger above must fail with an error and leave the item where it was.

### ENGE-03 Several integer arguments are cast to `i32` with `as` and wrap
- Severity: S3
- Confidence: confirmed
- Where: `pcb_track_via_properties.rs:146` `set_via` (`args.opt_int("diameter").map(|nm| nm as i32)`); `pcb_global_tracks.rs:126`; `pcb_autoroute.rs:130`; `pcb_courtyard_conflicts.rs:219`; `pcb_search.rs:246`; `sch_move_to_sheet.rs:201` `sheet_drop_target`; `sch_net_navigator.rs:275-276`; `pcb_pad_primitives.rs:19,76`; `pcb_zone_edit.rs:183-209`
- Trigger: `via.set_properties {"selection":[<via>], "diameter":4294967297}` (also any `*_width`, `at`, `origin`, `offset`, `slop` argument above 2^31).
- What happens: `4294967297 as i32 == 1`, so the via gets a 1 nm diameter and the command reports success. The same cast turns an `at` point of 5e9 into 705032704. Compare `pcb_create.rs:coordinate()` and `pcb_draw::checked_point`, which refuse correctly: the checked helpers exist but are not used here.
- Cause: `as i32` on an `i64` argument.
- Fix: S, mechanical. Replace each cast with `i32::try_from(..).map_err(|_| CommandError::argument(name, ..))` (a shared `Args::opt_length(name) -> Result<Option<i32>>` would remove the whole class).
- Check: each call with a value of 2^32+1 must return an argument error.

### ENGE-04 `board.place_footprints` applies a stale autoplacer result without checking the board
- Severity: S2
- Confidence: likely (engine side read in full; the app side shows no edit lock while the job runs)
- Where: `crates/engine/src/core/pcb_autoplace.rs:177` `place_footprints` and `:154` `move_placed`; app caller `crates/app/src/shell/autoplace.rs:41` `autoplace` / `:115` `finish_autoplace`
- Trigger: start Place Selected Footprints on a big board (the job runs on a thread over a copy of the board), and while it runs move, lock or delete one of the chosen footprints, or undo.
- What happens: `autoplace_run.is_some()` blocks only a second autoplace (`palette/enable.rs:43`); other edits stay enabled. When the job ends, the app sends absolute positions. `move_placed` moves every id to the copy's position: a footprint the user moved or locked meanwhile is overwritten; a deleted one makes `commit.modify` return `UnknownItem`, which reverts the whole result and the user sees an error after a long run. `place_footprints` also does not check that an id is a footprint (an id of a track is accepted: `commit.modify` runs the closure, the `if let` does nothing, and the id is still listed in `"placed"`), and does not refuse locked footprints, whereas `board.autoplace_selected` removes them.
- Cause: `move_placed` trusts its input: `commit.modify(DocId::Board, placement.footprint, |item| { if let Item::Board(BoardItem::Footprint(footprint)) = item { ... } })`.
- Fix: M. Zone fill already does this right: `keep_filled_zones` in `crates/app/src/shell/zone_fill.rs` hands the result over with the `Stamp` of the board it started from and refuses when the board changed (`hand_over_filled_board(filled, of)`). Do the same for autoplace: carry the `Stamp` in `AutoplaceJob`, refuse in `place_footprints` when it differs, and verify kind and lock state per entry.
- Check: start a job in a test with a hook that pauses, move a footprint, release; the result must be refused with a clear message and the moved footprint must stay.

### ENGE-05 Placement near a target reads the design rules file from disk, not the open design
- Severity: S2
- Confidence: confirmed
- Where: `crates/engine/src/core/pcb_place_near.rs:390` `spot` (lines `let rules = design.file(DocId::Board).with_extension("kicad_dru"); let (drc, _) = DrcEngine::new(&expr, rules.is_file().then_some(rules.as_path()));`); caller `pcb_create.rs:move_near`
- Trigger: `drc_rules.set` with a new clearance rule (not saved yet), then `board.place_footprint {"near":"U2", ...}`.
- What happens: the spot search uses the old saved rules (or none), while DRC (`checks.rs:DrcInput::sharing` uses `design.drc_rules`) uses the new text. The footprint is placed at a spot that the very next `drc.markers` reports as a clearance or courtyard violation. After a save the result differs, so the behaviour depends on whether the file was saved.
- Cause: `DrcEngine::new(expr, path)` reads a file; every other caller uses `DrcEngine::with_rules_text(&expr, design.drc_rules.as_deref(), &rules_file)`.
- Fix: S. Use `with_rules_text` with `design.drc_rules` and the rules file name, as `checks.rs:DrcInput::run` does.
- Check: board with an unsaved `drc_rules.set` that forbids 5 mm courtyard clearance; the placed spot must honour it.

### ENGE-06 Parity DRC silently drops the parity check when the schematic is not beside the board under the same name
- Severity: S2
- Confidence: confirmed
- Where: `crates/engine/src/core/checks.rs:354` `DrcInput::run` (`match schematic_netlist(&path.with_extension("kicad_sch")) { Ok(..) => .., Err(_) => options.test_footprints = false }`); callers `drc_markers`, `drc_report` (`parity` argument)
- Trigger: project whose root schematic is not named like the board (`board.kicad_pcb` with `main.kicad_sch`, common after a rename), or a schematic that fails to load; call `drc.markers {"parity":true}` or `drc.report {"parity":true}`.
- What happens: `parity=true` is requested, the netlist read fails, and the code turns parity off without telling anybody. `drc_lists(..., parity)` then returns an empty parity page, which looks like "schematic and board agree". An agent or user reads that as a pass and fabricates a board that does not match its schematic.
- Cause: the `Err(_)` arm discards the error and the file name guess ignores the project's real top-level schematic (the in-memory `engine.design().schematic` has it; `test_parity_with_the_open_schematic` already uses it for the GUI path).
- Fix: S/M. Resolve the schematic path from the project/top-level, and return `CommandError::Refused("parity: cannot read <file>: <error>")` instead of dropping the test; in `drc_markers`/`drc_report` call `test_parity_with_the_open_schematic` when the design has a schematic.
- Check: rename the root schematic and call with `parity=true`: must be an error or a populated parity page, never an empty page.

### ENGE-07 `near` coordinates are millimetres when small and nanometres when large
- Severity: S3
- Confidence: confirmed
- Where: `crates/engine/src/core/pcb_place_near.rs:96` `nanometres` (`if number.abs() <= LARGEST_MM { number * 1e6 } else { number }`); argument text in `pcb_create.rs` `PLACE_FOOTPRINT`
- Trigger: `board.place_footprint {"footprint":"R_0402:R","near":[12000, 8000]}` (an agent that uses nm like every other argument of the same command, `at` is nm).
- What happens: 8000 is read as 8000 mm, 12000 as nm (0.012 mm): the footprint lands about 8 m from the target and the search fails with "no free spot" or is placed in nonsense space. In the same command `at` is nanometres and `near` is millimetres, with a magic threshold between them.
- Cause: `Value::Number(number) => number.as_f64().map(|number| if number.abs() <= LARGEST_MM { number * 1e6 } else { number })`.
- Fix: S. Make `near` points always millimetres (reject numbers above 1000 mm with an error naming the unit) or always nanometres like `at`.
- Check: `near:[50000000, 30000000]` must be an error or the same spot as `[50, 30]`.

### ENGE-08 `drc.exclude`/`erc.exclude` store any text after the key; marker keys are not checked against a violation
- Severity: S3
- Confidence: confirmed
- Where: `crates/engine/src/core/checks.rs:750` `erc_marker` (`marker.split('|').next()` then `ErcCode::from_key`), `:745` `drc_marker`, `:792` `erc_exclude`
- Trigger: `erc.exclude {"marker":"pin_not_connected|garbage"}`.
- What happens: the string is written into `erc.erc_exclusions` of the `.kicad_pro` file and survives forever; KiCad shows an exclusion that matches nothing, and a later typo in a real key silently excludes nothing while the call says success.
- Cause: only the prefix is validated.
- Fix: S. Accept only keys that the current run lists (`erc.markers`), or parse the full key like `Violation::deserialize` does for DRC.
- Check: the trigger returns an argument error and the project file is not marked modified.

---

### ENGE-09 Move Exactly, circular arrays and Position Relative refuse a single straight track
- Severity: S1
- Confidence: confirmed
- Where: `crates/engine/src/core/pcb_swap.rs:40` `position` (arm `BoardRef::Track(BoardTrack::Track(track)) => track.mid.map(|mid| calc_arc_center(track.start, mid, track.end))`); callers `pcb_edit.rs:484` `item_move_exact`, `pcb_array.rs:184,192` `transform_item`, `pcb_array.rs:337` `arrange`, `pcb_position_relative.rs` (`position` import)
- Trigger: `board_item.move_exact {"ids":["<id of a straight segment>"], "dx":1000000}` (one id means the default anchor `item`); or `board_item.create_array {"kind":"circular","centre":[..],"ids":["<straight segment>"]}`; or `board_item.position_relative` with `reference_item` a straight segment.
- What happens: the call fails with `the position of segment <id> is not ported`. The move exactly never needed a rotation point here (`angle` is 0) yet the code asks for it. `position()` was written for Swap, where straight tracks are filtered out first (`swap` does `ids.retain(... track.mid.is_none())`), and returns `None` for them. The other callers share it and inherit the hole. KiCad's `PCB_TRACK::GetPosition()` is the start point. The existing test `move_exact_moves_then_turns_about_the_anchor` uses `gr_line` shapes, not tracks, so nothing covers this.
- Cause: in `item_move_exact`: `let centre = if anchor == "item" { position(commit.design(), id)? } else { centre };` is evaluated for every item whether or not `angle` is 0; `position` returns `None` for a non-arc track.
- Fix: S. Make `position` return `track.start` for a straight segment (Swap already excludes them) or, in `item_move_exact`, compute `centre` only when `angle != 0`, and use `pcb_item::position` there.
- Check: engine test with one `segment`: `board_item.move_exact {"dx":1000000}` must move it by 1 mm; `create_array` circular with a segment must give the copies; both fail today.

### ENGE-10 Align, Distribute and Move Exactly refuse any selection that holds a reference image or a tuning pattern
- Severity: S2
- Confidence: confirmed
- Where: `crates/engine/src/core/pcb_select.rs:578` `item_bbox` (`BoardRef::Generator(_) => None`), `crates/engine/src/pcb/item_bbox.rs:101` `drawing_bbox` (`Drawing::ReferenceImage(_) => return None`), `pcb_select.rs:group_bbox` (None when one member has none); users: `pcb_align.rs:100` `bounding_box`, `pcb_edit.rs:458` `selection_center`, `pcb_pack.rs:220`
- Trigger: select a footprint and a reference image (or a meander tuning pattern, or a group that contains one) and run `board_item.align`, `board_item.distribute`, or `board_item.move_exact` with several items (default anchor `selection_center`).
- What happens: the whole command fails with `the box of image <id> is not ported` / `the box of generated <id> is not ported`; nothing moves. KiCad aligns and moves these items. A board with a routed length-tuned pair is the common case: select the pair and its footprints and Move Exactly stops working.
- Cause: the bounding box is not ported for these two item kinds and the commands turn `None` into a hard refusal for the whole selection.
- Fix: M. Port the two boxes (reference image: position and scaled bitmap size; tuning pattern: bbox of its member tracks, which `group_bbox` can already do through `members`), or skip box-less items and say so in the output.
- Check: add a reference image to the test board and run the three commands with it in the selection; they must succeed.

### ENGE-11 `item.move` moves a pad twice when its id is listed twice; `item.delete` of a pad does nothing and succeeds
- Severity: S3
- Confidence: confirmed
- Where: `crates/engine/src/core/commands.rs:766` `item_move` (`let (pads, others) = ids.iter().partition(...)` and `for pad in pads { ... move_pad ... }`), `commands.rs:750` `item_delete` (`pcb_footprint_children::split(commit, &board_ids, false)` drops a pad id when free pads are off)
- Trigger: `item.move {"ids":["<pad>","<pad>"],"dx":100000}` (with free pads allowed); `item.delete {"ids":["<pad>"]}` without free pads.
- What happens: the pad list is not de-duplicated (`expand_groups` de-duplicates the other items, the pad loop does not), so the pad moves 0.2 mm. `item.delete` of a pad returns success with an empty change set and no message, so an agent believes it deleted the pad.
- Cause: missing de-duplication; `split` returns `continue` for a pad with `pads_stand_for_footprint == false` and the caller does not report it.
- Fix: S. De-duplicate `pads`; make `item.delete` return `CommandError::Refused("pad X is not deleted without free pads; ...")` as `board_item.delete` does.
- Check: the two triggers.

### ENGE-12 Label increment skips numbers above i32 (KiCad does not); `item.repeat` then leaves two identical labels
- Severity: S3
- Confidence: confirmed
- Where: `crates/engine/src/core/sch_repeat.rs:63` `increment_string` (`digits.parse::<i32>().ok()?.wrapping_add(increment as i32)`), used by `repeat_item`
- Trigger: repeat a label `ADDR3000000000` with `item.repeat`.
- What happens: `parse::<i32>` fails, `increment_string` returns `None`, the copy keeps the text `ADDR3000000000`. Two local labels with one text are one net, so the repeat shorts the copy onto the original silently. KiCad (`common/increment.cpp`, `digits.ToLong`) uses a 64-bit `long` on Linux and macOS and increments it. The `increment as i32` cast also wraps for large `increment`.
- Cause: `i32` instead of `i64`.
- Fix: S. Parse as `i64`, `checked_add`, return `None` only on a negative result or overflow, and refuse the command when a label could not be incremented.
- Check: unit test `increment_string("ADDR3000000000", 1) == Some("ADDR3000000001")`.

### ENGE-13 `board.place_footprint near` with an unsaved or absent rules file and open outlines silently skips edge checks
- Severity: S3
- Confidence: likely
- Where: `crates/engine/src/core/pcb_place_near.rs:428` (`closed: closed && outline.outline_count() > 0`), `fits` (edge test only `if self.closed`)
- Trigger: `board.place_footprint` with `near` on a board whose Edge.Cuts is not a closed loop (a gap of 1 nm).
- What happens: the tool description says "inside the board outline"; with an open outline it silently places anywhere including outside, and nothing in the output says the edge test was skipped.
- Cause: the open-outline case turns the whole edge rule off with no report.
- Fix: S. Add `"outline_closed": false` / a warning string to the `commit.output` of `move_near`, or refuse like `fab::stitch` does (`"the board outline is not closed"`).
- Check: board with an open outline: the output must say the edge was not checked.

### ENGE-14 A polygon, zone or rule area whose corners are collinear or repeated is accepted as a 1 or 2 point outline
- Severity: S2
- Confidence: likely (command path read; the behaviour of the zone filler on a 2-point outline was not traced)
- Where: `crates/engine/src/core/pcb_zone_create.rs:52` `outline` (shared by `board.add_polygon`, `board.add_zone`, `board.add_rule_area`)
- Trigger: `board.add_zone {"layer":"F.Cu","points":[[0,0],[1000000,0],[2000000,0]]}` (three collinear corners), or three corners of which two are equal.
- What happens: the count check `points.len() < 3` runs on the input, before `chain.simplify(1)`. Simplify drops the collinear and repeated corners, so the stored `LineChain` has 2 (or 1) points; the command succeeds, adds a zero-area copper zone (and, for a zone, takes the next free priority), and the description's promise "Fewer than three corners ... are refused" is false. Such a zone shows nothing, cannot fill, and clutters the zone manager; a later fill or DRC runs polygon code on a degenerate outline.
- Cause: the check is on the raw input: `if points.len() < 3 { return Err(...) }` precedes `chain.simplify(1)`; after simplification only `chain.point_count() >= 3` guards the optional extra `remove_one(0)`.
- Fix: S. After the simplify and `remove_one` step, refuse when `chain.point_count() < 3` (and, as KiCad's zone tool does, when the area is zero).
- Check: the trigger must be refused and add no item; add a test for repeated corners.

### ENGE-15 `board.add_zone` ignores `settings` that is not an object and still reports success
- Severity: S3
- Confidence: confirmed
- Where: `crates/engine/src/core/pcb_zone_create.rs:257` `place_zone` (`let Some(Value::Object(settings)) = args.opt_json("settings") else { return Ok(()) };`)
- Trigger: `board.add_zone {"layer":"F.Cu","points":[...],"settings":"{\"clearance\": 300000}"}` (an agent passing the JSON as a string, which happens often), or an array.
- What happens: the zone is added with the default settings and the call succeeds; the requested clearance, pad connection, net and so on are lost with no message. `edit_zones` is only called for an object.
- Cause: the `let ... else { return Ok(()) }` accepts every other JSON type as "no settings".
- Fix: S. Return `CommandError::argument("settings", "an object is expected")` unless the value is null or an object.
- Check: the trigger returns an argument error and nothing is added.

---

## Counts by severity

| Severity | Count |
| --- | --- |
| S0 | 0 |
| S1 | 2 (ENGE-01, ENGE-09) |
| S2 | 6 (ENGE-02, ENGE-04, ENGE-05, ENGE-06, ENGE-10, ENGE-14) |
| S3 | 7 (ENGE-03, ENGE-07, ENGE-08, ENGE-11, ENGE-12, ENGE-13, ENGE-15) |

## The ten findings to fix first

1. ENGE-09 move exactly / circular array / position relative refuse a straight track (daily use, one-line fix).
2. ENGE-01 Create Array without a size limit: hang, memory, panic.
3. ENGE-06 parity DRC silently turns itself off.
4. ENGE-04 autoplace result applied to a changed board (and not locked/kind-checked).
5. ENGE-10 align/distribute/move exact refuse reference images and tuning patterns.
6. ENGE-05 place near reads the rules file from disk instead of the open design.
7. ENGE-02 moves past the coordinate range wrap silently.
8. ENGE-03 `as i32` casts of agent integers (one shared helper fixes all).
9. ENGE-07 `near` unit heuristic.
10. ENGE-14 degenerate zones and polygons accepted (then ENGE-11, ENGE-15).

## Not covered

Read in full or in the parts that matter: `pcb_delete`, `pcb_create`, `pcb_edit`, `pcb_array`, `pcb_align` (command part), `pcb_pack`, `pcb_unroute`, `pcb_repair`, `pcb_clipboard`, `pcb_footprint_children`, `pcb_place_near`, `pcb_autoplace`, `pcb_carry`, `pcb_multichannel_sheet`, `pcb_swap` (position/swap), `pcb_zone_tools` (merge), `pcb_track_via_properties`, `pcb_property` (set path), `stitch_vias`, `stackup_preset`, `checks.rs`, `drc_rules.rs`, `rule_state.rs`, `inspection.rs`, `queries.rs`, `parts_library.rs`, `library.rs`, `args.rs`, `commit.rs` (remove/pickers), `engine_apply.rs` (transaction), `commands.rs` (`item.add/delete/move/replace/set`, `merge_filled`), `sch_delete`, `sch_repeat`, `sch_move_to_sheet`, `sch_netclass_assign`, `sch_annotate` (arguments), `sch_wire` (cleanup scope), `sch_sheet` (header), `fab/assembly.rs`, `fab/bundle.rs`, `fab/checks.rs` (`board_checks`), `fab/stitch/{mod,candidates}.rs`, `fab/mod.rs`, `parts/{mod,library,fetch}.rs`, `parts/import.rs` (first half).

Skipped or only skimmed (no finding does not mean clean):
- pcb: `pcb_group` (only `remove_from_group`), `pcb_global_edit`, `pcb_global_tracks`, `pcb_global_delete`, `pcb_global_teardrops`, `pcb_teardrops`, `pcb_track`, `pcb_via`, `pcb_via_drc`, `pcb_zone_create`, `pcb_zone_edit`, `pcb_swap_nets`, `pcb_swap_layers`, `pcb_cleanup_tracks`, `pcb_cleanup_graphics`, `pcb_transform` (only refusal and unreachables), `pcb_multichannel`, `pcb_multichannel_copy`, `pcb_multichannel_generate`, `pcb_multichannel_areas`, `ar_autoplacer`, `ar_matrix`, `pcb_netclass*`, `pcb_properties`, `pcb_search`, `pcb_text`, `pcb_draw`, `pcb_corner`, `pcb_modify_lines`, `pcb_generators`, `pcb_select*`, `pcb_snap`, `pcb_table_*`.
- sch: `sch_create` (1094 lines), `sch_drag`, `sch_edit`, `sch_wire` (second half), `sch_place`, `sch_label*`, `sch_clipboard`, `sch_symbol*`, `sch_fields*`, `sch_swap*`, `sch_bus*`, `sch_search`, `sch_global_edit`, `sch_properties`, `sch_back_annotate*`, `sch_import`, `sch_cvpcb`, `sch_find`.
- `footprint_edit.rs`, `symbol_edit.rs`, `pcb_search.rs`.
- `fab/`: `house.rs`, `house_rules.rs`, `preflight.rs`, `canvas.rs`, `rotations.rs`, `panel/*`, `ibom/*`, `stackup/*`, rest of `fab/stitch`. `fab/assembly.rs` was read fully; the JLC rotation/offset formulas were not checked against the JLC toolkit.
- `parts/`: `create/*`, `datasheet/*`, `easyeda.rs`, `footprint.rs`, `symbol.rs`, `klc.rs`, `jlc.rs`, `stock.rs`, `step_marks.rs`, `model.rs`, `pin_types.rs`, `check.rs`; second half of `import.rs`. File-name sanitising (`parts/mod.rs:cleaned`) and the cache write path looked correct (no path traversal found).
- The rest of the 375 files in `core/` (route, setup, sync, design_block, project_*, sim, vcs, variants and others) belong to other scouts or were out of the area.
