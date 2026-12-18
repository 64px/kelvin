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

## Done

- Harnesses written and run; the before-list above.
- Guard: `core/schematic_only.rs` lists the commands and queries that need a loaded schematic; `Engine::query` and `run_calls` refuse them with `CommandError::Refused("the project has no schematic")`, the message `sch_bom.rs` and the others give. `Design::loaded_schematic()` is the typed accessor; `sch_bom.rs` and `sch_bus_migration.rs` use it.
- `bus.unfold` refuses an id that is not on a sheet.

## Remaining

- Run the engine harness after the fix; the app action sweep (an action ends the test process with exit 0xffffffff: trace which); snapshots; break-and-restore of the harness.

## Decisions

## Evidence

## For the orchestrator

- 2026-12-18 22:40: drive C fell to 5 GB free during my run on seat-eng2 (a build failed with "not enough space on the disk" at 22:30, pc-sh exits 75 now). Retrying every 10 minutes.

- `board.add_microwave_inductor` with start equal to end and `length` above 0 never leaves the loop in `build_corners_list_s_shape` (`pcb_microwave.rs`, KiCad `MICROWAVE_TOOL::createInductorBetween` has the same `do ... while (full_len < length)`), so it panics on `segment_count` overflow in a debug build and spins in a release build. Not a board-only bug. Exact port kept; a deviation (refuse when the pads cannot hold the length) needs your decision. The harness avoids it by giving each point argument its own place.

- 2026-12-18 20:15: the first build on seat-eng stopped at the build guard: drive C has 9.2 GB free (floor 10 GB, lane rule 27). Work that needs no build goes on; the build is retried every 10 minutes.
