# `table.edit` line widths on agent paths

`table.edit` `border_width` and `separators_width` now convert nanometres to schematic units on agent paths. Nothing has been built or run. The Windows proof below is pending. The app dialog has the same defect and is unchanged.

## Cause

`ax/units.rs` `measure` reads the unit of an argument from its description. Both descriptions held the word `nanometre`, so both measured as `Nm`. The handler (`stroke_of` in `core/sch_table_edit.rs`) stores the number as schematic units of 100 nm. An agent that asked for `"0.1524mm"` got 15.24 mm.

## Change

| File | Edit |
| --- | --- |
| `crates/engine/src/core/sch_table_edit.rs` | The two descriptions say `in schematic units (100 nm)`. The sentences about plain numbers and the 100 times error are gone. |
| `crates/engine/src/ax/tests.rs` | `table.edit.border_width` and `.separators_width` joined the `known` list of `every_argument_measured_in_schematic_units_takes_nanometres`. |
| `crates/engine/src/ax/tests/saved.rs` | New test `a_table_line_width_from_an_agent_is_not_stored_a_hundred_times_too_wide`. It sits here because `ax/tests.rs` is at 1,000 lines. |

`units.rs`, the handler, the raw engine units and the UI are unchanged. The agent documentation rewrites the phrase to `in nanometres` (`reference.rs` `in_units`), so agents read the same contract as for other lengths.

## Reproduction

Python copy of `measure` and the schematic branch of `length`, fed the `border_width` description before and after. This is a simulation, not the Rust code.

| Agent gives | Before: stored width | After: stored width |
| --- | --- | --- |
| `"0.1524mm"` | 15.24 mm | 0.1524 mm |
| `152400` | 15.24 mm | 0.1524 mm |
| `1524` | 0.1524 mm | refused, not a multiple of 100 nm |
| `1270050` | 127.005 mm | refused, not a multiple of 100 nm |

`rustfmt` parses the three edited files. `ax/tests.rs` is 1,000 lines.

## Behaviour that changes for callers

- On agent paths (`ax.resolve`), a plain number is now nanometres. A caller that followed the old text and passed schematic units is refused for `1524`. A multiple of 100 of at least 1000, such as `1500`, is accepted and stores a width 100 times thinner than that caller meant.
- A plain number from 1 to 999 is refused by the under-a-micrometre check, because `table.*` is not in the schematic command families.
- On raw paths (`apply_batch`, the typed `table_edit` MCP tool, saved call lists), the number is still schematic units. The raw schema now says so.

## Neighbouring lengths

A scan of every `Integer`, `Length`, `Point`, `Points`, `Box` and `Anchor` argument in the schematic, symbol, library and design block files, with its measured unit, found no other mismatch. The scan is the repo's `opus/extract_ops.py` plus a second regular expression pass for the arguments it skips. Handlers were read for the conversion:

| Group | Conversion found |
| --- | --- |
| Points and anchors | `point_iu`, `to_iu` or `resolve_anchor` |
| `dx`, `dy` | `Design::offset`, which divides by 100 on a screen or symbol library |
| Sizes, widths, offsets, `grid`, `step`, pin lengths | `to_iu` |
| `grid_current` and the other grid sizes | `GridSizes::of` |
| `lib_symbol.pin_table` rows (JSON) | divided by 100 |
| `schematic.connection_at` `at`, `slop` | already `Sch`, handler does not divide |
| `schematic_formatting.set` | already `Sch` |
| `net_classes.merge` `wire_width`, `bus_width` | `NESTED_SCHEMATIC_LENGTHS` |
| `net_classes.set` `wire_width`, `bus_width` | the handler takes nanometres |

The extractor diff before and after the edit shows two changed rows, both `Nm` to `Sch` on `table.edit`.

## Remaining limits

- **App Table Properties dialog, not fixed.** `crates/app/src/dialogs/sch/table_properties.rs` declares both widths as nanometres (`LENGTH`) and `load` passes schematic units to `fill_length`. By reading: the dialog shows a width 100 times too small, and a typed length is stored 100 times too wide. An untouched value round-trips. The fix is to multiply by 100 in `load` and divide by 100 in `args`. The existing dialog test `table_properties_of_a_schematic_table_edit_the_cell_texts_and_the_border` sets no width.
- The generic palette form no longer treats these two as lengths (`is_length` looks for `nanometre`). If that form is reachable for `table.edit`, it shows a plain schematic unit count.
- The description words changed, so the ranking tests in `ax/reference.rs` could move.

## Windows proof

1. `cargo check --workspace --all-targets`, then `cargo te`.
2. Watch `a_table_line_width_from_an_agent_is_not_stored_a_hundred_times_too_wide`, `every_argument_measured_in_schematic_units_takes_nanometres`, `lengths_are_told_from_counts`, `edit_table_sets_the_cell_texts_and_the_lines_as_the_table_properties_dialog_does` (raw `300_000` must still store as given), the reference search tests and `crates/cli/tests/help.rs`.

Mutations, none run:

| Mutation in `sch_table_edit.rs` | Expected failure |
| --- | --- |
| `border_width`: `in schematic units (100 nm)` to `in nanometres` | Both tests. The `known` list misses `table.edit.border_width`; the new test stores `152_400`. |
| The same for `separators_width` only | Both tests, on the separator. |
| `stroke_of`: store `wanted / 100` | The new test stores `15`, `25`. The raw test fails too. |
