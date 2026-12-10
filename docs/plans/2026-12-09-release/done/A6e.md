# A6e Rename a net everywhere: `net.rename`
Lane: t3/A6e (lead thread delegated-task:b1c55ec4)   Model: Ember 1.1   Branch: t3/A6e   Commits: 0a1134361..752fbcd2f plus this record
Files changed: 5; largest: crates/engine/src/core/sch_net_rename.rs (new, ~340 lines), crates/engine/src/core/sch_net_rename_tests.rs (new, ~200 lines), crates/engine/src/core/commands.rs (registration + import), crates/engine/src/core/mod.rs (2 mod lines), crates/engine/src/ax/recipes.tsv (new, 1 row)
Steps done: 1-5   Steps not done: none
Anchors that had moved or were gone: `crates/engine/src/ax/recipes.tsv` did not exist at defff1147 or now (A3c creates it); created it with the one row. `do_tool.rs` is in crates/ax/src, not engine. All named functions found: label.add (sch_create.rs:132), label.convert (sch_label.rs:29), recalculate/subgraph_net_name (graph.rs:121/:785), commands.rs COMMANDS. No deviation: docs/deviations.md section 1, a Kelvin-only command that changes no KiCad result.
Ran (all `~/kelvin-build/mac-seat`, seat-mac):
- test -p kelvin-engine --lib sch_net_rename: "test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 2662 filtered out"
- break 1 (skip hierarchical labels): "test result: FAILED. 0 passed; 1 failed" (a_net_has_one_name_on_every_sheet_after_a_rename) then restored
- break 2 (ignore collision check): "test result: FAILED. 0 passed; 1 failed" (a_rename_onto_an_existing_net_is_refused_and_merge_joins_them) then restored
- break 3 (rename the power flag anyway): "test result: FAILED. 0 passed; 1 failed" (a_power_symbol_with_a_fixed_library_value_is_left_and_listed) then restored
- break 4 (apply the preview): "test result: FAILED. 0 passed; 1 failed" (a_rename_is_one_undo_step_and_preview_changes_nothing) then restored; final run again "4 passed"
Tests added (each seen failing: yes):
- a_net_has_one_name_on_every_sheet_after_a_rename: fixture netlist has SDA spanning root+child (global labels, local label, hierarchical pair, sheet pin); after rename I2C_SDA on both sheets, no SDA net left; breaks when hierarchical labels are skipped
- a_rename_onto_an_existing_net_is_refused_and_merge_joins_them: SDA->SCL refused with both nets' pads (1 and 4) and the merge hint; merge:true joins, reply joined {with: SCL, pads: 1}
- a_power_symbol_with_a_fixed_library_value_is_left_and_listed: +3V3 symbol Value renamed to +5V; PWR_FLAG on the same net left in left_undone, reason "its name is the library's"
- a_rename_is_one_undo_step_and_preview_changes_nothing: preview lists 5 carriers and changes no text or net; one undo after the real rename restores every name
Scenes rendered and judged: none (no app or render change; engine command only)
Deviations from the package:
- recipes.tsv created with the single "rename a net" row (the file does not exist in v02 yet; A3c of group A-2 creates it with ~25 rows, keep this row)
- Added the `preview` bool argument (default false): step 5 lists only from/to/merge, but step 4 and the Proof test require preview
- "Fixed library value" read as the PWR_FLAG symbol (lib_id item name PWR_FLAG, the rails.rs precedent in crates/engine/src/ax/review/rails.rs), not "placed value equals library value": every stock +3V3 symbol has the library value, so that reading would never rename a power net
- Collision candidates: `to` itself plus, per matched subgraph, its sheet-prefix form (locals) or bare form (globals); case-only-different nets proceed with a warning, and are named in the refusal when an exact collision also exists
Unsure about: the collision candidate set can over-refuse in one corner: renaming a hierarchical/local net when a root-local net already has the candidate's prefixed name on the sheet-pin side; a power pin whose library symbol is missing from the document is not a carrier (its name comes from the pin's library name); bus-member warnings carry at [0.0, 0.0] because a generated member subgraph has no item position
Lead's verdict: pending
