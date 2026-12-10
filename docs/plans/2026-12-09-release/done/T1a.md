# T1a Esc, tool switch and view switch end the running tool
Lane: built by the T-C lead (thread:delegated-task:command%3Amcp%3Aecd49ecc-e32f-4985-8129-a149e4b0dc7a%3Adelegate-task%3A0ccfb9ed-2821-41ca-b222-cfb3d4d264c4)   Model: Sonnet 5.5   Branch: int/T-C   Commits: 3f781f086..4081506a9
Files changed: 26 code files, largest: tools/lifecycle_tests.rs, tools/lifecycle.rs (new), selection_prune.rs (new), tools/mod.rs, tools/route.rs
Steps done: 1 to 10   Steps not done: none
Anchors that had moved or were gone: none that stopped a step
Ran: seat-app1 `cargo test -p kelvin-app -- lifecycle tools:: route_drag_tests drag_setting_tests move_variants_tests inline_drag_tests mouse_drag_tests` on int/T-C with v02 17c25bd06 merged -> "181 passed; 0 failed; 8 ignored"
Ran: `cargo xtask comments`, `dead-pub`, `dup-fn`, `swallow` -> 0 problems; `file-size` 2 and `test-bar` 1, all in files this branch does not change (see Unsure about)
Tests added: the 12 of the package's Proof table plus an_edit_elsewhere_keeps_the_selected_pad_and_fields; seen failing: yes, all 13 (two builds with the fixes reverted: 11 failed, then 3 failed)
Scenes rendered and judged: route-autoroute-running with a temporary finished run and a running tool (ROUTE-15). The card text ran past the card; fixed in 4081506a9, rendered again, correct.
Deviations from the package:
- commit_anyway_follows_cmd checks the step arguments (new route::drag_fix_args). The dragger reads the flag only when the first drag step fails; 72 drops on pic_programmer committed with Cmd and with Control alike, so the commit cannot show it.
- The cancelled release of a sheet drawing is handled in tools::on_primary, not sheet_draw::primary: file-size lets no listed file grow. For the same reason the new functions are in tools/lifecycle.rs and selection_prune.rs, and the tools/mod.rs entry went from 1517 to 1507.
- end_active returns nothing (nothing would read it). It also returns a lent router first (route::give_back_now).
- Delete, zoom area, drill and grid origin, reference and sheet placement starts also end the running tool, beyond the package's list.
- Move got button_down, so a cancelled release ends a Move only when the Move saw the button.
- The "drag, press Esc, release" hand check is the headless-runtime test esc_during_a_held_move_drag_puts_the_items_back; --snap takes no input.
Unsure about:
- v02 itself fails two cheap gates: file-size (core/pcb_tests.rs 2326 of 2318, plugins/src/tests.rs 1087 of 1037) and test-bar (crates/cli/src/replay.rs, a test that prints).
- The selection prune knows board, sheet, symbol-editor and footprint-editor ids, not drawing-sheet items.
Lead's verdict: accepted for the batch. Built and read by the lead; no second reader.
