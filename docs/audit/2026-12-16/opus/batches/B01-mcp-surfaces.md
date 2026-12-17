# B01: MCP surfaces and do keys

Files: crates/cli/src/{session,surface,mcp}.rs, crates/ax/src/ax/{surface,picture/save}.rs, crates/ax/src/do_tool/{parse,text}.rs

Decide K-MCP-01 (full tools) and K-MCP-14 (legacy) with the orchestrator first: deleting a surface makes K-MCP-02, K-MCP-03 and K-MCP-04 moot. The rest is independent.

## Rules for the worker

- Read AGENTS.md first. Porting rules: a change may not alter any file Kelvin writes or any number or order in a KiCad-compatible output. Kelvin-only commands (pcb update, plugin, lib, ax, mcp) are not under that rule.
- Tests: add one only if it pins a bug, checks logic no gate reaches, or guards a contract (MCP/CLI/plugin API, the user's files). Break the behaviour once and watch it fail before committing.
- Builds go to the PC seats per AGENTS.md (CARGO_TARGET_DIR per lane, KICAD_CLI set, disk floor). Merge condition: cargo check --workspace --all-targets.
- The working tree was being edited while this audit ran. Before changing a file, re-read the cited lines; if the problem is gone, record that and move on.
- Report each recommendation as fixed, already fixed, or skipped with the reason, and rerun `python3 -I docs/audit/2026-12-16/opus/build_entries.py .` so status probes update.

## Recommendations, highest value first

### K-MCP-01 (value 4, 12 entries): Retire or gate the --full-tools surface

Status: open (read in source on 2026-12-16; no automatic probe)

Problem. `kelvin mcp --full-tools` lists open, save, undo, redo, apply_batch, preview_batch, render, execute, plugin and one tool per engine operation: 667 operations from source (440 commands, 151 queries, 10 Git queries, 22 Git commands, 22 project operations, 22 route steps). Names, titles, descriptions and argument descriptions alone come to about 573 KB before schema keywords. tools/list has no nextCursor paging. Most clients cap tools well below this, and the list is advertised in `kelvin mcp --help`.

Evidence:
- crates/cli/src/session.rs:456-509 (tools())
- crates/cli/src/help.rs:7 (kelvin mcp --help advertises --full-tools)
- crates/cli/src/mcp.rs:384 (listed(): no cursor)
- docs/audit/2026-12-16/opus/extract_ops.py output: 667 ops

Fix. Prototype mode allows deleting baggage: remove --full-tools and the six raw tools, or keep them only behind KELVIN_MCP_TOOLS=full with a stderr warning and no mention in --help. If kept, add a test that fails when tools/list exceeds a byte budget, like the_agent_tool_list_is_ten_tools_within_6000_bytes.

Verify. Add a cli test that serialises tools() and asserts the chosen budget or absence; run `kelvin mcp --help` and check the flag is gone or marked.

Risk. External scripts that call raw tool names break. The engine registries stay reachable through do {plan} and kelvin.apply/query, so no capability is lost.

Entries: `MCP.full.open`, `MCP.full.save`, `MCP.full.undo`, `MCP.full.redo`, `MCP.full.apply_batch`, `MCP.full.preview_batch`, `MCP.full.render`, `MCP.full.execute`, `MCP.full.plugin`, `MCP.full.project_ops`, `CLI.mcp`, `CLI.--help / --version`

### K-MCP-03 (value 4, 1 entries): Full-tools open must not drop unsaved work silently

Status: open: full-tools open has no unsaved check

Problem. The full-tools `open` adopts a new engine without checking has_unsaved(). Its description says the open project 'closes without a save'. The default surface refuses with UNSAVED and requires discard: true. An agent on the raw surface that opens a second file after edits loses them with no error.

Evidence:
- crates/cli/src/session.rs:548-558 (open: no has_unsaved check)
- crates/cli/src/session.rs:488 (description: closes without a save)
- crates/cli/src/surface.rs:198-204 (default open refuses with UNSAVED)

Fix. Refuse when session.has_unsaved() unless args.discard == true; reuse surface::UNSAVED. Add discard to the schema. Drop if K-MCP-01 deletes the surface.

Verify. Session test: apply_batch an item.move, then open another board: error names discard; with discard: true it opens.

Risk. Scripts that relied on the silent drop get an error. That is the intent.

Entries: `MCP.full.open`

### K-MCP-02 (value 3, 1 entries): Full-tools project_* tools: use project_needs and reload after import

Status: open: project() still requires Level::All

Problem. The full-tools `project` handler requires level all for every PROJECT_OPS entry and never reloads the open design. The do/plan path grades the same operations with project_needs (level project inside the folder) and reloads after project.import_schematic and project.import_board. At --level project an in-folder project_archive is refused on one surface and allowed on the other. After project_import_board the open engine still holds the old board.

Evidence:
- crates/cli/src/session.rs:656-660 (project(): Level::All, no reload)
- crates/cli/src/session.rs:639-654 (agent_project: project_needs + reload)
- crates/plugins/src/policy.rs:329-361 (project_level, project_needs)

Fix. Make project() call agent_project(session, json!({name: def.name, args})) so both surfaces share one gate and one reload. Drop this item if K-MCP-01 deletes the surface.

Verify. Session test at Level::Project: project_archive with output inside the folder succeeds; project_import_board on the open project replies reloaded: true and a following summary shows the imported board.

Risk. None beyond K-MCP-01; the function already exists.

Entries: `MCP.full.project_ops`

### K-MCP-05 (value 3, 31 entries): Give the do, open, render and find schemas machine constraints instead of prose

Status: open (read in source on 2026-12-16; no automatic probe)

Problem. 16 of 21 do properties have no description and no constraint, including undo (accepts only undo, redo, all, to:NAME), job (j1/r1 ids), verify, accept, key, limit, wait and stop. render lacks descriptions on 9 of 15, find on 5 of 12, open on 3 of 5. The semantics live only in server instructions and the installed skill. Clients that drop instructions, or KELVIN_MCP_INSTRUCTIONS=none, leave the model guessing. The byte budget tests explain why prose was cut.

Evidence:
- crates/cli/src/surface.rs:42-76 (do_schema)
- crates/cli/src/surface.rs:29-40 (open_schema)
- crates/ax/src/ax/surface.rs:113-134 (render_schema), 73-93 (find_schema)
- crates/ax/src/do_tool/parse.rs:119-125 (undo values only in the error text)
- crates/cli/src/session.rs:674-684 (6,000 B budget test)

Fix. Add constraints that cost few bytes: undo `pattern: ^(undo|redo|all|to:.+)$`, job `pattern: ^[jr][0-9]+$`, from `minimum: 0`, wait/limit already bounded, kind/annotate already enums. Add a 3-6 word description only where no constraint can carry the meaning (code: 'JS function body, sync'; key: 'idempotency key'). Keep the budget test green.

Verify. Budget tests stay green; a schema validator rejects do {undo:'back'} before the call; offline workflows.py `recover` scenario still passes.

Risk. Pattern mistakes would reject valid calls; copy the patterns from parse.rs and add one valid and one invalid example per pattern in a test.

Entries: `MCP.v2.local.open`, `MCP.v2.local.do`, `MCP.v2.local.render`, `MCP.v2.attached.open`, `MCP.v2.attached.do`, `MCP.legacy.local.check`, `MCP.legacy.attached.check`, `MCP.legacy.local.edit`, `MCP.legacy.attached.edit`, `MCP.legacy.local.undo`, `MCP.legacy.attached.undo`, `MCP.legacy.local.plugin`, `MCP.legacy.attached.plugin`, `DO.code`, `DO.setup`, `DO.plugin`, `DO.undo`, `DO.checkpoint`, `DO.save/expected_rules/accept`, `DO.preview`, `DO.verify`, `DO.key`, `DO.job/wait/stop/discard`, `DO.select/snapshot/from`, `DO.deliver`, `DO.create`, `DO.recover`, `AX.find`, `JS.kelvin.brief`, `JS.kelvin.setup`, `GUIDE.instructions.v2`

### K-MCP-06 (value 3, 2 entries): Attached open must refuse a path instead of ignoring it

Status: open (read in source on 2026-12-16; no automatic probe)

Problem. The attached `open` schema has no path, but open_remote ignores every argument except focus, check and erc. An agent that sends open {path:'other.kicad_pro'} gets the app's design summary with no warning and edits the wrong design. The attached do tool does refuse path with a clear message.

Evidence:
- crates/cli/src/surface.rs:232-248 (open_remote, open_more)
- crates/cli/src/surface.rs:101 (attached open schema)
- crates/ax/src/do_tool/parse.rs:77-80 (do refuses path when attached)

Fix. Reject any key other than focus, check and erc in open_remote, with the same wording as parse.rs: the app holds the design; ask the person to open the other project.

Verify. Unit test with a stub Remote: open {path:'x'} returns an error naming path; open {} still returns the digest.

Risk. None found; the schema already omits path.

Entries: `MCP.v2.attached.open`, `GUIDE.attach-brief`

### K-MCP-09 (value 3, 12 entries): render save must not replace an existing project picture silently

Status: open (read in source on 2026-12-16; no automatic probe)

Problem. render {save:'x.png'} confines the path to the project and refuses a non-PNG file of that name, but replaces any existing PNG without notice (atomic write). A project's own documentation image can be overwritten by a review picture.

Evidence:
- crates/ax/src/ax/picture/save.rs:131-150 (resolve_save, write_save)

Fix. If the file exists, refuse unless overwrite: true is given, or reply replaced: true with the old size. Prefer refusal: the user's files rule in AGENTS.md.

Verify. ax test: save over an existing PNG without overwrite is refused and the bytes are unchanged; with overwrite: true it is replaced.

Risk. Agents that re-render the same review path need overwrite: true; mention it in the error hint.

Entries: `MCP.v2.local.render`, `MCP.v2.attached.render`, `MCP.legacy.local.render`, `MCP.legacy.attached.render`, `MCP.full.render`, `AX.render`, `JS.kelvin.export.fab`, `JS.kelvin.export.ibom`, `JS.kelvin.export.model`, `JS.kelvin.export.render3d`, `JS.kelvin.export.layers`, `JS.kelvin.fab`

### K-MCP-12 (value 3, 3 entries): Attached open should report what the person has selected

Status: open (read in source on 2026-12-16; no automatic probe)

Problem. In the app the person points at parts, but the attached open digest is the engine Summary, which has no selection or active sheet; the agent must guess or run kelvin.selection() in a script.

Evidence:
- crates/engine/src/ax/summary.rs:23-39 (Summary fields)
- crates/plugins/src/prelude.js:663 (kelvin.selection)
- crates/cli/src/surface.rs:232-235 (open_remote forwards summary)

Fix. Add selection (references, capped at 20) and the shown sheet or board side to the attached digest, from the app side of the attach protocol.

Verify. Attached test: select R1 and R2 in a headless app session; open returns selection: [R1, R2].

Risk. Must not leak more than the person sees; cap the list.

Entries: `MCP.v2.attached.open`, `AX.summary`, `GUIDE.attach-brief`

### K-MCP-14 (value 3, 25 entries): Retire the legacy MCP surface

Status: open (read in source on 2026-12-16; no automatic probe)

Problem. KELVIN_MCP_TOOLS=legacy switches both the stdio and the attached server to the ten-tool surface (summary, check, render, edit, search, open, save, undo, execute, plugin) with its own instructions (codemode::INSTRUCTIONS), notes and tests. The v2 surface (open, do, render, search) is the default and the skill and workflows describe only v2. Prototype mode allows deleting baggage; each surface doubles the tests and the docs that agents can see.

Evidence:
- crates/cli/src/session.rs:146-148, 359-373 (legacy_surface switches)
- crates/cli/src/surface.rs:149-151 (legacy_tools)
- crates/ax/src/codemode.rs:15 (legacy INSTRUCTIONS)
- xtask/src/agent_text.rs:71-74 (agent_text serves the legacy surface)

Fix. Decide with the orchestrator whether a compatibility window is needed. If not, delete legacy_tools, attached_legacy_tools, the env switch and their tests; keep the shared handlers that v2 calls through local_call.

Verify. cargo check --workspace --all-targets; MCP tests for v2 pass; KELVIN_MCP_TOOLS=legacy prints a clear error or is ignored with a warning.

Risk. Anyone pinned to the legacy tools must move to do; benchmark harnesses in xtask may name legacy tools, so grep xtask first.

Entries: `MCP.legacy.local.summary`, `MCP.legacy.attached.summary`, `MCP.legacy.local.check`, `MCP.legacy.attached.check`, `MCP.legacy.local.render`, `MCP.legacy.attached.render`, `MCP.legacy.local.edit`, `MCP.legacy.attached.edit`, `MCP.legacy.local.search`, `MCP.legacy.attached.search`, `MCP.legacy.local.open`, `MCP.legacy.local.save`, `MCP.legacy.attached.save`, `MCP.legacy.local.undo`, `MCP.legacy.attached.undo`, `MCP.legacy.local.execute`, `MCP.legacy.attached.execute`, `MCP.legacy.local.plugin`, `MCP.legacy.attached.plugin`, `MCP.full.save`, `MCP.full.undo`, `MCP.full.redo`, `DO.key`, `CLI.mcp`, `GUIDE.instructions.legacy`

### K-DO-01 (value 2, 11 entries): One meaning per do key: split discard

Status: open (read in source on 2026-12-16; no automatic probe)

Problem. `discard` on do means 'drop the router's copper' beside job+stop, and 'create over a deleted project' beside create; on open it means 'lose unsaved changes'. One word with three effects, two of them destructive, invites the wrong one.

Evidence:
- crates/cli/src/surface.rs:326-333 (create + discard)
- crates/ax/src/ax/shell.rs RECIPES '## Long runs' (stop + discard)
- crates/cli/src/surface.rs:36 (open discard)

Fix. Rename the job form to drop_copper (keep discard as a deprecated alias for one release) and the create form to replace_missing.

Verify. workflows.py `discarded` and `interrupted` scenarios pass with the new names; the old name still works and the reply says it is deprecated.

Risk. Prototype mode allows the rename; keep the alias briefly for installed skills.

Entries: `MCP.v2.local.open`, `MCP.v2.local.do`, `MCP.v2.attached.do`, `MCP.legacy.local.save`, `MCP.legacy.attached.save`, `DO.undo`, `DO.checkpoint`, `DO.key`, `DO.job/wait/stop/discard`, `DO.create`, `DO.recover`

### K-DO-02 (value 2, 3 entries): Advertise setup and deliver only where they work

Status: open (read in source on 2026-12-16; no automatic probe)

Problem. TAKES lists setup and deliver for every do; the attached schema omits them, but an attached do {deliver} is refused only after parsing and the unknown-key error lists all 22 keys including deliver.

Evidence:
- crates/ax/src/do_tool/parse.rs:27, 81-83
- crates/cli/src/surface.rs:416-418

Fix. Build the accepted key list per surface and use it in the unknown-key error.

Verify. Attached do {foo:1} lists keys without deliver and setup.

Risk. None.

Entries: `MCP.v2.attached.do`, `DO.setup`, `DO.deliver`

### K-MCP-04 (value 2, 23 entries): Annotate the tools of the legacy surface

Status: open (read in source on 2026-12-16; no automatic probe)

Problem. Under KELVIN_MCP_TOOLS=legacy no tool carries MCP annotations, and a test pins that. summary, check and search never write, so clients that gate on readOnlyHint ask for approval on every read.

Evidence:
- crates/cli/src/mcp.rs:740 (test asserts no annotations on legacy)
- crates/cli/src/session.rs:158-174 (agent_tools: Hints::unspecified())
- crates/cli/src/surface.rs:81-87 (default_hints for the v2 surface)

Fix. Give agent_tools() the same Hints as the v2 surface for search and render, readOnlyHint for summary and check, destructiveHint false for edit, undo and execute, and leave save and plugin unhinted. Replace the pinning test with one that asserts the hints per tool.

Verify. tools/list under KELVIN_MCP_TOOLS=legacy shows readOnlyHint on summary, check and search, and no hint on edit, save, undo, execute or plugin.

Risk. Hints are advisory per the MCP spec. Wrong hints would be worse than none, so assert them per tool.

Entries: `MCP.legacy.local.summary`, `MCP.legacy.attached.summary`, `MCP.legacy.local.check`, `MCP.legacy.attached.check`, `MCP.legacy.local.edit`, `MCP.legacy.attached.edit`, `MCP.legacy.local.search`, `MCP.legacy.attached.search`, `MCP.legacy.local.open`, `MCP.legacy.local.save`, `MCP.legacy.attached.save`, `MCP.legacy.local.undo`, `MCP.legacy.attached.undo`, `MCP.legacy.local.execute`, `MCP.legacy.attached.execute`, `MCP.full.save`, `MCP.full.undo`, `MCP.full.redo`, `MCP.full.apply_batch`, `MCP.full.preview_batch`, `MCP.full.render`, `MCP.full.execute`, `MCP.full.plugin`

### K-MCP-07 (value 2, 8 entries): Do not route MCP-only agents to shell commands in the server instructions

Status: open (read in source on 2026-12-16; no automatic probe)

Problem. The default MCP instructions (BODY) send the agent to `kelvin fab check . fab` and `kelvin sim netlist ...` in a shell. Clients such as Claude Desktop or Cursor chat connect MCP with no shell. The MCP equivalents exist for fab check (kelvin.fab.check) and for schematic simulation (kelvin.sim.run).

Evidence:
- crates/ax/src/do_tool/text.rs:3-6 (BODY)
- crates/plugins/kelvin.d.ts:467 (kelvin.fab.check)
- crates/plugins/kelvin.d.ts:149 (kelvin.sim.run)

Fix. Name the script call first: `return kelvin.fab.check({folder:'fab'})`; keep the shell form only in the installed skill. sim netlist has no script equivalent; say 'with a shell:' before it.

Verify. Instructions byte budget test stays green; guide_recipes.py in docs/audit/2026-12-14 still passes.

Risk. Low.

Entries: `AX.setup --print`, `CLI.fab check`, `CLI.sim netlist`, `JS.kelvin.export.fab`, `JS.kelvin.fab.check`, `JS.kelvin.sim.run`, `GUIDE.skill`, `GUIDE.instructions.v2`

### K-MCP-08 (value 2, 5 entries): Say so when open rereads changed files

Status: open (read in source on 2026-12-16; no automatic probe)

Problem. open of the already-open project, with no unsaved edits but files changed on disk, silently reopens: the undo history is dropped and the reply is a plain summary. When the files did not change, the reply carries a note that history is kept. The agent cannot tell which happened.

Evidence:
- crates/cli/src/surface.rs:200-212 (same/unsaved/disk_changes branches)

Fix. In the reopen branch, prefix 'note: the files changed on disk and were read again; undo history starts here' and list engine.disk_changes() before reopening.

Verify. Session test: open, rewrite the board file externally, open again: the reply names the changed file.

Risk. None.

Entries: `MCP.v2.local.open`, `MCP.legacy.local.open`, `MCP.full.open`, `DO.create`, `DO.recover`

### K-MCP-10 (value 2, 2 entries): Carry the approval notes into the attached v2 render and search descriptions

Status: open (read in source on 2026-12-16; no automatic probe)

Problem. The legacy attached surface appends per-tool notes (render: 'in run mode saving an image waits for approval'), and a test pins them. The v2 attached surface copies render and search descriptions unchanged, so an agent does not learn that render {save} can block on the person.

Evidence:
- crates/cli/src/surface.rs:106 (attached(): description: tool.description)
- crates/cli/src/session.rs:204-212 (attached_note)

Fix. Append attached_note(&tool.name) in attached() as attached_legacy_tools() does.

Verify. Attached tools/list: render description contains 'waits for approval'; attached byte budget test still passes.

Risk. None.

Entries: `MCP.v2.attached.render`, `GUIDE.attach-brief`

### K-MCP-13 (value 1, 5 entries): Type the items of render marks

Status: open (read in source on 2026-12-16; no automatic probe)

Problem. render's marks property is {type: array} with a prose description ({at|from,to|box, label, color?} in mm). A client validator cannot catch a mark without a label or with a box of three numbers.

Evidence:
- crates/ax/src/ax/surface.rs:113-134 (render_schema marks)

Fix. Declare items as oneOf of three small objects (at, from+to, box) with label required and color optional.

Verify. Schema test: a mark {at:[1,2]} without label fails validation; current guide examples validate.

Risk. A few hundred bytes more in tools/list; check the budget test.

Entries: `MCP.v2.local.render`, `MCP.v2.attached.render`, `MCP.legacy.local.render`, `MCP.legacy.attached.render`, `AX.render`

### K-OP-FULLROW (value 1, 11 entries): Remove the per-operation tool from --full-tools (see K-MCP-01)

Status: open (read in source on 2026-12-16; no automatic probe)

Problem. Each operation is a separate tool on the full-tools surface, which is too large for clients.

Evidence:
- docs/audit/2026-12-16/opus/ops_signals.json (per-op evidence)
- crates/engine/src/core/args.rs:728-768 (schema)

Fix. Covered by K-MCP-01.

Verify. Covered by K-MCP-01.

Risk. Text-only for most; K-OP-ENUM changes validation, so add only values the run function accepts.

Entries: `OP.zone.fill`, `OP.net.rename`, `OP.board_item.lock`, `OP.board.set_pad_properties`, `OP.board.edit_footprint_fields`, `OP.board.patch_fields`, `OP.net_classes.merge`, `OP.drc_severities.set`, `OP.board.tidy_silkscreen`, `OP.footprint.edit_fields`, `OP.board.footprint_field_table`
