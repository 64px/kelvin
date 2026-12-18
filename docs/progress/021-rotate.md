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

## Remaining

See the end of this file for the latest state.
