# 022-save-as-command

Lane of Kelvin 0.2.2: a finished Agent Bar run that applied a script gets one quiet action, "Save as command". It asks for a name inline, writes `.kelvin/plugins/<slug>/`, reads the plugin list again, and the command is in Cmd+K.

## The user's task

Who: an engineer who asked an agent for a bulk edit and wants the same edit next week on another selection. How often: a few times per project, after a run went well. Shortest path: look at the finished run in the history card, press "Save as command", press Enter on a suggested name, press Cmd+K and type the name.

## Design

- Record: `agentbar::called` keeps the code of the last `execute` call (not a preview) in `SaveAs.awaiting`; `plugins::ghost::settled` (the one place where a parked or auto-applied agent script resolves with `applied`) calls `agentbar::script_applied`, which moves it into `Turn.scripts` (at most 6 per turn, each at most 24 KB). A rejected, failed or no-change script is never recorded. `edit` calls are not scripts and are not recorded.
- Save: `kelvin_plugins::save_command` (`crates/plugins/src/saved.rs`) writes a JS plugin through `scaffold::write_plugin`. One script: top-level `const|let NAME = <number|string|bool literal>;` lines (at most 4) become `[[params]]` with that value as default and the line becomes `const NAME = params.NAME;`. A number is `length_mm` when the name says a length (spacing, gap, pitch, width, size, radius, offset, clearance, length, height, diameter, distance, margin, thickness, or ends in mm), `int` when whole, otherwise it stays a literal. Several scripts: each becomes one `async` step, run in order, no params. Permissions are `board.read`, `board.write` only, so no trust prompt.
- UI: `agentbar/save.rs`. The action sits under the answer of an answered turn that has scripts, in the history card. Pressing it swaps the button for one name field (suggested from the request) with Save and Cancel; Enter saves, Escape cancels, an error shows in place. After saving it reads "Saved as "name". Run it from" plus the Cmd+K caps. No new persistent chrome.
- Palette, params panel, ghost preview and single undo step are the existing plugin path (`plugins/`), unchanged.

## Done

see git log; evidence below.

## Remaining / not proven

filled in at the end.
