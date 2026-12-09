# S4d Results that are stale or false: autoplace, net classes, fab preflight

| | |
| --- | --- |
| Track | Safety of the user's work |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group S-2 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5: the autoplace hand-over copies a pattern (`Stamp`) across the app/engine boundary and the fab checks need sourced numbers. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group S-2 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 |
| Size | M, about 650 changed lines (autoplace 200, net settings 40, fab checks 200, stackup check 40, tests 170) |
| Depends on | S4c for `pcb_autoplace.rs` (S4c edits `:48` to `:57` first) |
| Blocks | none |
| Owns | `crates/engine/src/core/pcb_autoplace.rs` (`:154` to `:190` only), `crates/app/src/shell/autoplace.rs`, `crates/engine/src/core/engine_open.rs` (`read_project_settings`), `crates/engine/src/core/design.rs` (the `net_settings` field only), `crates/engine/src/fab/checks.rs`, `crates/engine/src/fab/house.rs`, `crates/engine/src/fab/stackup/mod.rs` (test only) |
| Shares | `pcb_autoplace.rs` with S4c (S4c first). |

## Outcome

- Place Selected Footprints no longer overwrites what the user did while it ran: if the board changed, its result is refused with a clear message and nothing moves. A result for a track id, a locked footprint or a deleted item is refused whole.
- The "Net Class" property of pads, tracks, vias and zones follows the project's net classes after any edit, undo, redo or new project.
- The fab preflight checks zone thickness, copper graphics and silkscreen against the board house, so a pass means the fab will not reject those items.
- The stackup presets no longer produce a "not a listed thickness" warning from the same tool's preflight.

## Findings covered

| Id | Sev | One line | Anchor in the live tree |
| --- | --- | --- | --- |
| ENGE-04 | S2 | `board.place_footprints` applies a stale autoplacer result without checking the board | `crates/engine/src/core/pcb_autoplace.rs:154` `move_placed`, `:177` `place_footprints`; app `crates/app/src/shell/autoplace.rs:36` `autoplace`, `:109` `finish_autoplace`; the pattern to copy: `crates/app/src/shell/zone_fill.rs:106` `hand_over_filled_board(filled, of)`, `engine/src/core/stamp.rs:6` `Stamp`, `core/mod.rs:800` |
| ENGL-03 | S2 | Net class data is a snapshot taken at open and never refreshed | `engine_open.rs:139` (the only assignment of `design.net_settings`), `engine_open.rs:197` `read_project_settings`; readers `design.rs:716` `net_class_names`, `pcb_microwave.rs:273`; refresh points `engine_apply.rs:217` (after a project edit) and `:233` (undo, redo, draft abort), `sch_project.rs:140` `adopt_created_project` |
| ENG2-07 | S2 | Fab preflight checks only tracks, vias and pad drills | `crates/engine/src/fab/checks.rs:102` `board_checks`, `fab/house.rs:75` `Limits` |
| ENG2-08 | S3 | Stackup presets set a thickness the house check calls "not a listed thickness" | `fab/checks.rs:116` to `:118` (tolerance `0.02`), `fab/stackup/mod.rs:208` test `every_preset_adds_up_to_about_1_6_mm`, `core/stackup_preset.rs:45` and `:67` |

## How the code works today

**Autoplace.** `State::autoplace` (`autoplace.rs:36`) makes an `AutoplaceJob` from the engine (`engine.autoplace_job(selection, false)`), runs it on a thread over a copy of the board, and when it ends `finish_autoplace` (`:109`) sends one `board.place_footprints` call with absolute positions (`engine_apply`). While it runs only a second autoplace is blocked (`autoplace_run.is_some()`, `palette/enable.rs:43`); the user can move, lock or delete footprints, or undo. `place_footprints` (`pcb_autoplace.rs:177`) parses the list and calls `move_placed` (`:154`): for each placement `commit.modify(.., |item| { if let Item::Board(BoardItem::Footprint(footprint)) = item { move_footprint(footprint, position - footprint.pos) } })`. A non-footprint id passes silently and is still listed in `"placed"`; a locked footprint is moved; a deleted id gives `UnknownItem` and the whole result is reverted after a long run. The zone fill already does this right: `keep_filled_zones` stores the `Stamp` of the board it started from and `hand_over_filled_board(filled, of)` (`core/mod.rs:800`) refuses when `engine.stamp() != of`.

**Net classes.** `design.net_settings: Option<NetSettings>` (`design.rs:45`) is set once at open (`engine_open.rs:139`). `read_project_settings(design, file)` (`:197`) refreshes annotation, drawing, text variables and the reuse flag but not `net_settings`, and it is the function that runs on a project edit (`engine_apply.rs:217`), on undo, redo and draft abort (`:233`) and on `adopt_created_project` (`sch_project.rs:140`).

**Fab checks.** `board_checks(house, board)` (`fab/checks.rs:102`) reports copper layer count, weight, board thickness (`:116`, `(offered - thickness).abs() < 0.02` against `house.thicknesses_mm()`), outline size, then loops over tracks, vias and pad drills for width, drill, diameter and ring minima (`Limits`, `house.rs:75`). `Limits` has no entry for zones, copper graphics or silkscreen.

## Work, in order

1. **Autoplace hand-over (ENGE-04).**
   (a) `AutoplaceJob`/the app `Running` (`autoplace.rs:20`) keeps the `Stamp` taken in `autoplace()` before the job starts: `let stamp = engine.stamp();`.
   (b) New engine method `Engine::hand_over_placements(&mut self, placements: Vec<Placement>, of: &Stamp) -> Result<(), CommandError>`: refuses with `CommandError::Refused("the board changed while the autoplacer ran, so its result was not applied; run it again")` when `self.stamp() != *of`, then applies through the existing `board.place_footprints` command so the undo step and the output stay as they are. Mirror `hand_over_filled_board` (`core/mod.rs:800`) for the shape; do not add a second internal command if the first can be called.
   (c) `finish_autoplace` calls it instead of `engine_apply(Call { "board.place_footprints" ... })`, and on `Err` shows the message in the toast with a "Not placed" title (the autoplace `TITLE` constant is what it uses today).
   (d) `place_footprints` (the public command, also callable by an agent) validates each entry before moving any: the id is a footprint (`board.footprints` contains it), it is not locked (a locked footprint is refused with its reference in the message, as `board.autoplace_selected` removes locked ones by default), and ids are unique. Any failure refuses the whole list with `CommandError::argument("placements", ...)` naming the entry. `move_placed` then cannot meet a non-footprint or an unknown id. Reason: today's behaviour with a stale list is partial truth; both layers (the stamp for the app, the validation for direct callers) are needed.
   Trap: `Stamp` equality includes the engine's revision, which every edit bumps, including an unrelated one; the same limitation the zone fill has and accepts. State it in the toast text ("The board changed while it ran"), not a technical word.

2. **Net settings (ENGL-03).** In `read_project_settings` (`engine_open.rs:197`) add `design.net_settings = Some(file.net_settings());` as its first line, and delete the assignment at `:139` (the call at `:142` already runs right after it for a project). Check that `read_project_settings` is not called with a file that is not the project's (`rg -n read_project_settings crates/engine`: the five callers listed above). When the design has no project, `net_settings` stays `None` as today. Reason: one place decides what the net classes are, and every path that changes the project file goes through it. The audit's "better" option (drop the field and compute from `project.file`) needs the project in `net_class_names`, which has none; not done.

3. **Fab preflight (ENG2-07).** Add to `Limits` (and so to every house in `house.rs`) four values: `zone_width: Option<i32>` (the narrowest copper a fill may leave, compared with the zone's `min_thickness`), `copper_graphic: Option<i32>` (the narrowest copper-layer `gr_*` line or polygon outline width), `silk_stroke: Option<i32>`, `silk_text_height: Option<i32>`. In `board_checks` add three passes after the pad loop:
   - zones: for every zone on a copper layer that is not a rule area, `min_thickness` below `zone_width` gives a `Fail` check "Zone minimum width" with the zone's name or net and its position (the shape of `track_checks` and `minimum(..)`: read them and produce the same `Check` rows, one row per rule, naming the worst offender and the count, not one row per item).
   - copper graphics: `board.drawings` on copper layers, stroke width below `copper_graphic`: "Copper graphic width".
   - silkscreen: drawings and texts (board texts and footprint field texts that are visible) on `F.SilkS`/`B.SilkS`: stroke width below `silk_stroke` is "Silkscreen line width"; text height (`size.y`) below `silk_text_height` or text stroke below `silk_stroke` is "Silkscreen text size".
   The numbers: they must come from each house's published capability page, with a source URL for each value in the progress file. The audit quotes JLCPCB: silkscreen stroke 0.15 mm, text height 1 mm, copper 0.127 mm minimum; I did not verify those. Where `Limits` for a house already cites a source in `house.rs` (read the comments and the `docs/` it points to), use the same page. A value that cannot be sourced stays `None`, its check is skipped, and the progress file says so. Trap: a board that has no such items must pass as before, row for row (the existing preflight snapshot tests must not change), so add a row only when the board has items of that kind.

4. **Thickness (ENG2-08).** The presets copy the manufactured thickness of the house's stackup (1.5689, 1.541, 1.484, 1.6256, 1.5422 mm); the check compares it with the nominal listing within 0.02 mm, which a real 1.6 mm board does not meet. Change the check, not the presets: compare with the tolerance the house publishes for its thickness classes, per house in `Limits` (`thickness_tolerance_percent: f64`, default 10.0, which is the usual figure for boards of 1 mm and above; confirm each house's own figure and write the URL), so a listed thickness T accepts `|measured - T| <= T * tolerance / 100`. Replace the unit test `every_preset_adds_up_to_about_1_6_mm` (range 1.45 to 1.66, which pins nothing) with a test that applies every preset to a fixture board and asserts the "Board thickness" check passes for the house the preset belongs to (the contract this finding is about), and keep a negative case: 2.4 mm on a 1.6 mm class warns. Read `core/stackup_preset.rs:67` (it asserts `1_542_200` for one preset) so that test stays true.

## Proof

Commands: `blaze test -p kelvin-engine fab core::pcb_autoplace core::engine_open`, `blaze test -p kelvin-app autoplace`. Gate: the fab bundle output of the corpus must not change for boards without the new item kinds: run `cargo xtask` preflight comparison if the lane has it; else say "not run". Each test is broken once to see it fail.

| Finding | Reproduction before, after |
| --- | --- |
| ENGE-04 | `a_stale_autoplace_result_is_refused_and_the_moved_footprint_stays` in `app/src/shell/autoplace.rs` tests (pins the bug): start a job with a hook that pauses before its result is sent (the job has `AutoplaceHooks`; if no hook can pause it, send the job's result through a channel the test controls), move one chosen footprint, release; the result is refused with the "board changed" message, and the moved footprint is where the user put it. Before: overwritten. And `place_footprints_refuses_a_track_id_and_a_locked_footprint` (guards a contract: the command) in `core/pcb_autoplace.rs` tests. |
| ENGL-03 | `net_class_follows_a_project_edit_and_undo` (pins the bug): a command that assigns pattern `VCC*` to a new class `Power` (use the Net Classes setup command; `rg -n net_classes crates/engine/src/core/setup`), then `item.properties` of a track on `VCC`: "Net Class" is `Power`; `engine.undo()`: back to `Default`. Before: stays `Default`. And a created project (`adopt_created_project`) reports its classes. |
| ENG2-07 | `the_preflight_checks_zone_copper_graphics_and_silk` in `fab/checks.rs` tests (pins the bug): a board with a zone of `min_thickness` 0.1 mm, a copper `gr_line` of 0.1 mm and silk text 0.5 mm high with 0.05 mm stroke, house `jlcpcb`: three `Fail` rows naming the items; the same board with compliant values passes; a board with none of these has the same checks as before. |
| ENG2-08 | `every_preset_passes_its_own_houses_thickness_check` (guards a contract: the tool agrees with itself) and the negative case. Before: the oshpark preset warns. |

## Out of scope

- `pcb_autoplace.rs:48` to `:57` (the rules source): S4c.
- Making the autoplacer itself see the edits made while it runs: not planned; the stamp refuses instead.
- DRC rules for silk, copper and mask web written into `.kicad_dru` by `house_rules.rs`: unchanged.

## Owner decisions

None. The tolerance (10 percent, overridable per house) and the source numbers of step 3 are decided by the published house pages; the executor records them.

## Dropped

None.
