# 0.2.1 lane `rotate`: rotate by a typed angle (issue 5)

Branch `021-rotate`. PC seat `seat-app1`. Started 2026-12-18.

## The user's task, before the code

Who: a person placing parts, several times an hour, who wants a part at 45, 30 or 22.5 degrees (issue 5). Shortest path: select the part (or hover it), press the chord, type the number, press Enter. The result shows on the part while they type. Escape puts everything back. `R` keeps its 90 degree step.

## Decisions

- Chord: `Shift+R` is taken (KiCad's rotate clockwise in board, footprint and schematic; the router's mode cycle). Nearest free chord: `Mod+R` (`Cmd+R` on macOS, `Ctrl+R` elsewhere), checked against every row of `shell/keymap.rs`. The palette action is "Rotate by Angle" (`kelvin.Edit.rotateByAngle`).
- Scope: board and footprint editors. Not in the schematic and symbol editors (KiCad turns those in 90 degree steps only): the action is disabled there and says "Schematic items turn in steps of 90 degrees. Press R."
- Preview: an engine draft. Each keystroke rewinds the draft to its start and applies one rotate of the whole typed angle, so no rounding drift builds up. Esc aborts the draft: no undo entry, no redo entry, no modified flag, same revision. Enter aborts the draft and sends one normal `board_item.rotate` call (fills, repeat, toast and one undo step as for `R`).
- Sign: positive is counterclockwise on screen, as `R`. The field has a "degrees counterclockwise" accessible name.
- Safety: any other engine command, undo, redo, a pointer press on the canvas, a view change or a tool change cancels the card first, so no draft stays open.
- Card position: below the selection as it was at open (above when there is no room), clamped inside the canvas above the palette. The anchor is the original selection box, so the card does not move while the part turns.
- Empty or `0` commits nothing.

## Done

- `crates/app/src/shell/tools/rotate_card.rs`, wiring in `edit_keys.rs`, `tools/mod.rs`, `lifecycle.rs`, `keymap.rs`, `kicad_action.rs`, `shell/mod.rs`, `scene_table.rs`.
- Deviation entry in `docs/deviations.md`.

## Evidence

- `cargo test -p kelvin-app --bin kelvin-app rotate_card` on seat-app1: 6 tests pass (`typed_angles_read_as_degrees_with_either_decimal_mark`, `enter_turns_the_footprint_by_exactly_the_typed_angle_in_one_undo_step`, `escape_leaves_the_footprint_and_the_history_exactly_as_they_were`, `any_other_engine_command_ends_the_preview_instead_of_failing_busy`, `undo_with_the_input_open_only_closes_it`, `the_schematic_does_not_offer_an_arbitrary_angle`).
- Each behaviour broken by one changed line, seen failing, then restored (log `~/kelvin-build/021/rotate/all.log`):
  - commit angle plus 0.001: `enter_turns_the_footprint_by_exactly_the_typed_angle_in_one_undo_step` fails;
  - Esc commits the draft instead of aborting it: `escape_leaves_the_footprint_and_the_history_exactly_as_they_were` fails (and three more);
  - `engine_command` no longer cancels the card: `any_other_engine_command_ends_the_preview_instead_of_failing_busy` fails;
  - undo not swallowed while the card is open: `undo_with_the_input_open_only_closes_it` fails;
  - schematic offers the action: `the_schematic_does_not_offer_an_arbitrary_angle` fails.
  After the restore: 6 passed, 0 failed.
- Chord: the owner approved `Cmd+R` and `Ctrl+R` (orchestrator message, 2026-12-18).
- Disk floor: pc-sh exited 75 twice (C at 5.6 GB, then 8.0 GB of 10); I waited and reran when it cleared.

## Remaining

Snapshots (`rotate-angle`, `rotate-angle-invalid`, light, dark, small) judged by eye: see the end of this file.
