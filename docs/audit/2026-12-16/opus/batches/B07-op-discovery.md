# B07: Discovery for every operation: examples, return shapes, search needs, typed calls

Files: crates/engine/src/ax/{reference.rs,search_needs_dev.tsv}, crates/plugins/src/operation_types.rs

K-OP-DTS is partly done in the working tree (operation_types.rs). Generate, do not hand-write, for the 642 operations.

## Rules for the worker

- Read AGENTS.md first. Porting rules: a change may not alter any file Kelvin writes or any number or order in a KiCad-compatible output. Kelvin-only commands (pcb update, plugin, lib, ax, mcp) are not under that rule.
- Tests: add one only if it pins a bug, checks logic no gate reaches, or guards a contract (MCP/CLI/plugin API, the user's files). Break the behaviour once and watch it fail before committing.
- Builds go to the PC seats per AGENTS.md (CARGO_TARGET_DIR per lane, KICAD_CLI set, disk floor). Merge condition: cargo check --workspace --all-targets.
- The working tree was being edited while this audit ran. Before changing a file, re-read the cited lines; if the problem is gone, record that and move on.
- Report each recommendation as fixed, already fixed, or skipped with the reason, and rerun `python3 -I docs/audit/2026-12-16/opus/build_entries.py .` so status probes update.

## Recommendations, highest value first

### K-OP-DTS (value 2, 104 entries): Generate typed overloads of kelvin.apply/kelvin.query from the registries

Status: partly addressed in the working tree: crates/plugins/src/operation_types.rs (untracked) generates kelvin-operations.d.ts with argument types for every command and query, installed beside kelvin.d.ts and printed by kelvin plugin api; apply/query keep untyped overloads and results stay untyped

Problem. kelvin.d.ts types apply(command: string, args: object) and query(name, args?): any, so editors and models get no argument names.

Evidence:
- docs/audit/2026-12-16/opus/ops_signals.json (per-op evidence)
- crates/engine/src/core/args.rs:728-768 (schema)

Fix. Generate `apply(command: 'item.move', args: {ids: string[]; dx?: number; dy?: number})` overloads from ArgDefs into kelvin.d.ts (or a second generated file) and check it in.

Verify. A help test regenerates the overloads and diffs them with the checked-in file.

Risk. Text-only for most; K-OP-ENUM changes validation, so add only values the run function accepts.

Entries: 104; list with `jq '.entries[] | select(.improvements[].rec == "K-OP-DTS") | .id' entries.json`.

### K-OP-EXAMPLE (value 2, 651 entries): Generate a runnable example for every operation

Status: open (read in source on 2026-12-16; no automatic probe)

Problem. operation_guide() holds 13 hand examples and a few paired reads; 642 operations show only a schema.

Evidence:
- docs/audit/2026-12-16/opus/ops_signals.json (per-op evidence)
- crates/engine/src/core/args.rs:728-768 (schema)

Fix. Generate a minimal kelvin.apply/kelvin.query call from required ArgDefs (placeholder ids from the open design via find) when no hand example exists; keep hand examples first.

Verify. search detail for any op contains a kelvin.apply( or kelvin.query( line; guide_recipes.py still passes.

Risk. Text-only for most; K-OP-ENUM changes validation, so add only values the run function accepts.

Entries: 651; list with `jq '.entries[] | select(.improvements[].rec == "K-OP-EXAMPLE") | .id' entries.json`.

### K-OP-OUTPUT (value 2, 640 entries): Describe what each operation returns

Status: open: the new kelvin-operations.d.ts says 'Results are not typed here'

Problem. CommandDef/QueryDef have no output field; the reply shape appears only in some descriptions.

Evidence:
- docs/audit/2026-12-16/opus/ops_signals.json (per-op evidence)
- crates/engine/src/core/args.rs:728-768 (schema)

Fix. Add an optional `returns` text (or serde-derived schema) to the defs and show it in search detail and kelvin.help.

Verify. kelvin.help(op).returns is present for the ops in the batch.

Risk. Text-only for most; K-OP-ENUM changes validation, so add only values the run function accepts.

Entries: 640; list with `jq '.entries[] | select(.improvements[].rec == "K-OP-OUTPUT") | .id' entries.json`.

### K-OP-NEED (value 1, 376 entries): Pin discovery of the operation with a search-need row

Status: open (read in source on 2026-12-16; no automatic probe)

Problem. No search_needs row names the operation, so a ranking change can hide it with no failing check.

Evidence:
- docs/audit/2026-12-16/opus/ops_signals.json (per-op evidence)
- crates/engine/src/core/args.rs:728-768 (schema)

Fix. Add a plain-language need row (written before checking ranking) to search_needs_dev.tsv.

Verify. search-needs test passes with the row.

Risk. Text-only for most; K-OP-ENUM changes validation, so add only values the run function accepts.

Entries: 376; list with `jq '.entries[] | select(.improvements[].rec == "K-OP-NEED") | .id' entries.json`.
