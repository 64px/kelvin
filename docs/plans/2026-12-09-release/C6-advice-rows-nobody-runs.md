# C6 Advice rows that nobody runs: reference text on the silkscreen, vias in pads, copper balance, via aspect ratio

| | |
| --- | --- |
| Track | Convenience: the work the software takes over |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group T-C (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Ember 1.1: four rows with the test, the wording, the level and the numbers' source given; each is a pure function of the board. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group T-C (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 (reads each row for a false positive on five corpus boards) |
| Size | M, about 800 changed lines (about 380 code, 420 tests) |
| Depends on | C3 (`bundle.rs` and the new `produced_checks` call site first), C1 (the sheet first) |
| Blocks | none |
| Owns | `crates/engine/src/fab/advice.rs` (new), `crates/engine/src/fab/mod.rs` (one `mod` line), `crates/engine/src/fab/house.rs` (one new field `Limits.max_aspect`, only if step 4 finds a figure) |
| Shares | `crates/engine/src/fab/bundle.rs` with C1 and C3 (they first): one call inside `design_rules`; `crates/engine/src/fab/house.rs` `Limits` with C3 (C3 first) |

## Outcome

- The preflight sheet and `-report.json` carry up to four rows that no tool runs by default, each at Info or Warn, never Fail, never blocking an export:
  - "Reference text": parts in the BOM whose reference label is hidden or not on a silkscreen layer ("the reference designators will not be on the board: R5, R6, U2").
  - "Vias in pads": how many vias sit inside a pad of a footprint ("3 vias are inside pads: C4 pad 1, U1 pad 9, ...; the solder can run down them unless the fab fills and caps them").
  - "Copper balance": the share of the board covered by copper on each copper layer, as a fact; a Warn when the two outer layers differ by more than 30 points.
  - "Via aspect ratio": the board thickness over the smallest via drill against the house's published limit, only for a house whose page gave a figure.
- `kelvin.fab` returns the Warn rows to an agent in `problems` with no further work (the plugin already filters Warn and Fail).
- Each row has a hand-computed test and a stated reason for its number or its absence of one.

## Findings covered

| Id | Score | One line | Live anchor |
| --- | --- | --- | --- |
| FRIC-28 | 48 | Acid traps, copper imbalance and via aspect ratio are nobody's check; this package takes copper balance and aspect ratio, not acid traps | `crates/engine/src/fab/checks.rs` has `board_checks` (`:102`), `drc_checks` (`:235`), `assembly_checks` (`:276`) and none of the three; KiCad's `copper_sliver` and `track_angle` are in the DRC and stay there |
| Section 4 row 11 | n/a | Reference designators exist on the plotted silkscreen | no row; `Footprint.fields` / `Field.text.base.visible` and `layer` hold it |
| Section 4 row 52 | n/a | Via in pad needs fill and cap | no row; `pcb/pad_geom.rs:290` `Pad::hit_test(position, accuracy, max_error)` exists |
| FRIC-18 (first comparison) | 60 | Reference text exists on the silkscreen for each placed part | same as section 4 row 11; the other FRIC-18 comparison (drill holes) is C3 |

## How the code works today

`bundle::build` (`fab/bundle.rs:111`) runs `rayon::join(|| export(..), || options.drc.then(|| design_rules(&options, &board)))`. `design_rules` (`bundle.rs:103`) clones the board, refills its zones when `options.check_zones`, and returns `drc_checks(options.house, &options.board, &checked)`. The filled board `checked` is therefore the only place a refilled board exists; the advice rows read zone fills from it. With `--no-drc` (`options.drc == false`) the arm does not run, and so these rows do not appear: say so in the PR and in the usage line of `kelvin pcb fab`.

`Check::new(level, title, detail)` makes a row (`checks.rs:47`); `Level::Info` is a fact, `Level::Warn` is advice. The plugin's `kelvin.export.fab` returns only Warn and Fail rows (`crates/plugins/src/export/fab.rs`, the `problems` filter). Fields: `Footprint.fields: Vec<Field>`, `Field {text: Text, id: FieldId, ..}` (`pcb/text.rs:237`); `FieldId::Reference`; `Text.layer`, `Text.base.visible`. Layers: `F_SILKS`, `B_SILKS`, `F_CU`, `B_CU` (`pcb/layer.rs`). Pads: `Pad::hit_test` above; `board.footprints[..].pads`. Vias: `pcb/track.rs:45` `Via {pos, padstack, ..}`; the drill and the diameter are in the padstack (`rg -n "drill" crates/engine/src/pcb/padstack.rs`). Copper outlines as polygons: `pcb/item_polygons.rs:230` `pad_to_polygon`, the zone fill polygons on the zone, tracks via the same module; a union and an area on `ShapePolySet` (`geom/shape_poly_set/`; `triangulated.rs:122` `area`). `board.design.board_thickness` is the thickness in nanometres (used at `bundle.rs` in the facts line). The outline: `fab::checks::outline(board)` (`checks.rs:80`) gives the size.

## Work, in order

1. **The module.** New `fab/advice.rs` with `pub fn advice_checks(house: House, board: &Board) -> Vec<Check>` calling four private functions in the order below and returning the non-empty results. In `bundle.rs::design_rules`, after `drc_checks(..)`, `checks.extend(advice::advice_checks(options.house, &checked))`. Do not touch `checks.rs`.
2. **Reference text.** For each footprint with at least one pad that is not excluded from the BOM (`footprint.excluded_from_bom_for_variant(&board.current_variant)`, as `assembly.rs:192` uses it): its `Reference` field is a problem when `!text.base.visible` or `text.layer` is not `F_SILKS` or `B_SILKS`. Row: `Warn`, title "Reference text", detail "the reference designators will not be on the silkscreen: R5, R6, U2" (natural order, at most 10 names, then `+N more`). No row when none. Never moves or shows anything. Test: `a_hidden_reference_is_named` (three footprints: visible on F.SilkS, hidden, visible on F.Fab; two named; break: ignore the layer test).
3. **Vias in pads.** For each via, if any pad of any footprint contains the via's centre (`Pad::hit_test(via.pos, 0, board.design.max_error)`; test the pads' boxes first for speed; a via's layer set must overlap the pad's), count it and name `reference pad-number` for the first 6. Row: `Info`, title "Vias in pads", detail "{n} vias are inside pads: C4 pad 1, U1 pad 9. The solder can run down a via in a pad unless the fab fills and caps it". Level Info because it is a fact the designer decides on. No row when none. Test: `a_via_on_a_pad_centre_is_counted_and_one_beside_it_is_not` (hand-built: a 1 mm pad at the origin, vias at 0,0 and 0.8,0; one counted; break: use the pad box instead of the shape and put a via at the corner of a round pad).
4. **Via aspect ratio.** Add `pub max_aspect: Option<f64>` to `Limits` (`house.rs:75`), `None` for every house, and set `Some(figure)` only for a house whose own capability page (in `House::sources()`) gives the maximum board-thickness to drill ratio. For JLCPCB open `https://jlcpcb.com/capabilities/pcb-capabilities` and look for "aspect ratio"; for the others, their pages in `sources()`. Write the figure and the page into the PR. If the page gives no figure or cannot be read, skip this whole step and leave the field out; do not use a textbook value. When set: the smallest via drill on the board (all vias, `ViaType` through only; blind and buried have their own ratio and are skipped and not named) with `board_thickness / drill > max_aspect` gives a `Warn`, title "Via aspect ratio", detail "{thickness} mm board over a {drill} mm via is {ratio}:1; {house} allows {max}:1". `Pass` row when within the limit and some via was tested. Test: `a_thin_drill_in_a_thick_board_warns` (1.6 mm board, 0.1 mm drill, limit 10: 16:1 warns; break: divide the other way).
5. **Copper balance.** For each copper layer `F_CU`, `B_CU`, and each inner copper layer, build one `ShapePolySet` of the zone fills on that layer, the tracks and arcs, the pads (`pad_to_polygon` for the layer) and the vias with copper on it, take the union, and divide its area by the area of the board outline's polygon (the Edge.Cuts closed shape; when there is no closed outline, no row). The row: `Info`, title "Copper balance", detail "F.Cu 62 %, In1.Cu 90 %, B.Cu 11 %" (one decimal rounded to whole percent). A `Warn` instead of the Info when `|F.Cu - B.Cu| > 30` points, with the same detail followed by "; the outer layers differ by 51 points, which can bow the board in the oven. A fab can add copper thieving". The 30 points is Kelvin's own threshold, not a fab figure: the detail must not call it a fab rule (the review module labels its own numbers the same way, `ax/review/mod.rs` `CHECKS`). The board must be the filled one: `advice_checks` receives `checked`. If the board has unfilled zones (check_zones false), the detail ends "zones not refilled: the numbers leave out pours that are not filled". Tests: `coverage_of_a_half_poured_square` (a 10 mm square outline, a zone fill covering exactly the left half on F.Cu, nothing on B.Cu: F.Cu 50 %, B.Cu 0 %, a Warn; break: add a copper sliver double count), `overlapping_copper_counts_once` (a track inside a pour changes nothing; break: sum areas instead of union).
6. **Reading the rows.** Add one line to the usage text of `kelvin pcb fab` (`crates/ax/src/fab.rs:8`): "Advice rows (reference text, vias in pads, copper balance, via aspect ratio) read pass, info or warn and never fail; they need DRC on." Do not edit anything else of that file (A3e reads it).

## Proof

Environment as in C1.

- On five demo boards from `D:/kelvin/ref/kicad/demos` (a dense SMD board, a through-hole board, a 4-layer board with planes, a one-sided board, one with hidden references; name them), run `kelvin pcb fab <copy> --preset jlcpcb -o <scratch>/out` and quote each board's four rows. For every Warn, open the board picture (`--snap` or the preflight `-top.png`) and say by eye whether it is true. A row that is wrong on a board where you looked is removed or fixed before merge, not tuned.
- Before: the same command on the unchanged tree prints none of the four. After: they appear. `-report.json` has them under `checks`.
- `kelvin.fab` through the code mode (A3e): `do {code: "return kelvin.export.fab({house:'jlcpcb', folder:'fab'})"}` returns the Warn rows in `problems`.
- Gates: `cargo xtask test-bar`, `dead-pub`, `file-size`, `dup-fn`, `comments`; `cargo xtask oracle gerbers` unchanged (no output of the plot changes).

## Out of scope

Acute copper angles and acid traps in pours (Later). Test-point and ground-via access (Later, review module). Fab-specific mask minimums (C3). Polarity and pin-1 marks present and visible (Not building: C0). Fonts embedded: not a check here, because the bundle plots Gerbers with the text drawn as strokes, so a font that is not embedded does not reach the fab (the report's rows come from houses that take a `.kicad_pcb` directly). Surface finish against fine-pitch pads (Later). Making any row a Fail or a gate.

## Owner decisions

None. The 30-point threshold is a Kelvin heuristic and is labelled as one; the reviewer may change it.

## Dropped

Section 4 row 48 (fonts embedded): dropped for the reason above. Not verified: how the via drill and diameter are stored in the padstack; the exact function names for the track polygons; that `Pad::hit_test` honours the pad's layer for a through via; JLCPCB's aspect-ratio figure (step 4 reads it or skips the row).
