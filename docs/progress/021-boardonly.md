# 021 boardonly

Lane `boardonly` of 0.2.1: nothing a person or an agent does in a board-only project (no `.kicad_sch`) may panic. Issue #9; PR #10 (2c975dd0f) fixed the bus-migration query only.

Branch `021-boardonly`, PC seat `seat-eng`.

## Plan

1. Harness `crates/engine/src/core/board_only_tests.rs`: every registered query and command, three argument sets each, on four board-only fixtures; asserts no panic.
2. Same idea for the AX tools, the IPC API and the app scenes.
3. Fix at the boundary; one guard covers many callers.

## Harnesses

- Engine: `core::board_only_tests` (every registered query and command, three argument sets each, on five board-only fixtures: issue 9 project, `modern.kicad_pcb`, three corpus boards). `cargo te board_only`.
- CLI and MCP: `board_only_tests` in `crates/cli` (every tool of the legacy and default surfaces with schema-built arguments, every `find` kind, ERC, review, every render view, code-mode scripts). `cargo test -p kelvin-cli --bin kelvin board_only`.
- App: `shell::board_only_tests` (every view, split with each partner, palette search with every scope, every enabled keymap action and menu entry in each view). `cargo test -p kelvin-app --bin kelvin-app board_only`.

## Before (seat-eng2, 2026-12-18 21:24, engine harness, main + #10 merged)

Queries that panicked "a screen document belongs to a loaded schematic": `symbol.fields`, `schematic.netclass_assignment`, `schematic.net_navigator`, `schematic.find`, `schematic.connection_at`.

Commands that panicked with the same message (caught by the batch, answered as an internal error): `symbol.set_fields`, `symbol.rename_field`, `symbol.remove_field`, `symbol.add_field`, `sheet.set_page_number`, `schematic.set_page_settings`, `schematic.replace_all`, `schematic.edit_text_and_graphics`, `schematic.annotate`, `pin.swap_pins`, `design_block.save_sheet`, `annotation.increment`, `annotation.clear`, `project.remap_symbols`.

Other: `bus.unfold` with the id of a board item panicked "Board is not a screen" (any project). `board.add_microwave_inductor` with start equal to end and a positive length loops until `segment_count` overflows (any project; KiCad has the same unbounded loop; see For the orchestrator).

CLI/MCP harness: 0 panics (the tools reach the engine through the same registry, and `summary`, `find`, `check` already guard). App harness, views and splits: 0 panics (issue 9 project and pic_programmer board alone, all six views, three splits).

## After (seat-eng2, 2026-12-18 22:50, commit before the copy fix)

- Engine `cargo te board_only`: `core::board_only_tests::no_query_or_command_panics_on_a_project_without_a_schematic_issue_9` ok, 52.6 s (4 fixtures, every query and command, 3 argument sets each, `DownloadsPart` and `SearchesParts` skipped).
- App `cargo test -p kelvin-app --bin kelvin-app board_only`: ok, 34.1 s (6 views, 3 splits, 15 palette searches in 2 views, every enabled keymap action and menu entry in Board and Schematic, plus the actions whose only reason to be disabled is "The project has no schematic.").
- CLI `cargo test -p kelvin-cli --bin kelvin board_only`: ok, 4.5 s (legacy and default tool surfaces, `find` kinds, ERC, review, render views, code mode, the `kelvin sch ...` jobs).
- The first app pass found `RescueSymbols` (in every view), then `UpdateSymbols` and `ChangeSymbols`: the dialogs read `project.rescue_candidates`, `symbol.library_links` and `schematic.update_symbol_fields`, which panic without a schematic.
- The library-effect pass of the engine harness (queries and commands that contact a library server, skipped in the first pass) found `project.rescue_symbols`, `symbol.update`, `symbol.set_library_links`, `symbol.library_links`, `schematic.update_symbol_fields`, `project.rescue_candidates`.

## Done

- Harnesses written and run; the before-list above.
- Guard: `core/schematic_only.rs` lists the commands and queries that need a loaded schematic; `Engine::query` and `run_calls` refuse them with `CommandError::Refused("the project has no schematic")`, the message `sch_bom.rs` and the others give. `Design::loaded_schematic()` is the typed accessor; `sch_bom.rs` and `sch_bus_migration.rs` use it. PR #8's refusal for `schematic.bus_migrations` and `bus_migration.apply` is in its own commit with a `Co-authored-by` for the author.
- `bus.unfold` refuses an id that is not on a sheet.
- App: Rescue Symbols, Remap Symbols, Update Symbols and Change Symbols are disabled with "The project has no schematic." (`palette/enable.rs`); Rescue Symbols says why when the engine refuses.
- Copy: the no-schematic, no-board and no-3D-board notices said "the switch at the top left"; the switch is at the top centre. Now "Switch to Board at the top." and "Switch to Schematic at the top."
- Snapshots (before the copy fix): `~/kelvin-build/021/boardonly/board-issue9.png`, `board-pic.png`, `sheet-plain-issue9.png`, `sheet-plain-pic.png`.

## Break and restore (seat-eng2, 2026-12-18 23:10 to 23:25)

| Break (one changed line, restored after) | Harness | Result |
| --- | --- | --- |
| `schematic.find` removed from the guard list | engine | FAILED, 4 panics: `query schematic.find` on the four fixtures |
| `check {erc: true}` guard in `ax/check.rs` replaced by the old panic | CLI | FAILED, 1 panic: `legacy check {"erc":true}` |
| `schematic.update_symbol_fields` removed from the guard list | app | FAILED, 2 panics: `ChangeSymbols` and `UpdateSymbols` in the Board view |

First tries that did not fail the harness, and why: a break in `ax/find_sch.rs` (the `find` tool refuses earlier, so the line is unreachable on a board-only project) and `symbol.library_links` (the dialogs read the update fields; the library links dialog guards itself).

## Snapshots (after the copy fix), judged by eye

- `~/kelvin-build/021/boardonly/board-issue9.png`: 20 by 10 mm board, Board view, calm; layers panel, tool strip, the Board / Schematic / 3D switch. Grade B (nothing misleads; the empty board has no hint of what to do, which is the same for any empty board).
- `~/kelvin-build/021/boardonly/board-pic.png`: the PIC programmer board with its schematic removed, Board view; identical to a project with a schematic except the Schematic tab.
- `~/kelvin-build/021/boardonly/sheet-plain-issue9.png` and `sheet-plain-pic.png`: Schematic tab: "This project has no schematic" and "Switch to Board at the top." (the old text said "the switch at the top left"; the switch is at the top centre). Grade A for the state: the title says what is true, the line says what to do, the switch is where the line points.
- Untested: split view with a schematic partner (the split action is disabled without a schematic, "This project has no schematic."; the harness runs it), dark mode (no change).

## Remaining

- Nothing for the lane. Out of scope and open: the microwave inductor loop (above).

## Decisions

## Evidence

## For the orchestrator

- 2026-12-18 22:40: drive C fell to 5 GB free during my run on seat-eng2 (a build failed with "not enough space on the disk" at 22:30, pc-sh exits 75 now). Retrying every 10 minutes.

- `board.add_microwave_inductor` with start equal to end and `length` above 0 never leaves the loop in `build_corners_list_s_shape` (`pcb_microwave.rs`, KiCad `MICROWAVE_TOOL::createInductorBetween` has the same `do ... while (full_len < length)`), so it panics on `segment_count` overflow in a debug build and spins in a release build. Not a board-only bug. Exact port kept; a deviation (refuse when the pads cannot hold the length) needs your decision. The harness avoids it by giving each point argument its own place.

- 2026-12-18 20:15: the first build on seat-eng stopped at the build guard: drive C has 9.2 GB free (floor 10 GB, lane rule 27). Work that needs no build goes on; the build is retried every 10 minutes.

## 021-microwave-guard (follow-up, 2026-12-18 23:40)

Orchestrator approved the microwave inductor deviation. Branch `021-microwave-guard` from main. `board.add_microwave_inductor` refuses start equal to end with a positive length; `build_corners_list_s_shape` refuses "Requested length too large" when a pass has no segment length and no radius. Deviation entry added. Test `an_inductor_whose_pads_cannot_hold_any_coil_is_refused_where_kicad_loops_until_its_counter_overflows`; with both guards off it fails ("attempt to add with overflow", 36.7 s under `timeout 300`). The board-only harness uses start == end again and passes (60.8 s).
