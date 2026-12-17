# Argument units no longer come from help text

`ax/units.rs` `measure(operation, arg)` now decides an argument's unit from the operation name, the argument name and the argument kind. It reads no description. Nothing has been built or run in Rust. The proof below is pending.

## Cause

`measure` searched the argument and command descriptions for words such as `in millimetres`, `schematic unit` and `nanometre`. A wording edit could change what a number meant. In snapshot `4bfcc9757`, "Height in mm of a User paper" no longer matched, so an agent's nanometres reached `schematic.set_page_settings` unconverted.

## Comparison with 1220a9cf9

A Python port of the old `measure` classified all 2,728 arguments of the 667 registered operations at each revision. `measure` itself is the same at both revisions, so every difference comes from help text.

| Argument | 1220a9cf9 | 4bfcc9757 | Before this change | Now |
| --- | --- | --- | --- | --- |
| `schematic.set_page_settings` `width`, `height` | Mm | Raw | Mm | Mm |
| `table.edit` `border_width`, `separators_width` | Nm | Nm | Sch | Sch (the 100 nm fix, kept) |
| `board.set_footprint_models` `models` | Raw | Mm | Mm | Raw |
| `footprint.set_properties` `models` | Mm | Mm | Mm | Raw (differs from 1220a9cf9 on purpose) |

Every other argument has its 1220a9cf9 unit: 453 `Nm`, 8 `Sch`, 16 `Mm`, the rest `Raw`.

The two `models` rows are lists of objects, so no number in them was converted. As `Mm`, the agent reference typed them `nm` and rewrote "offset is in millimetres" to "in nanometres", while the handler reads millimetres. As `Raw` they are `json` and keep the sentence. One other change: a `models` value sent as a string now reaches the handler instead of failing in `ax` with "is not a length".

## The rule

| Argument | Unit |
| --- | --- |
| `Point`, `Points`, `Box`, `Anchor`, `Anchors`, `Length` | `Nm` |
| `Integer` | `Nm` when the name holds a length word and no count word, or is `x` or `y` |
| `Integer` exceptions | `offset` on four listing queries is `Raw`; `trapezoid_delta`, `pin_text_position` and `lib_pin.repeat` `step` are `Nm` |
| Listed in `stored_in_schematic_units` | `Sch` |
| `Number`, `Json` listed in `stored_in_millimetres` | `Mm` |
| Everything else | `Raw` |

## Edits

| File in `crates/engine/src/ax` | Edit |
| --- | --- |
| `units.rs` | New rule; `says_sch`, `says_nm` and `enumerated` removed; two new tests |
| `unit_baseline.txt` | New: the unit of each non-`Raw` argument, one `unit operation args...` line per group |
| `edit.rs` | Callers pass the operation name; `schematic_side` removed (no caller left) |
| `reference.rs`, `reference/invocation.rs` | Callers updated; unused parameters, field and import removed |
| `tests.rs` | Two loops call `measure(name, arg)`; assertions unchanged |

No description was edited.

`unit_baseline.txt` was generated from the 1220a9cf9 classification plus the `table.edit` and `models` rows above, not from the new Rust.

## Checked here

- A Python script read the word lists and match patterns out of the new `units.rs` and evaluated them over the current registry: 477 non-`Raw` arguments, the same set as the baseline, and no listed name that is missing from the registry. It is a copy of the rule, not the Rust code. It caught three wrong lengths in a first draft.
- The same script, with one line broken at a time, reported drift for `table.edit`, the page height, the `models` list, the `offset` exception, the word `skew`, `trapezoid_delta` and `schematic.connection_at`.
- `rustfmt` parses the edited files.

## Limits

- A new argument gets no unit from its help text. A new `Point` or `Length` defaults to `Nm`, and the baseline test fails until someone records it. A new argument stored in schematic units must be added to `stored_in_schematic_units`, or it is converted as nanometres, 100 times too wide.
- A new `Number` or `Json` argument in millimetres defaults to `Raw`, and the baseline test does not flag it. An agent's nanometres would arrive as millimetres. Add it to `stored_in_millimetres` with the operation.
- A new `Integer` length whose name has no length word defaults to `Raw` and is not flagged either. A value with a unit is then refused as "a number, not a length".
- The agent reference still rewrites help text for display (`in_units`, and `in millimetres` to `in nanometres` for `Mm`). If such a phrase is reworded, conversion stays right but the printed unit can be wrong.
- The app palette (`shell/palette/form.rs` `is_length`) still reads `nanometre` from help text. It is not an agent path and is unchanged.
- The App Table Properties defect recorded in `width.md` is unchanged.
- The mutation table in `width.md` that edits `sch_table_edit.rs` descriptions no longer applies: those edits now change no unit.

## Windows proof

1. `cargo check --workspace --all-targets`: no new warning.
2. `cargo te`. Watch these:
   - `every_registered_argument_keeps_its_unit_whatever_its_help_says`
   - `a_model_list_keeps_millimetre_offsets_in_the_agent_reference`
   - `lengths_are_told_from_counts`
   - `every_argument_measured_in_schematic_units_takes_nanometres`
   - `every_argument_stored_in_millimetres_takes_nanometres`
   - `a_table_line_width_from_an_agent_is_not_stored_a_hundred_times_too_wide`
   - the reference and search tests, and `crates/cli/tests/help.rs`
3. `cargo xtask comments`, `dead-pub`, `file-size`, `test-bar`.
4. Break one line, see the failure, restore it:

| Mutation in `units.rs` | Expected failure |
| --- | --- |
| Remove `"height"` from the `set_page_settings` arm | Baseline test and the millimetre test |
| Remove the `table.edit` arm | Baseline test, the schematic-unit test, the table width test |
| Add `("board.set_footprint_models", "models")` to `stored_in_millimetres` | Both new tests |
| Remove the `offset` exception | Baseline test (`items offset Nm`) |
| In `measure`, return `Nm` when `arg.description` contains `nanomet`, ahead of the `match` | Baseline test, at the empty-description assertion or in the drift list |
