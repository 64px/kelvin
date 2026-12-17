# project.jsonl: argument descriptions for 51 operations

Branch `v02`, edited in place, not committed. Only `ArgDef`s, their shared constants, and one operation description changed. No handler changed. Each edited file parses under `rustfmt --emit stdout`; nothing was built or run beyond that and the audit's two Python scripts.

## IDs

`item.set`, `variant.set_attribute`, `circuit.paste`, `circuit.copy`, `drc.exclude`, `erc.exclude`, `drc.markers`, `drc.report`, `erc.markers`, `erc.report`, `ds_item.add`, `ds_item.move`, `ds_item.set`, `ds_item.set_point`, `ds_settings.set`, `ds_preview.set`, `board.stitch_vias`, `board_stackup.impedance_targets`, `project.set_ipc2581_bom`, `board.exchange_footprints`, `design.audit`, `items`, `library.search`, `item.properties`, `sim.run`, `sim.workbook`, `sim.command_form`, `sim.command_build`, `sim.workbook_text`, `calc.transline`, `vcs.diff`, `vcs.changes`, `vcs.remove`, `vcs.commit`, `vcs.amend`, `vcs.revert`, `vcs.remote`, `vcs.push`, `vcs.clone`, `project.templates`, `project.new`, `project.from_template`, `project.import`, `project.import_schematic`, `project.import_board`, `project.tree`, `project.archive`, `project.backup`, `pcm.packages`, `pcm.install`, `pcm.pin`.

## Choices that change the schema

- `project.import` and `project.import_schematic` `format` now declare `.values()` with the eight names `SchematicFormat::parse` accepts. The accepted set is the same. An unknown name now fails in `Args::parse` ("is not one of ...") instead of with the handler's sentence. `ltspice` stays in the `project.import` list so that the handler's "use project.import_schematic" refusal is still reached.
- `project.import` accepted `geda` but neither its argument nor its operation text said so. Both do now. This is the only operation description that changed.

`project.create` and `part.import` are in none of the four work lists. Their texts already say "Not undoable" and "undo does not remove them", so they are unchanged.

## Wording that must stay

`crates/engine/src/ax/units.rs` reads argument text. A `Json` argument containing `in millimetres` takes `"2.54mm"` strings and is documented to facade callers as nanometres (`reference.rs`, `arg`). The rewritten text keeps the phrase where it was (`ds_item.add`, `.move`, `.set_point`, `ds_settings.set`) and does not add it elsewhere. It gives no bare numeric example for those arguments, because the same sentence reads "in nanometres" to a facade caller.

## Exceptions: `op_signals.py` still reports these

| Signal | Arguments | Why it stays |
| --- | --- | --- |
| `SIG-JSON-SHAPELESS`, booleans | `variant.set_attribute.value`, `ds_preview.set.portrait`, `vcs.diff.staged`, `vcs.changes.amend`, `vcs.remove.delete_history`, `vcs.push.force`, `project.new.create_folder`, `project.from_template.overwrite`, `project.import.create_folder`, `project.archive.extra`, `project.backup.force`, `pcm.pin.pinned` | The text says "A JSON boolean" and what true does. The script only accepts brackets, "list of", "an object", "a map" or "array". |
| `SIG-JSON-SHAPELESS`, numbers | `ds_item.add.x`, `ds_item.move.dx`, `ds_item.set_point.x`, `ds_settings.set.value` | The text says "a number". A numeric example would be wrong on one of the two surfaces (see above). |

The script does not list `project.set_ipc2581_bom` as an operation: `extract_ops.py` puts it under `unregistered`, because `commands.rs` names it without `super::`. Its six descriptions were checked by hand against `project_ipc2581.rs` and `pcb/export/ipc2581/bom.rs`.

## Behaviour seen in the handlers, not changed

1. `vcs.remove` replies `deleted: true` even when the project folder has no `.git`, for example when the repository root is a parent folder.
2. `vcs.revert` with no paths, or `[]`, restores every tracked file of the whole repository, not only the project's.
3. `vcs.commit` has no check for an unchanged tree, so it can write an empty commit.
4. `project.import_schematic` passes `sch_id: ""` through as an id. `project.import` treats `""` as left out.
5. `pcm.pin` on a package that is not installed changes nothing and replies with the requested value.
6. `ds_preview.set` with a new `width_mm` or `height_mm` turns any page type into `User`.
7. `project.tree` resolves a relative `dir` against the process folder, not the project, and does not check that it is inside the project.

## Proof for the parent to run on Windows

1. `cargo check --workspace --all-targets`.
2. `cargo te`. Watch `ax/tests.rs` (millimetre arguments, search detail byte budgets) and the `drawing_sheet`, `vcs` and `project_import` tests.
3. `cargo xtask comments`, `file-size`. `core/commands.rs` is still 1,000 lines.
4. Calls worth one run each:
   - `project.import {format: "nope", ...}` lists the eight choices; `format: "ltspice"` still names `project.import_schematic`.
   - `kelvin.apply("ds_item.move", {indexes: [0], dx: "2.54mm"})` moves 2.54 mm.
   - `ds_item.set {index, property: "text", value: "2.54mm"}` on a text item keeps the string.
   - `sim.command_build {page: "tran", fields: {step: "1u", final: "10m", initial: "", max_step: "", uic: false}}` returns `.tran 1u 10m`.
   - `calc.transline {model: "microstrip", inputs: {width_m: 0.0002, substrate_height_m: 0.0002, epsilon_r: 4.5}}` succeeds.
   - `circuit.paste` with `options: {dry_run: true}` pastes footprints with no nets and no tracks.
