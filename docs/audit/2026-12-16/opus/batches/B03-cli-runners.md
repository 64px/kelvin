# B03: Kelvin CLI runners and the kicad-cli tree

Files: crates/ax/src/{exporters,update,plugin,parts,plot,studio,preview}.rs, crates/ax/src/cli/{mod,api}.rs, crates/cli/src/{main,help}.rs

K-CLI-01 and K-CLI-02 already exist in the working tree (crates/cli/src/help.rs, KELVIN_COMMANDS): verify and commit, do not rewrite. K-CLI-05 is the largest item; give it its own worker.

## Rules for the worker

- Read AGENTS.md first. Porting rules: a change may not alter any file Kelvin writes or any number or order in a KiCad-compatible output. Kelvin-only commands (pcb update, plugin, lib, ax, mcp) are not under that rule.
- Tests: add one only if it pins a bug, checks logic no gate reaches, or guards a contract (MCP/CLI/plugin API, the user's files). Break the behaviour once and watch it fail before committing.
- Builds go to the PC seats per AGENTS.md (CARGO_TARGET_DIR per lane, KICAD_CLI set, disk floor). Merge condition: cargo check --workspace --all-targets.
- The working tree was being edited while this audit ran. Before changing a file, re-read the cited lines; if the problem is gone, record that and move on.
- Report each recommendation as fixed, already fixed, or skipped with the reason, and rerun `python3 -I docs/audit/2026-12-16/opus/build_entries.py .` so status probes update.

## Recommendations, highest value first

### K-CLI-05 (value 4, 54 entries): MCP-only agents cannot run KiCad job exports

Status: open (read in source on 2026-12-16; no automatic probe)

Problem. cli::execute (the kicad-cli tree: STEP, ODB++, IPC-2581, IPC-D-356, GenCAD, DXF/SVG/PDF/PS plots, netlists, BOM, schematic PDF/SVG, DRC/ERC reports, upgrades, jobsets) is reachable only from the kelvin binary's argv and the app. No host op, plan step or do key runs a job. An agent in an MCP-only client (no shell) cannot produce a STEP or a schematic PDF; kelvin.export covers only fab, ibom, glb/pcb3d, layer PNG and 3D picture.

Evidence:
- crates/cli/src/main.rs:109 (only argv route: kelvin_ax::cli::execute)
- crates/ax/src/cli/mod.rs:327-358 (execute, finish)
- crates/plugins/src/prelude.js:637-643 (kelvin.export members)
- grep: no execute_to_job/job_from_argv use under crates/plugins or crates/ax/src/do_tool

Fix. Add one plan step, e.g. job.run {argv:[...]} in the do plan path (not in code, like other file writers), parsed by cli::job_from_argv, with every input and output path checked by policy::inside_project at level project and outside at level all. Reply with the written files and the job's stdout/stderr lines.

Verify. Offline workflow test: do {plan:[{command:'job.run', args:{argv:['pcb','export','step','-o','out/b.step','b.kicad_pcb']}}]} writes out/b.step; an output outside the folder is refused at level project.

Risk. Largest item in this audit. Paths in jobset files and --define-var must be checked too; start with single-command argv and refuse jobset run.

Entries: `MCP.v2.local.do`, `MCP.legacy.local.execute`, `MCP.legacy.attached.execute`, `MCP.full.execute`, `DO.code`, `DO.plan`, `DO.preview`, `DO.deliver`, `CLI.pcb fab`, `CLI.pcb plot`, `CLI.pcb models`, `CLI.pcb vrml`, `CLI.pcb jobfile`, `CLI.pcb drill`, `CLI.sim netlist`, `CLI.sch sim`, `KCLI.pcb import`, `KCLI.pcb upgrade`, `KCLI.pcb export dxf`, `KCLI.pcb export gencad`, `KCLI.pcb export ipc2581`, `KCLI.pcb export ipcd356`, `KCLI.pcb export odb`, `KCLI.pcb export pdf`, `KCLI.pcb export ps`, `KCLI.pcb export stats`, `KCLI.pcb export svg`, `KCLI.pcb export 3dpdf`, `KCLI.pcb export brep`, `KCLI.pcb export ply`, `KCLI.pcb export step`, `KCLI.pcb export stl`, `KCLI.pcb export stpz`, `KCLI.pcb export u3d`, `KCLI.pcb export vrml`, `KCLI.pcb export xao`, `KCLI.sch upgrade`, `KCLI.sch export netlist`, `KCLI.sch export python-bom`, `KCLI.sch export dxf`, `KCLI.sch export pdf`, `KCLI.sch export ps`, `KCLI.sch export svg`, `KCLI.fp export svg`, `KCLI.fp upgrade`, `KCLI.sym export svg`, `KCLI.sym upgrade`, `KCLI.jobset run`, `JS.kelvin.export.fab`, `JS.kelvin.export.ibom`, `JS.kelvin.export.model`, `JS.kelvin.export.render3d`, `JS.kelvin.export.layers`, `JS.kelvin.fab`

### K-CLI-06 (value 4, 6 entries): Kelvin CLI writers save without the checked-save gate, sometimes after reporting failure

Status: open: update.rs, autoroute.rs and stitch.rs save without a gate

Problem. pcb update saves after board.update_from_schematic whenever the board changed, then exits 1 if any report row is an error. pcb autoroute saves in place even when --require-complete fails (exit 2 after writing) and even when the run stopped or timed out, which the MCP do path holds back; with --json it also drops the 'Saved' lines, so a JSON caller cannot tell a file was written. pcb stitch saves whenever a via was placed, with exit 0 even when the DRC loop gave up. None of them runs the checked-save gate (new DRC errors, changed rules, pads off their nets) that do {save} applies.

Evidence:
- crates/ax/src/update.rs:55-70
- crates/ax/src/autoroute.rs:178-195 (require_complete code 2, save regardless, Saved lines only without --json)
- crates/ax/src/stitch.rs:121-131

Fix. Run the same checked-save gate as do {save} (kelvin_engine's checked_save_holds) before writing in all three, and do not save when the command is about to exit non-zero unless --force is given. In autoroute --json, add a written list to the JSON.

Verify. Fixtures: update with a missing footprint, autoroute with --require-complete on a board it cannot finish, stitch that gives up. Without --force each leaves the board hash unchanged and exits non-zero; with --force it writes and says so.

Risk. Changes CLI behaviour for scripts that relied on partial writes; these are Kelvin commands, not kicad-cli, so no porting rule applies.

Entries: `DO.save/expected_rules/accept`, `DO.job/wait/stop/discard`, `CLI.plugin run`, `CLI.pcb stitch`, `CLI.pcb autoroute`, `CLI.pcb update`

### K-CLI-01 (value 3, 63 entries): Every Kelvin subcommand answers --help with exit 0

Status: addressed in the working tree: crates/cli/src/help.rs (untracked, written during this audit) answers --help for every runner; not built or run here, so a worker only verifies with crates/cli/tests/help.rs and commits

Problem. Several hand-written runners treat --help as an error: pcb place and pcb jobfile print 'unknown argument --help' and exit 1; pcb vrml swallows it and fails on missing --scale; pcb update exits 1; pcb plot and pcb drill have no help branch; studio.rs returns usage as Err (exit 1) for pcb render --studio and pcb export glb --studio/pcb3d; `api serve --help`, `plugin test --help` and `lib import --help` exit 2. The help test covers only plugin, mcp, api, render and ax.

Evidence:
- crates/ax/src/exporters.rs:21-106
- crates/ax/src/update.rs:27-37
- crates/ax/src/plot.rs:13-17
- crates/ax/src/studio.rs:31
- crates/ax/src/cli/pcb_studio.rs:17-30
- crates/ax/src/cli/api.rs:15-25
- crates/ax/src/plugin.rs:160
- crates/ax/src/parts.rs:48
- crates/cli/tests/help.rs:19

Fix. Add one helper in crates/ax/src/cli/common.rs: if args contain -h or --help, return Outcome { stdout: USAGE, code: 0 }. Call it first in each runner. Extend help.rs to loop over every KELVIN_COMMANDS row plus the hidden ones.

Verify. cargo test -p kelvin-cli --test help: each `kelvin <command> --help` exits 0 and stdout starts with usage:.

Risk. None.

Entries: 63; list with `jq '.entries[] | select(.improvements[].rec == "K-CLI-01") | .id' entries.json`.

### K-CLI-03 (value 3, 78 entries): Search results for shell commands should carry their flags

Status: open: shell_docs still builds args: Vec::new()

Problem. shell_docs builds each KiCad-tree Doc with args: Vec::new(), so search detail for `kelvin pcb export step` says only 'run --help'. An agent spends one shell call per command to learn flags that the tree already holds (Arg names and help).

Evidence:
- crates/ax/src/cli/mod.rs:446-462 (shell_docs: args: Vec::new())
- crates/ax/src/cli/argparse.rs:213-225 (Command/Arg carry names and help)

Fix. Fill Doc.args from Command.arguments (names joined with |, metavar, help, default). Keep the non-detail line short.

Verify. kelvin ax search 'kelvin pcb export step' --detail lists --output and --force; search byte budgets stay within their tests.

Risk. Longer detail text; only shown with detail.

Entries: 78; list with `jq '.entries[] | select(.improvements[].rec == "K-CLI-03") | .id' entries.json`.

### K-CLI-07 (value 3, 13 entries): kelvin plugin test must fail when the plugin adds DRC or ERC errors

Status: open: test exit code follows the script result only

Problem. test sets passed = the script did not throw, adds only a note when new DRC/ERC errors appear, and exits 0. The installed workflows tell agents to run `plugin run` only when test shows none, but the exit code cannot tell them. plugin run then saves with no check.

Evidence:
- crates/ax/src/plugin.rs:58-64 (passed, note)
- crates/ax/src/plugin.rs:199 (exit code from passed)
- crates/ax/src/plugin.rs:201-216 (run saves)
- crates/ax/src/ax/shell.rs RECIPES 'run saves even with new errors'

Fix. Exit 3 from test when new_errors, keeping passed for the script result. Add `run --if-clean` that runs the same DRC/ERC delta and refuses to save on new errors. Update the workflows text.

Verify. Scaffolded plugin that adds a track across two nets: test exits 3; run --if-clean leaves the board hash unchanged.

Risk. Exit code change for existing callers.

Entries: `MCP.legacy.local.plugin`, `MCP.legacy.attached.plugin`, `MCP.full.plugin`, `DO.plugin`, `DO.save/expected_rules/accept`, `AX.setup --install`, `CLI.plugin test`, `CLI.plugin run`, `JS.kelvin.plugins`, `JS.kelvin.plugin`, `PY.pcbnew`, `PY.worker`, `GUIDE.workflows`

### K-CLI-02 (value 2, 20 entries): List the hidden Kelvin commands in kelvin --help

Status: addressed in the working tree: KELVIN_COMMANDS lists the hidden commands and shell_docs indexes them (uncommitted, written during this audit); verify only

Problem. main.rs routes pcb render --studio, pcb export glb --studio and pcb export pcb3d, and cli::execute routes sch sim, but KELVIN_COMMANDS lists none of them. Agents that read kelvin --help, and search (shell_docs walks only the KiCad tree), never find them.

Evidence:
- crates/cli/src/main.rs:72-79
- crates/ax/src/cli/pcb_studio.rs:17-19
- crates/ax/src/cli/mod.rs:328-330 (sch sim)
- crates/ax/src/cli/mod.rs:34-57 (KELVIN_COMMANDS)

Fix. Add four rows to KELVIN_COMMANDS and turn KELVIN_COMMANDS into search Docs (via: shell) next to shell_docs.

Verify. help.rs asserts each routed prefix in main.rs appears in kelvin --help; kelvin ax search 'studio render' names the command.

Risk. None.

Entries: `MCP.v2.local.search`, `MCP.v2.attached.search`, `AX.(root)`, `AX.search`, `CLI.plugin untrust`, `CLI.pcb ibom`, `CLI.pcb stitch`, `CLI.pcb autoroute`, `CLI.pcb diff`, `CLI.pcb models`, `CLI.pcb stackup`, `CLI.sch diff`, `CLI.sch sim`, `CLI.pcb render --studio`, `CLI.pcb export glb --studio`, `CLI.pcb export pcb3d`, `CLI.--help / --version`, `KCLI.version`, `DISC.search`, `DISC.search-needs`

### K-CLI-08 (value 2, 2 entries): kelvin lib import --json must report failed parts in the JSON

Status: open: --json has no failed list

Problem. With --json, successful reports go to stdout as JSON while each failed part number goes only to stderr as text; the exit code holds the last error only. A caller parsing stdout cannot tell which numbers failed.

Evidence:
- crates/ax/src/parts.rs:88-107

Fix. Emit {imported:[...], failed:[{number, error, code}]} when --json is set.

Verify. Offline test with a cached good number and a malformed one: JSON has both lists.

Risk. Changes the JSON shape from an array to an object.

Entries: `CLI.lib import`, `CLI.lib create-part`

### K-CLI-09 (value 2, 15 entries): Disambiguate kelvin lib (LCSC) from kelvin.lib (local libraries)

Status: open (read in source on 2026-12-16; no automatic probe)

Problem. `kelvin lib` imports, searches and creates LCSC parts. In scripts kelvin.lib.* reads the local KiCad libraries and kelvin.parts.* is LCSC. The same word means different things on two surfaces, and kelvin --help describes `lib` as 'search, import and create parts'.

Evidence:
- crates/ax/src/parts.rs:11-13
- crates/plugins/src/prelude.js:613-653
- crates/ax/src/cli/mod.rs:38

Fix. Add `kelvin parts` as the documented name with `lib` as an alias, and say 'LCSC' in the help row. Optionally add `kelvin lib find|symbol|footprint` for local libraries later.

Verify. kelvin --help shows parts with LCSC; kelvin lib search still works.

Risk. Alias only; nothing breaks.

Entries: `CLI.lib import`, `CLI.lib search`, `CLI.lib create-part`, `CLI.--help / --version`, `JS.kelvin.lib.create`, `JS.kelvin.lib.resolve`, `JS.kelvin.lib.find`, `JS.kelvin.lib.symbol`, `JS.kelvin.lib.footprint`, `JS.kelvin.lib.pick`, `JS.kelvin.lib.libraries`, `JS.kelvin.parts.search`, `JS.kelvin.parts.import`, `JS.kelvin.parts.create`, `JS.kelvin.build`

### K-CLI-10 (value 2, 1 entries): kelvin pcb place should write a file, not JSON-wrapped text

Status: open (read in source on 2026-12-16; no automatic probe)

Problem. pcb place prints {"text": <whole position file>, "count": N} on stdout and has no --output. Callers must unwrap JSON to get a CSV or ASCII file, unlike every other export.

Evidence:
- crates/ax/src/exporters.rs:21-52

Fix. Add -o/--output FILE; keep the JSON form when --output is absent for compatibility, or print the file text plainly.

Verify. kelvin pcb place b.kicad_pcb --csv -o pos.csv writes the same text that the JSON held.

Risk. None.

Entries: `CLI.pcb place`

### K-KCLI-REPORT (value 2, 8 entries): Guide agents to structured job reports

Status: open (read in source on 2026-12-16; no automatic probe)

Problem. The installed workflows show `kelvin pcb drc --exit-code-violations -o drc.rpt` and the ERC equivalent with the text report, though both commands take --format json.

Evidence:
- crates/ax/src/ax/shell.rs RECIPES '## Shell' block
- crates/ax/src/cli/pcb.rs:73 (--format json, report)

Fix. Show --format json in the examples and say which keys hold the counts.

Verify. guide_recipes.py runs the shown commands and parses the JSON.

Risk. None.

Entries: `AX.check`, `AX.setup --print`, `AX.setup --install`, `CLI.pcb fab`, `CLI.fab check`, `KCLI.pcb drc`, `KCLI.sch erc`, `GUIDE.workflows`

### K-CLI-04 (value 1, 5 entries): Keep removed HPGL commands out of search

Status: open (read in source on 2026-12-16; no automatic probe)

Problem. pcb export hpgl and sch export hpgl only print 'no longer supported as of KiCad 10.0' and exit with ERR_ARGS, but shell_docs offers them as searchable commands.

Evidence:
- crates/ax/src/cli/pcb.rs:392-399
- crates/ax/src/cli/sch.rs:196-201
- crates/ax/src/cli/mod.rs:446-462

Fix. Skip commands whose description starts with 'No longer supported' in shell_docs, or mark them removed in the Doc.

Verify. kelvin ax search hpgl returns no runnable command.

Risk. None; the commands stay for kicad-cli compatibility.

Entries: `MCP.v2.local.search`, `MCP.v2.attached.search`, `AX.search`, `KCLI.pcb export hpgl`, `KCLI.sch export hpgl`
