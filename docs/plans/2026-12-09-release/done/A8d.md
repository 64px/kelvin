# A8d The `document` argument stops being a wall: infer it, or list the choices
Lane: thread:delegated-task:command%3Amcp%3Aecd49ecc-e32f-4985-8129-a149e4b0dc7a%3Adelegate-task%3A7e8be061-a575-4f16-ac1d-224b0770659c   Model: Ember 1.1   Branch: t3/a8d   Commits: d1d3b532b..the commit that adds this record
Files changed: 19; document_inference_tests.rs 223, args.rs 80, sch_clipboard.rs 19, sch_create.rs 24, sch_grid.rs 16 (lines changed)
Steps done: 1 infer sole schematic in resolvers in args.rs (`schematic_document_arg`/`document_arg` + commit wrappers, called by run fns per step 5 default; `run_calls` unchanged); 2 item-named lookup built: `Design::find_one` over the cached uuid index (`indexed_slots` get_or_insert) is cheap, first `ids`/`item` id names the document (inside items via the parent sheet pin's holder); 3 refusal by `args::missing_document` ("is required: the design has N schematic documents: ...; give one", zero case "has no schematic document"); 4 inferred name emitted as commit output `{"document": name}` (queries add the same key; `items` already returned it); 5 all counted tables now optional with the leave-it-out text, schema honest
Counted and covered (27, not 14): apply schematic (20) symbol.place, wire.add, bus.add, line.add, junction.add, sheet.add, bus_entry.add, text.add, text_box.add, shape.add, graphics.import, table.add, rule_area.add, image.add, sheet.import, sheet.add_from_file, sheet.save_copy, design_block.place_as_sheet, circuit.paste, schematic.replace; apply mixed (3) item.add, clipboard.paste, design_block.place (infer only sole document overall or item-named, refusal lists all documents); queries (4) grid.snap, terminal.point, schematic.wire_label_name, items
Steps not done: none
Anchors that had moved or were gone: none gone; `Args::parse` now args.rs:97-119, `run_calls` engine_apply.rs:284, DOCUMENT sites unchanged from the package lines; sch_create.rs resolvers moved to args.rs because sch_create.rs is listed at 1094 lines in file-size and grew to 1155
Ports: the CommandDef tables and the run fns' document resolution are Kelvin's own command core; the ported KiCad drawing logic in those files is untouched and a given document resolves exactly as before (`screen_document`/`document`)
Ran (`~/kelvin-build/mac-seat`, gates from the worktree with the seat-built xtask):
- test -p kelvin-engine --lib (6 new tests): "ok. 6 passed"; breaks below, each restored with git checkout
- test -p kelvin-engine --lib -- ax:: core::sch + 6 new: "ok. 234 passed; 0 failed; 42 ignored"
- test -p kelvin-ax -p kelvin-cli -p kelvin-plugins --no-fail-fast: ax "81 passed", cli "50 passed; 1 failed" (only the known base `replay::attack3_a_save_that_fails_halfway_still_says_what_was_applied`), plugins "129 passed"
- check -p kelvin-app --all-targets: "Finished"
- file-size: "2 problems" (only the known base menu.rs, scene_table.rs); test-bar, dead-pub, comments, swallow, dup-fn, empty-hint: each "0 problems" / "0 forbidden"
- agent-text --kelvin seat kelvin: "ok, hash c6875dd0daf2f7be5f1ccbe7764d47d9570b6a938c72924e3b6ff0c819f942bc (tools/list 4440 B, instructions 3850 B), no denied names"; no file changed
- Proof (seat kelvin mcp --full-tools on $TMPDIR copies, chmod u+w): interf_u (1 schematic + board) `wire.add` without document replied isError false with `"output":[{"document":"interf_u.kicad_sch"}]`; complex_hierarchy (2 schematics) replied isError true "calls[0] (wire.add): argument `document`: is required: the design has 2 schematic documents: complex_hierarchy.kicad_sch, ampli_ht.kicad_sch; give one"
Tests added (each seen failing: yes):
- a_command_without_document_runs_on_the_only_schematic (19 apply commands incl. item.add, clipboard.paste; break: sole-document arm always errs -> FAILED, restored)
- queries_without_document_run_on_the_only_schematic (grid.snap, terminal.point, schematic.wire_label_name, items; same break -> FAILED, restored)
- design_block_commands_run_without_document_on_the_only_document (design_block.place, place_as_sheet; same break -> FAILED, restored)
- with_three_schematics_the_refusal_lists_them_by_name (break: names.join -> empty string -> FAILED, restored)
- a_wrong_document_is_still_an_error (break: given-path ignores the name, takes first screen -> FAILED, restored)
- an_item_names_its_schematic_document (schematic.replace by item in a 4-schematic design; break: `opt_id("item")` -> None -> FAILED, restored)
Scenes rendered and judged: none (no screen changed)
Deviations from the package:
- Counted 27 required-document commands (the package's 14 through image.add, plus sheet.import, sheet.add_from_file, sheet.save_copy, design_block.place_as_sheet, circuit.paste, schematic.replace, item.add, clipboard.paste, design_block.place, grid.snap, terminal.point, schematic.wire_label_name, items) and covered all 27 per the lead's ruling
- Step 2 built (lookup is cheap over the cached uuid index); in practice it fires for schematic.replace (`item`) and item-named mixed calls, the 14 creation commands carry no existing-item argument
- Mixed-kind commands infer only a sole document overall or an item-named one, so a board+schematic design refuses with both names rather than guessing the kind; their refusal says "documents", not "schematic documents"
- circuit.paste is implemented through the same wrapper but is not in the loop test (its fixture needs a circuit.copy source and a board update); every other counted apply command is in a test
- Resolvers live in args.rs, not sch_create.rs (file-size listed size above); the refusal helper is there too, as the package owns it
Unsure about: clipboard.paste inference by board table-cell ids (Board outcome) has no test; an open library footprint counts in `documents()`, so a mixed command on a schematic+footprint design refuses instead of inferring the schematic (conservative, possibly surprising); queries gained a `document` key only when inferred, so reply shapes differ between given and inferred calls by design
Lead's verdict: accepted into int/A-2. Read the whole diff: every optional `document` has a reader that infers or refuses (the remaining `text("document")` readers are footprint commands and `compare`, which still require it). One self-path tidied in args.rs. The batch build runs the tests again after the merge.
