# Board graphic lookup through find (round 3)

`kelvin.find({kind: "graphic"})` and the engine `find` tool list the board's drawn shapes. `graphic` is another name for the existing `shape` kind, so one row type serves both and the reply still says `kind: "shape"` with the rows under `shapes`.

## Wiring

| Place | Change |
| --- | --- |
| `crates/engine/src/ax/find.rs` | `#[serde(alias = "graphic")]` on `Kind::Shape`. `Query.kind` deserializes through `kind_or_guidance`: `ratsnest` and `ratsnests` fail with a message that names `board.ratsnest` and `kelvin.board.opens({net: "GND"})`. Any other unknown kind keeps serde's own variant list. Shape defaults gain `loose` and `gap`, extras gain `ends`. The two default columns are dropped from a reply unless a shown row has a loose end, like `xm` and `ym` for arcs. Two unit tests at the end of the file. |
| `crates/engine/src/ax/find/shapes.rs` (new, `mod shapes;` in `find.rs`) | The shape rows moved out of `find.rs`, which stayed under 1,000 lines. New: `ends`, `loose`, `gap`, and filtering by the stroke's own geometry. Unit tests at the end of the file. |
| `crates/plugins/src/prelude.js`, find section | `graphic` and `graphics` in `kinds`; `kelvin.find("graphic", "Edge.Cuts")` reads its string as a layer (`filterKey`); `noRatsnest()` is thrown from `filterOf` (string form) and from `find` (object form). |
| `crates/plugins/src/reads_find_tests.rs` | Three contract tests at the end. |

## Row columns of a shape

| Column | Meaning |
| --- | --- |
| `id`, `layer`, `shape`, `width` | uuid, layer, type (`line`, `rect`, `arc`, `circle`, `poly`, `bezier`), stroke width in mm. `type` is not a column: `shape` is the type, and `fields: ["type"]` lists the valid columns. |
| `x1 y1 x2 y2` | Bounding box in mm, stroke included (KiCad's `GetBoundingBox`). |
| `points` | Flat `x, y` list in mm: line start and end; rect opposite corners; circle centre then a point on the circle; arc start, mid, end; bezier start, two controls, end; poly vertices (200 numbers at most, `points_more` counts the rest). |
| `closed`, `filled`, `name` | As before. |
| `ends` | `[x1, y1, x2, y2]`: the two ends of an open path (line, arc, bezier, open poly). Absent for closed shapes. |
| `loose` | Edge.Cuts only: the ends of this shape that meet no other open Edge.Cuts end within 0.01 mm (KiCad's default chaining epsilon, `DEFAULT_CHAINING_EPSILON_MM`). `[x, y]` or `[x1, y1, x2, y2]`. |
| `gap` | mm from the nearest loose end of this shape to an end of another Edge.Cuts shape. A 0.05 mm gap points at a rounding error; a gap of 3 mm points at a missing piece. |

## Filtering

`layer`, `near` and `box` work on the stroke, not the bounding box. A line, arc, bezier, unfilled rectangle or polygon and the ring of an unfilled circle use their path minus half the stroke width. A filled shape still uses its bounding box. `near` sorts by that distance and shows it as `dist`.

## Limits

- Only drawings of the board are listed. Footprint graphics are not rows, and a footprint's Edge.Cuts shape does not close a loose end.
- A point where three or more ends meet counts as joined; the outline is still ambiguous there.
- Filled polygons use their bounding box for `near` and `box`. Dimensions, text and tables are not shapes and are not listed.
- A lone arc is reported as loose at both ends, like KiCad's outline check.
- `crates/ax/src/ax/surface.rs` still lists the `kind` enum without `graphic`. A client that validates the schema first rejects the name. The enum and the `find` description need `graphic` and `ends`, `loose`, `gap` in a shared edit. The same holds for `operation_types/query_results.d.ts` and the reference text.
- `kelvin.find({kind: "ratsnest"})` is refused on purpose. Open connections come from `kelvin.board.opens()`; there is no `ratsnest` row type.

## Checked in this session (no build here; the parent's binary of 10:46 already carried the change)

Scratch boards in `$HOME/kelvin-build/tmp-tokens16/graphic-lookup`, `kelvin do BOARD CODE --json` and `kelvin ax find`, `KELVIN_OFFLINE=1` and private `HOME`, `TMPDIR`, `KICAD_CONFIG_HOME`. The binary is 268 MB, so it ran in place; a copy would break the 130 MB budget.

| Case | Result |
| --- | --- |
| Square, fourth side stops 0.05 mm short | `graphic` on Edge.Cuts: 4 rows; the first and fourth carry `loose` `[0,0]` and `[0,0.05]`, `gap` 0.05; the other two carry none. |
| `box: [8,0,10,2]`, diagonal silk line plus two outline sides | 2 matches (the sides); the line's own bounding box meets the box, the stroke does not. |
| `near: [8,2], radius: 4.3` | Two sides at 1.95 mm, the diagonal at 4.1926 mm (hand value 4.24264 mm minus 0.05 mm). |
| Closed rect and circle, unfilled | No `ends`, no `loose`. |
| `near: [5,5], radius: 1` inside the rect; `box` inside the circle | 0 matches: the ring, not the disc. `near: [5,0.5]` finds the rect at 0.45 mm. |
| Lone arc | `ends` and `loose` both `[30,0,32,3]`. |
| `kelvin.find({kind:"ratsnest"})`, `kelvin.find("ratsnest")` | Refused naming `kelvin.board.opens()`. |
| `kelvin ax find --kind ratsnest` | Refused naming `board.ratsnest` and `kelvin.board.opens()`. |
| `kelvin ax find --kind gizmo` | Serde's variant list, unchanged. |
| `ref: "U1"` on a graphic, `fields: ["type"]`, `layer: "Nope.Cu"` | Refused with the valid filters, columns, layers. |

## Test mutations (each must turn the named test red; restore afterwards)

| Test | One-line break |
| --- | --- |
| `an_open_outline_names_the_two_loose_ends_and_the_gap_between_them` | In `shapes.rs`, `Outline::loose`: replace `!(other == uuid && at == which) &&` with `false &&`. |
| `a_gap_within_the_chaining_tolerance_of_kicad_is_closed` | `CHAINING_EPSILON_NM` from `10_000` to `9_999`. |
| `loose_ends_are_reported_for_edge_cuts_only` | `if shape.layer == EDGE_CUTS` to `if true`. |
| `a_box_that_meets_only_the_bounding_box_of_a_diagonal_line_keeps_nothing` | In `reach`, delete the `ShapeType::Segment` arm so it falls to `_`. |
| `near_measures_to_the_stroke_not_to_the_bounding_box` | In `reach`, replace `(centre - i64::from(base.width() / 2)).max(0)` with `centre.max(0)`. |
| `an_unfilled_circle_is_its_ring_and_not_its_disc` | In `ring`, return `(nearest - radius).max(0)`. |
| `graphic_asks_for_the_board_shapes` | Remove the `alias = "graphic"` attribute. |
| `ratsnest_points_to_the_opens_and_other_unknown_kinds_keep_the_variant_list` | In `kind_or_guidance`, change `"ratsnest" \| "ratsnests"` to `"ratsnests"`. |
| `contract_a_graphic_find_shows_the_loose_ends_of_an_open_edge_cuts_outline` | In `prelude.js`, remove `graphic: "shape"` from `kinds`, or `if (kind === "shape") return "layer";` from `filterKey`. |
| `contract_a_graphic_find_keeps_only_the_shapes_whose_stroke_meets_the_box` | Same as the box and near mutations above. |
| `contract_a_ratsnest_find_points_to_the_opens` | Remove the two `noRatsnest()` throws; the second case then fails on the engine message instead, so also remove the engine guard to see both red. |

Commands for the parent: `cargo te`-style runs of `kelvin-engine` tests `ax::find::` and `kelvin-plugins` tests `reads_find_tests`; `cargo xtask comments`, `file-size`, `dead-pub`.

Not exercised on a board: bezier shapes and an open poly. Their paths are in the code and in no test.
