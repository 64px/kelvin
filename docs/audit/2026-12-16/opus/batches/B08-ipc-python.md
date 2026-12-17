# B08: KiCad IPC API and Python

Files: crates/api/{proto,src,python}, crates/ax/src/cli/api.rs

K-IPC-01 needs KiCad 10.0.8 source on the PC (D:/kelvin/ref/kicad).

## Rules for the worker

- Read AGENTS.md first. Porting rules: a change may not alter any file Kelvin writes or any number or order in a KiCad-compatible output. Kelvin-only commands (pcb update, plugin, lib, ax, mcp) are not under that rule.
- Tests: add one only if it pins a bug, checks logic no gate reaches, or guards a contract (MCP/CLI/plugin API, the user's files). Break the behaviour once and watch it fail before committing.
- Builds go to the PC seats per AGENTS.md (CARGO_TARGET_DIR per lane, KICAD_CLI set, disk floor). Merge condition: cargo check --workspace --all-targets.
- The working tree was being edited while this audit ran. Before changing a file, re-read the cited lines; if the problem is gone, record that and move on.
- Report each recommendation as fixed, already fixed, or skipped with the reason, and rerun `python3 -I docs/audit/2026-12-16/opus/build_entries.py .` so status probes update.

## Recommendations, highest value first

### K-IPC-06 (value 3, 4 entries): IPC SaveDocument writes without the checked-save gate

Status: open (read in source on 2026-12-16; no automatic probe)

Problem. SaveDocument over the IPC API calls engine.save() directly. A Python plugin or an agent using kipy can write a board with new DRC errors or pads off their nets, which do {save} would hold. KiCad's own API also saves unchecked, so the default must stay; Kelvin can offer an opt-in check.

Evidence:
- crates/api/src/pcb/info.rs:376-378 (handle_save_document)
- crates/api/src/pcb/mod.rs:110

Fix. Add a Kelvin extension message (e.g. KelvinCheckedSave) that runs the same gate and returns the held reasons; document it next to SaveDocument. Do not change SaveDocument.

Verify. kiapi test: KelvinCheckedSave after creating an overlapping track returns held reasons and leaves the file hash unchanged; SaveDocument still writes.

Risk. Porting rule: SaveDocument keeps KiCad's behaviour; only the new message differs.

Entries: `CLI.api serve`, `IPC.kiapi.board.commands.UpdateBoardStackup`, `IPC.transport`, `PY.worker`

### K-CLI-11 (value 2, 14 entries): kelvin api serve: say how to stop it and print the socket before blocking

Status: open (read in source on 2026-12-16; no automatic probe)

Problem. api serve prints KICAD_API_SOCKET and KICAD_API_TOKEN then blocks forever with no shutdown request and no --help (exit ERR_ARGS). Agents that start it in a foreground shell hang their tool call.

Evidence:
- crates/ax/src/cli/api.rs:15-98

Fix. Add --help, document 'runs until killed', and add --exit-after-idle SECONDS for agent use.

Verify. kelvin api serve --help exits 0; with --exit-after-idle 1 the process ends after one idle second.

Risk. None.

Entries: `CLI.api serve`, `IPC.kiapi.board.commands.KelvinCommand`, `IPC.kiapi.board.commands.KelvinExportSpecctraDsn`, `IPC.kiapi.board.commands.KelvinFillZones`, `IPC.kiapi.board.commands.KelvinGetArcCenters`, `IPC.kiapi.board.commands.KelvinImportSpecctraSession`, `IPC.kiapi.board.commands.KelvinMergePrimitives`, `IPC.kiapi.board.commands.KelvinMoveItems`, `IPC.kiapi.board.commands.KelvinQuery`, `IPC.kiapi.board.commands.KelvinRotateItems`, `IPC.kiapi.board.commands.KelvinSetItemSettings`, `IPC.kiapi.board.commands.UpdateBoardStackup`, `IPC.kiapi.common.commands.RefreshEditor`, `IPC.transport`

### K-IPC-01 (value 2, 2 entries): Answer the two proto requests the server does not handle, or document them

Status: open (read in source on 2026-12-16; no automatic probe)

Problem. crates/api/proto declares kiapi.board.commands.UpdateBoardStackup and kiapi.common.commands.RefreshEditor as requests, but no handler names them, so they return AS_UNHANDLED. Whether KiCad 10.0.8 handles them must be checked in D:/kelvin/ref/kicad (not on this Mac).

Evidence:
- crates/api/proto/board/board_commands.proto
- crates/api/proto/common/commands/editor_commands.proto
- crates/api/src/server.rs:170-199 (dispatch → unhandled)

Fix. Read KiCad's api_handler_pcb.cpp and api_handler_editor.cpp; port the handlers that KiCad has; record any that KiCad also leaves unhandled.

Verify. A kiapi round-trip test sends each request; the reply is AS_OK or matches KiCad's status.

Risk. Porting rule: match KiCad's status exactly, including if KiCad returns unhandled.

Entries: `IPC.kiapi.board.commands.UpdateBoardStackup`, `IPC.kiapi.common.commands.RefreshEditor`

### K-IPC-02 (value 2, 13 entries): Document the Kelvin IPC extensions and what a headless server answers

Status: open (read in source on 2026-12-16; no automatic probe)

Problem. The server adds KelvinCommand, KelvinQuery, KelvinFillZones, KelvinMoveItems, KelvinRotateItems, KelvinSetItemSettings, KelvinMergePrimitives, KelvinGetArcCenters, KelvinExportSpecctraDsn and KelvinImportSpecctraSession. KelvinCommand/KelvinQuery reach every engine operation, but the only description is the proto file; search and the skill do not mention them.

Evidence:
- crates/api/proto/board/board_commands.proto (Kelvin* messages)
- crates/api/src/pcb/ (handlers)

Fix. Add a short section to the plugin docs and a search Doc (via: ipc) per Kelvin message with the engine op it maps to, and say which editor-only KiCad messages (RefreshEditor, selection, RunAction) do nothing under kelvin api serve.

Verify. kelvin ax search 'ipc fill zones' names KelvinFillZones.

Risk. None.

Entries: `IPC.kiapi.board.commands.KelvinCommand`, `IPC.kiapi.board.commands.KelvinExportSpecctraDsn`, `IPC.kiapi.board.commands.KelvinFillZones`, `IPC.kiapi.board.commands.KelvinGetArcCenters`, `IPC.kiapi.board.commands.KelvinImportSpecctraSession`, `IPC.kiapi.board.commands.KelvinMergePrimitives`, `IPC.kiapi.board.commands.KelvinMoveItems`, `IPC.kiapi.board.commands.KelvinQuery`, `IPC.kiapi.board.commands.KelvinRotateItems`, `IPC.kiapi.board.commands.KelvinSetItemSettings`, `IPC.kiapi.common.commands.RefreshEditor`, `IPC.transport`, `PY.pcbnew`

### K-IPC-07 (value 2, 5 entries): Pin the untested Kelvin IPC extensions

Status: open (read in source on 2026-12-16; no automatic probe)

Problem. KelvinExportSpecctraDsn, KelvinFillZones, KelvinImportSpecctraSession, KelvinMergePrimitives and KelvinSetItemSettings appear in no Rust test, no crates/api test and no xtask kipy script, while the KiCad messages are covered by the kipy oracle. They are a plugin API contract that no gate checks.

Evidence:
- crates/api/proto/board/board_commands.proto (Kelvin* messages)
- xtask/src/kipy.rs, xtask/src/api/*.rs (no mention)
- crates/api/src/tests.rs (no mention)

Fix. One contract test per message in crates/api/src/tests.rs: send it on a corpus board copy and compare with the engine command it wraps.

Verify. Break the handler once (return early) and see the test fail, as AGENTS.md requires.

Risk. None.

Entries: `IPC.kiapi.board.commands.KelvinExportSpecctraDsn`, `IPC.kiapi.board.commands.KelvinFillZones`, `IPC.kiapi.board.commands.KelvinImportSpecctraSession`, `IPC.kiapi.board.commands.KelvinMergePrimitives`, `IPC.kiapi.board.commands.KelvinSetItemSettings`

### K-IPC-04 (value 1, 7 entries): List the pcbnew compatibility gaps in one place

Status: open (read in source on 2026-12-16; no automatic probe)

Problem. The pcbnew Python shim (crates/api/python/pcbnew, 33,285 lines) raises NotImplementedError in at least 10 places with per-method text; a plugin author or agent learns of a gap only at run time.

Evidence:
- crates/api/python/pcbnew/_containers.py:18-350
- crates/api/python/pcbnew/plugins.py:453
- crates/api/python/pcbnew/_item_geometry.py:16

Fix. Generate a table of unimplemented methods from the NotImplementedError sites and expose it via `kelvin plugin api --python` or the docs.

Verify. The table lists every NotImplementedError site; a test fails when a new site lacks a row.

Risk. None.

Entries: `CLI.plugin list`, `CLI.plugin trust`, `IPC.kiapi.board.commands.KelvinGetArcCenters`, `IPC.kiapi.board.commands.KelvinMoveItems`, `IPC.kiapi.board.commands.KelvinRotateItems`, `PY.pcbnew`, `PY.worker`
