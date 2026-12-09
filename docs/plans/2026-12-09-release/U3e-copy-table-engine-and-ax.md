# U3e The copy table, engine and agent rows

| | |
| --- | --- |
| Track | Screens |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group U-2 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Ember 1.1: every row has its replacement written; each change comes with the test or fixture that names the string. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group U-2 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 |
| Size | M, about 241 changed lines (67 rows: CASE 9, ERR 37, JARGON 3, TERM 3, TONE 11, TYPO 4; plus the expectations in tests that name these strings) |
| Depends on | U3a, U0f |
| Blocks | none |
| Owns | the string literals named in the table (`crates/engine/src/core`, `crates/engine/src/pcb`, `crates/ax/src`), and the tests that assert them |
| Shares | the engine files with T1c, S4a, S4b (they add refusals; this package changes only existing strings, one literal each), `crates/engine/src/core/commit.rs` with S4d. |

## Outcome

- The 67 engine and agent messages of the sweep read as the glossary says: a sentence that says what is wrong and what to do, with the user's words (item references, not UUIDs or field names), and `…` in progress texts.
- No file that Kelvin writes and no number or order in an output changes; the strings are messages only.

## Findings covered

### The table

| Row | Fault | Where | String as written | Replacement |
| --- | --- | --- | --- | --- |
| COPY-0048 | ERR | `ax/src/exporters.rs:47` | `cannot read {board}` | `The board {board} could not be read: {error}. Check the path.` |
| COPY-0049 | ERR | `ax/src/exporters.rs:71` | `cannot read {board}` | `The board {board} could not be read: {error}. Check the path.` |
| COPY-0050 | ERR | `ax/src/exporters.rs:80` | `cannot write {output}` | `The jobfile {output} could not be written: {error}. Choose another output path.` |
| COPY-0051 | ERR | `ax/src/plot.rs:115` | `cannot read {board}` | `The board {board} could not be read: {error}. Check the path.` |
| COPY-0052 | ERR | `ax/src/studio.rs:90` | `cannot read {path}` | `The file {path} could not be read: {error}. Check the path.` |
| COPY-0053 | ERR | `ax/src/cli/sch_jobs.rs:25` | `Failed to load schematic` | `The schematic {file} could not be loaded: {error}.` |
| COPY-0054 | ERR | `ax/src/cli/pcb_render.rs:145` | `Failed to create output directory` | `The output folder {path} could not be created: {error}.` |
| COPY-0055 | ERR | `ax/src/cli/pcb_render.rs:150` | `Error creating 3D render image` | `The 3D picture could not be rendered: {error}.` |
| COPY-0056 | ERR | `ax/src/cli/jobset_run.rs:105` | `Failed to create temporary directory {temp_path}` | `A temporary folder could not be created: {error}.` |
| COPY-0057 | ERR | `ax/src/cli/jobset_run.rs:109` | `Destination precheck failed for destination {id}` | `The destination {name} cannot be used: {cause}. Fix the destination, then run again.` |
| COPY-0058 | ERR | `engine/src/core/mod.rs:597` | `no command or query is named {name:?}` | `There is no command or query named '{name}'.` |
| COPY-0059 | ERR | `engine/src/core/mod.rs:598 (text changed, find by the proposed text)` | `argument \`{name}\`: {reason}` | `The argument '{name}' {reason}.` (agents still see which argument failed; the sentence reads as a sentence) |
| COPY-0060 | ERR | `engine/src/core/mod.rs:599` | `no document is named {name:?}; summary lists the documents` | `No document is named '{name}'. List the open documents with the summary query.` |
| COPY-0061 | ERR | `engine/src/core/mod.rs:600` | `no item has id {id}` | `The item {id} is no longer in the design.` (the app layer already drops the id; the Display text should not carry it) |
| COPY-0062 | ERR | `engine/src/core/mod.rs:602` | `id {id} is inside item {parent}; commands take {parent}, and item.replace changes what is inside it` | Name the parent item and the user action, not the command |
| COPY-0063 | ERR | `engine/src/core/mod.rs:604` | `more than one item has id {id}` | `More than one item has the same id ({id}). Run Repair Board.` |
| COPY-0064 | ERR | `engine/src/core/mod.rs:605` | `id {id} is already in use` | `The id {id} is already in use. Choose another id.` |
| COPY-0065 | ERR | `engine/src/core/mod.rs:606` | `the item text does not parse: {message}` | `The item text is not valid: {message}. Fix the text, then try again.` |
| COPY-0066 | ERR | `engine/src/core/mod.rs:608` | `the item has no property named {name:?}; item.properties lists them` | `This item has no property '{name}'. List its properties first.` |
| COPY-0067 | ERR | `engine/src/core/mod.rs:609` | `property {name:?} is read-only` | `The property '{name}' cannot be changed.` |
| COPY-0068 | ERR | `engine/src/core/mod.rs:610` | `property {name:?} is not available for this item now` | `The property '{name}' does not apply to this item now.` |
| COPY-0069 | ERR | `engine/src/core/mod.rs:611` | `property {name:?}: {reason}` | `The property '{name}': {reason}` |
| COPY-0070 | ERR | `engine/src/core/mod.rs:627` | `calls[{index}] ({command}): {error}` | `Step {index} ({command}) failed: {error}` — at minimum in user words; agents still get the command name |
| COPY-0071 | ERR | `engine/src/core/pcb_place_near.rs:458` | `no free spot within {} mm of {} on the {} side: … next: side:{:?}, or give \`at\`` | Write the side as its plain name and `or give a position with at` |
| COPY-0072 | ERR | `engine/src/core/footprint_edit/items.rs:257` | `the footprint already has a field {:?}` | `The footprint already has a field '{name}'.` |
| COPY-0073 | ERR | `engine/src/core/footprint_edit/wizard.rs:82` | `no footprint wizard is named {:?}` | `No footprint wizard is named '{name}'.` |
| COPY-0074 | ERR | `engine/src/core/footprint_edit/wizard.rs:91` | `the wizard {:?} has no parameter {key:?}` | `The wizard '{name}' has no parameter '{key}'.` |
| COPY-0075 | ERR | `engine/src/core/impedance_targets.rs:258` | `the project has no net class {:?}; its classes are {}` | `The project has no net class '{name}'. Its classes are {list}.` |
| COPY-0076 | ERR | `engine/src/core/item_properties.rs:295` | `property {:?} is not complete: the setter needs {}` | `The property '{name}' is not set completely: {need}.` |
| COPY-0077 | ERR | `engine/src/core/pcb_create.rs:84` | `no footprint library holds {:?}` | `No footprint library holds '{name}'.` |
| COPY-0078 | ERR | `engine/src/core/pcb_find.rs:156` | `the board has no footprint {:?}` | `The board has no footprint '{name}'.` |
| COPY-0079 | ERR | `engine/src/core/sch_create.rs:433` | `library {} has no symbol {:?}` | `Library {library} has no symbol '{name}'.` |
| COPY-0080 | ERR | `engine/src/core/sch_create.rs:546` | `{value:?} is not LIBRARY:NAME` | `'{value}' is not a library:symbol name, such as 'Device:R'.` |
| COPY-0081 | ERR | `engine/src/core/args.rs:321` | `{text:?} is not a UUID` | `'{text}' is not an item id.` |
| COPY-0082 | ERR | `engine/src/core/checks.rs:259` | `{other:?} is not error, warning or exclusion` | `'{other}' is not error, warning or exclusion.` |
| COPY-0083 | ERR | `engine/src/core/calc.rs:191` | `a synthesis of {model} cannot solve for {solve_for:?}` | Name the quantity in words: `cannot solve for the {quantity}` |
| COPY-0086 | ERR | `engine/src/core/design_block/pcb.rs:349` | `Error loading board.` | `The board could not be loaded: {error}.` |
| COPY-0088 | JARGON | `engine/src/core/route_steps.rs:378` | `Commit although the tracks violate the rules.` | `Apply although the tracks violate the rules.` |
| COPY-0089 | JARGON | `engine/src/core/pcb_route_auto.rs:139` | `add the stage that gave up` | `add the step that gave up` |
| COPY-0090 | JARGON | `engine/src/core/commit.rs:493` | `a change keeps the identifier and the kind of {kind} {id}` | `The change does not match the item {reference}.` |
| COPY-0102 | TERM | `ax/src/cli/common.rs:53` | `Output directory` | `Output folder` |
| COPY-0105 | TERM | `engine/src/core/pcb_reannotate.rs:379` | `PCB has {} empty or invalid reference designations.` | `The board has {} empty or invalid reference designations.` |
| COPY-0106 | TERM | `engine/src/core/pcb_reannotate.rs:404` | `PCB successfully reannotated` | `Board reannotated` |
| COPY-0211 | TONE | `engine/src/core/design_block/pcb.rs:49` | `Please select a library to save the design block to.` | `Select a library to save the design block to.` |
| COPY-0212 | TONE | `engine/src/core/design_block/pcb.rs:236` | `Please select some items to save as a design block.` | `Select some items to save as a design block.` |
| COPY-0213 | TONE | `engine/src/core/design_block/sch.rs:138` | `Please select a library to save the design block to.` | `Select a library to save the design block to.` |
| COPY-0214 | TONE | `engine/src/core/design_block/sch.rs:165` | `Please select a design block to save the schematic to.` | `Select a design block to save the schematic to.` |
| COPY-0215 | TONE | `engine/src/core/design_block/sch.rs:336` | `Please select some items to save as a design block.` | `Select some items to save as a design block.` |
| COPY-0216 | TONE | `engine/src/core/footprint_edit/properties.rs:179` | `You are trying to remove layers that are used by the footprint: {}.\nPlease remove the objects that use thes… | `…\nRemove the objects that use these layers first.` |
| COPY-0217 | TONE | `engine/src/core/pcb_import_graphics.rs:83` | `Please select a file to import.` | `Select a file to import.` |
| COPY-0219 | TONE | `engine/src/core/pcb_collect_models.rs:99` | `{embedded} 3D model(s) successfully embedded.` | `{embedded} 3D models embedded.` |
| COPY-0220 | TONE | `engine/src/core/footprint_edit/export.rs:45` | `No footprints to export!` | `No footprints to export.` |
| COPY-0221 | TONE | `engine/src/core/pcb_reannotate.rs:374` | `Selected options resulted in errors! Change them and try again.` | `The selected options gave errors. Change them and try again.` |
| COPY-0222 | TONE | `engine/src/core/sch_remap.rs:157` | `Symbol library table mapping complete!` | `The symbols now use the new symbol library table.` |
| COPY-0223 | CASE | `engine/src/pcb/zone_fill/mod.rs:598` | `Building zone fills...` | `Building zone fills…` |
| COPY-0224 | CASE | `engine/src/core/checks.rs:331` | `Refilling all zones...` | `Refilling all zones…` |
| COPY-0225 | CASE | `engine/src/core/ar_autoplacer.rs:461` | `Autoplacing components...` | `Autoplacing components…` |
| COPY-0226 | CASE | `engine/src/core/sync/updater_variants.rs:153` | `Updating design variants...` | `Updating design variants…` |
| COPY-0227 | CASE | `ax/src/cli/pcb_render.rs:238` | `Loading 3D models...` | `Loading 3D models…` |
| COPY-0241 | CASE | `engine/src/core/pcb_via.rs:93` | `Via hole size must be smaller than via diameter` | `Via hole size must be smaller than via diameter.` |
| COPY-0242 | CASE | `engine/src/core/pcb_microwave.rs:216` | `Requested length can't be represented` | `Requested length can't be represented.` |
| COPY-0243 | CASE | `engine/src/core/footprint_edit/field_table.rs:138` | `The reference designator cannot contain text variable references` | `The reference designator cannot contain text variable references.` |
| COPY-0244 | CASE | `engine/src/core/design_block/apply.rs:143` | `could not load the design block's layout` | `The design block's layout could not be loaded.` |
| COPY-0245 | TYPO | `engine/src/core/footprint_wizard/bga.rs:36` | `Package length is too small (< {}mm` | `Package length is too small (< {}mm)` |
| COPY-0257 | TYPO | `engine/src/core/symbol_edit/save_as.rs:105` | `Symbol '{name}' cannot replace another symbol '{}' that is a descendent of it.` | `…that is a descendant of it.` |
| COPY-0258 | TYPO | `engine/src/core/sch_import.rs:256` | `The entire schematic could not be loaded.  Errors occurred attempting to load hierarchical sheet schematics.… | `The entire schematic could not be loaded. Errors occurred while loading its hierarchical sheets:\n{}` |
| COPY-0260 | TYPO | `engine/src/core/footprint_wizard/circular.rs:23` | `Centre distance between pads` | `Center distance between pads` |

## How the code works today

- These messages are `CommandError` texts and progress lines. The app presents them through `shell/words.rs` (`command_error`, `clean`, `io_reason`), which already strips UUIDs and engine names (`is_uuid`, `is_engine_name`, line 173-181); the agent and the CLI show them as they are, so a fix here helps the agent surface too.
- Tests assert many of them. Each change to a literal is accompanied by the test edit in the same commit; the executor runs `grep -rn` on the old text in `crates/engine`, `crates/ax`, `crates/cli`, `xtask` before the edit.
- The agent benchmark (`cargo xtask bench-ax`) may read some of the messages; a message change that the benchmark parses is left alone and reported (the executor greps `xtask/src/bench_ax` for the old text).

## Work, in order

1. Copy the table below into `docs/progress/u3e.md` with a column "done".
2. For each row: change the literal; grep the old text across the four crates and `xtask`; update the assertion in each hit (or delete a test that only checks the words, AGENTS.md); run `cargo test -p kelvin-engine <module>` through the stream's build directory for the module of the row.
3. Do not touch a message that is also a file format string (the sweep did not list any; if one turns up, stop and report).
4. At the end run `cargo check --workspace --all-targets` and the ax benchmark's text check if it has one.

## Proof

- `cargo check --workspace --all-targets` passes; every edited module's tests pass (numbers in the report).
- Each row's string appears only in its new form: `grep -rn "<old text>" crates xtask` is empty for the 55 old texts (the executor attaches the empty greps).
- The reviewer reads the diff against the table, and opens `route-autoroute-failed`, `autoplace-progress`, `checks-drc` to see the progress texts with the real `…`.
- Judged against `docs/design-bar.md` section 8 (U0f) where a picture shows the words: the orchestrator opens the scenes listed above; target A.

## Out of scope

- Strings in `crates/engine` that the sweep did not list (agent-facing command descriptions: `copy-sweep.md`, "Not covered").
- Making the engine return structured errors (`reason`, `next step`): not in this release; the app's `words.rs` stays the translator.

## Owner decisions

_None._

## Dropped

_None._
