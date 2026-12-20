# 021 schonly

Lane `schonly` (issue #17): the app closed when Board was chosen in a project with a schematic and no `.kicad_pcb`. Branch `021-schonly`, seat `seat-app4`.

## Cause

`kelvin-app --scene board` on a schematic-only copy of pic_programmer panicked with "the board document belongs to a loaded board" (`Design::pcb()`), first seen at `pcb_multichannel_generate.rs:168` (`board.rule_area_sources`, which the multichannel dialog's `why_not` runs in the Board view). The real window has no panic output, so it just closed. The headless shell runtime did not reproduce it (it never runs that query). The engine sweep found 114 commands and 7 queries that unwrap the board; `RouterInputs::of` also called `design.file(DocId::Board)`.

## Done

- Engine guard `core/board_required.rs` (explicit lists, like `schematic_only.rs`), `Design::loaded_board()`; `RouterInputs::of` tolerates no board.
- App open (`Engine::open_with`) gives a project with a schematic and no board file an in-memory empty board named after the project; the project still opens on its schematic; nothing is written until a board edit is saved. Deviation entry in `docs/deviations.md`.
- Session restore: Kelvin keeps no view across launches (only the split pair, which needs both views available), so nothing saved can send a relaunch back to Board; the reporter's relaunch loop was the OS reopening a project whose Board click crashed. No change needed.

## Evidence

- Before: `snap2.log`/`snap3.log` in `~/kelvin-build/021/schonly/`: panic, no PNG.
- After: `--scene board` exits 0; `~/kelvin-build/021/schonly/board-schematic-only.png` (empty board, A4 sheet, title block file `pic_programmer.kicad_pcb`, "This board has no footprints yet. Update PCB from Schematic F8"), `default-schematic-only.png`.
- Engine `cargo te board_only`: 6 passed (sweep 61 s).
- App `cargo test -p kelvin-app -- menu_reach_tests shell::os_open shell::symbol_viewer shell::dialog_tests shell::project_less_save shell::import shell::workspace shell::saving`: 117 passed, 0 failed, 7 ignored.
- Break-check: with `board.rule_area_sources` out of the guard and `open_with` passing `false`: sweep failed (2 panics on that query), engine new-board test failed, app test failed at "Board shows the empty board". Restored.
