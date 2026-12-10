# S4a argument layer and coordinate range

Branch t3/S4a. Package: docs/plans/2026-12-09-release/S4a-argument-layer-and-coordinate-range.md.

## Anchors (found by name at 737c7623b)

All named anchors exist. Line numbers still match the package at every checked site:
args.rs Args/int/opt_int/point/opt_point/parse_value/schema, design.rs offset,
pcb_item.rs move_item, commands.rs item_move, pcb_array.rs options/transform/
transform_item/arrange/create_array, sch_place.rs col_count/row_count,
sch_create.rs to_iu, pcb_create.rs coordinate, pcb_draw.rs checked_point,
pcb_select.rs item_bbox, pcb_pack.rs packed_target, engine_apply.rs apply_typed.

## Decisions recorded here (package leaves these open or AGENTS.md forbids the alternative)

- COORD_LIMIT sentence: AGENTS.md forbids comments in Rust code, so the constant in
  geom/mod.rs carries no sentence. The sentence stands here: COORD_LIMIT is KiCad's
  working limit for board geometry, 1_073_741_823 internal units (about 1.07 m).
- translate rule, per axis and side: refuse when the moved box passes
  [-COORD_LIMIT, COORD_LIMIT] on that side and the move takes it further out than it
  was (or it was inside). An item already beyond the limit can move back or sideways,
  never further out. This is the reading that satisfies both step 2 and the Proof
  case (via at 1_500_000_000 already past the limit, dx 1_000_000_000 refused).
- pcb_create.rs coordinate() unchanged: its error names "at" fixed, so Args checks
  do not reuse it. The Shares note allows touching that line only; no edit needed.
- Extra file beyond Owns: sch_clipboard.rs paste-at placement gets the same
  translate swap (one site, same pattern as pcb_clipboard paste).
- Docs sentence (step 7): docs/ax holds no argument tables (bench files only), so
  the sentence goes where the unit rule is written for command users. Found at
  implementation time; recorded in done/S4a.md.

## Step 2 classification of move_by( / move_item( hits in crates/engine/src/core

Argument-driven, changed to Commit::translate or a check_extremes pre-check:
- commands.rs item_move main loop and pads branch
- pcb_edit.rs item_move_exact moves; item_duplicate (pre-check on the original)
- pcb_clipboard.rs paste at a point (pre-check on clones, then add)
- pcb_pack.rs pack_footprints final move
- pcb_position_relative.rs translate()
- pcb_align.rs move_item() group branch and pad branch
- pcb_array.rs transform_item move
- pcb_multichannel_copy.rs: internal placement from existing footprint positions
  (disp comes from design positions, not JSON arguments); clones placed by
  rotation about the origin then disp. Left unchanged, classified internal.
  Recorded here so the lead can overrule.
- sch_move_to_sheet.rs selection() first move (dx/dy arguments, clones;
  pre-checked with Work::bbox extremes)
- sch_clipboard.rs paste placement move (at argument; extra file, see above)

Left unchanged, internal (delta from design geometry, editor frames, import,
router or scratch buffers; no user JSON delta reaches them):
- sch_drag/* (mouse-driven, package says leave)
- sch_item.rs, design/types.rs Item::move_by, pcb_item.rs move_item definitions
- pcb_swap.rs place/swap moves (positions from existing items)
- pcb_property.rs delta(old) (item.set value is Json; inspector sweep is S4b)
- pcb_create.rs move_near move_by (shared with S4c, its callers)
- design_block/pcb.rs import placement; circuit.rs copy placement
- sync/*, sch_import.rs, sch_import_graphics.rs, pcb_import_graphics.rs imports
- inspection.rs, engine_route.rs, ar_autoplacer.rs, pcb_place_near.rs scratch moves
- pcb_route.rs MoveFootprint (router result applied internally)
- footprint_edit/* editor-frame conversions; symbol_edit/* library editor
- sch_edit.rs Work::move_by (align/rotate helpers over existing items)
- sch_symbol.rs, sch_swap.rs, sch_repeat.rs, sch_field_items.rs, pcb_footprint_children.rs
  (relative field/text moves inside a parent; parents move through translate)
- commands.rs item_move fields and texts branches (relative moves inside the
  parent symbol/footprint; not in the package site list)
- pcb_zone_tools.rs test helper move; pcb_tests.rs test helpers

## Timing

- 10,000-place grid array of one footprint (defaults, reannotate on), seat-eng
  2026-12-10: test binary started 01:02:03 and still ran at full CPU at 01:20
  (about 18 minutes, unfinished). Killed on the lead's instruction after verifying
  pid 79040 was kelvin_engine (taskkill /PID 79040 /F /T, cargo pid 75944); seat
  released. The renumbering in the array path
  (`reannotate_duplicates`, pcb_array.rs) rebuilds the used-reference list over
  all board footprints for every copy and linear-searches it for each reference
  increment, so a default 10,000-place array is super-linear and did not finish.
  That code is unchanged by this package. Per the lead, the cap is taken from the
  package (10,000 places, 100,000 items) and 10,000 items were not timed again.
  Neighbours in the same run passed: 13 ok lines (sch_place suite,
  lengths_are_told_from_counts, grid/circular/naming geometry cases).

## Runs

- Before-fix reproductions and after-fix named tests: quoted in done/S4a.md.
