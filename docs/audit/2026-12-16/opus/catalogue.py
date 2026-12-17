"""Recommendation catalogue for the 2026-12-16 agent entry-point audit.

Each recommendation has a stable id. `evidence` names file:line in the working tree
of branch v02 on 2026-12-16 (untracked files included). `verify` is how a worker
proves the change. Values: 5 = blocks or corrupts agent work, 1 = polish.
"""

REC = {}


def rec(id, value, batch, title, problem, evidence, fix, verify, risk):
    REC[id] = dict(id=id, value=value, batch=batch, title=title, problem=problem, evidence=evidence, fix=fix, verify=verify, risk=risk)


rec("K-MCP-01", 4, "B01", "Retire or gate the --full-tools surface",
    "`kelvin mcp --full-tools` lists open, save, undo, redo, apply_batch, preview_batch, render, execute, plugin and one tool per engine operation: 667 operations from source (440 commands, 151 queries, 10 Git queries, 22 Git commands, 22 project operations, 22 route steps). Names, titles, descriptions and argument descriptions alone come to about 573 KB before schema keywords. tools/list has no nextCursor paging. Most clients cap tools well below this, and the list is advertised in `kelvin mcp --help`.",
    ["crates/cli/src/session.rs:456-509 (tools())", "crates/cli/src/help.rs:7 (kelvin mcp --help advertises --full-tools)", "crates/cli/src/mcp.rs:384 (listed(): no cursor)", "docs/audit/2026-12-16/opus/extract_ops.py output: 667 ops"],
    "Prototype mode allows deleting baggage: remove --full-tools and the six raw tools, or keep them only behind KELVIN_MCP_TOOLS=full with a stderr warning and no mention in --help. If kept, add a test that fails when tools/list exceeds a byte budget, like the_agent_tool_list_is_ten_tools_within_6000_bytes.",
    "Add a cli test that serialises tools() and asserts the chosen budget or absence; run `kelvin mcp --help` and check the flag is gone or marked.",
    "External scripts that call raw tool names break. The engine registries stay reachable through do {plan} and kelvin.apply/query, so no capability is lost.")

rec("K-MCP-02", 3, "B01", "Full-tools project_* tools: use project_needs and reload after import",
    "The full-tools `project` handler requires level all for every PROJECT_OPS entry and never reloads the open design. The do/plan path grades the same operations with project_needs (level project inside the folder) and reloads after project.import_schematic and project.import_board. At --level project an in-folder project_archive is refused on one surface and allowed on the other. After project_import_board the open engine still holds the old board.",
    ["crates/cli/src/session.rs:656-660 (project(): Level::All, no reload)", "crates/cli/src/session.rs:639-654 (agent_project: project_needs + reload)", "crates/plugins/src/policy.rs:329-361 (project_level, project_needs)"],
    "Make project() call agent_project(session, json!({name: def.name, args})) so both surfaces share one gate and one reload. Drop this item if K-MCP-01 deletes the surface.",
    "Session test at Level::Project: project_archive with output inside the folder succeeds; project_import_board on the open project replies reloaded: true and a following summary shows the imported board.",
    "None beyond K-MCP-01; the function already exists.")

rec("K-MCP-03", 4, "B01", "Full-tools open must not drop unsaved work silently",
    "The full-tools `open` adopts a new engine without checking has_unsaved(). Its description says the open project 'closes without a save'. The default surface refuses with UNSAVED and requires discard: true. An agent on the raw surface that opens a second file after edits loses them with no error.",
    ["crates/cli/src/session.rs:548-558 (open: no has_unsaved check)", "crates/cli/src/session.rs:488 (description: closes without a save)", "crates/cli/src/surface.rs:198-204 (default open refuses with UNSAVED)"],
    "Refuse when session.has_unsaved() unless args.discard == true; reuse surface::UNSAVED. Add discard to the schema. Drop if K-MCP-01 deletes the surface.",
    "Session test: apply_batch an item.move, then open another board: error names discard; with discard: true it opens.",
    "Scripts that relied on the silent drop get an error. That is the intent.")

rec("K-MCP-04", 2, "B01", "Annotate the tools of the legacy surface",
    "Under KELVIN_MCP_TOOLS=legacy no tool carries MCP annotations, and a test pins that. summary, check and search never write, so clients that gate on readOnlyHint ask for approval on every read.",
    ["crates/cli/src/mcp.rs:740 (test asserts no annotations on legacy)", "crates/cli/src/session.rs:158-174 (agent_tools: Hints::unspecified())", "crates/cli/src/surface.rs:81-87 (default_hints for the v2 surface)"],
    "Give agent_tools() the same Hints as the v2 surface for search and render, readOnlyHint for summary and check, destructiveHint false for edit, undo and execute, and leave save and plugin unhinted. Replace the pinning test with one that asserts the hints per tool.",
    "tools/list under KELVIN_MCP_TOOLS=legacy shows readOnlyHint on summary, check and search, and no hint on edit, save, undo, execute or plugin.",
    "Hints are advisory per the MCP spec. Wrong hints would be worse than none, so assert them per tool.")

rec("K-MCP-05", 3, "B01", "Give the do, open, render and find schemas machine constraints instead of prose",
    "16 of 21 do properties have no description and no constraint, including undo (accepts only undo, redo, all, to:NAME), job (j1/r1 ids), verify, accept, key, limit, wait and stop. render lacks descriptions on 9 of 15, find on 5 of 12, open on 3 of 5. The semantics live only in server instructions and the installed skill. Clients that drop instructions, or KELVIN_MCP_INSTRUCTIONS=none, leave the model guessing. The byte budget tests explain why prose was cut.",
    ["crates/cli/src/surface.rs:42-76 (do_schema)", "crates/cli/src/surface.rs:29-40 (open_schema)", "crates/ax/src/ax/surface.rs:113-134 (render_schema), 73-93 (find_schema)", "crates/ax/src/do_tool/parse.rs:119-125 (undo values only in the error text)", "crates/cli/src/session.rs:674-684 (6,000 B budget test)"],
    "Add constraints that cost few bytes: undo `pattern: ^(undo|redo|all|to:.+)$`, job `pattern: ^[jr][0-9]+$`, from `minimum: 0`, wait/limit already bounded, kind/annotate already enums. Add a 3-6 word description only where no constraint can carry the meaning (code: 'JS function body, sync'; key: 'idempotency key'). Keep the budget test green.",
    "Budget tests stay green; a schema validator rejects do {undo:'back'} before the call; offline workflows.py `recover` scenario still passes.",
    "Pattern mistakes would reject valid calls; copy the patterns from parse.rs and add one valid and one invalid example per pattern in a test.")

rec("K-MCP-06", 3, "B01", "Attached open must refuse a path instead of ignoring it",
    "The attached `open` schema has no path, but open_remote ignores every argument except focus, check and erc. An agent that sends open {path:'other.kicad_pro'} gets the app's design summary with no warning and edits the wrong design. The attached do tool does refuse path with a clear message.",
    ["crates/cli/src/surface.rs:232-248 (open_remote, open_more)", "crates/cli/src/surface.rs:101 (attached open schema)", "crates/ax/src/do_tool/parse.rs:77-80 (do refuses path when attached)"],
    "Reject any key other than focus, check and erc in open_remote, with the same wording as parse.rs: the app holds the design; ask the person to open the other project.",
    "Unit test with a stub Remote: open {path:'x'} returns an error naming path; open {} still returns the digest.",
    "None found; the schema already omits path.")

rec("K-MCP-07", 2, "B01", "Do not route MCP-only agents to shell commands in the server instructions",
    "The default MCP instructions (BODY) send the agent to `kelvin fab check . fab` and `kelvin sim netlist ...` in a shell. Clients such as Claude Desktop or Cursor chat connect MCP with no shell. The MCP equivalents exist for fab check (kelvin.fab.check) and for schematic simulation (kelvin.sim.run).",
    ["crates/ax/src/do_tool/text.rs:3-6 (BODY)", "crates/plugins/kelvin.d.ts:467 (kelvin.fab.check)", "crates/plugins/kelvin.d.ts:149 (kelvin.sim.run)"],
    "Name the script call first: `return kelvin.fab.check({folder:'fab'})`; keep the shell form only in the installed skill. sim netlist has no script equivalent; say 'with a shell:' before it.",
    "Instructions byte budget test stays green; guide_recipes.py in docs/audit/2026-12-14 still passes.",
    "Low.")

rec("K-AX-01", 3, "B02", "kelvin ax render/diff: never overwrite an existing picture without --out",
    "Without --out the shell writes ./kelvin-render.png and replaces any file of that name. Two renders in one folder lose the first. diff writes PNGs too.",
    ["crates/ax/src/ax/shell.rs:109 (DEFAULT_PICTURE)", "crates/ax/src/ax/shell.rs:239-252 (write_picture: std::fs::write)"],
    "If the default path exists, write kelvin-render-2.png, -3 and so on, and print the path; or refuse with a hint to pass --out. Prefer the numbered name: scripts already read the printed path.",
    "Run render twice in a scratch folder; both files exist and both paths are printed.",
    "Scripts that expect the fixed name must read the printed png path; the reply already carries it.")

rec("K-AX-02", 4, "B02", "kelvin ax check --fail-on must fail when the check did not run",
    "--fail-on counts only the errors and warnings keys. A refused DRC input, a refused region scene or a cancelled check returns Report::of_nothing with errors: 0 and the reason in unread, so the command exits 0 in CI while nothing was checked.",
    ["crates/ax/src/ax/shell.rs:195-199 (failed = counted errors/warnings)", "crates/ax/src/ax/shell.rs:232-237 (counted)", "crates/engine/src/ax/check.rs:512-546 (unread on refusal or cancel)"],
    "When --fail-on is error or warning, also fail on a present unread key. Return a distinct exit code, for example 3, and print 'not checked: <unread>' on stderr.",
    "Shell test with a board that the DRC refuses (or a stopped check): --fail-on error exits non-zero; a clean board still exits 0.",
    "CI that ran on unreadable boards starts failing, which is the point.")

rec("K-AX-03", 2, "B02", "Add --fail-on to kelvin ax review",
    "check has --fail-on, review does not, so a CI step cannot gate on review findings without parsing TOON. Review findings carry a severity.",
    ["crates/ax/src/ax/shell.rs:84-89 (review flags)", "crates/ax/src/ax/shell.rs:154-158 (fail_on parsed only from flags a command declares)"],
    "Accept fail-on on review and count findings by severity from the review reply; reuse counted().",
    "help.rs: kelvin ax review --fail-on error exits 1 on the crystal fixture and 0 on a clean fixture.",
    "Low; review severities must be mapped to error/warning words.")

rec("K-AX-04", 2, "B02", "kelvin ax setup --print should include kelvin.d.ts or say where to get it",
    "The printed SKILL links [API](kelvin.d.ts) beside it, but --print emits only the skill, workflows and registration. --install writes the d.ts; a manual setup from --print has a dead link.",
    ["crates/ax/src/ax/shell.rs:774-800 (setup --print)", "crates/ax/src/ax/install.rs:119-121 (install writes kelvin.d.ts)"],
    "In --print add a line: 'save `kelvin plugin api` as kelvin.d.ts beside SKILL.md', or add a \"types\" key in --json.",
    "kelvin ax setup --print --json has a types key or the text names kelvin plugin api.",
    "None.")

rec("K-CLI-01", 3, "B03", "Every Kelvin subcommand answers --help with exit 0",
    "Several hand-written runners treat --help as an error: pcb place and pcb jobfile print 'unknown argument --help' and exit 1; pcb vrml swallows it and fails on missing --scale; pcb update exits 1; pcb plot and pcb drill have no help branch; studio.rs returns usage as Err (exit 1) for pcb render --studio and pcb export glb --studio/pcb3d; `api serve --help`, `plugin test --help` and `lib import --help` exit 2. The help test covers only plugin, mcp, api, render and ax.",
    ["crates/ax/src/exporters.rs:21-106", "crates/ax/src/update.rs:27-37", "crates/ax/src/plot.rs:13-17", "crates/ax/src/studio.rs:31", "crates/ax/src/cli/pcb_studio.rs:17-30", "crates/ax/src/cli/api.rs:15-25", "crates/ax/src/plugin.rs:160", "crates/ax/src/parts.rs:48", "crates/cli/tests/help.rs:19"],
    "Add one helper in crates/ax/src/cli/common.rs: if args contain -h or --help, return Outcome { stdout: USAGE, code: 0 }. Call it first in each runner. Extend help.rs to loop over every KELVIN_COMMANDS row plus the hidden ones.",
    "cargo test -p kelvin-cli --test help: each `kelvin <command> --help` exits 0 and stdout starts with usage:.",
    "None.")

rec("K-CLI-02", 2, "B03", "List the hidden Kelvin commands in kelvin --help",
    "main.rs routes pcb render --studio, pcb export glb --studio and pcb export pcb3d, and cli::execute routes sch sim, but KELVIN_COMMANDS lists none of them. Agents that read kelvin --help, and search (shell_docs walks only the KiCad tree), never find them.",
    ["crates/cli/src/main.rs:72-79", "crates/ax/src/cli/pcb_studio.rs:17-19", "crates/ax/src/cli/mod.rs:328-330 (sch sim)", "crates/ax/src/cli/mod.rs:34-57 (KELVIN_COMMANDS)"],
    "Add four rows to KELVIN_COMMANDS and turn KELVIN_COMMANDS into search Docs (via: shell) next to shell_docs.",
    "help.rs asserts each routed prefix in main.rs appears in kelvin --help; kelvin ax search 'studio render' names the command.",
    "None.")

rec("K-CLI-03", 3, "B03", "Search results for shell commands should carry their flags",
    "shell_docs builds each KiCad-tree Doc with args: Vec::new(), so search detail for `kelvin pcb export step` says only 'run --help'. An agent spends one shell call per command to learn flags that the tree already holds (Arg names and help).",
    ["crates/ax/src/cli/mod.rs:446-462 (shell_docs: args: Vec::new())", "crates/ax/src/cli/argparse.rs:213-225 (Command/Arg carry names and help)"],
    "Fill Doc.args from Command.arguments (names joined with |, metavar, help, default). Keep the non-detail line short.",
    "kelvin ax search 'kelvin pcb export step' --detail lists --output and --force; search byte budgets stay within their tests.",
    "Longer detail text; only shown with detail.")

rec("K-CLI-04", 1, "B03", "Keep removed HPGL commands out of search",
    "pcb export hpgl and sch export hpgl only print 'no longer supported as of KiCad 10.0' and exit with ERR_ARGS, but shell_docs offers them as searchable commands.",
    ["crates/ax/src/cli/pcb.rs:392-399", "crates/ax/src/cli/sch.rs:196-201", "crates/ax/src/cli/mod.rs:446-462"],
    "Skip commands whose description starts with 'No longer supported' in shell_docs, or mark them removed in the Doc.",
    "kelvin ax search hpgl returns no runnable command.",
    "None; the commands stay for KiCad CLI compatibility.")

rec("K-CLI-05", 4, "B03", "MCP-only agents cannot run KiCad job exports",
    "cli::execute (the KiCad CLI tree: STEP, ODB++, IPC-2581, IPC-D-356, GenCAD, DXF/SVG/PDF/PS plots, netlists, BOM, schematic PDF/SVG, DRC/ERC reports, upgrades, jobsets) is reachable only from the kelvin binary's argv and the app. No host op, plan step or do key runs a job. An agent in an MCP-only client (no shell) cannot produce a STEP or a schematic PDF; kelvin.export covers only fab, ibom, glb/pcb3d, layer PNG and 3D picture.",
    ["crates/cli/src/main.rs:109 (only argv route: kelvin_ax::cli::execute)", "crates/ax/src/cli/mod.rs:327-358 (execute, finish)", "crates/plugins/src/prelude.js:637-643 (kelvin.export members)", "grep: no execute_to_job/job_from_argv use under crates/plugins or crates/ax/src/do_tool"],
    "Add one plan step, e.g. job.run {argv:[...]} in the do plan path (not in code, like other file writers), parsed by cli::job_from_argv, with every input and output path checked by policy::inside_project at level project and outside at level all. Reply with the written files and the job's stdout/stderr lines.",
    "Offline workflow test: do {plan:[{command:'job.run', args:{argv:['pcb','export','step','-o','out/b.step','b.kicad_pcb']}}]} writes out/b.step; an output outside the folder is refused at level project.",
    "Largest item in this audit. Paths in jobset files and --define-var must be checked too; start with single-command argv and refuse jobset run.")

rec("K-CLI-06", 4, "B03", "Kelvin CLI writers save without the checked-save gate, sometimes after reporting failure",
    "pcb update saves after board.update_from_schematic whenever the board changed, then exits 1 if any report row is an error. pcb autoroute saves in place even when --require-complete fails (exit 2 after writing) and even when the run stopped or timed out, which the MCP do path holds back; with --json it also drops the 'Saved' lines, so a JSON caller cannot tell a file was written. pcb stitch saves whenever a via was placed, with exit 0 even when the DRC loop gave up. None of them runs the checked-save gate (new DRC errors, changed rules, pads off their nets) that do {save} applies.",
    ["crates/ax/src/update.rs:55-70", "crates/ax/src/autoroute.rs:178-195 (require_complete code 2, save regardless, Saved lines only without --json)", "crates/ax/src/stitch.rs:121-131"],
    "Run the same checked-save gate as do {save} (kelvin_engine's checked_save_holds) before writing in all three, and do not save when the command is about to exit non-zero unless --force is given. In autoroute --json, add a written list to the JSON.",
    "Fixtures: update with a missing footprint, autoroute with --require-complete on a board it cannot finish, stitch that gives up. Without --force each leaves the board hash unchanged and exits non-zero; with --force it writes and says so.",
    "Changes CLI behaviour for scripts that relied on partial writes; these are Kelvin commands, not KiCad CLI, so no porting rule applies.")

rec("K-CLI-07", 3, "B03", "kelvin plugin test must fail when the plugin adds DRC or ERC errors",
    "test sets passed = the script did not throw, adds only a note when new DRC/ERC errors appear, and exits 0. The installed workflows tell agents to run `plugin run` only when test shows none, but the exit code cannot tell them. plugin run then saves with no check.",
    ["crates/ax/src/plugin.rs:58-64 (passed, note)", "crates/ax/src/plugin.rs:199 (exit code from passed)", "crates/ax/src/plugin.rs:201-216 (run saves)", "crates/ax/src/ax/shell.rs RECIPES 'run saves even with new errors'"],
    "Exit 3 from test when new_errors, keeping passed for the script result. Add `run --if-clean` that runs the same DRC/ERC delta and refuses to save on new errors. Update the workflows text.",
    "Scaffolded plugin that adds a track across two nets: test exits 3; run --if-clean leaves the board hash unchanged.",
    "Exit code change for existing callers.")

rec("K-CLI-08", 2, "B03", "kelvin lib import --json must report failed parts in the JSON",
    "With --json, successful reports go to stdout as JSON while each failed part number goes only to stderr as text; the exit code holds the last error only. A caller parsing stdout cannot tell which numbers failed.",
    ["crates/ax/src/parts.rs:88-107"],
    "Emit {imported:[...], failed:[{number, error, code}]} when --json is set.",
    "Offline test with a cached good number and a malformed one: JSON has both lists.",
    "Changes the JSON shape from an array to an object.")

rec("K-CLI-09", 2, "B03", "Disambiguate kelvin lib (LCSC) from kelvin.lib (local libraries)",
    "`kelvin lib` imports, searches and creates LCSC parts. In scripts kelvin.lib.* reads the local KiCad libraries and kelvin.parts.* is LCSC. The same word means different things on two surfaces, and kelvin --help describes `lib` as 'search, import and create parts'.",
    ["crates/ax/src/parts.rs:11-13", "crates/plugins/src/prelude.js:613-653", "crates/ax/src/cli/mod.rs:38"],
    "Add `kelvin parts` as the documented name with `lib` as an alias, and say 'LCSC' in the help row. Optionally add `kelvin lib find|symbol|footprint` for local libraries later.",
    "kelvin --help shows parts with LCSC; kelvin lib search still works.",
    "Alias only; nothing breaks.")

rec("K-CLI-10", 2, "B03", "kelvin pcb place should write a file, not JSON-wrapped text",
    "pcb place prints {\"text\": <whole position file>, \"count\": N} on stdout and has no --output. Callers must unwrap JSON to get a CSV or ASCII file, unlike every other export.",
    ["crates/ax/src/exporters.rs:21-52"],
    "Add -o/--output FILE; keep the JSON form when --output is absent for compatibility, or print the file text plainly.",
    "kelvin pcb place b.kicad_pcb --csv -o pos.csv writes the same text that the JSON held.",
    "None.")

rec("K-CLI-11", 2, "B08", "kelvin api serve: say how to stop it and print the socket before blocking",
    "api serve prints KICAD_API_SOCKET and KICAD_API_TOKEN then blocks forever with no shutdown request and no --help (exit ERR_ARGS). Agents that start it in a foreground shell hang their tool call.",
    ["crates/ax/src/cli/api.rs:15-98"],
    "Add --help, document 'runs until killed', and add --exit-after-idle SECONDS for agent use.",
    "kelvin api serve --help exits 0; with --exit-after-idle 1 the process ends after one idle second.",
    "None.")

rec("K-JS-01", 4, "B04", "State units on every numeric position in kelvin.d.ts; stop mixing mm and nm silently",
    "kelvin.pads() returns pad x/y in nanometres while kelvin.find({kind:'pad'}) returns x/y in millimetres. kelvin.d.ts declares Footprint, SchSymbol and Item x/y, kelvin.pads x/y and kelvin.items box as bare numbers with no unit. An agent that mixes the two reads is off by 10^6.",
    ["crates/plugins/src/reads.rs:340 (\"x\": pad.pos.x, nm)", "crates/plugins/src/prelude.js:353 (find pads x: p.x/1e6, mm)", "crates/plugins/kelvin.d.ts:26-55 (Footprint/SchSymbol/Item x, y)", "crates/plugins/kelvin.d.ts:200, 219 (items box, pads x/y)"],
    "Name the unit in each doc comment now (nm for pads/footprints/items; schematic symbols in schematic IU). Next, add x_mm/y_mm beside x/y, or rename to x_nm. Add a help test that fails when a d.ts numeric field named x, y, box, at, width or size has no unit word in its comment.",
    "help_tests: new check passes; kelvin.pads('R1')[0].x / 1e6 equals kelvin.find({kind:'pad',ref:'R1'})[0].x in a plugins test.",
    "Renaming fields breaks scripts; adding _mm fields and docs does not.")

rec("K-JS-02", 2, "B04", "Replace any/object returns in kelvin.d.ts with the real shapes",
    "summary returns object; item, query, changes, plugin and parts.import return any; properties returns Record<string, any>; near returns [kind: string]: any; Applied.output is any[]. Models and editors that read the d.ts get no field names for the calls agents make most.",
    ["crates/plugins/kelvin.d.ts:163, 180, 224, 194, 359, 362, 379, 119, 76"],
    "Write the shapes from the engine's serde structs (Summary, Inspected, Diff) or at least the top-level keys. Keep any only for plugin().",
    "help_tests: no `): any` and no `): object` except kelvin.plugin; tsc --noEmit on the d.ts passes.",
    "Wrong shapes mislead more than any; generate them from the structs where possible.")

rec("K-JS-03", 2, "B04", "Document the undocumented script calls",
    "footprint, symbols, nets and layers have no doc comment in kelvin.d.ts, so search and kelvin.help(name) give only the signature.",
    ["crates/plugins/kelvin.d.ts:205-221"],
    "Add one-line comments with the unit and an example.",
    "A help test lists every kelvin.* declaration without a preceding /** */ and expects none.",
    "None.")

rec("K-JS-04", 2, "B04", "kelvin.help on a script call should return its parameter shape",
    "kelvin.help(name) returns args for commands and queries but only {about} for kind 'script api', so a script cannot read the option names of kelvin.inspect or kelvin.lib.create at run time.",
    ["crates/plugins/kelvin.d.ts:370 (help return type)", "crates/plugins/src/reference.rs (signature_of)"],
    "Return the parsed TypeScript parameter list from reference::signature_of in help for script calls.",
    "kelvin.help('kelvin.inspect').args names checks, refill, samples, per_rule and from.",
    "None.")

rec("K-JS-05", 2, "B04", "Add search-need rows for script calls that no row pins",
    "The search needs tables pin ranking for engine operations and some kelvin.* calls. Calls absent from every row can drop out of search results with no failing check.",
    ["crates/engine/src/ax/search_needs*.tsv", "crates/engine/src/ax/recipes.tsv"],
    "Add one plain-language need per listed call to search_needs_dev.tsv and keep held-out rows separate.",
    "The existing search-needs test passes with the new rows.",
    "Rows written to match current ranking prove little; write the need first, then check.")

OP_RECS = {
    "SIG-ENUM-PROSE": ("K-OP-ENUM", 3, "Declare .values() for arguments whose description lists the choices",
                       "Choices only in prose produce a schema with no enum, so a wrong word fails at run time instead of at validation.",
                       "Add .values(&[...]) to the ArgDef; the schema then carries enum.", "args::schema output has enum; an invalid word fails with the allowed list."),
    "SIG-UNIT-UNSTATED": ("K-OP-UNIT", 4, "Name the unit of length-like integer arguments",
                          "Board commands take integer nm, find/measure take mm; an argument with no unit in its description invites a 10^6 error.",
                          "Add 'in nanometres' (or the real unit) to the ArgDef description.", "op_signals.py reports no SIG-UNIT-UNSTATED."),
    "SIG-JSON-SHAPELESS": ("K-OP-JSON", 3, "Describe the shape of ArgKind::Json arguments",
                           "ArgKind::Json becomes an empty schema; with no shape in the description the agent guesses keys.",
                           "Write the object or array shape with one example in the description, or give the arg a dedicated ArgKind.", "op_signals.py reports no SIG-JSON-SHAPELESS for the op."),
    "SIG-NOT-UNDOABLE": ("K-OP-UNDO", 3, "Mark operations that cannot be undone",
                         "The description says the change cannot be undone, but nothing machine-readable says so; a do batch can mix it with undoable edits.",
                         "Add an Effect (e.g. Effect::NotUndoable) shown in search and refused in preview batches mixed with other edits, or require it alone in a plan.", "search detail for the op shows 'not undoable'."),
    "SIG-OMIT-UNSAID": ("K-OP-OMIT", 2, "Say what happens when an optional argument is left out",
                        "Optional arguments with no default and no omission rule leave the agent to guess (all items? none? the selection?).",
                        "Add a default or a 'leave out for ...' clause to the ArgDef.", "op_signals.py reports no SIG-OMIT-UNSAID for the op."),
    "SIG-UI-WORDING": ("K-OP-UIWORDS", 2, "Describe dialog-derived arguments by meaning, not by widget",
                       "Arguments ported from dialogs are described as 'the Locked box', 'Size X' or a tab name; an agent cannot map a widget to intent.",
                       "Rewrite the description by meaning and unit; keep the KiCad widget name in parentheses.", "op_signals.py reports no SIG-UI-WORDING for the op."),
    "SIG-LONG-DESC": ("K-OP-LONG", 1, "Shorten descriptions over 700 characters",
                      "Long descriptions repeat in search detail and cost context on every lookup.",
                      "Move edge cases to the operation guide; keep the first sentence and the refusals.", "op_signals.py reports no SIG-LONG-DESC."),
    "SIG-NO-EXAMPLE": ("K-OP-EXAMPLE", 2, "Generate a runnable example for every operation",
                       "operation_guide() holds 13 hand examples and a few paired reads; 642 operations show only a schema.",
                       "Generate a minimal kelvin.apply/kelvin.query call from required ArgDefs (placeholder ids from the open design via find) when no hand example exists; keep hand examples first.",
                       "search detail for any op contains a kelvin.apply( or kelvin.query( line; guide_recipes.py still passes."),
    "SIG-NO-OUTPUT-SCHEMA": ("K-OP-OUTPUT", 2, "Describe what each operation returns",
                             "CommandDef/QueryDef have no output field; the reply shape appears only in some descriptions.",
                             "Add an optional `returns` text (or serde-derived schema) to the defs and show it in search detail and kelvin.help.",
                             "kelvin.help(op).returns is present for the ops in the batch."),
    "SIG-NO-SEARCH-NEED": ("K-OP-NEED", 1, "Pin discovery of the operation with a search-need row",
                           "No search_needs row names the operation, so a ranking change can hide it with no failing check.",
                           "Add a plain-language need row (written before checking ranking) to search_needs_dev.tsv.", "search-needs test passes with the row."),
    "SIG-UNTYPED-D-TS": ("K-OP-DTS", 2, "Generate typed overloads of kelvin.apply/kelvin.query from the registries",
                         "kelvin.d.ts types apply(command: string, args: object) and query(name, args?): any, so editors and models get no argument names.",
                         "Generate `apply(command: 'item.move', args: {ids: string[]; dx?: number; dy?: number})` overloads from ArgDefs into kelvin.d.ts (or a second generated file) and check it in.",
                         "A help test regenerates the overloads and diffs them with the checked-in file."),
    "SIG-FULL-TOOLS-ROW": ("K-OP-FULLROW", 1, "Remove the per-operation tool from --full-tools (see K-MCP-01)",
                           "Each operation is a separate tool on the full-tools surface, which is too large for clients.",
                           "Covered by K-MCP-01.", "Covered by K-MCP-01."),
}
for sig, (rid, value, title, problem, fix, verify) in OP_RECS.items():
    batch = {"K-OP-UNIT": "B05", "K-OP-ENUM": "B05", "K-OP-JSON": "B05", "K-OP-UNDO": "B05", "K-OP-OMIT": "B06", "K-OP-UIWORDS": "B06", "K-OP-LONG": "B06",
             "K-OP-EXAMPLE": "B07", "K-OP-OUTPUT": "B07", "K-OP-NEED": "B07", "K-OP-DTS": "B07", "K-OP-FULLROW": "B01"}[rid]
    rec(rid, value, batch, title, problem, ["docs/audit/2026-12-16/opus/ops_signals.json (per-op evidence)", "crates/engine/src/core/args.rs:728-768 (schema)"], fix, verify,
        "Text-only for most; K-OP-ENUM changes validation, so add only values the run function accepts.")

rec("K-KCLI-REPORT", 2, "B03", "Guide agents to structured job reports",
    "The installed workflows show `kelvin pcb drc --exit-code-violations -o drc.rpt` and the ERC equivalent with the text report, though both commands take --format json.",
    ["crates/ax/src/ax/shell.rs RECIPES '## Shell' block", "crates/ax/src/cli/pcb.rs:73 (--format json, report)"],
    "Show --format json in the examples and say which keys hold the counts.",
    "guide_recipes.py runs the shown commands and parses the JSON.",
    "None.")

rec("K-IPC-01", 2, "B08", "Answer the two proto requests the server does not handle, or document them",
    "crates/api/proto declares kiapi.board.commands.UpdateBoardStackup and kiapi.common.commands.RefreshEditor as requests, but no handler names them, so they return AS_UNHANDLED. Whether KiCad 10.0.8 handles them must be checked in D:/kelvin/ref/kicad (not on this Mac).",
    ["crates/api/proto/board/board_commands.proto", "crates/api/proto/common/commands/editor_commands.proto", "crates/api/src/server.rs:170-199 (dispatch → unhandled)"],
    "Read KiCad's api_handler_pcb.cpp and api_handler_editor.cpp; port the handlers that KiCad has; record any that KiCad also leaves unhandled.",
    "A kiapi round-trip test sends each request; the reply is AS_OK or matches KiCad's status.",
    "Porting rule: match KiCad's status exactly, including if KiCad returns unhandled.")

rec("K-IPC-02", 2, "B08", "Document the Kelvin IPC extensions and what a headless server answers",
    "The server adds KelvinCommand, KelvinQuery, KelvinFillZones, KelvinMoveItems, KelvinRotateItems, KelvinSetItemSettings, KelvinMergePrimitives, KelvinGetArcCenters, KelvinExportSpecctraDsn and KelvinImportSpecctraSession. KelvinCommand/KelvinQuery reach every engine operation, but the only description is the proto file; search and the skill do not mention them.",
    ["crates/api/proto/board/board_commands.proto (Kelvin* messages)", "crates/api/src/pcb/ (handlers)"],
    "Add a short section to the plugin docs and a search Doc (via: ipc) per Kelvin message with the engine op it maps to, and say which editor-only KiCad messages (RefreshEditor, selection, RunAction) do nothing under kelvin api serve.",
    "kelvin ax search 'ipc fill zones' names KelvinFillZones.",
    "None.")

rec("K-IPC-04", 1, "B08", "List the pcbnew compatibility gaps in one place",
    "The pcbnew Python shim (crates/api/python/pcbnew, 33,285 lines) raises NotImplementedError in at least 10 places with per-method text; a plugin author or agent learns of a gap only at run time.",
    ["crates/api/python/pcbnew/_containers.py:18-350", "crates/api/python/pcbnew/plugins.py:453", "crates/api/python/pcbnew/_item_geometry.py:16"],
    "Generate a table of unimplemented methods from the NotImplementedError sites and expose it via `kelvin plugin api --python` or the docs.",
    "The table lists every NotImplementedError site; a test fails when a new site lacks a row.",
    "None.")

rec("K-DO-01", 2, "B01", "One meaning per do key: split discard",
    "`discard` on do means 'drop the router's copper' beside job+stop, and 'create over a deleted project' beside create; on open it means 'lose unsaved changes'. One word with three effects, two of them destructive, invites the wrong one.",
    ["crates/cli/src/surface.rs:326-333 (create + discard)", "crates/ax/src/ax/shell.rs RECIPES '## Long runs' (stop + discard)", "crates/cli/src/surface.rs:36 (open discard)"],
    "Rename the job form to drop_copper (keep discard as a deprecated alias for one release) and the create form to replace_missing.",
    "workflows.py `discarded` and `interrupted` scenarios pass with the new names; the old name still works and the reply says it is deprecated.",
    "Prototype mode allows the rename; keep the alias briefly for installed skills.")

rec("K-DO-02", 2, "B01", "Advertise setup and deliver only where they work",
    "TAKES lists setup and deliver for every do; the attached schema omits them, but an attached do {deliver} is refused only after parsing and the unknown-key error lists all 22 keys including deliver.",
    ["crates/ax/src/do_tool/parse.rs:27, 81-83", "crates/cli/src/surface.rs:416-418"],
    "Build the accepted key list per surface and use it in the unknown-key error.",
    "Attached do {foo:1} lists keys without deliver and setup.",
    "None.")

ENTRY_ONLY = {}

rec("K-MCP-08", 2, "B01", "Say so when open rereads changed files",
    "open of the already-open project, with no unsaved edits but files changed on disk, silently reopens: the undo history is dropped and the reply is a plain summary. When the files did not change, the reply carries a note that history is kept. The agent cannot tell which happened.",
    ["crates/cli/src/surface.rs:200-212 (same/unsaved/disk_changes branches)"],
    "In the reopen branch, prefix 'note: the files changed on disk and were read again; undo history starts here' and list engine.disk_changes() before reopening.",
    "Session test: open, rewrite the board file externally, open again: the reply names the changed file.",
    "None.")

rec("K-MCP-09", 3, "B01", "render save must not replace an existing project picture silently",
    "render {save:'x.png'} confines the path to the project and refuses a non-PNG file of that name, but replaces any existing PNG without notice (atomic write). A project's own documentation image can be overwritten by a review picture.",
    ["crates/ax/src/ax/picture/save.rs:131-150 (resolve_save, write_save)"],
    "If the file exists, refuse unless overwrite: true is given, or reply replaced: true with the old size. Prefer refusal: the user's files rule in AGENTS.md.",
    "ax test: save over an existing PNG without overwrite is refused and the bytes are unchanged; with overwrite: true it is replaced.",
    "Agents that re-render the same review path need overwrite: true; mention it in the error hint.")

rec("K-MCP-10", 2, "B01", "Carry the approval notes into the attached v2 render and search descriptions",
    "The legacy attached surface appends per-tool notes (render: 'in run mode saving an image waits for approval'), and a test pins them. The v2 attached surface copies render and search descriptions unchanged, so an agent does not learn that render {save} can block on the person.",
    ["crates/cli/src/surface.rs:106 (attached(): description: tool.description)", "crates/cli/src/session.rs:204-212 (attached_note)"],
    "Append attached_note(&tool.name) in attached() as attached_legacy_tools() does.",
    "Attached tools/list: render description contains 'waits for approval'; attached byte budget test still passes.",
    "None.")

rec("K-MCP-12", 3, "B01", "Attached open should report what the person has selected",
    "In the app the person points at parts, but the attached open digest is the engine Summary, which has no selection or active sheet; the agent must guess or run kelvin.selection() in a script.",
    ["crates/engine/src/ax/summary.rs:23-39 (Summary fields)", "crates/plugins/src/prelude.js:663 (kelvin.selection)", "crates/cli/src/surface.rs:232-235 (open_remote forwards summary)"],
    "Add selection (references, capped at 20) and the shown sheet or board side to the attached digest, from the app side of the attach protocol.",
    "Attached test: select R1 and R2 in a headless app session; open returns selection: [R1, R2].",
    "Must not leak more than the person sees; cap the list.")

rec("K-MCP-13", 1, "B01", "Type the items of render marks",
    "render's marks property is {type: array} with a prose description ({at|from,to|box, label, color?} in mm). A client validator cannot catch a mark without a label or with a box of three numbers.",
    ["crates/ax/src/ax/surface.rs:113-134 (render_schema marks)"],
    "Declare items as oneOf of three small objects (at, from+to, box) with label required and color optional.",
    "Schema test: a mark {at:[1,2]} without label fails validation; current guide examples validate.",
    "A few hundred bytes more in tools/list; check the budget test.")

rec("K-MCP-14", 3, "B01", "Retire the legacy MCP surface",
    "KELVIN_MCP_TOOLS=legacy switches both the stdio and the attached server to the ten-tool surface (summary, check, render, edit, search, open, save, undo, execute, plugin) with its own instructions (codemode::INSTRUCTIONS), notes and tests. The v2 surface (open, do, render, search) is the default and the skill and workflows describe only v2. Prototype mode allows deleting baggage; each surface doubles the tests and the docs that agents can see.",
    ["crates/cli/src/session.rs:146-148, 359-373 (legacy_surface switches)", "crates/cli/src/surface.rs:149-151 (legacy_tools)", "crates/ax/src/codemode.rs:15 (legacy INSTRUCTIONS)"],
    "Decide with the orchestrator whether a compatibility window is needed. If not, delete legacy_tools, attached_legacy_tools, the env switch and their tests; keep the shared handlers that v2 calls through local_call.",
    "cargo check --workspace --all-targets; MCP tests for v2 pass; KELVIN_MCP_TOOLS=legacy prints a clear error or is ignored with a warning.",
    "Anyone pinned to the legacy tools must move to do; benchmark harnesses in xtask may name legacy tools, so grep xtask first.")

rec("K-JS-06", 2, "B04", "Two different calls are named datasheet",
    "kelvin.datasheet reads any PDF in the project (outline, find, page text). kelvin.parts.datasheet turns a datasheet into a part spec for SOIC/SOT-23. kelvin.parts.create documents its spec only by pointing to the shell: '`kelvin lib create-part --help` lists the fields', which an MCP-only agent cannot run.",
    ["crates/plugins/kelvin.d.ts:120-127 (parts.datasheet, parts.create)", "crates/plugins/kelvin.d.ts:430-438 (kelvin.datasheet)", "crates/ax/src/parts.rs:57-60 (create-part --help prints spec_help)"],
    "Rename parts.datasheet to parts.specFromDatasheet (keep an alias), and expose spec_help() through kelvin.help('kelvin.parts.create') so scripts can read the fields.",
    "kelvin.help('kelvin.parts.create') returns the spec fields; the old name still works.",
    "Alias keeps scripts working.")

rec("K-JS-07", 1, "B04", "Give each script call one example in its doc comment",
    "Doc comments in kelvin.d.ts feed search and kelvin.help. About half of the script calls have an example line (kelvin.find, kelvin.connections, kelvin.rules); the rest describe options in prose only.",
    ["crates/plugins/kelvin.d.ts (per-entry line in entries.json)", "crates/plugins/src/reference.rs (docs from d.ts)"],
    "Add one `kelvin.x(...)` line to each doc comment that lacks one, using names from the demo projects.",
    "A help test fails when a kelvin.* declaration's doc comment has no kelvin.<name>( line; guide_recipes.py runs the examples on StickHub.",
    "Examples that do not run are worse than none; run them.")

rec("K-JS-08", 2, "B04", "Do not declare options that the call refuses or ignores",
    "kelvin.board.setOutline declares radius in its TypeScript signature while its comment says rounded corners are not supported yet. A model that trusts the type sends radius.",
    ["crates/plugins/kelvin.d.ts:388-395"],
    "Remove radius from the signature until it works, or implement it; check what the host does with it today and make it an error if ignored.",
    "kelvin.board.setOutline({rect:[...], radius:1}) fails with a clear error, or draws rounded corners.",
    "None.")

rec("K-JS-09", 1, "B04", "State the default of each optional script option",
    "Several script calls declare optional options whose doc comment states no default (for example connections source, lib.find kind and limit). The agent must guess which document or how many rows it gets.",
    ["crates/plugins/kelvin.d.ts (per-entry line in entries.json)"],
    "Add 'default: ...' for each optional option in the doc comment.",
    "A help test fails when an optional option of a kelvin.* call has no default in its comment; exceptions listed.",
    "None.")

rec("K-JS-10", 2, "B04", "kelvin.lib.symbol should give pin positions",
    "kelvin.lib.symbol lists pins as number, name, kind, unit and side, with no position, length or orientation. An agent that wires a placed symbol needs pin ends and must place it first and read them back.",
    ["crates/plugins/kelvin.d.ts:305-311"],
    "Add at_mm and length_mm (symbol coordinates, unit 1) per pin, within the existing 60-pin cap.",
    "kelvin.lib.symbol('Device:R').pins[0].at_mm equals the pin end from the library file.",
    "Larger replies; keep the cap.")

rec("K-JS-11", 3, "B04", "kelvin.fab.check must not write into the package it verifies",
    "With picture: true, fab.check writes one PNG per layer to <folder>/check/ inside the fab folder under check. The package then holds files that the house did not ask for, and the workflows say never to edit the published package by hand.",
    ["crates/plugins/src/export/fab_check.rs:585-602"],
    "Write the pictures to a sibling folder (e.g. fab-check/) or return them inline only; say where in the reply.",
    "After fab.check({folder:'fab', picture:true}) the hash list of fab/ is unchanged.",
    "Callers that read pictures from fab/check need the new path from the reply.")

rec("K-JS-12", 2, "B04", "kelvin.shape.setPoints should keep the shape's id",
    "setPoints deletes the shape and adds a new one, returning id_changed: true. Ids held by the agent, groups or later plan steps go stale; KiCad's point editor keeps the uuid.",
    ["crates/plugins/src/prelude.js:542-563 (setPoints)"],
    "Edit the points in place through item.set or item.replace with the same uuid.",
    "After setPoints, kelvin.item(oldId) returns the edited shape.",
    "Check undo grouping stays one step.")

rec("K-JS-13", 1, "B04", "kelvin.lib.pick could show runners-up",
    "lib.pick returns a single symbol/footprint choice with a note. For an ambiguous need ('led 0603') the agent cannot see the next candidates without a second lib.find.",
    ["crates/plugins/kelvin.d.ts:323"],
    "Add alternatives: up to 3 {symbol, footprint} with the reason each lost.",
    "kelvin.lib.pick('led 0603').alternatives has length 1 to 3.",
    "Reply grows slightly.")

rec("K-IPC-06", 3, "B08", "IPC SaveDocument writes without the checked-save gate",
    "SaveDocument over the IPC API calls engine.save() directly. A Python plugin or an agent using kipy can write a board with new DRC errors or pads off their nets, which do {save} would hold. KiCad's own API also saves unchecked, so the default must stay; Kelvin can offer an opt-in check.",
    ["crates/api/src/pcb/info.rs:376-378 (handle_save_document)", "crates/api/src/pcb/mod.rs:110"],
    "Add a Kelvin extension message (e.g. KelvinCheckedSave) that runs the same gate and returns the held reasons; document it next to SaveDocument. Do not change SaveDocument.",
    "kiapi test: KelvinCheckedSave after creating an overlapping track returns held reasons and leaves the file hash unchanged; SaveDocument still writes.",
    "Porting rule: SaveDocument keeps KiCad's behaviour; only the new message differs.")

rec("K-IPC-07", 2, "B08", "Pin the untested Kelvin IPC extensions",
    "KelvinExportSpecctraDsn, KelvinFillZones, KelvinImportSpecctraSession, KelvinMergePrimitives and KelvinSetItemSettings appear in no Rust test, no crates/api test and no xtask kipy script, while the KiCad messages are covered by the kipy oracle. They are a plugin API contract that no gate checks.",
    ["crates/api/proto/board/board_commands.proto (Kelvin* messages)", "xtask/src/kipy.rs, xtask/src/api/*.rs (no mention)", "crates/api/src/tests.rs (no mention)"],
    "One contract test per message in crates/api/src/tests.rs: send it on a corpus board copy and compare with the engine command it wraps.",
    "Break the handler once (return early) and see the test fail, as AGENTS.md requires.",
    "None.")
