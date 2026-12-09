# S4a Argument layer and coordinate range: one checked path for lengths, points and moves

| | |
| --- | --- |
| Track | Safety of the user's work |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group S-2 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5: it changes the engine's command core (`Args`, `Commit`, `Design::offset`) that every command and the agent surface share. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group S-2 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: orchestrator |
| Size | L, about 1,000 changed lines (args.rs 200, commit and design 200, array and table 150, move sites 150, tests 300) |
| Depends on | none |
| Blocks | S4b (needs `ArgKind::Length` and the accessors), S3c (nothing, only coordination on the typed guard) |
| Owns | `crates/engine/src/core/args.rs`, `design.rs` (`offset`), `commit.rs` (the new `translate`), `pcb_array.rs`, `sch_place.rs` (`table_add`), `pcb_item.rs` (`move_item` callers), `pcb_edit.rs`, `pcb_clipboard.rs`, `pcb_pack.rs`, `pcb_position_relative.rs`, `pcb_align.rs`, `commands.rs` (`item_move`), `engine_apply.rs` (`apply_typed` guard only), `crates/engine/src/geom/mod.rs` (one constant), and the `docs/ax` text that lists argument units |
| Shares | `crates/engine/src/core/pcb_create.rs` with S4c (S4c edits `move_near`/`spot` callers; this package edits `coordinate()` at `:87` only to re-export it); `crates/engine/src/core/pcb_courtyard_conflicts.rs`, `pcb_autoplace.rs`, `pcb_search.rs`, `pcb_autoroute.rs` with S4b and S4c: this package does not edit them. |

## Outcome

- `board_item.create_array` refuses an array of more than 10,000 places (or 100,000 new items), in under a second, and never overflows `i32`: positions are computed in 64 bits and a place outside the board range is an error.
- `item.move`, `move_exact`, `duplicate`, `create_array`, `paste` at a point, `position_relative`, `align` and `pack` refuse a move that would take an item past the working range of the board, and leave the item where it was. Nothing wraps to the other side of the number range.
- Every point, list of points and box argument of every command is checked at parse time to fit 32-bit nanometres, so `as i32` on them cannot wrap. A new `ArgKind::Length` does the same for single lengths, with a checked accessor.
- `table.add` refuses a table of more than 10,000 cells.
- The API's typed batch cannot put an item outside the working range (the engine side of API-08).

## Findings covered

| Id | Sev | One line | Anchor in the live tree |
| --- | --- | --- | --- |
| ENGE-01 | S1 | Create Array has no size limit and overflows its own arithmetic | `crates/engine/src/core/pcb_array.rs:281` `options`, `:127` `transform` (the `extent_x` line at `:132`), `:182` `transform_item`, `:328` `arrange` (loop at `:332`), `:346` `create_array` |
| ENGE-02 | S2 | Offsets that leave the coordinate range wrap (move exactly, duplicate, array, pack, paste at) | `design.rs:674` `Design::offset`, `pcb_item.rs:144` `move_item`, `geom/vector2d.rs:125` `Add for V2` (`wrapping_add`), consumers `pcb_edit.rs`, `pcb_pack.rs`, `pcb_clipboard.rs` |
| ENGL-04 | S2 | `item.move` can wrap a coordinate and silently teleport the item | `commands.rs:766` `item_move` (calls `commit.modify(doc, id, \|item\| item.move_by(delta))` at `:780`), same causes as ENGE-02 |
| ENGE-03 | S3 | `as i32` casts of arguments (the mechanism; the 14 call sites are S4b) | `args.rs:92` `Args`, `:163` `int`, `:205` `opt_int`, `:241` `point`, `:245` `opt_point`, `:328` `parse_value` |
| ENG2-05 | S2 | `table.add` has no limit on the number of cells | `sch_place.rs:95` (`col_count`, `row_count` at `:95` and `:96`), `sch_create.rs:247` `to_iu` |
| API-08 | S2 | Out-of-range coordinates (engine side) | `engine_apply.rs` `apply_typed` (the typed batch from the IPC API); the unpack side is S3c |

## How the code works today

**Arguments.** `Args::parse(defs, json)` (`args.rs:97`) turns a JSON object into `ArgValue`s by `ArgKind` (`parse_value`, `:328`). `ArgKind::Integer` becomes an `i64` with no range; `Point`, `Points` and `Box` become `[i64; 2]`, `Vec<[i64;2]>` and `[i64; 4]` (`:352` to `:362`), also with no range. Commands read them with `args.int`, `opt_int`, `point`, `opt_point`, `opt_box`, and then cast, mostly `as i32` (14 sites, listed in S4b). Two checked helpers exist and are used in a few commands only: `pcb_create.rs:87` `coordinate(value) -> Result<i32, CommandError>` and `pcb_draw.rs:144` `checked_point`.

**Offsets.** `Design::offset(doc, dx, dy)` (`design.rs:674`) divides by the document's unit (1 nm for a board, 100 nm for a schematic), refuses a value that is not a multiple of the unit in a schematic and a value whose quotient does not fit `i32`, and returns a `V2`. Its callers then move items by `commit.modify(doc, id, |item| item.move_by(delta))`. `move_by` ends in `pcb_item.rs:144` `move_item`, which does `track.start += delta` and so on, and `V2 += V2` is `wrapping_add` (`geom/vector2d.rs:125`): `1_500_000_000 + 1_000_000_000` becomes `-1_794_967_296`. So the sum of a valid position and a valid offset lands on the other side of the number range, the command reports success, and the file is written with it. KiCad has no check either, but KiCad's dialogs cannot take such numbers; the agent surface can.

**Array.** `options` (`pcb_array.rs:281`) accepts `count`, `nx`, `ny` that are at least 1 and fit `i32` (`nx.checked_mul(ny)` is the only bound). `arrange` loops `for array_index in 0..options.array_size()` and deep-copies every selected item per place inside one commit. `transform` computes `(nx - 1) * delta.x + (ny - 1) * offset.x` and `x * delta.x + y * offset.x` in `i32`.

**Table.** `table_add` (`sch_place.rs:95`): `col_count = (requested.x / (font_size * 15)).max(1)`, `row_count = (requested.y / (font_size * 2)).max(1)`, then a double loop pushes one `TextBox` per cell.

## Work, in order

1. **The range constant and the Length kind.** In `crates/engine/src/geom/` add `pub const COORD_LIMIT: i32 = i32::MAX / 2;` (1,073,741,823 internal units) with the sentence that it is KiCad's working limit for board geometry (`pcb_pack.rs:78` `packed_target` already uses it; reuse that constant there). In `args.rs` add `ArgKind::Length` (and a `JSON schema` entry in `schema()` at `:382`, type integer, the same as `Integer`; also every `match kind` in `crates/ax` and `docs`/reference generators that the compiler flags). `parse_value` for `Length`: an integer that fits `i32` (`i32::try_from`), error text "{value} nm does not fit a board coordinate; a length is at most 2147483647 nm". For `Point`, `Points`, `Box`: each component must fit `i32` with the same message (these are always coordinates). Add accessors that cannot fail after parsing: `Args::length(name) -> i32`, `opt_length`, `v2(name) -> V2`, `opt_v2`, `points_v2(name) -> Vec<V2>`. Keep `int`, `opt_int`, `point`, `opt_point` for counts, codes and the callers S4b has not converted yet. Reason: parse is the one boundary every command passes, so a check there closes the class and the sweep becomes `as i32` to a typed accessor, which S4b does. Trap: schematic arguments are nanometres too (converted by `Design::offset`/`to_iu` later), so the `i32` check on nanometres is correct for both documents and looser than needed for the schematic, which `to_iu` re-checks. Trap: `Args` also parses the defaults of the table (`def.default`); make sure no default is out of range (a test below walks the table).

2. **One checked translation.** Add `Commit::translate(&mut self, doc: DocId, id: Kiid, delta: V2) -> Result<(), CommandError>` in `commit.rs`: take the item's bounding box (for a board item `pcb_select.rs:578` `item_bbox`, for a schematic item the existing `item_bbox` of `sch_*`; read `Item::bounding_box` first and use what exists), convert the box and the delta to `i64`, and refuse when the moved box leaves `[-COORD_LIMIT, COORD_LIMIT]` on any side and the unmoved box was inside (a file that already holds an item beyond the limit must still open, edit and move back). The error is `CommandError::argument("dx", "the item would leave the board range of about 1 m; move it less")` naming `dx` or `dy` for the axis that failed (a schematic limit is the same number in internal units). On success call `item.move_by(delta)` through `modify`. Reason this is a pre-check and not a post-check: the wrapped result is in range, so only the arithmetic before the add can see the fault. Then replace every argument-driven `commit.modify(doc, id, |item| item.move_by(delta))` and every direct `move_item(.., delta)` with `commit.translate`: run `rg 'move_by\(|move_item\(' crates/engine/src/core` and classify each hit in the progress file as argument-driven (change it) or internal (leave it): `commands.rs:780` `item_move`, `:788` pads, `pcb_edit.rs` `item_move_exact` and `item_duplicate`, `pcb_clipboard.rs` paste at, `pcb_pack.rs`, `pcb_position_relative.rs`, `pcb_align.rs`, `pcb_array.rs:182`, `pcb_multichannel_copy.rs`, `sch_drag/*` (mouse-driven, leave), `sch_move_to_sheet.rs`. Unchanged: `V2`'s `Add` stays wrapping because the geometry kernel and the router rely on integer arithmetic that is bounded by construction.

3. **Array (ENGE-01).** In `options` refuse `array_size() > 10_000` with `CommandError::argument("count", "an array has at most 10000 places; this one has N")` (for the grid name `nx` and `ny` in the message), and in `create_array` refuse `array_size() * selection.len() > 100_000`. Make `transform` return `Result<(V2, EdaAngle), CommandError>` and compute in `i64`: `(nx - 1) as i64 * delta.x as i64 + ...`, refuse when any component leaves `[-COORD_LIMIT, COORD_LIMIT]` after adding the item's position. `transform_item` and `arrange` pass the error up. Reason for 10,000: it is far above any real board array and below the point where the commit stops answering. Say in the progress file how long a 10,000-place array of one footprint takes on the lane's machine.

4. **Table (ENG2-05).** In `table_add` compute `requested` with `i64` subtraction (`end - start` can wrap for a pair more than `i32::MAX` apart), and refuse `col_count * row_count > 10_000` before the loop with `CommandError::argument("end", "this table would have R rows and C columns; the limit is 10000 cells")`.

5. **`Design::offset`.** Keep it, but make it refuse an offset larger than twice the limit (`> 2 * COORD_LIMIT` after dividing by the unit) with the same "too large" error it already has, so no caller sees an offset that cannot be applied to any item.

6. **API-08, engine side.** In `Engine::apply_typed` (`engine_apply.rs`; locate by `rg 'fn apply_typed' crates/engine`), for every item of `Typed.items`, refuse the batch with `CommandError::argument` when the item's bounding box leaves `[-COORD_LIMIT, COORD_LIMIT]` and the item it replaces (same uuid, if any) did not. Do not do this if the typed path already runs through `Commit::translate`; read first. S3c handles the unpack side with the full `i32` range; this is the second belt.

7. **Docs.** The argument tables in `docs/ax` (or wherever the unit rule is written; `rg -l "nanometres" docs crates/ax/src`) get one sentence: "Lengths and coordinates are whole nanometres and must fit 32 bits; a move may not take an item past about 1 m from the origin."

## Proof

Commands: `blaze test -p kelvin-engine core::pcb_array core::args core::commit`, then the gates that touch moves: `cargo xtask roundtrip` is unaffected (no file format change); run `cargo xtask oracle` only if the lane's machine has the KiCad oracle and say so, otherwise say "not run". Each new test below is of the kind named in AGENTS.md "Verification", and its author breaks the named line first.

| Finding | Reproduction before, after |
| --- | --- |
| ENGE-01 | `an_array_of_two_billion_places_is_refused_at_once` (pins the bug: the hang): one-footprint board, `board_item.create_array {"kind":"circular","centre":[0,0],"count":2000000000}`, assert an argument error in under 1 s and the undo depth unchanged. Same test for `{"nx":40000,"ny":40000}` and for `{"nx":5000,"dx":1000000000}` (the overflow). Before: hang or panic or wrapped coordinates. Run the "before" in a thread with a 10 s timeout so the test run cannot hang. |
| ENGE-02, ENGL-04 | `a_move_past_the_board_range_is_refused` (pins the bug): board with a via at `x = 1_500_000_000`, `board_item.move_exact {"ids":[via],"dx":1000000000}`, `item.move` and `board_item.duplicate` with the same `dx`: each returns an argument error naming `dx`, the item has not moved, and the undo depth is unchanged. Before: the via is at about `-1_794_967_296`. And `translate_is_ok_exactly_when_the_box_stays_inside` (property, many `(coordinate, delta)` pairs including the extremes, compared with `i64` arithmetic written in the test). |
| ENGE-03 (the mechanism) | `every_point_argument_refuses_five_billion` (checks logic no gate reaches): for every command in `COMMANDS` and every `ArgDef` of kind `Point`, `Points` or `Box`, build a JSON object with `[5000000000, 0]` (or the matching shape) and assert `Args::parse` returns `CommandError::Argument` naming that argument. And `a_length_of_2_pow_32_plus_1_is_refused` for `ArgKind::Length`. And `no_default_is_out_of_range`. |
| ENG2-05 | `a_huge_table_is_refused_quickly` (pins the bug): `table.add` with `end = [20000000000, 20000000000]`, argument error under 1 s, schematic and undo depth unchanged. Before: millions of cells and several GB. |
| API-08 engine side | `a_typed_batch_beyond_the_range_is_refused` (guards a contract: the API): hand `apply_typed` a track whose end is `COORD_LIMIT + 1`; refused; a track already beyond the limit that is only changed in width is allowed. |

## Out of scope

- Converting the 14 `as i32` sites and the zone, symbol, annotate, panel, repeat, near and inspector fixes: S4b.
- The router and DRC rules source: S4c.
- The API's unpack helpers: S3c.
- Changing `V2`'s `Add` to saturating or checked arithmetic: not done on purpose (see step 2).

## Owner decisions

1. The working limit, 1,073,741,823 nm (about 1.07 m). Recommendation: this value, because KiCad uses it, it leaves room for sums of two coordinates in `i32`, and no PCB approaches it. Default if no answer: as written.
2. The caps 10,000 places and 10,000 cells. Recommendation: as written. Default: as written.

## Dropped

None.
