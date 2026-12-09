# A3d Measure things, and save annotated pictures to a file

| | |
| --- | --- |
| Track | Agents |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group A-2 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5: `measure` must give the number KiCad would print, which needs the DRC geometry, and the picture marks change the shared renderer path. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group A-2 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: orchestrator |
| Size | M, about 900 changed lines (about 450 code, 450 tests) |
| Depends on | A2a (the `render` violation numbering and the `Do` hint syntax) |
| Blocks | A5; A1a's `review` family scores findings that agents back with these pictures |
| Owns | `crates/engine/src/ax/measure.rs` (new), `crates/plugins/src/reads.rs` and `facade.rs` (host ops `measure`, `measure.neck`, `measure.coverage`), `crates/plugins/src/prelude.js` (`measure` block), `crates/plugins/kelvin.d.ts` (block), `crates/ax/src/ax/picture.rs` (`RenderArgs`, marks, save), `crates/ax/src/ax/surface.rs` (`render_schema`) |
| Shares | `prelude.js` and `kelvin.d.ts` with A2b, A3a, A3b, A3c (order A2b, A3a, A3c, A3b, A3d); `picture.rs` with A2a (A2a first: violation numbering at `:161`) |

## Outcome

- `kelvin.measure("U1.3", "C2.1")` answers "how far apart are these two things" in millimetres, edge to edge, with the two nearest points and the clearance rule that applies, as KiCad's DRC would print it (`actual`). j3 wrote its own point-to-segment function for this and sampled a grid for a plane's coverage.
- `kelvin.measure.neck("USB_D+")` returns the narrowest width along a net; `kelvin.measure.coverage({net:"GND", layer:"In1.Cu", box})` returns the fraction of a box covered by filled copper.
- `render {box, marks: [{at, label}, {from, to, label}, {box, label}], save: "review/f1.png"}` draws callouts, writes the PNG inside the project folder and still returns the image. j3 spent about 15 calls and a hand-written PNG encoder on three pictures.

## Findings covered

| Id | Sev | One line | Anchor in the live tree (commit `fbc72a129`) |
| --- | --- | --- | --- |
| AXT-15 | S2 | No measurement and no annotated picture: j3 calls 17, 21, 38 to 53 | no `measure` anywhere in `crates/engine/src/ax/`; `RenderArgs` has `deny_unknown_fields` and no `marks` or `save` (`crates/ax/src/ax/picture.rs:70-88`); the image goes to the model only (`Picture`, `Drawing::finish`, `picture.rs:124`) |

## How the code works today

**Geometry.** KiCad's clearance test asks each item for its effective shape and calls `Collide(otherShape, clearance, &actual, &location)`. The port has the same pieces: `Track::effective_shape(layer, board)` (`crates/engine/src/pcb/track_geom.rs:51`), `Pad::effective_shape(shapes, layer, flash, board)` (`pad_geom.rs:404`), `Shape::effective_shape(max_error)` for graphics (`shape_geom.rs:388`), and `collide_seg`/`collide_point` with `actual` and `location` out-parameters in `crates/engine/src/geom/shape.rs:228,243` and the compound, rect, segment shapes. The DRC copper clearance test is the model for how two items are compared on one layer (`crates/engine/src/pcb/drc/`, find the copper clearance provider with `rg -n 'CopperClearance\|copper_clearance' crates/engine/src/pcb/drc`).

**Pictures.** `render` parses `RenderArgs { view, focus, violation, box, sheet, annotate, size }` (`picture.rs:70-88`), builds a `BoardDraw` with `layers: Vec<Annotated>` (`Labels`, `Lines`, `Drc`) and `mark: Option<(String, V2)>`, and draws through helper functions `mark`, `ring`, `beside`, `label` (`picture.rs:664-678`) into an overlay of four scene layers (halo, marks, ratsnest, labels; `Overlay::add`, `:64`). The reply is `Picture { view, sheet, box_mm, size, revision, drawn }` plus one PNG. `size` is capped at 1000 px (`render_schema`, `ax/surface.rs:122`; default 800). There is a precedent for writing a picture to a file inside the project: `kelvin.export.layers({file, picture:true})` (`crates/plugins/src/export/layers.rs`, written through `crates/plugins/src/outputs.rs`, which confines the path).

## Work, in order

1. **`measure(a, b, opts)`** in `crates/engine/src/ax/measure.rs`. `a` and `b` are names, handles or ids resolved by `Names` (a part, a pad `U1.3`, a net, a track or via id, a zone, a footprint courtyard `C2:courtyard`, `outline` for the board edge) or a point `[x, y]` in mm. Behaviour:
   - For each pair of copper items, take every layer both are on; build both effective shapes on that layer; call the shape collision with clearance 0 and read `actual`; report the minimum over layers: `{gap_mm, layer, a: {id, text}, b: {id, text}, from: [x, y], to: [x, y], rule_mm, margin_mm}` where `rule_mm` is the clearance that the DRC would apply to this pair on this layer (use the engine's own constraint lookup: `rg -n 'fn clearance\|ClearanceConstraint' crates/engine/src/pcb/drc` and call it; do not re-derive net class values) and `margin_mm = gap_mm - rule_mm`. Zones: use the filled polygons of that layer. Same net: `rule_mm: null` and `note: "same net"`.
   - A net against a net: the minimum over all item pairs, found with the DRC's spatial index, not a double loop (a 2,000 track net against a 2,000 track net must finish in under 1 s).
   - An item against the outline: `b: "outline"` uses the `Edge.Cuts` shapes and the `copper_edge_clearance` constraint.
   - `gap_mm` is negative for overlap; rounding: 3 decimals, as the DRC prints `actual`.
   - The number must equal what KiCad prints. Oracle for the test: seed a board with two parallel tracks 0.068 mm apart (the j3 case), run `kicad-cli pcb drc` through the wrapper, and read `actual` from the JSON `clearance` violation; `measure` must agree to 1 nm of the integer value. The DRC reports actual only below the rule, so the seed uses a rule of 0.2 mm.
2. **`measure.neck(net, {layer?})`**: for the tracks and vias of one net (and per layer when asked): `{neck_mm, at: [x, y], layer, item: {id}, vias: n, track_mm: {min, max}, length_mm}`. The neck is the narrowest track width along the net, and the narrowest of the via drill and pad annular ring where the net changes layer; filled zones are not measured in this version and the reply says `zones: "not measured"` when the net has a pour (do not claim a neck through copper that was not checked, checklist E3). `at` is the middle of the narrowest segment.
3. **`measure.coverage({net?, layer, box? | zone?})`**: fraction of the box (or of a zone's outline) covered by filled copper of that net on that layer, from the engine's polygon operations on the zone fills (`crates/engine/src/geom/clipper`, the same intersection used by the fill itself): `{coverage: 0.87, area_mm2, covered_mm2, islands: n, largest_hole_mm2, at_hole: [x, y]}`. Stale fills (a zone marked dirty, `crates/engine/src/core/pcb_zone_damage.rs`) must be reported as `fill: "stale"` rather than measured: refill first (the reply says so).
4. **`kelvin.measure` in the sandbox** (`reads.rs`, `facade.rs`, `prelude.js`, `kelvin.d.ts`): `kelvin.measure(a, b, opts)`, `kelvin.measure.neck`, `kelvin.measure.coverage`. Read-only, mm in and out (the facade rule of the d.ts header). Reply budget 400 bytes each. Add three lines to `search` docs via the d.ts blocks (A3c's block search).
5. **`render {marks, save, show}`** (`picture.rs`, `ax/surface.rs`):
   - `RenderArgs` gains `marks: Vec<Mark>` with `Mark = {at: [x,y]} | {from: [x,y], to: [x,y]} | {box: [x1,y1,x2,y2]}`, each with `label: string` (at most 24 characters) and optional `color: "red"|"orange"|"yellow"|"green"|"cyan"|"magenta"` (default cycles red, orange, yellow); at most 24 marks; coordinates in mm on the board (`view: "board"`) or on the page (`view: "schematic"`). Add `Annotated::Marks` next to `Labels`, `Lines`, `Drc`; draw `at` with the existing `ring` and `label`, `from/to` as a line with a label at its middle (`Annotated::Lines` draws lines already: reuse), `box` as four lines with the label at the top left. Marks outside the frame are listed under `drawn` as `outside the frame: <label>`; if `box` is not given and marks are, the frame is the bounding box of the marks plus 5 mm, so the agent can say only `render {marks}` and get a legible crop.
   - `save: "<relative path>"`: write the PNG bytes of this picture to that path; the path must be relative, inside the project folder (the folder of the open `.kicad_pro`) and end in `.png`; parent folders are created; refuse an existing file that is not a PNG; refuse `..` and absolute paths with "pictures are saved inside the project folder". Reuse the confinement of `crates/plugins/src/outputs.rs`. Reply adds `saved: {path, bytes, px: [w, h], box_mm}`. `show: false` returns no image to the model (saves its image tokens when the agent only needs the file). The picture is the same pixels as the one shown.
   - `size` cap stays 1000 for the image sent to the model; a saved picture may be larger: `save_size` up to 2400 px long side (default: `size`). A saved 2400 px picture costs nothing in model tokens when `show: false`.
   - `render_schema` gets `marks`, `save`, `show`, `save_size`; the tool description gains one clause (A5 sets the words). The `deny_unknown_fields` stays.
   - Tests: `a_saved_picture_is_a_png_inside_the_project_and_has_the_marks` (decode the PNG header and size; assert the mark pixels near the converted coordinates: pixel to mm round trip within one grid unit, which is checklist I2); `a_save_outside_the_project_is_refused` (guards a sandbox limit; break: drop the confinement); `a_mark_outside_the_frame_is_listed_not_dropped`.

## Proof

- Before: j3's calls 17, 21, 38 to 53 (`~/kelvin-build/audit/ax-runs/j3`, `analyze.py j3 --calls`): a hand-written distance function, a grid sample for the plane coverage, a search for PIL, ImageMagick, Swift, rsvg, Inkscape, and a Python PNG encoder. After: `do {code: "return kelvin.measure('<track id>', '<track id>')"}` returns the 0.068 mm gap; `render {marks: [...], save: "review/f1.png", show: false}` writes the file; one call each. Paste the replies.
- Oracle test for `measure` against `kicad-cli pcb drc` as described in step 1 (`#[ignore]` without `KICAD_CLI`; run in the lane gate). Break: use centre distance instead of edge distance.
- Tests: `measure_net_to_net_finds_the_closest_pair_on_a_large_net` (property: result equals the brute force on 200 random tracks; break: use the first pair), `neck_is_the_narrowest_track_and_says_zones_were_not_measured`, `coverage_of_a_full_pour_is_one_and_of_an_empty_box_is_zero` (hand-computed), `coverage_of_a_stale_fill_says_stale`.
- UI-free: no scene to render; the picture tests decode the PNG in the test.

## Out of scope

- A text or SVG output for pictures; schematic callouts beyond marks at points (the `view: "schematic"` marks work with the same code path; no extra schematic features).
- Zone neck and bridge width.
- The checks themselves (`check {review}`: a later package).

## Owner decisions

None.

## Dropped

None.
