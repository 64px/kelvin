# B04: Script API (kelvin.d.ts, prelude.js, host)

Files: crates/plugins/kelvin.d.ts, crates/plugins/src/{prelude.js,reads.rs,host.rs,reference.rs,export/fab_check.rs}

K-JS-01 first (units). Coordinate with whoever owns the new crates/plugins/src/operation_types.rs.

## Rules for the worker

- Read AGENTS.md first. Porting rules: a change may not alter any file Kelvin writes or any number or order in a KiCad-compatible output. Kelvin-only commands (pcb update, plugin, lib, ax, mcp) are not under that rule.
- Tests: add one only if it pins a bug, checks logic no gate reaches, or guards a contract (MCP/CLI/plugin API, the user's files). Break the behaviour once and watch it fail before committing.
- Builds go to the PC seats per AGENTS.md (CARGO_TARGET_DIR per lane, KICAD_CLI set, disk floor). Merge condition: cargo check --workspace --all-targets.
- The working tree was being edited while this audit ran. Before changing a file, re-read the cited lines; if the problem is gone, record that and move on.
- Report each recommendation as fixed, already fixed, or skipped with the reason, and rerun `python3 -I docs/audit/2026-12-16/opus/build_entries.py .` so status probes update.

## Recommendations, highest value first

### K-JS-01 (value 4, 35 entries): State units on every numeric position in kelvin.d.ts; stop mixing mm and nm silently

Status: open (read in source on 2026-12-16; no automatic probe)

Problem. kelvin.pads() returns pad x/y in nanometres while kelvin.find({kind:'pad'}) returns x/y in millimetres. kelvin.d.ts declares Footprint, SchSymbol and Item x/y, kelvin.pads x/y and kelvin.items box as bare numbers with no unit. An agent that mixes the two reads is off by 10^6.

Evidence:
- crates/plugins/src/reads.rs:340 ("x": pad.pos.x, nm)
- crates/plugins/src/prelude.js:353 (find pads x: p.x/1e6, mm)
- crates/plugins/kelvin.d.ts:26-55 (Footprint/SchSymbol/Item x, y)
- crates/plugins/kelvin.d.ts:200, 219 (items box, pads x/y)

Fix. Name the unit in each doc comment now (nm for pads/footprints/items; schematic symbols in schematic IU). Next, add x_mm/y_mm beside x/y, or rename to x_nm. Add a help test that fails when a d.ts numeric field named x, y, box, at, width or size has no unit word in its comment.

Verify. help_tests: new check passes; kelvin.pads('R1')[0].x / 1e6 equals kelvin.find({kind:'pad',ref:'R1'})[0].x in a plugins test.

Risk. Renaming fields breaks scripts; adding _mm fields and docs does not.

Entries: `MCP.legacy.local.summary`, `MCP.legacy.attached.summary`, `DO.code`, `AX.summary`, `AX.inspect`, `AX.find`, `CLI.plugin scaffold`, `CLI.plugin api`, `JS.kelvin.find`, `JS.kelvin.item`, `JS.kelvin.near`, `JS.kelvin.items`, `JS.kelvin.footprints`, `JS.kelvin.footprint`, `JS.kelvin.symbols`, `JS.kelvin.properties`, `JS.kelvin.pads`, `JS.kelvin.drc`, `JS.kelvin.drc.local`, `JS.kelvin.rules`, `JS.kelvin.lib.footprint`, `JS.kelvin.measure`, `JS.kelvin.measure.neck`, `JS.kelvin.measure.coverage`, `JS.kelvin.erc`, `JS.kelvin.board.outline`, `JS.kelvin.board.setOutline`, `JS.kelvin.board.zonesAt`, `JS.kelvin.board.stitchPlan`, `JS.kelvin.panel.plan`, `JS.kelvin.panel.write`, `GUIDE.skill`, `GUIDE.d.ts`, `GUIDE.instructions.v2`, `GUIDE.instructions.legacy`

### K-JS-11 (value 3, 1 entries): kelvin.fab.check must not write into the package it verifies

Status: open (read in source on 2026-12-16; no automatic probe)

Problem. With picture: true, fab.check writes one PNG per layer to <folder>/check/ inside the fab folder under check. The package then holds files that the house did not ask for, and the workflows say never to edit the published package by hand.

Evidence:
- crates/plugins/src/export/fab_check.rs:585-602

Fix. Write the pictures to a sibling folder (e.g. fab-check/) or return them inline only; say where in the reply.

Verify. After fab.check({folder:'fab', picture:true}) the hash list of fab/ is unchanged.

Risk. Callers that read pictures from fab/check need the new path from the reply.

Entries: `JS.kelvin.fab.check`

### K-JS-02 (value 2, 13 entries): Replace any/object returns in kelvin.d.ts with the real shapes

Status: open (read in source on 2026-12-16; no automatic probe)

Problem. summary returns object; item, query, changes, plugin and parts.import return any; properties returns Record<string, any>; near returns [kind: string]: any; Applied.output is any[]. Models and editors that read the d.ts get no field names for the calls agents make most.

Evidence:
- crates/plugins/kelvin.d.ts:163, 180, 224, 194, 359, 362, 379, 119, 76

Fix. Write the shapes from the engine's serde structs (Summary, Inspected, Diff) or at least the top-level keys. Keep any only for plugin().

Verify. help_tests: no `): any` and no `): object` except kelvin.plugin; tsc --noEmit on the d.ts passes.

Risk. Wrong shapes mislead more than any; generate them from the structs where possible.

Entries: `DO.select/snapshot/from`, `CLI.plugin api`, `JS.kelvin.query`, `JS.kelvin.apply`, `JS.kelvin.changes`, `JS.kelvin.summary`, `JS.kelvin.item`, `JS.kelvin.near`, `JS.kelvin.properties`, `JS.kelvin.parts.import`, `JS.kelvin.parts.create`, `JS.kelvin.plugin`, `GUIDE.d.ts`

### K-JS-03 (value 2, 7 entries): Document the undocumented script calls

Status: open (read in source on 2026-12-16; no automatic probe)

Problem. footprint, symbols, nets and layers have no doc comment in kelvin.d.ts, so search and kelvin.help(name) give only the signature.

Evidence:
- crates/plugins/kelvin.d.ts:205-221

Fix. Add one-line comments with the unit and an example.

Verify. A help test lists every kelvin.* declaration without a preceding /** */ and expects none.

Risk. None.

Entries: `DO.plugin`, `CLI.plugin scaffold`, `CLI.plugin preview`, `JS.kelvin.footprint`, `JS.kelvin.symbols`, `JS.kelvin.nets`, `JS.kelvin.layers`

### K-JS-04 (value 2, 66 entries): kelvin.help on a script call should return its parameter shape

Status: open (read in source on 2026-12-16; no automatic probe)

Problem. kelvin.help(name) returns args for commands and queries but only {about} for kind 'script api', so a script cannot read the option names of kelvin.inspect or kelvin.lib.create at run time.

Evidence:
- crates/plugins/kelvin.d.ts:370 (help return type)
- crates/plugins/src/reference.rs (signature_of)

Fix. Return the parsed TypeScript parameter list from reference::signature_of in help for script calls.

Verify. kelvin.help('kelvin.inspect').args names checks, refill, samples, per_rule and from.

Risk. None.

Entries: 66; list with `jq '.entries[] | select(.improvements[].rec == "K-JS-04") | .id' entries.json`.

### K-JS-05 (value 2, 9 entries): Add search-need rows for script calls that no row pins

Status: open (read in source on 2026-12-16; no automatic probe)

Problem. The search needs tables pin ranking for engine operations and some kelvin.* calls. Calls absent from every row can drop out of search results with no failing check.

Evidence:
- crates/engine/src/ax/search_needs*.tsv
- crates/engine/src/ax/recipes.tsv

Fix. Add one plain-language need per listed call to search_needs_dev.tsv and keep held-out rows separate.

Verify. The existing search-needs test passes with the new rows.

Risk. Rows written to match current ranking prove little; write the need first, then check.

Entries: `JS.kelvin.brief`, `JS.kelvin.inspect`, `JS.kelvin.connections`, `JS.kelvin.documents`, `JS.kelvin.board.pours`, `JS.kelvin.shape.setPoints`, `JS.kelvin.selection`, `JS.kelvin.setup`, `DISC.search-needs`

### K-JS-06 (value 2, 3 entries): Two different calls are named datasheet

Status: open (read in source on 2026-12-16; no automatic probe)

Problem. kelvin.datasheet reads any PDF in the project (outline, find, page text). kelvin.parts.datasheet turns a datasheet into a part spec for SOIC/SOT-23. kelvin.parts.create documents its spec only by pointing to the shell: '`kelvin lib create-part --help` lists the fields', which an MCP-only agent cannot run.

Evidence:
- crates/plugins/kelvin.d.ts:120-127 (parts.datasheet, parts.create)
- crates/plugins/kelvin.d.ts:430-438 (kelvin.datasheet)
- crates/ax/src/parts.rs:57-60 (create-part --help prints spec_help)

Fix. Rename parts.datasheet to parts.specFromDatasheet (keep an alias), and expose spec_help() through kelvin.help('kelvin.parts.create') so scripts can read the fields.

Verify. kelvin.help('kelvin.parts.create') returns the spec fields; the old name still works.

Risk. Alias keeps scripts working.

Entries: `JS.kelvin.parts.datasheet`, `JS.kelvin.parts.create`, `JS.kelvin.datasheet`

### K-JS-08 (value 2, 1 entries): Do not declare options that the call refuses or ignores

Status: open (read in source on 2026-12-16; no automatic probe)

Problem. kelvin.board.setOutline declares radius in its TypeScript signature while its comment says rounded corners are not supported yet. A model that trusts the type sends radius.

Evidence:
- crates/plugins/kelvin.d.ts:388-395

Fix. Remove radius from the signature until it works, or implement it; check what the host does with it today and make it an error if ignored.

Verify. kelvin.board.setOutline({rect:[...], radius:1}) fails with a clear error, or draws rounded corners.

Risk. None.

Entries: `JS.kelvin.board.setOutline`

### K-JS-10 (value 2, 1 entries): kelvin.lib.symbol should give pin positions

Status: open (read in source on 2026-12-16; no automatic probe)

Problem. kelvin.lib.symbol lists pins as number, name, kind, unit and side, with no position, length or orientation. An agent that wires a placed symbol needs pin ends and must place it first and read them back.

Evidence:
- crates/plugins/kelvin.d.ts:305-311

Fix. Add at_mm and length_mm (symbol coordinates, unit 1) per pin, within the existing 60-pin cap.

Verify. kelvin.lib.symbol('Device:R').pins[0].at_mm equals the pin end from the library file.

Risk. Larger replies; keep the cap.

Entries: `JS.kelvin.lib.symbol`

### K-JS-12 (value 2, 1 entries): kelvin.shape.setPoints should keep the shape's id

Status: open (read in source on 2026-12-16; no automatic probe)

Problem. setPoints deletes the shape and adds a new one, returning id_changed: true. Ids held by the agent, groups or later plan steps go stale; KiCad's point editor keeps the uuid.

Evidence:
- crates/plugins/src/prelude.js:542-563 (setPoints)

Fix. Edit the points in place through item.set or item.replace with the same uuid.

Verify. After setPoints, kelvin.item(oldId) returns the edited shape.

Risk. Check undo grouping stays one step.

Entries: `JS.kelvin.shape.setPoints`

### K-JS-07 (value 1, 31 entries): Give each script call one example in its doc comment

Status: open (read in source on 2026-12-16; no automatic probe)

Problem. Doc comments in kelvin.d.ts feed search and kelvin.help. About half of the script calls have an example line (kelvin.find, kelvin.connections, kelvin.rules); the rest describe options in prose only.

Evidence:
- crates/plugins/kelvin.d.ts (per-entry line in entries.json)
- crates/plugins/src/reference.rs (docs from d.ts)

Fix. Add one `kelvin.x(...)` line to each doc comment that lacks one, using names from the demo projects.

Verify. A help test fails when a kelvin.* declaration's doc comment has no kelvin.<name>( line; guide_recipes.py runs the examples on StickHub.

Risk. Examples that do not run are worse than none; run them.

Entries: `JS.kelvin.attempt`, `JS.kelvin.tryCopper`, `JS.kelvin.checkpoint`, `JS.kelvin.changes`, `JS.kelvin.summary`, `JS.kelvin.documents`, `JS.kelvin.items`, `JS.kelvin.footprints`, `JS.kelvin.nets`, `JS.kelvin.layers`, `JS.kelvin.pads`, `JS.kelvin.lib.create`, `JS.kelvin.measure`, `JS.kelvin.measure.neck`, `JS.kelvin.measure.coverage`, `JS.kelvin.board.opens`, `JS.kelvin.board.outline`, `JS.kelvin.board.zonesAt`, `JS.kelvin.board.stitchPlan`, `JS.kelvin.board.pours`, `JS.kelvin.panel.plan`, `JS.kelvin.panel.write`, `JS.kelvin.parts.search`, `JS.kelvin.parts.datasheet`, `JS.kelvin.datasheet`, `JS.kelvin.blender.open`, `JS.kelvin.sim.run`, `JS.kelvin.selection`, `JS.kelvin.plugins`, `JS.kelvin.commands`, `JS.kelvin.help`

### K-JS-09 (value 1, 10 entries): State the default of each optional script option

Status: open (read in source on 2026-12-16; no automatic probe)

Problem. Several script calls declare optional options whose doc comment states no default (for example connections source, lib.find kind and limit). The agent must guess which document or how many rows it gets.

Evidence:
- crates/plugins/kelvin.d.ts (per-entry line in entries.json)

Fix. Add 'default: ...' for each optional option in the doc comment.

Verify. A help test fails when an optional option of a kelvin.* call has no default in its comment; exceptions listed.

Risk. None.

Entries: `JS.kelvin.find`, `JS.kelvin.connections`, `JS.kelvin.review`, `JS.kelvin.lib.resolve`, `JS.kelvin.lib.find`, `JS.kelvin.lib.libraries`, `JS.kelvin.board.opens`, `JS.kelvin.blender.open`, `JS.kelvin.help`, `JS.kelvin.build`

### K-JS-13 (value 1, 1 entries): kelvin.lib.pick could show runners-up

Status: open (read in source on 2026-12-16; no automatic probe)

Problem. lib.pick returns a single symbol/footprint choice with a note. For an ambiguous need ('led 0603') the agent cannot see the next candidates without a second lib.find.

Evidence:
- crates/plugins/kelvin.d.ts:323

Fix. Add alternatives: up to 3 {symbol, footprint} with the reason each lost.

Verify. kelvin.lib.pick('led 0603').alternatives has length 1 to 3.

Risk. Reply grows slightly.

Entries: `JS.kelvin.lib.pick`
