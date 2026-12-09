# A3c Library queries, schematic reads, discovery, the typed API and input examples

| | |
| --- | --- |
| Track | Agents |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group A-2 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5: new read verbs and the `search` ranking set the shape every later agent works against; the recipe table needs judgement about what a real job needs. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group A-2 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: orchestrator |
| Size | L, about 1,450 changed lines (about 650 code, 250 data and docs, 550 tests and fixtures) |
| Depends on | A2b (net display, handle index), A3a step 3 (`find` kind `shape`) |
| Blocks | A3b (uses `lib.symbol`, `lib.pick`), A5 |
| Owns | `crates/engine/src/ax/library.rs` (new), `crates/engine/src/ax/find.rs` (kinds `pin`, `label`, `sheet`, `field`), `crates/engine/src/ax/reference.rs` (ranking, recipes), `crates/engine/src/ax/recipes.tsv` (new), `crates/engine/src/ax/search_needs.tsv` (new), `crates/plugins/src/reads.rs` and `facade.rs` (host ops), `crates/plugins/src/prelude.js` (`lib`, `rules` blocks), `crates/plugins/kelvin.d.ts` (blocks), `crates/ax/src/ax/surface.rs` (`search_schema`), `crates/cli/src/surface.rs` (input examples) |
| Shares | `find.rs` with A2b (first) and A3a (first); `prelude.js` and `kelvin.d.ts` with A2b, A3a, A3b, A3d (order A2b, A3a, A3c, A3b, A3d); `surface.rs` text with A5 (last) |

## Outcome

- An agent asked for "an ESP32-C3 board" can learn symbol, pin names, pin numbers, electrical types, the default footprint, its pads and courtyard from the default surface in one or two calls of at most 2.5 KB, with no shell and no KiCad install beside Kelvin (j1 used twelve shell calls on KiCad's install for this).
- `kelvin.find` answers schematic questions as well as board questions: pins with their nets and positions, labels, sheets, fields and notes by text; `kelvin.rules()` returns the project's rule values as data.
- `search` returns at most 5 hits per need, each with a signature that has the types and units, and starts with a "recipe" when the words ask how to do a job ("start a design", "route a board", "make a fab package"). The first two queries of j1 returned 4 and 5.5 KB; they return under 1.5 KB.
- `search {query: "kelvin.find"}` returns the typed signature and doc of that API member, so the 16 KB `kelvin.d.ts` is never loaded whole.
- The four tool schemas carry `examples`, measured on the A1 suite before they stay.

## Findings covered

| Id | Sev | One line | Anchor in the live tree (commit `fbc72a129`) |
| --- | --- | --- | --- |
| AXT-02 | S1 | The agent went to KiCad's install for pins and footprint pads: twelve shell calls | `search` returns commands only (`crates/engine/src/ax/reference.rs:28` `engine_docs`); queries exist but are not offered: `library.search`, `library.item`, `library.list`, `library.items` (`crates/engine/src/core/queries.rs:149-182`, args `crates/engine/src/core/library.rs:18` `ITEM_ARGS`, `:83` `SEARCH_ARGS`) |
| AXT-03 | S2 | `search` is the discovery path and it is expensive: 454 matches showing 30 at 4 to 5 KB; single commands asked by exact name | `crates/engine/src/ax/reference.rs:108` `search`, `:134` `ranked`; limit 8 default in `search_schema` (`crates/ax/src/ax/surface.rs:144`), `limit` 30 and 40 passed by the agent |
| AXT-14 | S2 | Reading a schematic still means reading the file: 17 shell calls in j3 | `find` kinds `part symbol pad net track via zone` only (`crates/engine/src/ax/find.rs:48-75`); `find_schema` enum (`crates/ax/src/ax/surface.rs:79`) |
| RES-10 | S2 | Typed API on demand: the 16 KB `kelvin.d.ts` is written beside the skill and the skill says not to load it when MCP is connected; the agent has no typed view | `crates/plugins/kelvin.d.ts`; `crates/ax/src/ax/shell.rs:377` `skill` |
| RES-09 | S2 | `input_examples` missing from every tool (checklist C5: 72 to 90 % on complex parameters in Anthropic's test) | `crates/cli/src/surface.rs:38-65` (`do_schema`, `open_schema`), `crates/ax/src/ax/surface.rs:60-154` |

## How the code works today

**Library.** `engine.libraries()` holds the project's and the stock library tables. The query `library.search {kind, text, limit, footprint_filter_for}` ranks with KiCad's chooser rules; `library.item {kind, lib_id}` returns "one library symbol (fields, description, keywords, datasheet, footprint filters, units, and every pin) or one library footprint (description, keywords, attributes, pads, layers, and 3D model names)" (`queries.rs:171`). Both are reachable from a script as `kelvin.query("library.search", {...})` today (`policy::refusal` does not block them: `crates/plugins/src/policy.rs:148`), but their replies are the engine's full shapes (all fields, all pins), and nothing in the always-on text or `search` tells an agent they exist for a job like "find an ESP32-C3".

**Search.** `reference::search(docs, query, limit)` (`reference.rs:108`) splits the query on `;` and `,` into intents, scores each doc by name parts (10), name prefix (6), about-text words (2), exact name (+100), and interleaves the intents. `docs` are `engine_docs()` (every command and query, 489 names) plus the `kelvin.*` calls of the d.ts (`crates/ax/src/ax/mod.rs:25`). The reply is one line per hit `name(sig) [via] gist` and, with an exact name or `detail`, the arguments.

**find.** `find.rs` has `Kind` (part, symbol, pad, net, track, via, zone; A3a adds shape), a `Query` with filters `ref value net layer near radius box fields limit`, a per-kind default and optional field list (`:63-67`), and one function per kind. Rows are mm. The `symbol` kind exists (`ref,value,sheet,x,y` plus `lib unit id`).

**Rules.** The project's rule values live in the `.kicad_pro` JSON (`board.design_settings`, `net_settings`) and in `.kicad_dru`; `board.inspect_constraints` reports the constraints of one item (`search` j1 call 48). There is no read that returns them as data.

## Work, in order

1. **The library card** (`crates/engine/src/ax/library.rs`, new). Pure functions on top of `engine.libraries()`:
   - `symbol_card(lib_id) -> SymbolCard { id, description, keywords, datasheet, footprint, units, pins: Vec<PinRow{n, name, kind, unit, side}> , w_mm, h_mm }`; `kind` is KiCad's electrical type name (`power_in`, `bidirectional`, `passive`, ...); `side` is `left|right|top|bottom` from the pin's angle and position (`pin_groups` is not computed).
   - `footprint_card(lib_id) -> FootprintCard { id, description, pads: Vec<PadRow{n, kind: smd|thru|npth|connect, shape, x, y, w, h, drill}> (at most 40 rows: collapse pads that share number and size into one row with `count`), size_mm, courtyard_mm, notes: Vec<String> (user text on `Dwgs.User`/`Cmts.User` of the footprint, at most 3: this is where "PCB Edge" lives, j1 calls 37 and 38), models: Vec<{name, present: bool}> (at most 3) }`.
   - `find_cards(kind, text, limit, for_symbol) -> Vec<Hit{id, description, pins|pads, footprint}>` through the existing `library::search` ranking (do not re-implement it).
   - `pick(need: &str) -> Pick { symbol, footprint, value, model: bool, note }`: a small deterministic parser for "cap 100nF 0603", "res 10k 0603", "led red 0603", "diode 1N4148 sod-123", "ind 10uH 0805", "hole M2", "button smd", "header 1x04". Table of kinds to `Device:C`, `Device:R`, `Device:LED`, `Device:D`, `Device:L`, `MountingHole:MountingHole_2.2mm_M2`, `Switch:SW_Push`, `Connector_Generic:Conn_01x04`; packages to the stock footprint names by KiCad's naming rule (`Capacitor_SMD:C_0603_1608Metric`, `Resistor_SMD:R_0603_1608Metric`, `LED_SMD:LED_0603_1608Metric`; imperial size to metric code table 0402/1005, 0603/1608, 0805/2012, 1206/3216). Every pick is checked to exist in the libraries; a miss returns `{error, closest: [...]}`. Anything the table does not know is refused with "use lib.find". The table lives in a `const` array, not in JSON, and has no entry copied from a benchmark task.
   - Budgets (bytes of the TOON reply): `symbol_card` at most 2.5 KB (cap 60 pin rows then `pins_more: N` and a `pins: "pattern"` filter argument; pattern is a glob over name or number), `footprint_card` at most 2 KB, `find_cards` at most 1.5 KB for 5 hits.
   - Tests (logic no gate reaches, expectation from KiCad's own library files): `symbol_card_lists_the_pins_of_a_stock_symbol_as_its_file_does` (compare `pins` count and each name and number with a minimal parser of the `.kicad_sym` text in the test, for `Device:R`, `Connector:USB_C_Receptacle_PowerOnly_6P`, and one 40-pin module; break: swap name and number); `pick_maps_a_need_to_stock_names_that_exist` (property over 30 needs; every result exists in the library); `a_card_is_within_its_byte_budget` for the largest stock symbol (property).
2. **Host ops and `kelvin.lib`** (`facade.rs`, `reads.rs`, `prelude.js`): `kelvin.lib.find(text, {kind: "symbol"|"footprint", limit: 5, for: "Lib:Sym"})`, `kelvin.lib.symbol(id, {pins: "EN|IO*"})`, `kelvin.lib.footprint(id)`, `kelvin.lib.pick(need)`, `kelvin.lib.libraries({match})` (nicknames with counts; at most 40, then `more`). All are read-only and need no permission beyond `board.read`-free `Any` scope (as `library.*` queries have today: `ReadScope::Any`, `queries.rs:182`). Add to `kelvin.d.ts` with one example each. In an attached session these run in the app's engine like every other read.
3. **Schematic `find` kinds** (`find.rs`):
   - `pin`: rows `{pin: "U1.3", name, type, net, x, y, sheet, id}` (`x`,`y` mm in sheet coordinates, `net` as the schematic names it, `unit`); filters `ref`, `net`, `near`, `box`, and a new `name` glob (the pin name). Default fields `pin, name, net, type`; optional `x y sheet id unit`. A symbol with 200 pins at default fields is under 6 KB: apply the existing `limit` (default 50) and say `matches`.
   - `label`: `{text, scope: local|global|hier, sheet, x, y, net, id}`; filters `net` (glob over text), `near`, `box`.
   - `sheet`: `{sheet: "/CH1/", page, file, parts, labels}` (the hierarchy; at most 40 then `more`).
   - `field`: rows over symbol fields and text notes: `{ref, field, text, sheet, x, y}`; the filter `text` is a glob over the text (note and field search); `field` filter names the field (`Datasheet`, `Description`, `Value`, user fields).
   Extend `Query`, `Kind`, the per-kind `(default, optional)` tables (`find.rs:63-75`), `find_schema` enum, the `plural` table in `prelude.js:~264` and the d.ts. Do not change the semantics of the existing kinds. Test (logic against an expectation outside the code): `find_pin_gives_the_net_a_netlist_export_gives` on the `pic_programmer` schematic: for 30 pins the `net` equals the net that `kicad-cli sch export netlist` assigns (strip a leading `/` on both sides; `#[ignore]` without `KICAD_CLI`). Break: return the label text instead of the net.
4. **`kelvin.rules()`** (`reads.rs`, `prelude.js`): returns `{board: {min_track_mm, min_clearance_mm, min_via_diameter_mm, min_via_drill_mm, min_annular_mm, min_hole_to_hole_mm, min_copper_edge_mm, min_silk_clearance_mm}, classes: [{name, track_mm, clearance_mm, via_mm, via_drill_mm, diff_width_mm, diff_gap_mm, nets: n}], patterns: [{pattern, class}], layers: n, stackup: [{layer, type, thickness_mm}] (at most 20), custom_rules: "file name and rule count or none", severities_changed: [rule: from -> to] (at most 10)}`, 1.5 KB at most. Source: the same project settings the app's Board Setup reads (`crates/engine/src/core/setup/`; find the typed accessors with `rg -n 'min_clearance|MinClearance' crates/engine/src/core/setup`). j3 spent shell calls on this (the `.kicad_pro` read by Python).
5. **Search that is cheap and task-shaped** (`reference.rs`, `recipes.tsv`, `search_schema`):
   - Default `limit` 5 (was 8), hard cap 10 whatever the agent passes; when `matches > shown`, the reply says `matches: 454, shown: 5; add words, or search an exact name` and nothing else (no 30 or 40 rows). Each hit line keeps `name(sig) [via] gist` with `sig` showing types and units (`at: [x,y] mm`), required arguments first.
   - Recipes: a TSV `crates/engine/src/ax/recipes.tsv` of about 25 rows `words<TAB>title<TAB>calls` where `calls` is a `;`-separated list of API names in order, for example `start new design project<TAB>start a design<TAB>do {path, create:true}; kelvin.lib.find; kelvin.build; kelvin.board.setOutline`. A query whose words match a recipe's words (any two) returns the recipe first as `recipe: <title>` plus its call list, then the ranked hits. The recipes are written from the real traces of the three jobs (`~/kelvin-build/audit/ax-runs/j1..j3`) and from the engineer-facing verbs of A3 (`build`, `lib.*`, `measure`, `fab`, `render {marks}`); no recipe may name a part, net or file of a benchmark task, and the file is reviewed against `xtask/src/bench_ax/tasks*.rs` (a test greps the strings `C50`, `U2.14`, `pic_programmer`, `multichannel`, `StickHub` out of it).
   - `search` of a name that begins `kelvin.` (or an `api:` prefix) returns the typed block of that member from `kelvin.d.ts`: split the d.ts at build time into blocks (a doc comment plus the declaration that follows; parse by the blank-line and `/** ... */` structure of the existing file; unit-test that every `declare function` or member has a block) and match by exact name first, then by prefix (`kelvin.board.` lists the members). Reply at most 1.2 KB per block. `search {query: "types"}` lists the type names, `search {query: "type:Footprint"}` returns that type. This is the "typed API on demand" of checklist F4 without a new tool.
   - Measurement (checklist J1): `crates/engine/src/ax/search_needs.tsv` has 50 needs in natural language with the expected top-3 names, written from the search queries that agents made in the three audit jobs and in `docs/progress/v02-ax-eff.md` transcripts (not from benchmark prompts). Test `search_finds_the_command_for_a_need_in_the_top_three` asserts at least 42 of 50 (84 %) before and after, with the measured numbers in the commit message; tune weights in `ranked` (`reference.rs:134`) until it holds, break by scrambling the scores.
6. **Input examples** (checklist C5). Add a JSON-Schema `examples` array to the `inputSchema` of `open`, `do`, `render`, `search` (the standard keyword; the Anthropic API's separate `input_examples` field is not carried by MCP). At most 3 examples for `do`, 2 for `render`, 2 for `search`, 1 for `open`, written for jobs that are not in the benchmark (a capacitor swap by reference class, a schematic label, a picture of a net), 600 bytes in all. The `tools/list` cap of 4,600 bytes is checked by `the_default_surface_is_four_tools_within_4600_bytes` (`crates/cli/src/session.rs:~426`): A5 sets the new budget; raise the cap here only by the examples' size and say so. Whether the client forwards `examples` to the model is not verified; the examples stay only if the A1 suite (arm `kelvin` against a build without them, 12 jobs, the weekly plan of A1b) shows no loss in finished-and-clean and a drop of at least 3 % in cost-weighted tokens or in tool errors. If it does not, delete them and say so in the PR.

## Proof

- AXT-02: before, j1 calls 4 to 9, 29, 37, 38 (12 shell calls). After: `do {code: "return kelvin.lib.symbol('RF_Module:ESP32-C3-MINI-1', {pins:'EN|IO*|3V3'})"}` and `kelvin.lib.footprint('Connector_USB:USB_C_Receptacle_GCT_USB4125-xx-x_6P_TopMnt_Horizontal')` return the pin names, numbers and the `PCB Edge` note; paste both replies with byte counts.
- AXT-03: before, `search {query: "create project, new schematic, add symbol, add label, wire, set footprint, board outline, add zone, keepout, hole", limit: 30}` returns 4,229 bytes (j1 call 1) and call 2 returns 5,518. After: both queries return recipes and at most 5 hits each, under 1.5 KB; paste sizes.
- AXT-14: before, j3's shell reads of pins, rules and notes. After: the same facts through `find {kind:"pin"}`, `find {kind:"field", text:"*datasheet*"}`, `kelvin.rules()`; paste the replies for the `cm5_minima` project of j3 (`~/kelvin-build/audit/ax-runs/j3/work`).
- RES-10: `search {query:"kelvin.find"}` returns the typed block.
- Tests named in the steps, each broken once. Regression: `cargo test -p kelvin-engine ax::`, `-p kelvin-ax`, `-p kelvin-plugins`.

## Out of scope

- `build` and its spec: A3b. Project creation, outline, shapes: A3a. Measure and pictures: A3d. Fab: A3e. The wording of the always-on text: A5.
- LCSC `part.search` and `part.import` (network): unchanged. `lib.pick` never goes to the network.
- A new tool for reads (a `read` tool, read-only annotations): A4 and A5.

## Owner decisions

None.

## Dropped

None. RES-09 is conditional on a measurement (step 6): if the examples do not pay, the step ends with a deletion.
