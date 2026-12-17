# B05: Engine operation schemas: enums, units, JSON shapes, undo

Files: the def files listed per operation below; crates/engine/src/core/args.rs

Text and ArgDef changes only; each change must keep the KiCad port behaviour. Run op_signals.py before and after.

## Rules for the worker

- Read AGENTS.md first. Porting rules: a change may not alter any file Kelvin writes or any number or order in a KiCad-compatible output. Kelvin-only commands (pcb update, plugin, lib, ax, mcp) are not under that rule.
- Tests: add one only if it pins a bug, checks logic no gate reaches, or guards a contract (MCP/CLI/plugin API, the user's files). Break the behaviour once and watch it fail before committing.
- Builds go to the PC seats per AGENTS.md (CARGO_TARGET_DIR per lane, KICAD_CLI set, disk floor). Merge condition: cargo check --workspace --all-targets.
- The working tree was being edited while this audit ran. Before changing a file, re-read the cited lines; if the problem is gone, record that and move on.
- Report each recommendation as fixed, already fixed, or skipped with the reason, and rerun `python3 -I docs/audit/2026-12-16/opus/build_entries.py .` so status probes update.

## Recommendations, highest value first

### K-OP-UNIT (value 4, 5 entries): Name the unit of length-like integer arguments

Status: open (read in source on 2026-12-16; no automatic probe)

Problem. Board commands take integer nm, find/measure take mm; an argument with no unit in its description invites a 10^6 error.

Evidence:
- docs/audit/2026-12-16/opus/ops_signals.json (per-op evidence)
- crates/engine/src/core/args.rs:728-768 (schema)

Fix. Add 'in nanometres' (or the real unit) to the ArgDef description.

Verify. op_signals.py reports no SIG-UNIT-UNSTATED.

Risk. Text-only for most; K-OP-ENUM changes validation, so add only values the run function accepts.

Operations (entry, source, evidence):

- `kelvin.rules` crates/plugins/src/prelude.js:587-666; crates/plugins/kelvin.d.ts: rules() reads mm, while its write partner constraints.set takes the _mm names in mm and every other name in nm
- `constraints.set` crates/engine/src/core/setup.rs:261: length-like arg `min_clearance` (Integer) says no unit: "Minimum clearance."; the agent guide says board commands take integer nm while find/measure take mm
- `mask_paste.set` crates/engine/src/core/setup/board_rules.rs:500: length-like arg `solder_mask_min_width` (Length) says no unit: "Solder mask minimum web width."; the agent guide says board commands take integer nm while find/measure take mm
- `board_defaults.set` crates/engine/src/core/setup/defaults.rs:158: length-like arg `board_outline_line_width` (Integer) says no unit: "Edge cuts: line thickness."; the agent guide says board commands take integer nm while find/measure take mm
- `schematic_formatting.set` crates/engine/src/core/setup/sch_formatting.rs:118: length-like arg `default_text_size` (Integer) says no unit: "Default text size."; the agent guide says board commands take integer nm while find/measure take mm

### K-OP-ENUM (value 3, 4 entries): Declare .values() for arguments whose description lists the choices

Status: open (read in source on 2026-12-16; no automatic probe)

Problem. Choices only in prose produce a schema with no enum, so a wrong word fails at run time instead of at validation.

Evidence:
- docs/audit/2026-12-16/opus/ops_signals.json (per-op evidence)
- crates/engine/src/core/args.rs:728-768 (schema)

Fix. Add .values(&[...]) to the ArgDef; the schema then carries enum.

Verify. args::schema output has enum; an invalid word fails with the allowed list.

Risk. Text-only for most; K-OP-ENUM changes validation, so add only values the run function accepts.

Operations (entry, source, evidence):

- `board.import_graphics` crates/engine/src/core/pcb_import_graphics.rs:31: arg `units` lists choices in prose (": inches, feet, millimeters, centimeter or mils.") but declares no .values(), so the JSON schema has no enum and a wrong word is caught only at run time
- `board_finish.set` crates/engine/src/core/setup/stackup.rs:400: arg `edge_connector` lists choices in prose (": none, yes, or bevelled.") but declares no .values(), so the JSON schema has no enum and a wrong word is caught only at run time
- `project.import` crates/engine/src/core/project.rs:68: arg `format` lists choices in prose (": eagle, cadstar, pads, altium, easyeda or easyedapro.") but declares no .values(), so the JSON schema has no enum and a wrong word is caught only at run time
- `project.import_schematic` crates/engine/src/core/project.rs:81: arg `format` lists choices in prose (": eagle, cadstar, pads, altium, easyeda, easyedapro, geda or ltspice.") but declares no .values(), so the JSON schema has no enum and a wrong word is caught only at run time

### K-OP-JSON (value 3, 17 entries): Describe the shape of ArgKind::Json arguments

Status: open (read in source on 2026-12-16; no automatic probe)

Problem. ArgKind::Json becomes an empty schema; with no shape in the description the agent guesses keys.

Evidence:
- docs/audit/2026-12-16/opus/ops_signals.json (per-op evidence)
- crates/engine/src/core/args.rs:728-768 (schema)

Fix. Write the object or array shape with one example in the description, or give the arg a dedicated ArgKind.

Verify. op_signals.py reports no SIG-JSON-SHAPELESS for the op.

Risk. Text-only for most; K-OP-ENUM changes validation, so add only values the run function accepts.

Operations (entry, source, evidence):

- `item.set` crates/engine/src/core/commands.rs:182: arg `value` is ArgKind::Json (schema `{}`) and its description gives no shape or example: "The new value."
- `circuit.paste` crates/engine/src/core/circuit.rs:44: arg `options` is ArgKind::Json (schema `{}`) and its description gives no shape or example: "The options of board.update_from_schematic for the paste's check and update, as the user s"
- `ds_item.set` crates/engine/src/core/drawing_sheet/mod.rs:82: arg `value` is ArgKind::Json (schema `{}`) and its description gives no shape or example: "The new value."
- `predefined_sizes.set` crates/engine/src/core/setup.rs:302: arg `track_widths` is ArgKind::Json (schema `{}`) and its description gives no shape or example: "Track widths."
- `teardrops.set` crates/engine/src/core/setup/board_rules.rs:141: arg `rect` is ArgKind::Json (schema `{}`) and its description gives no shape or example: "Rectangular shapes: the fields of round."
- `tuning_patterns.set` crates/engine/src/core/setup/board_rules.rs:354: arg `single_track` is ArgKind::Json (schema `{}`) and its description gives no shape or example: "Single track: min_amplitude, max_amplitude, spacing, corner_style, corner_radius_percentag"
- `tuning_profiles.set` crates/engine/src/core/setup/tuning.rs:88: arg `profiles` is ArgKind::Json (schema `{}`) and its description gives no shape or example: "The profiles, in order."
- `bom_presets.set` crates/engine/src/core/setup/bom_presets.rs:34: arg `bom_presets` is ArgKind::Json (schema `{}`) and its description gives no shape or example: "The Bill of Materials presets."
- `viewports_3d.set` crates/engine/src/core/setup/viewports_3d.rs:18: arg `viewports` is ArgKind::Json (schema `{}`) and its description gives no shape or example: "The viewports, in the form that the project file stores."
- `layer_presets.set` crates/engine/src/core/setup/layer_presets.rs:26: arg `presets` is ArgKind::Json (schema `{}`) and its description gives no shape or example: "The presets, in the form that the project file stores."
- `viewports_2d.set` crates/engine/src/core/setup/viewports_2d.rs:25: arg `viewports` is ArgKind::Json (schema `{}`) and its description gives no shape or example: "The viewports, in the form that the project file stores."
- `board.autoroute` crates/engine/src/core/pcb_route_contract.rs:7: arg `intent_overrides` is ArgKind::Json (schema `{}`) and its description gives no shape or example: "Per-net overrides for role, skip, protect, soft, width_mm, min_width_mm and max_skew_mm."
- `sim.command_build` crates/engine/src/core/queries.rs:308: arg `fields` is ArgKind::Json (schema `{}`) and its description gives no shape or example: "The fields of that page, as sim.command_form returns them."
- `calc.transline` crates/engine/src/core/queries.rs:472: arg `inputs` is ArgKind::Json (schema `{}`) and its description gives no shape or example: "The inputs of the model in SI units. A missing input takes the panel's default."
- `board.snap` crates/engine/src/core/pcb_snap.rs:56: arg `layers` is ArgKind::Json (schema `{}`) and its description gives no shape or example: "The layer names whose items attract: the active layer, or the layers of the items that mov"
- `board_stackup.report` crates/engine/src/core/setup/stackup.rs:371: arg `items` is ArgKind::Json (schema `{}`) and its description gives no shape or example: "The stackup items to change, as in board_stackup.set."
- `lib_symbol.pin_table_text` crates/engine/src/core/symbol_edit/pin_table.rs:73: arg `rows` is ArgKind::Json (schema `{}`) and its description gives no shape or example: "The pins to export, in the order of the file."

### K-OP-UNDO (value 3, 7 entries): Mark operations that cannot be undone

Status: open (read in source on 2026-12-16; no automatic probe)

Problem. The description says the change cannot be undone, but nothing machine-readable says so; a do batch can mix it with undoable edits.

Evidence:
- docs/audit/2026-12-16/opus/ops_signals.json (per-op evidence)
- crates/engine/src/core/args.rs:728-768 (schema)

Fix. Add an Effect (e.g. Effect::NotUndoable) shown in search and refused in preview batches mixed with other edits, or require it alone in a plan.

Verify. search detail for the op shows 'not undoable'.

Risk. Text-only for most; K-OP-ENUM changes validation, so add only values the run function accepts.

Operations (entry, source, evidence):

- `do {undo}` crates/ax/src/do_tool/parse.rs:106-125: non-undoable ops in a batch are invisible to undo
- `do {checkpoint}` crates/ax/src/do_tool/parse.rs:130-133: undo to:NAME cannot cross a non-undoable op
- `do {preview}` crates/ax/src/do_tool/parse.rs:96: preview of a non-undoable op
- `kelvin.attempt` crates/plugins/src/prelude.js:587-666; crates/plugins/kelvin.d.ts: rolling back to a checkpoint or after a failed attempt cannot undo a non-undoable op in between, and nothing marks those ops
- `kelvin.checkpoint` crates/plugins/src/prelude.js:587-666; crates/plugins/kelvin.d.ts: rolling back to a checkpoint or after a failed attempt cannot undo a non-undoable op in between, and nothing marks those ops
- `project.create` crates/engine/src/core/commands.rs:30: the description says it is not undoable, yet nothing in its schema or tool hints marks it; a `do` batch mixes it with undoable edits
- `part.import` crates/engine/src/core/parts_library.rs:30: the description says it is not undoable, yet nothing in its schema or tool hints marks it; a `do` batch mixes it with undoable edits
