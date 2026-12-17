# kelvin.build holes: real mounting-hole symbols (R3-04, part 1)

Date: 2026-12-17. Owner files: `crates/plugins/src/build.js`, new `crates/plugins/src/tests_holes.rs`, one wiring line pair in `crates/plugins/src/tests_build.rs`. Cargo was not run (root owns it).

## Problem

`board.holes: N` placed bare `MountingHole` footprints with `board_only: true` (`build.js` hole step). `crates/engine/src/core/rule_state.rs:301` counts `FP_BOARD_ONLY` as a check setting, so the save gate held every new design that asked for holes with `rules_changed` ("H1 carries check settings that its library footprint does not"), and the agent had to read `rule_diff` and resend `expected_rules`.

## Change

For a hole `Hi` (i <= `board.holes`) that is not in `parts`, not a symbol in the schematic and not a footprint on the board, build now adds a schematic symbol before layout:

| Item | Value |
| --- | --- |
| Symbol | `Mechanical:MountingHole` (stock; `in_bom no`, `on_board yes`, no pins, so no net, no ERC item) |
| Footprint field | `k.lib.pick("hole M2").footprint`, today `MountingHole:MountingHole_2.2mm_M2` (the footprint the old step used) |
| Reference | `H1`..`H8`, set explicitly (no annotation) |
| Position on the sheet | the shelf layout puts it after the other parts, like any part; paper growth already accounts for it |
| Schematic attribute | `exclude_from_pos_files` set on the symbol with `item.set_attribute`, so the synced footprint has the same two attributes as its library footprint (`exclude_from_pos_files exclude_from_bom`) and a later update from the schematic keeps them |
| Board | `board.update_from_schematic` creates the footprint (linked, not `board_only`); the existing corner / anchor / keepout search then moves it. Positions are the same as before: corners 3.5 mm in, then the spare edge slots, `anchors_mm` exact |
| Report | `board.holes: {symbols: ["H1", ...]}` only when symbols were added. `parts`, `placed` and `board.footprints` still count the spec's parts only, so old specs and old numbers do not change |

No new spec key and no gate, guide or type change was made, so there is nothing to opt into. The legacy path is kept for the cases where a symbol would be wrong:

| Case | Behaviour (unchanged from before) |
| --- | --- |
| Hole already a footprint on the board (board-only hole from an older build or a hand-placed one) | Kept where it is, still `board_only`. Only the missing holes get symbols (`holes: 3` on a board with H1 gives symbols for H2, H3). |
| `Hi` already a symbol in the schematic | Kept; no second symbol. A repeat build adds nothing and writes the same bytes. |
| `Hi` listed in `parts` | The user's part, with their symbol and footprint; it counts toward `holes`. |
| `holes` without `place: "auto"`, `holes` outside 0..8, `preferred_mm` for a hole | Refused as before (the validation runs before the symbols are added). |
| `holes` with `anchors_mm` | Exact point; anchor in a keepout is refused naming the hole and nothing is kept (symbols included). |
| `dry_run` | Reports `board.holes`; no symbol or footprint is kept. |
| Stock library without `Mechanical.kicad_sym` | Refused by name: `holes: Mechanical:MountingHole is not in the libraries` (the old check refused through `lib.pick` too). No silent fall back to board-only holes, because that would bring back the gate hold. |

Not changed here: the pour-before-route order and the footprint candidate search of R3-04 (two other parts of the finding). `kelvin.build` still routes the GND tracks before the pour; that needs its own change.

## Proof (offline, nothing from the benchmarks)

Harness in `~/kelvin-build/tmp-tokens16/holes` (`harness.py NAME SCRIPT.js BUILD_JS`, `OLD_BUILD=old_build.js` for a before/after pair, `STOCK=dir` to swap the stock data folder). It runs `kelvin plugin run` from `~/kelvin-build/target-tokens16/debug/kelvin` on a fresh scratch project with `KELVIN_OFFLINE=1` and its own `HOME`, `KICAD_CONFIG_HOME`, `KICAD_CACHE_HOME`. `old_build.js` is the working copy from before this change.

| Check | Old | New |
| --- | --- | --- |
| 2 holes, no finish (`base.js`) | `rules_changed` on H1, H2 plus the unconnected hold | only the unconnected hold; no `rules_changed` |
| 3 parts, 2 holes, `finish.pour` GND (`fin.js`) | held on `rules_changed` | `saved` in one call; footprint `(attr exclude_from_pos_files exclude_from_bom)`, symbol `in_bom no / on_board yes / Footprint MountingHole_2.2mm_M2` |
| Saved design, kelvin CLI (engine port of kicad-cli) | | `sch erc` 0 violations; `pcb drc --schematic-parity` 0 violations, 0 parity; `sch export bom` has no H rows; `pcb export pos` has no H rows |
| Repeat of a 4-hole finish build (`repeat.js`, `t3.js`) | | second build `placed 0`, `kept 3`, no `board.holes`, item snapshot identical, same hole centres |
| No holes (`ex_nohole.js`, `s_nohole.js`) | | `result` md5 identical to old (after removing paths) |
| Hole centres, 22x24 and 20x20 boards with anchors (`e1.js`, `e2.js`) | H1..H4 at (103.5,103.5), (118.5,103.5), (103.5,120.5), (118.5,120.5); H1 at 116,116 | identical |
| Board-only H1 then `holes: 3` (`t5.js`, `s_mixed.js`) | | H1 stays at 110,110 and `board_only`; H2, H3 symbols; mixed old/new build keeps H1 and H2 bytes |
| Hole listed in parts, M3 footprint (`s_userref.js`) | | H1 keeps M3; only H2 is added |
| Anchor `H1: [115,110]` (`s_anchor.js`) | | exact; other hole at its corner |
| Anchor in keepout (`t7.js`, `s_keepout.js`) | | `error: spec`, part `H1`, 0 footprints, 0 symbols |
| Dry run (`s_dry.js`) | | `board.holes` reported, nothing kept |
| 17 parts + 8 holes (`crowd.js`) | | on A4, symbols x <= 252.73, y <= 140.97 |
| Missing Mechanical library (`STOCK=stock-nomech`) | refused | refused, same text |
| Not `place: "auto"` (`s_noauto.js`) | refused | refused |

Mutation runs through the harness (the Rust tests were not run):

| Mutation of `build.js` | Effect in the harness |
| --- | --- |
| remove `holeSymbols.add(ref)` | holes land at update-from-schematic spots (2.475, 2.475), no `board.holes` |
| `if (boardByRef.has(href)) continue;` in the hole loop | same wrong spots |
| drop `existingByRef` / `onBoardNow` / `partsByRef` guards from the hole loop | duplicate H1: `board.update_from_schematic` refuses ("fully annotated") or the board-only hole is duplicated; the repeat and legacy scripts fail |
| drop `!part.hole` from `onBoard` | `board.footprints` 4 instead of 2, holes mis-placed at (114.3, 105.8) |

## Rust tests (`cargo test -p kelvin-plugins holes`)

`tests_build::holes::*` in `tests_holes.rs`:

- `new_holes_are_stock_mounting_hole_symbols_linked_to_the_m2_footprint_with_no_board_only_exception`: symbol lib, `in_bom no`, `in_pos_files no`, `on_board yes`, no pins, Footprint field; footprint `FP_BOARD_ONLY` clear, BOM and pos-file exclusion set; corner positions hand computed (100 + 3.5, 130 - 3.5); `parts`, `placed`, `board.footprints` unchanged by holes.
- `a_build_without_holes_adds_no_hole_symbol_and_reports_none`
- `a_repeat_build_with_holes_and_finish_changes_no_byte_and_adds_no_second_symbol` (board bytes, undo depth 1, finish connects everything)
- `a_later_build_adds_symbols_only_for_the_holes_it_asks_beyond_those_already_there`
- `board_only_holes_already_on_the_board_are_kept_as_they_are_and_only_the_missing_ones_get_symbols`
- `a_hole_the_spec_lists_as_a_part_is_the_users_part_and_counts_toward_holes`
- `a_hole_anchor_places_the_symbol_footprint_exactly_and_an_anchor_inside_a_keepout_keeps_nothing`
- `a_dry_run_reports_the_holes_and_keeps_no_symbol_or_footprint`
- `eight_hole_symbols_beside_a_crowded_build_stay_on_the_a4_sheet_without_sharing_a_spot`

Mutations to run before commit (each must fail the named test, then restore):

1. `build.js`: delete `holeSymbols.add(ref);` -> first test.
2. `build.js`: change the hole-loop skip to `if (boardByRef.has(href)) continue;` -> first and anchor tests.
3. `build.js`: remove `existingByRef.has(ref) ||` from the hole guard -> repeat test.
4. `build.js`: remove `|| onBoardNow.has(ref)` -> board-only test.
5. `build.js`: remove `partsByRef.has(ref) ||` -> listed-part test.
6. `build.js`: remove `!part.hole &&` from `onBoard` -> first test (`board.footprints`).
7. `build.js`: delete the `item.set_attribute` line -> first test (`in_pos_files`, pos-file attribute).

## Root must do

1. **An existing test now fails and must change** (`tests_build.rs`, `the_first_placement_puts_decoupling_near_its_pin`, the lines that import `FP_BOARD_ONLY | FP_EXCLUDE_FROM_BOM | FP_EXCLUDE_FROM_POS_FILES` and assert `hole.attributes & mechanical == mechanical`). Holes of a new design are no longer board-only. Replace the check with:
   ```rust
   use kelvin_engine::pcb::footprint::{FP_BOARD_ONLY, FP_EXCLUDE_FROM_BOM, FP_EXCLUDE_FROM_POS_FILES};
   let library = FP_EXCLUDE_FROM_BOM | FP_EXCLUDE_FROM_POS_FILES;
   // per hole:
   assert_eq!(hole.attributes & (FP_BOARD_ONLY | library), library, "{reference} must match its library footprint");
   ```
   The rest of that test (footprint count 5, no outside_outline, no overlaps, caps near U1) is unchanged by this work (compared with `e1.js`/`e2.js` positions above). I did not edit it because the task allowed wiring only.
2. `crates/ax/src/ax/shell.rs:577` says "The two mounting holes in this example belong only on the board. If the save reports `rules_changed`, ... board-only settings for H1 and H2 ...". That is no longer true for new designs. Suggested text: "`board.holes` adds `Mechanical:MountingHole` symbols with the M2 footprint, so they pass the save gate like any part. `board.holes` in the result lists the new symbols."
3. `crates/plugins/kelvin.d.ts` result type, `board?: { ...` add `holes?: { symbols: string[] }`. The `holes?: number` input type is unchanged; the doc comment near line 801 ("sets an outline, mounting holes and a draft placement") can add "as schematic symbols".
4. Position-file note for the oracle run: the symbols carry `exclude_from_pos_files`, so `pcb export pos` and the BOM list no hole, as before. Without that attribute the stock symbol (`in_pos_files yes`) would have put H1..Hn in the placement file (checked with the kelvin CLI).
5. Run the KiCad oracle on a saved copy of the `fin.js` result (`run-fin/proj` in the scratch folder, or rebuild it): expect DRC 0/0 with parity, ERC 0/0.

## Not covered

- A schematic that already has an unrelated `H1` symbol that is not on the board: the old code counted it as a hole and placed a board-only footprint with the same reference. Unchanged; no new refusal was added.
- The holes-with-pour order (13 redundant GND tracks) and the `lib.find` candidate fallback of R3-04.
