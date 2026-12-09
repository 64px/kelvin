# A6f Read the settings you can set: four missing `setup` pages

| | |
| --- | --- |
| Track | Agents, second pass |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group A-3 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Ember 1.1: four small readers that mirror setters in the same folder; each has a file in `crates/engine/src/core/setup/` as its pattern. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group A-3 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: orchestrator |
| Size | S, about 350 changed lines (about 150 code, 200 tests) |
| Depends on | A3c (`kelvin.rules()` and the recipe row that points at `setup`) |
| Blocks | A9d (the `setup` family reads back what it set) |
| Owns | `crates/engine/src/core/setup.rs` (the `PAGES` list and the `read_page` match: four lines each), `crates/engine/src/core/setup/plot_settings.rs`, `layer_presets.rs`, `viewports_2d.rs`, `viewports_3d.rs` (one `read_` function each), `crates/engine/src/core/pcb_origin.rs` (the title block reader) |
| Shares | `setup.rs` with U4l and W2B (settings dialogs, which call `read_page`); `recipes.tsv` with A3c |

## Outcome

- `query("setup", {page: "plot_settings"})`, `"layer_presets"`, `"viewports"` and `"title_block"` return the values in the form that `plot_settings.set`, the layer-preset command, the viewport commands and `board.set_title_block` take. An agent can set, read back and see that the value is what it wrote.
- `search "plot settings"` and `search "title block"` find the page names, because the page list is the `values` of the `page` argument of `setup` (`setup.rs:339`).

## Findings covered

| Id | Sev | One line | Anchor (commit `defff1147`) |
| --- | --- | --- | --- |
| AG-06 | S3 | four setters without a page | `crates/engine/src/core/setup.rs:303-327` `PAGES`, `:352` `read_page`; `setup/plot_settings.rs:38`; `setup/layer_presets.rs:15`; `pcb_origin.rs:12` |

## How the code works today

- `read_page(page, file, board_file)` (`setup.rs:352`) is one `match` over page names; each arm calls a `read_*` function in a file of `core/setup/` (for example `board_rules::read_teardrops`). The same function feeds the Setup dialogs of the app, so a page that is added here is also readable by the app. The reply of a page has the shape of the arguments of its setter, so the agent can edit it and send it back.
- `plot_settings.set` takes 20 arguments (`plot_settings.rs:38-80`); its table of boolean fields is at `:21-36` (name and a field accessor). The project file holds the same values (`ProjectFile` plot section; the executor reads the field names from `plot_settings.rs` and `crates/engine/src/project/project_file.rs`). Layer presets live in `ProjectFile` `board.layer_presets` (`layer_presets.rs:1` names the KiCad source `presetsToJson`). The title block is on the board file (`pcb_origin.rs:12` writes it); the schematic one is `schematic.set_page_settings` (`sch_page.rs:21`), and whether a reader of the schematic's title block exists is not verified.
- The `setup` query takes `ReadScope::Any` (`setup.rs:333`), so it runs in a read-only session.

## Work, in order

1. **Plot settings.** `read_plot_settings(file)` returns the object that `plot_settings.set` takes, with `layers` as names. Reuse the field table at `plot_settings.rs:21-36` for the booleans so that the reader and the setter cannot drift: one table, two directions. Register `"plot_settings"` in `PAGES` and `read_page`.
2. **Layer presets.** `read_layer_presets(file)` returns the user presets in the order of their names, as `layer_presets.rs:15` takes them. Page `"layer_presets"`.
3. **Viewports.** `read_viewports(file)` returns the 2D viewports and the 3D viewports from `viewports_2d.rs` and `viewports_3d.rs` in one page `"viewports"` with two keys. Read the setter commands in those files first to name the keys the same.
4. **Title block.** `read_title_block(board)` returns title, date, revision, company and the nine comments as `board.set_title_block` takes them. Page `"title_block"`. For a design with a schematic and no board, return the title block of the root sheet only if its reader exists; otherwise the page says `board only` in its reply and the progress file lists the schematic one.
5. **Recipe.** One row in `recipes.tsv`: "what are the plot settings" and "read the project settings" point at `setup`.

## Proof

| Finding | Before | After |
| --- | --- | --- |
| AG-06 | `query("setup", {page: "plot_settings"})` returns "no such page" | the four pages return the values; a set then a read gives the same object |

- `setup_page_round_trips_what_the_setter_wrote` (a property over the four pages: set a value, read the page, set the page back, read again; the two reads are equal; logic that no gate reaches, with an expectation from the setter's own input). Break: skip one field in a reader; the round trip differs.
- `plot_settings_read_names_layers_not_numbers` (pins the form: layers by name, as the setter takes them). Break: return the layer ids.
- No test of the page list against itself.

Gate: `cargo xtask roundtrip` untouched (readers only).

## Out of scope

Pages for the settings that only the app owns (window layout, preferences, D6). The schematic title block if no reader exists. A writer for any page.

## Owner decisions

None.

## Dropped

Nothing. Not verified: whether the schematic title block has a reader; the executor greps `title_block` in `crates/engine/src/core/sch_*` first.
