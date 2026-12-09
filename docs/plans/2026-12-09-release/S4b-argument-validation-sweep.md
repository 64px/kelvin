# S4b Argument validation sweep: no `as i32`, no silent clamp, no success for nothing

| | |
| --- | --- |
| Track | Safety of the user's work |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group S-2 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Ember 1.1: many similar, bounded edits, each with its exact check and its proof spelled out below. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group S-2 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 |
| Size | L, about 1,100 changed lines (about 60 call sites at 4 to 12 lines each, 11 specific fixes, 450 lines of tests) |
| Depends on | S4a (`ArgKind::Length`, `Args::length`, `opt_length`, `opt_v2`, `points_v2`, `COORD_LIMIT`), S4c for the files named under Shares |
| Blocks | none |
| Owns | `crates/engine/src/core/{pcb_track_via_properties,pcb_global_tracks,pcb_autoroute,pcb_search,sch_move_to_sheet,sch_net_navigator,pcb_pad_primitives,pcb_pad_properties,pcb_generators,pcb_zone_edit,pcb_zone_create,sch_annotate,sch_repeat,sch_grid}.rs`, `crates/engine/src/core/symbol_edit/{clipboard,files,draw}.rs`, `crates/engine/src/core/setup/board_rules.rs`, `crates/engine/src/sch/annotate.rs`, `crates/engine/src/fab/panel/mod.rs`, `crates/app/src/shell/inspector/value.rs`, `crates/plugins/src/prelude.js` (`inNm` and `zonesAt` only) |
| Shares | `pcb_courtyard_conflicts.rs` (line 219, the `offset` cast) with S4c, which edits the rules code in the same file: S4c lands first. `pcb_generators.rs` (`:116` rules) with S4c: S4c first. `pcb_autoroute.rs` and `pcb_route*.rs` with S4c: S4c first. |

## Outcome

- Every numeric argument of a command is either checked against its documented range or cannot wrap: a value of 4,294,967,297 is an error, not a 1 nm via.
- `zone.edit` refuses hatch and thermal values it cannot store, and every range its description names. A zone with fewer than three real corners, and a `settings` that is not an object, are errors.
- Symbol paste and SVG export refuse a unit or body style the symbol does not have; annotate, label increment, panels and the inspector refuse overflow.
- `kelvin.board.zonesAt` takes nanometres only, as documented.

## Findings covered

| Id | Sev | One line | Anchor in the live tree |
| --- | --- | --- | --- |
| ENGE-03 | S3 | Integer arguments cast with `as i32` wrap | `pcb_track_via_properties.rs:146` `set_via`, `pcb_global_tracks.rs:126`, `pcb_autoroute.rs:130`, `pcb_courtyard_conflicts.rs:219`, `pcb_search.rs:246`, `sch_move_to_sheet.rs:201` `sheet_drop_target`, `sch_net_navigator.rs:275`, `:276`, `pcb_pad_primitives.rs:19`, `:76`, `pcb_zone_edit.rs:183` to `:209`; found in addition: `pcb_generators.rs` (3), `sch_grid.rs`, `setup/board_rules.rs`, `pcb_pad_properties.rs` |
| ENG2-02 | S2 | Zone edit checks a clamped hatch value and stores the unclamped cast | `pcb_zone_edit.rs:140` (check), `:183` `hatch_thickness`, `:186` `hatch_gap`, `:189` `hatch_smoothing_level`, `:209` `thermal_gap`, `:75` `within` |
| ENG2-06 | S2 | `symbol.lib_item_paste` never range-checks `unit` and `body_style` | `symbol_edit/clipboard.rs:111` `lib_item_paste` (cast at `:111`), `symbol_edit/draw.rs:303` `unit_arg`, `:474` `placement` |
| ENG2-09 | S3 | `sch.annotate` `start_number` unbounded, `+ 1` overflows | `sch_annotate.rs:278` to `:280`, `sch/annotate.rs:574`, `:583` |
| ENG2-10 | S3 | Panel `tooling_drill` and `bite_drill` unbounded, sums overflow | `fab/panel/mod.rs:188` `checked`, `:295`, `:332` `marks`, `:351` |
| ENG2-11 | S3 | `symbol.export_svg` casts `unit` and `body_style` | `symbol_edit/files.rs:312` |
| ENGE-12 | S3 | Label increment skips numbers above `i32` | `sch_repeat.rs:63` `increment_string`, caller `:121` |
| ENGE-14 | S2 | A polygon, zone or rule area with collinear or repeated corners is accepted | `pcb_zone_create.rs:52` `outline` (count check at `:54`, `simplify` at `:62`) |
| ENGE-15 | S3 | `board.add_zone` ignores a `settings` that is not an object | `pcb_zone_create.rs:257` `place_zone` |
| PANEL-16 | S3 | Integer inspector fields wrap on overflow | `crates/app/src/shell/inspector/value.rs:143` `plain` (`Int`, `OptInt`, `Uint`) |
| AX-09 | S3 | `kelvin.board.zonesAt` guesses mm or nm from the numbers | `crates/plugins/src/prelude.js:134` `inNm`, `:334` `zonesAt`, host op `host.rs:318` |

## How the code works today

After S4a lands: `Args::parse` refuses a `Point`, `Points` or `Box` component that does not fit `i32`, and `ArgKind::Length` plus `Args::length(name) -> i32` and `opt_length` exist. Before S4a, an `ArgKind::Integer` that is a length is an unchecked `i64`, and these commands do `as i32` on it. The checked helper that already exists for zones is `pcb_zone_edit.rs:75` `within(argument, value, least, most, what) -> Result<i32, CommandError>`: it uses `i32::try_from` and a range, which is the pattern to copy. The unit helper for symbols is `symbol_edit/draw.rs:303` `unit_arg(args, name, count)`, used by `placement(args, unit_count, body_style_count)` at `:474`.

## Work, in order

Rules for every step: no new abstraction beyond what S4a made; error text names the argument and the allowed range; the command must leave the design and the undo depth unchanged on error (check by reading the test result, not by reasoning). Do not add comments (AGENTS.md "Code rules").

1. **Convert the casts (ENGE-03).** For each site: change the `ArgDef` of the argument from `ArgKind::Integer` to `ArgKind::Length` where the argument is a length in nanometres, read it with `args.length(..)` or `opt_length(..)` (no `as i32`), and read points with `opt_v2`/`points_v2`. Sites and what each argument is:
   - `pcb_track_via_properties.rs:146` `diameter`: Length. Also read the neighbouring `drill`, `width` arguments of the same command; if they cast, convert them.
   - `pcb_global_tracks.rs:126` the closure `nanometres(name)`: Length for every argument it reads (`*_width`).
   - `pcb_autoroute.rs:130` `at`: it is a `Point`; use `opt_v2("at")`.
   - `pcb_courtyard_conflicts.rs:219` `offset`: `Point`, use `opt_v2("offset")`.
   - `pcb_search.rs:246` `origin`: `Point`, `opt_v2("origin")`.
   - `sch_move_to_sheet.rs:201` `x` and `y` (nanometres, divided by 100): make them `Length` and divide the `i32`; the quotient fits.
   - `sch_net_navigator.rs:275` `x`, `y` and `:276` `slop`: Length. A negative `slop` is an error.
   - `pcb_pad_primitives.rs:19` the point, `:76` the width: Length; width must be positive.
   - `pcb_generators.rs`, `sch_grid.rs`, `setup/board_rules.rs`, `pcb_pad_properties.rs`: the audit missed these; each has one `as i32` on an argument. Same treatment. Find them all with `rg -n "as i32" crates/engine/src/core | rg "args\.|opt_int|opt_point|\.int\(|\.point\("` and, because many casts span lines, also `rg -n -B3 "as i32" crates/engine/src/core/<file>` for each file named above. Record in the progress file every remaining `as i32` in `crates/engine/src/core` that touches an `Args` value, with the reason it is safe (a count already range-checked, an angle, a table index). Zero unexplained.
   - `pcb_zone_edit.rs:183` to `:209`: see step 2.

2. **Zone edit (ENG2-02).** Replace the check and the stores. Before the `for id in &ids` loop compute once, using `within` (`i32` range, then the lower bound):
   - `hatch_width`: `within("hatch_width", v, 0, i32::MAX, "The hatch width is a length from 0.")`
   - `hatch_gap`: same with name `hatch_gap`
   - `thermal_gap`: `within("thermal_gap", v, 0, i32::MAX, "The thermal gap is a length from 0.")`
   - `smoothing_level`: `within("smoothing_level", v, 0, 3, "The smoothing level is 0 to 3.")`
   - `smoothing_value` (a number): refuse outside `0.0..=1.0` with the same style of message, as the command's description says.
   Then the hatched check at `:140` uses the checked values (`hatch_width.unwrap_or(held) < minimum`) with no clamp, and the stores at `:183`, `:186`, `:189`, `:209` assign the checked values. KiCad's dialog rejects the same values (`pcbnew/zone_manager/panel_zone_properties.cpp`, `m_gridStyleThickness.Validate(minThickness, INT_MAX)`); keep the minimum rule that is there. Trap: the loop at `:134` is over zones, the values are the same for each zone; compute once.

3. **Symbol unit and body style (ENG2-06, ENG2-11).** `symbol_edit/clipboard.rs:111`: replace the two casts with `placement(args, unit_count, body_style_count)?` using the symbol's counts exactly as the neighbouring draw commands in `draw.rs` do (copy the lines that obtain `unit_count` and `body_style_count` from the edited symbol; the helper is in the same module tree, make it `pub(super)` if needed). A `unit` of 0 stays valid (all units). `symbol_edit/files.rs:312`: for the single-file SVG export, obtain the counts of the symbol being exported (the `single` branch has the staged library and `name`; read how `files.rs` loads it) and call the same helper before `run_symbol_unit_svg`; unit 0 and 9 on a one-unit symbol are errors.

4. **Annotate (ENG2-09).** `sch_annotate.rs:278`: after `i32::try_from`, refuse outside `0..=999_999` with `CommandError::argument("start_number", "the start number is 0 to 999999")` (KiCad's dialog allows a non-negative number; the upper bound keeps `start_number + 1` and the sheet-number arithmetic far from overflow). `sch/annotate.rs:574` and `:583`: use `start_number.saturating_add(1)` as a second belt. Port rule: this file is a port of `eeschema/annotation/...`; a saturating add changes no result for any value the command can now receive, so it needs no deviation entry.

5. **Panel (ENG2-10).** `fab/panel/mod.rs:188` `checked`: refuse `bite_drill` and `tooling_drill` above `mm_to_iu(10.0)` with `invalid("a drill is at most 10 mm")`, `bite_pitch` above `mm_to_iu(100.0)`, and a negative `tooling_drill`. Replace the sums at `:295` and `:332` to `:352` that add a drill to something with `saturating_add` (they cannot overflow after the bound, the saturating form is the belt). Arguments arrive in `crates/plugins/src/panel.rs` `PanelArgs` as millimetres floats: make sure a float such as `2147` mm is converted with a checked, rounded `i32` (read `mm_to_iu` and the conversion in `PanelArgs`) and the refusal text says millimetres.

6. **Label increment (ENGE-12).** `sch_repeat.rs:63`: parse the digit string as `i64`, add `increment` with `checked_add`, return `None` when the digits do not fit `i64`, when the add overflows, or when the result is negative (KiCad: `common/increment.cpp`, `digits.ToLong` and `IncrementString`; on Linux and macOS `long` is 64 bits, on Windows it is 32 bits, so Kelvin uses 64 bits everywhere and the result for a value below 2^31 is the same as KiCad's on every platform; say this in the progress file for the orchestrator). At the caller (`:121`), when `increment_string` returns `None` for a label, refuse the whole repeat with `CommandError::argument("ids", "the label X cannot be incremented")` instead of keeping the same text (two local labels with one text are one net). Check what KiCad does at the same place first (`eeschema/tools/ee_actions` `repeatDrawItem` in `sch_drawing_tools.cpp`, `SCH_EDIT_TOOL::RepeatDrawItem`): if KiCad keeps the text, the refusal is a deviation (class: loses the user's work, a silent short); list it under "For the orchestrator" and keep KiCad's behaviour until ruled.

7. **Polygon and zone outline (ENGE-14).** `pcb_zone_create.rs:52` `outline`: after the `simplify` and the `remove_one` step, `if chain.point_count() < 3 { return Err(CommandError::argument(name, "the corners make a line or a point; a polygon needs three corners that are not in one line".to_string())) }`. Also refuse a zero area (compute the shoelace area in `i64` from the final points; zero is an error). Keep the early `points.len() < 3` check. The description string of `board.add_zone`, `add_polygon`, `add_rule_area` already says fewer than three corners are refused; it becomes true. Trap: `outline` is shared by three commands and by `board.add_zone` through settings; one change, three effects, so test all three.

8. **Zone settings (ENGE-15).** `pcb_zone_create.rs:257` `place_zone`: `match args.opt_json("settings") { None | Some(Value::Null) => return Ok(()), Some(Value::Object(settings)) => settings, Some(_) => return Err(CommandError::argument("settings", "settings is a JSON object, such as {\"clearance\": 300000}; it was given as text or a list".to_string())) }`. The zone has already been added by `commit.add` above; because the command is one commit that fails as a whole, the add is rolled back (`Engine::run_with` reverts a failed batch); verify this in the test, do not assume it.

9. **Inspector integers (PANEL-16).** `crates/app/src/shell/inspector/value.rs:143` to `:146`: `Int` and `OptInt` use `i32::try_from(v).map_err(bad)`, `Uint` uses `u32::try_from(v).map_err(bad)`. `NOT_A_VALUE` is the existing message; keep it. Check other `parse::<i64>` plus `as` in the same file (`rg -n "as i32|as u32" value.rs`) and fix the same way.

10. **`zonesAt` (AX-09).** `crates/plugins/src/prelude.js:134` `inNm`: remove the millimetre guess. A point is `[x, y]` or `{x, y}`; each coordinate must be an integer (`Number.isInteger`), taken as nanometres. A non-integer throws `bad("kelvin.board.zonesAt", "12500000.5 is not a whole number of nanometres", "board coordinates are whole nanometres; write 12.5 mm as 12500000, or round")`. The unit-confusion guard: a coordinate with `0 < Math.abs(v) < 1000` also throws, with the hint "this looks like millimetres; zonesAt takes nanometres, write 50 mm as 50000000". Reason for the guard: callers written for the old guess (`[50, 30]`) would otherwise get an empty list and no error. Update the doc string of `zonesAt` in `prelude.js` and `reference.rs` to say nanometres only.

## Proof

Commands: `blaze test -p kelvin-engine core::`, `blaze test -p kelvin-app inspector`, `blaze test -p kelvin-plugins`. Tests follow AGENTS.md "Verification": a test table with one row per command is a good use of the rule "guards a contract" only if the author breaks the cast and sees the row fail. Do not write one test per row to fill a list: write one table test per kind (below).

| Finding | Reproduction before, after |
| --- | --- |
| ENGE-03 | One table test `a_length_of_two_to_the_32_plus_1_is_an_error_for_every_converted_argument` in `crates/engine/src/core/args_tests.rs` (checks logic no gate reaches): a list of `(command, args-json)` built from the sites of step 1, each with `4294967297` in the length argument (valid other arguments from a one-footprint fixture board or one-sheet schematic); every row returns `CommandError::Argument` naming that argument, and the undo depth is unchanged. Before: the via gets 1 nm, success. Break one cast back to `as i32` to see its row fail. |
| ENG2-02 | `zone_edit_refuses_hatch_and_thermal_values_it_cannot_store` (pins the bug): `hatch_width`, `hatch_gap`, `thermal_gap`, `smoothing_level` each with `4294967297`, `-1` (thermal gap) and `9` (smoothing level); the zone is unchanged. Before: stored as 1 or 0 or negative. |
| ENG2-06, ENG2-11 | `symbol_paste_and_svg_refuse_a_unit_the_symbol_does_not_have` (pins the bug): one-unit, one-style symbol; paste with `unit: 7`, `-4`, `4294967297`, and export with `unit: 9`; each an argument error naming `unit`; the saved library has no item with unit 7. |
| ENG2-09 | `annotate_refuses_a_start_number_out_of_range`: `2147483647` and `-5`: argument errors, schematic unchanged. Before: panic in a debug build, `R-2147483648` in release. |
| ENG2-10 | `a_panel_with_a_huge_drill_is_refused`: `bite_drill_mm: 2147` and `tooling_drill_mm: 2147` give the refusal text; a normal panel is byte-identical to before (compare the panel output of the existing panel tests). |
| ENGE-12 | `increment_string("ADDR3000000000", 1) == Some("ADDR3000000001")` (a value from KiCad's source semantics, hand-computed) and `item.repeat` of that label gives the next label, never a copy with the same text. |
| ENGE-14 | `a_zone_of_collinear_corners_is_refused`: `board.add_zone` with `[[0,0],[1000000,0],[2000000,0]]`, and with two equal corners among three; the same for `add_polygon` and `add_rule_area`; no item added, no priority taken. |
| ENGE-15 | `board_add_zone_with_settings_as_text_is_refused`: `settings` given as a JSON string and as an array; error, no zone added (undo depth unchanged). |
| PANEL-16 | `plain(Int, "4294967297")` is `Err` and `plain(Uint, "-1")` is `Err` (checks logic: a parse table). |
| AX-09 | `zones_at_takes_nanometres_only` in `crates/plugins/src/tests.rs` (guards a contract: the plugin API): `zonesAt([[12500000.5, 3000000]])` throws a `KelvinError` naming nm; `[[50, 30]]` throws the guard; `[[50000000, 30000000]]` answers. |

## Out of scope

- The argument layer itself and the move and array limits: S4a.
- The rules source of the router and DRC, and the `near` unit rule: S4c.
- Stale results and fab checks: S4d.

## Owner decisions

1. The unit rule: numbers in position arguments are always nanometres, a number whose absolute value is between 1 and 999 is refused as probably millimetres, millimetres are written as a string with a unit (`"12.5mm"`). Recommendation: this rule, in every command, in `near` (S4c) and in `zonesAt` (step 10). It means that a caller that passed `near: [50, 30]` meaning millimetres gets an error with the fix in its text instead of a wrong placement. Default if no answer: as written.
2. ENGE-12: if KiCad keeps the label text when it cannot increment, refusing the repeat is a deviation. Recommendation: refuse (a silent short between two labels loses the user's work). Default: keep KiCad's behaviour until the orchestrator rules, and write the case under "For the orchestrator".

## Dropped

None.
