# 022-save-as-command

Lane of Kelvin 0.2.2: a finished Agent Bar run that applied a script gets one quiet action, "Save as command". It asks for a name inline, writes `.kelvin/plugins/<slug>/`, reads the plugin list again, and the command is in Cmd+K.

## The user's task

Who: an engineer who asked an agent for a bulk edit and wants the same edit next week on another selection. How often: a few times per project, after a run went well. Shortest path: look at the finished run in the history card, press "Save as command", press Enter on a suggested name, press Cmd+K and type the name.

## Design

- Record: `agentbar::called` keeps the code of the last `execute` call (not a preview) in `SaveAs.awaiting`; `plugins::ghost::settled` (the one place where a parked or auto-applied agent script resolves with `applied`) calls `agentbar::script_applied`, which moves it into `Turn.scripts` (at most 6 per turn, each at most 24 KB). A rejected, failed or no-change script is never recorded. `edit` calls are not scripts and are not recorded.
- Save: `kelvin_plugins::save_command` (`crates/plugins/src/saved.rs`) writes a JS plugin through `scaffold::write_plugin`. One script: top-level `const|let NAME = <number|string|bool literal>;` lines (at most 4) become `[[params]]` with that value as default and the line becomes `const NAME = params.NAME;`. A number is `length_mm` when the name says a length (spacing, gap, pitch, width, size, radius, offset, clearance, length, height, diameter, distance, margin, thickness, or ends in mm), `int` when whole, otherwise it stays a literal. Several scripts: each becomes one `async` step, run in order, no params. Permissions are `board.read`, `board.write` only, so no trust prompt.
- UI: `agentbar/save.rs`. The action sits under the answer of an answered turn that has scripts, in the history card. Pressing it swaps the button for one name field (suggested from the request) with Save and Cancel; Enter saves, Escape cancels, an error shows in place. After saving it reads "Saved as "name". Run it from" plus the Cmd+K caps. No new persistent chrome.
- Palette, params panel, ghost preview and single undo step are the existing plugin path (`plugins/`), unchanged.

## Done (PC seat-app1, debug profile)

- `cargo test -p kelvin-plugins saved`: 9 passed (2 new); `scaffold`: 1 passed.
- `cargo test -p kelvin-app --bin kelvin-app shell::agentbar`: 22 passed, 2 ignored (real codex and droid), including the new end-to-end test and `save::tests`. The shared `until` helper now also ticks `plugins_poll`, as the real frame does.
- End-to-end test (`a_saved_run_is_a_palette_command_that_works_on_a_fresh_selection_and_undoes_in_one_step`, pic_programmer, stand-in agent): a rejected script is not kept; an accepted one is; Save writes `.kelvin/plugins/nudge-parts/` with `const step = params.step;` and `step` as an int param with default 2; the command is in `s.native.listed()` and in the Cmd+K list without a restart; with U2 selected it runs, the ghost shows U2 2 mm right, nothing changes before Accept, after Accept U2 moved and U1 did not, undo depth +1, one Undo restores U2.
- Break checks (one changed line, test seen failing, restored): `MOST_PARAMS` 4 to 5 and keeping the literal line both fail `contract_a_saved_command_lifts_only_the_plain_constants...`; recording the script on Reject fails the end-to-end test at "a rejected script is never kept".
- Pre-report gates: `cargo check --workspace --all-targets` ok; `comments`, `dead-pub`, `dup-fn`, `swallow`, `test-bar`, `theme-check` all 0; size check 0 over (the three scene entries share the line of `agent-bar-history` in `scene_table.rs`, which sat at its limit).
- Snapshots (`~/kelvin-build/022/save-as-command/`, 1440x900 at 2x, pic_programmer): `agent-bar-save-command.png`, `agent-bar-save-command-name.png`, `agent-bar-save-command-done.png`, against `agent-bar-history.png` as the baseline. Judged against design-bar: one quiet muted text action aligned under the answer, no new persistent chrome; the name step is inline (no dialog) with a prefilled name, Save and Cancel; the done line names the command and shows the palette keys. No fault found.

## Remaining / not proven

- Only `execute` scripts are recorded. A run that changed the design with `edit` calls (fixed ids) offers no action: such calls name items, not a reusable script.
- A script that hard-codes refs saves as a command on those refs; only a script that reads `kelvin.selection()` follows a fresh selection. Kelvin cannot tell the two apart.
- Permissions are `board.read` and `board.write`; a script that needs more fails with the normal permission error when run.
- Keyboard path of the name field (Enter, Escape) and the click on the button were not driven through a live window (no desktop session on the PC); the handlers are the ones of the main agent input, and the commit logic is covered by the test above.
- Literal sizes (8, 24, 28) in `save.rs` match the neighbouring history card; `theme-check` passes.
- No KiCad deviation: Kelvin-only feature, no saved board or schematic file changes.
