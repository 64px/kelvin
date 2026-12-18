# 021 boardonly

Lane `boardonly` of 0.2.1: nothing a person or an agent does in a board-only project (no `.kicad_sch`) may panic. Issue #9; PR #10 (2c975dd0f) fixed the bus-migration query only.

Branch `021-boardonly`, PC seat `seat-eng`.

## Plan

1. Harness `crates/engine/src/core/board_only_tests.rs`: every registered query and command, three argument sets each, on four board-only fixtures; asserts no panic.
2. Same idea for the AX tools, the IPC API and the app scenes.
3. Fix at the boundary; one guard covers many callers.

## Done

- Harness written.

## Remaining

- Run it on the PC for the before-list.

## Decisions

## Evidence

## For the orchestrator

- 2026-12-18 20:15: the first build on seat-eng stopped at the build guard: drive C has 9.2 GB free (floor 10 GB, lane rule 27). Work that needs no build goes on; the build is retried every 10 minutes.
