# A6c Read back what was made: the fab package as data and pictures, a 3D view in `render`

| | |
| --- | --- |
| Track | Agents, second pass |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group A-3 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Ember 1.1: every check and field is spelled out below, and the readers and the rasteriser it uses exist; Sonnet 5.5 reviews the verdict rules. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group A-3 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 |
| Size | M, about 900 changed lines (about 450 code, 100 d.ts and recipes, 350 tests and fixtures) |
| Depends on | A3e (`kelvin.fab` and the plain KiCad fab files that this package reads), A3d (PNG save and marks in `render`), A8c (reply budget) |
| Blocks | A9d (the `fabcheck` family), A9a (the review reads its verdict) |
| Owns | `crates/plugins/src/export/fab_check.rs` (new), `crates/plugins/src/export/mod.rs` (one registration), `crates/ax/src/ax/picture.rs` (the `3d` view only), `crates/ax/src/ax/surface.rs` (`render_schema` enum), `crates/plugins/src/prelude.js` and `crates/plugins/kelvin.d.ts` (one block each), `crates/engine/src/ax/recipes.tsv` (two rows) |
| Shares | `picture.rs` and `surface.rs` with A3d (first); `prelude.js`, `kelvin.d.ts`, `host.rs` with the other agent packages (separate blocks, order by package id) |

## Outcome

- `kelvin.fab.check({folder})` reads the Gerber, drill and job files that are in `folder` and returns, per file, its layer function, bounding box in mm, counts of flashes, draws and regions, and for drill files the holes by diameter and plating. It compares the package with the open board and answers `{ok, problems}`: a missing copper layer, an outline that differs from `Edge.Cuts`, a drill count that differs from the board's, an empty layer, a file that does not parse.
- `kelvin.fab.check({folder, picture: true})` also draws each file to a PNG inside the project and shows the pictures in the reply.
- `render {view: "3d", side, size}` returns the plain 3D board picture that `kelvin pcb render` draws, so an agent without a shell (the agent bar of the app has none) gets it. Footprint and symbol pictures are built only under the condition of step 5.
- `render {layers: [...]}` returns a picture of the named layers with no file left in the project (the `layers/*.png` that `kelvin.export.layers` writes were removed by the agent in 3 of 32 shell calls of the tuned runs).
- After a fab export an agent can say what the files hold without opening them as text, and a wrong package is found by the agent, not by the fab house.

## Findings covered

| Id | Sev | One line | Anchor (commit `defff1147`) |
| --- | --- | --- | --- |
| AG-03 | S2 | The fab package cannot be read back; there is no Gerber viewer for agents; `render` has only `board` and `schematic` and at most 1000 px; the 3D render is shell-only | `crates/engine/src/gerber/mod.rs:62` `read_gerber`, `:70` `read_excellon`, `gerber/raster.rs:663-708` (`bounds`, `render`); `crates/ax/src/ax/surface.rs:108` `render_schema`; `crates/plugins/kelvin.d.ts` `render3d` doc ("run `kelvin pcb render` in a shell") |

## How the code works today

- `read_gerber(bytes) -> GerberImage` and `read_excellon(bytes, defaults) -> GerberImage` (`crates/engine/src/gerber/mod.rs:62,70`). `GerberImage` (`image.rs:122`) holds `items` (`DrawItem`), `apertures`, `layer_params`, `attributes`, `net_names`, `messages` (parse problems), `file_function: Option<FileFunction>` (X2 `.FileFunction`, `x2.rs:63`, `params` strings such as `Copper`, `L1`, `Top`), `drill_comment_function`, `metric`, `md5`. `read_job_file(text)` parses the `.gbrjob` (`gerber/job.rs:12`).
- The rasteriser: `GerberImage::scene()` (`raster.rs:501`), `Scene::bounds()` (`:663`), `Viewport::covering(&Bounds, pitch)` (`:56`), `Scene::render(&Viewport) -> Bitmap` (`:708`), `Bitmap::to_gray(factor)` (`:150`). The app's viewer draws the same images (`crates/app/src/gerbview/display.rs`). Nothing in `crates/ax` or `crates/plugins` calls them.
- The plain 3D render is the job `Job::PcbRender` (`crates/ax/src/cli/mod.rs` `command_path`, file `crates/ax/src/cli/pcb_render.rs`, 406 lines). `kelvin.export.render3d` is the studio picture (`crates/plugins/src/export/render3d.rs:58`). `render` draws board and schematic through `crates/ax/src/ax/picture.rs` and `crates/cli/src/render.rs`; the size is capped at 1000 px (`ax/surface.rs` `render_schema`, `size`).
- The export host operations pattern is `host.rs:245` (`"export_fab"`: `permissions.require(BoardRead)`, `FilesWrite`, then a function in `crates/plugins/src/export/`). A PNG that goes into the reply uses `crates/plugins/src/picture.rs` (`picture: true` in `export_layers`).
- Not read: `pcb_render.rs` in detail, and whether `crates/render` can draw a footprint or a symbol on their own. Step 5 depends on it.

## Work, in order

1. **The reader.** New `fab_check.rs`: list the files of `folder` (no recursion), sort by name, and classify each by extension and by the X2 attribute: Gerber (`.gbr .gtl .gbl .gts .gbs .gto .gbo .gm1 .gko ...`, anything whose first lines hold `%FS`), Excellon (`.drl`), job (`.gbrjob`), other (listed as `other`, not an error). Read each with the matching reader, with a size cap of 64 MB per file (a bigger file is reported as skipped with its size, not read).
2. **Per-file facts.** `{file, kind, function: "Copper,L1,Top" | null, units, bbox_mm: [x1,y1,x2,y2], flashes, draws, regions, apertures, problems: [GerberImage.messages, at most 3]}`; for Excellon `{holes: [{diameter_mm, count, plated}], total}`. Bounding box from `Scene::bounds()` converted by `IU_PER_MM`. Do not invent a count the image does not hold: take the numbers from `items` by their `DrawItem` kind.
3. **Compare with the board.** Rules, each producing one `problems` row `{check, detail, fix}` and nothing else:
   - `copper_layer_missing`: for each copper layer of the board (`kelvin.layers()`), one Gerber whose `function` has `Copper` and the layer index or name. Fix names the layer and the call `kelvin.fab({folder})`.
   - `outline_differs`: the bbox of the `Profile` file (or the `Edge.Cuts` file) against `kelvin.board.outline()` bbox, more than 0.01 mm apart on any side.
   - `drill_count_differs`: total drilled holes against the board's pads with a drill plus vias plus mounting holes, counted with `kelvin.find` kinds `pad` and `via` (`drill > 0`); report both numbers. Plated and non-plated are compared separately only if the drill files are split by plating (name `NPTH`); otherwise compare the sum.
   - `layer_empty`: a copper or silkscreen Gerber with zero items while the board has items on that layer.
   - `file_unreadable`: a file whose `messages` are not empty and whose `items` are empty.
   `ok` is true when `problems` is empty. Never say `ok` for a folder with no Gerber file: answer `problems: [{check: "no_fab_files", ...}]`. Trap: do not read the board file for any of this; use the open design's data, because the point is to catch a package that is out of date against the design in memory too (say so in `problems` when the engine has unsaved changes: `unsaved_design`).
4. **Pictures.** With `picture: true` draw each Gerber to a PNG: `viewport = Viewport::covering(&bounds, pitch)` with `pitch` chosen so the long side is 1,000 px (a smaller size when a file is small), `render` then `to_gray` then PNG with the encoder that `crates/plugins/src/picture.rs` uses. Write them to `<folder>/check/<file>.png` inside the project (the containment of `outputs.rs:88`), show at most 4 in the reply and list the rest. Black ink on white. Trap: a Gerber with negative polarity (`image_negative`) must be inverted; the viewer does it in `display.rs`; reuse its rule, do not guess.
5. **The 3D view and the small views.** In `picture.rs` add the view `3d` to `RenderArgs` and call the code that `Job::PcbRender` calls (`crates/ax/src/cli/pcb_render.rs`), with `side` (`top`, `bottom`), `size` and the default KiCad camera. Add `3d` to the `view` enum in `render_schema`. `render {layers: ["F.Cu", "B.Cu"]}` returns a picture of the named layers without writing a file: `kelvin.export.layers` always writes `layers/*.png`, and the transcripts show agents deleting them (AG0 section 4b, tally 2: 3 of 32 shell calls in `axeff8`). Reuse the layer drawing of `kelvin.export.layers` (`crates/plugins/src/export/`; the executor reads the function) and return the image, no file. Footprint and symbol views: only if `crates/render` already has a function that draws a standalone `Footprint` or `Symbol` (read its public items first); then add `view: "footprint"` with `of: "Lib:Name"` and `view: "symbol"` the same way, 800 lines at most across the package. If not, do not build a scene: write "footprint and symbol pictures: not built, reason" in the progress file and leave AG-03's last clause open.
6. **JavaScript, types, recipes.** `prelude.js`: `kelvin.fab.check` as a property of the `fab` function that A3e adds. `kelvin.d.ts`: the block with the reply type. `recipes.tsv`: "check the fab package" and "look at the board in 3D".

## Proof

| Finding | Before | After |
| --- | --- | --- |
| AG-03 | in `do`, no call can say what a folder of Gerber files holds; `render {view: "3d"}` is refused as a bad enum | `kelvin.fab.check({folder})` on a package written by `kelvin.fab` for a corpus board answers `ok: true` with the real counts; `render {view: "3d"}` returns a PNG |

New tests (fixtures: a package written once from a small corpus board by the A3e code; a copy with one change each):

- `a_package_that_matches_its_board_checks_clean_with_the_counts_of_the_files` (checks logic against values read independently): the expected hole count and the copper layer set are taken from KiCad's own `pcb export drill` and `pcb export gerbers` of the same board (run once through the `kicad-cli` wrapper that `AGENTS.md` names, never typed directly) and stored as a small fixture; the verb must equal them. Break: count flashes as draws; the totals differ.
- `a_deleted_copper_layer_and_a_moved_outline_are_each_one_named_problem` (pins the rules): remove `B_Cu.gbl` from a copy; shift the `Edge_Cuts` file by 0.05 mm; expect exactly `copper_layer_missing` and `outline_differs`, nothing else. Break: raise the tolerance to 1 mm; the second case passes silently.
- `an_empty_folder_is_not_ok` (guards the honest verdict): a folder with no file answers `no_fab_files`, not `ok: true`. Break: return `ok` when `problems` is empty without the check.
- `a_negative_polarity_layer_is_drawn_inverted` (pins a drawing rule): hand-built 20-line Gerber with `%LPC*%`; the picture's centre pixel is the expected one. Break: ignore polarity.
- `render_3d_returns_a_png_of_the_requested_side` (guards a contract of the tool): top and bottom differ and have the size asked.

Pictures: the executor opens one fab-check PNG and the 3D PNG for the same board and checks them by eye against `kelvin pcb render` output; the reviewer sees the same. No `--snap` scene is changed (no `crates/app` change).

## Out of scope

- Writing fab files: A3e. The preflight verdict that `kelvin.fab` returns: A3e. A pass over the fab house's own rules: C1, C3, C6.
- A viewer for Gerbers as a person's tool: the app has one.
- STEP, GLB and other 3D exports: `kelvin.export.model` stays.

## Owner decisions

None.

## Dropped

Nothing. Not verified: that `Scene::render` is cheap enough for a 12-layer board at 1,000 px inside one tool call; the executor times it on the largest corpus board and writes the number in the progress file; over 5 s the pictures become an opt-in per file (`files: [...]`).
