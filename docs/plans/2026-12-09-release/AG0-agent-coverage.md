# AG0 Agent coverage: the whole product from the agent's seat

Track "Agents, second pass". Written 2026-12-09 against branch `v02`, commit `defff1147`. The first agent track is `A1a` to `A5` (index `_index-A.tsv`); this file does not repeat it. It is the matrix that decides what else is missing, the findings (`AG-01` to `AG-25`), the flagship decisions, the 30-error grade, and the order of all agent packages. Packages: `A6a` to `A9d` (index `_index-A2.tsv`).

The owner's order of 2026-12-09: "tune on basically making it AS good for agents as possible. on every single part." The 0.42x figure was tuned on its own benchmark. So this matrix starts from the product, not from the 12 benchmark tasks or the three real jobs. A cell is judged from the code.

## 1. How an agent reaches Kelvin today

| Path | What it is | Anchor | What it can do |
| --- | --- | --- | --- |
| Default MCP surface | four tools `open`, `do`, `render`, `search`; `do` runs JavaScript (`code`), a command list (`plan`), a plugin, or `undo` | `crates/cli/src/surface.rs` `tools()`; `crates/ax/src/do_tool.rs:289-297` (`run` sends `code` and `plan` to `execute`, plugins to `plugin`, undo to `undo`, and nothing else) | every command in `COMMANDS` and `QUERIES` that a script may call, the typed `kelvin.*` API, exports |
| Full and legacy surface | ten tools (`summary`, `find`, `check`, `render`, `edit`, `query`, `search`, `open`, `save`, `undo`) or about 650 tools | `crates/cli/src/session.rs:175` `legacy_surface`, `:293` (`PROJECT_OPS` only on `--full-tools`); `crates/ax/src/ax/surface.rs:10` `TOOLS` | `edit` runs the commands that a script cannot (files, simulator, Git); not on the default surface |
| Shell commands | `kelvin ax {summary,inspect,find,check,review,render,diff,setup}`, `kelvin pcb ...`, `kelvin sch ...`, `kelvin lib`, `kelvin plugin`, `kelvin api` | `crates/cli/src/main.rs:20-60`; `crates/ax/src/ax/shell.rs:44-86` | exports, simulation (`kelvin sch sim`, `crates/ax/src/cli/sim.rs:19`), diff, 3D render, stitching |
| Attached to the app | `kelvin mcp --attach`: every call goes to the running app; a changing call is a proposal that the person accepts | `crates/cli/src/session.rs:121` `attach`; `crates/app/src/shell/attach.rs:307` `agent_call`, `:632` `settle_proposal` | same tools, with human review per call |
| The agent bar of the app | the app starts Claude, Codex or Droid itself | `crates/app/src/shell/agentbar/agents.rs:205-244` | the **legacy** ten-tool surface, `--tools ""` (no shell), a 700-character brief that names the old tools (`agents.rs:10` `BRIEF`) |

Counts, checked on the live tree: 645 distinct `name: "x.y"` literals under `crates/engine/src/core` (the audit counted 489 in the frozen tree; I count literals with a dot, which includes queries, project operations, Git commands and route steps; the two counts were not reconciled). `crates/plugins/src/policy_gate.txt` lists 122 operations that a script refuses: 38 `refused file` (a path argument), 36 `refused -` (a file read or staged file effect), 32 `refused git`, 15 `refused simulator`, 1 `refused download` (`crates/plugins/src/policy.rs:148` `refusal`). The default surface has no route to any of the 122.

## 2. The matrix

Columns: **a** can an agent do it through `do`; **b** can it find the verb without knowing its name; **c** can it read the state back as data; **d** does the result say what changed and what is left; **e** can it get a picture; **f** is it undoable and attributed; **g** does a benchmark task (T1 to T12 of `xtask/src/bench_ax`) or an A1a family (`design`, `route`, `review`, `change`) exercise it. Y yes, P partial, N no, NV not verified (what I looked at is in the notes), n/a does not apply. An arrow names the package that already fixes the cell.

| # | Domain | a do | b find | c read | d result | e picture | f undo, author | g bench | Findings |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | Project and files | P | P | P | Y | n/a | P | P | AG-01 |
| 2 | Schematic capture | Y | P (A3b, A5) | N (A3c) | P (A3f) | Y | P | P | AG-05, AG-08, AG-25 |
| 3 | Symbols and symbol libraries | P | N (A3c) | N (A3c) | P | N | N | N | AG-01, AG-03, AG-20 |
| 4 | Footprints and footprint libraries | P | N (A3c) | N (A3c) | P | N | N | N | AG-01, AG-03, AG-20 |
| 5 | Board setup and stackup | Y | P | P | P (A2a) | N | Y | N | AG-06, AG-20 |
| 6 | Placement | Y | Y | Y | P (A3f) | Y | Y | Y | AG-18 |
| 7 | Routing by hand | Y | Y | Y | Y | Y | Y | Y | none |
| 8 | Autoroute | Y | Y | P | N (A3f, R0e) | Y | Y | Y | none new |
| 9 | Zones | Y | Y | Y | P (A2a, A2b) | Y | Y | Y | none new |
| 10 | Design rules | Y | P | P (A3c) | P (A2a) | N | Y | N | AG-06, AG-20 |
| 11 | DRC | Y | Y | Y | P | Y | n/a | Y | AG-16 |
| 12 | ERC | Y | Y | Y | P | NV | n/a | Y | AG-16 |
| 13 | Schematic-board parity | Y | P | Y | P | N | Y | Y | none new |
| 14 | 3D view and export | P | P | N | Y | Y | N | P | AG-03, AG-07 |
| 15 | Simulation | N | N | N | n/a | N | n/a | N | AG-02, AG-20 |
| 16 | Gerber viewer | N | N | N | n/a | N | n/a | N | AG-03 |
| 17 | Fab outputs | P (A3e) | P | N | P | P | N | P | AG-03 |
| 18 | BOM | P (A3e) | P | P | Y | n/a | N | P | AG-01 |
| 19 | Drawing sheet | Y | P | N | P | NV | Y | N | AG-06 |
| 20 | Text variables | Y | P | N | P | n/a | Y | N | AG-06 |
| 21 | Plugins | Y | Y | Y | Y | P | Y | Y | none new |
| 22 | Settings (the app's preferences) | N | N | N | n/a | n/a | n/a | N | decision D6 |
| 23 | Compare and version control | P | N | P | Y | Y (shell) | n/a | N | AG-01, AG-09 |
| 24 | Calculators | Y | Y | Y | Y | n/a | n/a | N | none |
| 25 | Import of other formats | N | N | n/a | n/a | n/a | N | N | AG-01 |
| 26 | Variants and design blocks | P | P | Y | P | N | P | N | AG-01 |
| 27 | Panelization | Y | Y | Y | Y | P | N | N | AG-20 |
| 28 | Parts and datasheets | P | Y | P | Y | N | N | N | AG-04 |
| 29 | The agent in the app (attach, review, history) | Y | n/a | n/a | P | Y | P | N | AG-07 to AG-12, AG-24 |

### Row notes, with evidence

1. **Project and files.** Open and save work through `do {path, save}` (`crates/cli/src/surface.rs:139` `do_local`, `crates/ax/src/do_tool.rs:285`). `project.new` is a `PROJECT_OPS` entry (`crates/engine/src/core/project.rs:43`), listed only for `--full-tools` (`session.rs:293`); `project.create` is refused in a script (`crates/engine/src/core/draft.rs:106`, "the command writes files outside the design"). A3a fixes creation. `project.archive`, `.backup`, `.templates`, `.tree`, `.recent` are in `PROJECT_OPS` and have no default-surface route: AG-01. The save reply lists files with a revision (`do_tool.rs:411`). `save` writes files at once and cannot be undone; the project lock is S1a.
2. **Schematic capture.** `symbol.place`, `label.add`, `wire.add`, `schematic.annotate` are in `COMMANDS` (`crates/engine/src/core/sch_create.rs:40,132`) and `search` finds them through `engine_docs` (`crates/engine/src/ax/reference.rs:28`), but the always-on text names almost none (`do_tool.rs:12-24`): A3b, A3c, A5 fix that. `find` kinds are `part symbol pad net track via zone` (`ax/surface.rs:73` `find_schema`): no pin, label, sheet or field (A3c). There is no command that renames a net on every sheet: C0 checks it (`rg` finds only `label.add`, `label.convert`); AG-05. Attribution is session memory (`Author::Agent`, `crates/engine/src/core/mod.rs:538`): AG-08.
3. **Symbol libraries.** `kelvin.parts.create({spec})` draws a symbol and a footprint into the project library (`crates/plugins/kelvin.d.ts` `KelvinParts`). Editing an existing library symbol is `lib_symbol.*`, `lib_pin.*`, `symbol_library.save_as`: the save commands are refused (`policy_gate.txt`: `symbol_library.add|create|save_as`, `lib_symbol.import|export` all `refused file`). A symbol picture is `kelvin sym export svg` only (`crates/ax/src/cli/mod.rs` `command_path`).
4. **Footprints.** `footprint.*` has 42 commands (`new`, `edit_pads`, `place_pad`, `save_as`, `export_file`, ...). Whether a script can reach the footprint editor document is NV: I did not trace how `footprint.new` selects its document in `kelvin.apply`. `footprint_library.add|create` are refused. `board.place_footprint` takes `Lib:Name` (`crates/engine/src/core/pcb_create.rs:137`).
5. **Board setup, stackup.** Setters exist for stackup, layers, constraints, net classes, severities, plot settings, tuning (`crates/engine/src/core/setup.rs`, 34 names; `text_variables.set` at `:77`). Reads: the query `setup {page}` returns 24 pages in the form that the setters take (`setup.rs:303-327` `PAGES`, `:352` `read_page`), a script calls it as `query("setup", {page})` (`kelvin.d.ts:199`), and `board_stackup.report` and `board_stackup.impedance_targets` read the stackup. Four setting groups have a setter and no page: plot settings, layer presets, viewports, the title block (AG-06, A6f). A3c adds `kelvin.rules()`. A rules change blocks `save` (`do_tool.rs:273` `RULES_CHANGED`, used at `:357`; A2a gives `accept`).
6. **Placement.** `board.place_footprint {near}`, `item.move`, `board.autoplace_selected`, `board.repeat_layout` exist; the call sheet names the first two. There is no "place this group around that part" verb: AG-18.
8. **Autoroute.** Engine output is rich (`crates/engine/src/core/pcb_route_auto.rs:705,719`); the `do` reply drops it unless the script returns it (A3f, R0e). Cancel and progress: R0b, A4a.
10. **Design rules.** `custom_rules.set|check`, `drc_rules.set`, `net_classes.set|merge`, `constraints.set`. Reads: A3c `kelvin.rules()`.
11. **DRC, 12. ERC.** `kelvin.drc()`, `drc.local`, `kelvin.erc()` (`kelvin.d.ts`). Scoped checks skip 18 board-wide rules and the 199-per-rule cap (`ax/surface.rs:23` `check` description). The research found region false negatives (`ax-research.md` E3); I did not re-verify whether later commits closed them. Reply size has no cursor: AG-16. ERC pictures: `render` marks `drc` only (`ax/surface.rs:108` `render_schema` enum `refs nets drc ratsnest pads`); whether an ERC violation can be drawn is NV.
13. **Parity.** `board.update_from_schematic` (`crates/engine/src/core/sync/mod.rs:57`); `drc()` returns `parity`.
14. **3D.** `kelvin.export.model` (glb, pcb3d) and `render3d` (studio look) write files; the plain KiCad 3D render is `kelvin pcb render` in a shell (`surface.rs` `DO`, removed by A1a step 1). The in-app agent has no shell (AG-07). 3D facts as data exist only as the verb `design.audit {check:"missing_3d"}`, which shipped for a benchmark task (`ax-research.md` 3.3).
15. **Simulation.** 15 `sim.*` operations, all `refused simulator` (`policy.rs:149`). `kelvin sch sim` runs ngspice from a shell and writes a file (`crates/ax/src/cli/sim.rs:19`). The engine has a request interface that returns JSON: `crates/engine/src/sim/simulator/queries.rs:263` `run_request`, and a cancellable run, `ngspice.rs:452` `run_with(session, cancel)`.
16. **Gerber viewer.** The reader (`crates/engine/src/gerber/mod.rs:62` `read_gerber`) and a rasteriser (`gerber/raster.rs`) exist; they are used by the app's viewer (`crates/app/src/gerbview/`). No command, query or CLI verb reads a Gerber file as data or as a picture. An agent cannot check the fab package it just wrote.
17. **Fab outputs.** `kelvin.export.fab({house})` writes house formats (`kelvin.d.ts` `KelvinExport.fab`); plain KiCad files only through shell recipes (removed by A1a, replaced by A3e `kelvin.fab`). Nothing reads the files back: AG-03.
18. **BOM.** `kelvin sch export bom` (shell). `sch.bom_generator` is refused (`refused file`). A3e puts a BOM in `kelvin.fab`.
19, 20. **Drawing sheet, text variables.** Setters: `ds_item.add|delete|move|set|set_point`, `ds_settings.set|reset`, `board.set_title_block`, `text_variables.set`. No query by those names (`rg 'name: "(text_variables|ds_settings)'` finds only `.set` and `.reset`); another route to read them is NV.
21. **Plugins.** `do {plugin}` scaffold, test, run; trust and sandbox: S3a to S3f; benchmark task 8.
22. **App preferences.** `crates/app/src/preferences` has no engine command. Left alone on purpose: see D6.
23. **Compare, version control.** 32 `vcs.*` operations are `refused git`. `kelvin ax diff` and `kelvin pcb diff` run in a shell and draw a picture (`crates/ax/src/diff.rs:87` `compare` returns `(Diff, Picture)`). An agent in a session cannot ask "what changed since the files on disk": AG-09. Local history and merge exist (`crates/engine/src/vcs/local_history.rs:236` `commit_snapshot`, `pcb_merge.rs:318` `merge_boards`) and nothing in the agent path uses them.
24. **Calculators.** 15 `calc.*` queries (`crates/engine/src/core/queries.rs`); `search` finds them by words.
25. **Import of other formats.** `project.import` (Eagle, CADSTAR, PADS, Altium, EasyEDA: `project.rs:69`), `project.import_board`, `board.import_netlist`, `board.import_layers`, `sheet.import`: none reachable (AG-01). LCSC part import works (`kelvin.parts.import`).
26. **Variants, design blocks.** `variants` and `variant.item` are queries (`queries.rs`); `variant.*` setters are not refused. 14 `design_block.*` commands are refused (`StagesFiles`).
27. **Panelization.** `kelvin.panel.plan|write` (`kelvin.d.ts`).
28. **Parts and datasheets.** `kelvin.parts.datasheet` reads the pin table and land pattern of SOIC and SOT-23 datasheets (`crates/engine/src/parts/datasheet/`); there is no "read page N" verb: C0 names the gap, AG-04. The PDF text extractor exists (`parts/datasheet/text.rs:200` `pages`).
29. **The agent in the app.** Presence, a proposal card with Accept and Reject, a ghost of the change on the canvas, History with the author's name, and "an agent takes back only its own change" exist (`crates/app/src/shell/agent.rs:34,72`, `attach.rs:632`, `history.rs:44,134`, `crates/engine/src/ax/edit.rs:618`). What is missing is in AG-07 to AG-12.

## 3. Findings

Severity scale of `PLAN-BRIEF.md`: S0 loses or corrupts the user's work, S1 blocks a common job or misleads on a safety question, S2 costs an agent or a person real time on a common job, S3 small or rare. No S0 was found in this pass. Every finding is in exactly one package or is deferred with its reason.

| Id | Sev | Finding | Evidence | Package |
| --- | --- | --- | --- | --- |
| AG-01 | S1 | 122 operations (design blocks, library files, imports, project operations, version control, the simulator) are refused in a script and the default surface has no other route; the refusal carries an empty hint | `policy_gate.txt`; `policy.rs:148`; `plugins/src/host.rs:363,395,400`; `do_tool.rs:289-297`; `session.rs:293` | A6a |
| AG-02 | S1 | An agent cannot simulate: 15 `sim.*` refused, the shell command writes a file and has no result data | `policy.rs:149`; `cli/sim.rs:19`; `sim/simulator/queries.rs:263` | A6b |
| AG-03 | S2 | An agent cannot read back what it made: no Gerber or drill read, no 3D, footprint, symbol or fab picture in `render`, and the 3D render is shell-only | `gerber/mod.rs:62`; `ax/surface.rs:108` | A6c |
| AG-04 | S2 | No verb reads a datasheet page (C0 names the gap behind FRIC-09, 20, 33) | `parts/datasheet/text.rs:200`; `kelvin.d.ts` `datasheet` | A6d |
| AG-05 | S2 | No command renames a net on every sheet | C0 FRIC-29 | A6e |
| AG-06 | S3 | The read `setup {page}` has 24 pages; four setting groups that have a setter have no page: plot settings (`plot_settings.set`), layer presets, 2D and 3D viewports, the title block (`board.set_title_block`). An agent that changes them cannot read what it changed | `core/setup.rs:303-327` (`PAGES`), `:352` `read_page`; `setup/plot_settings.rs:38`; `setup/layer_presets.rs:15`; `pcb_origin.rs:12` | A6f |
| AG-07 | S1 | The agent that the app starts runs the legacy ten-tool surface, with no shell and a brief that names old tools: none of A1 to A5 reaches it, and no benchmark runs it | `agentbar/agents.rs:10,205,211,244`; `agentbar/tests.rs:79` | A7a |
| AG-08 | S2 | Attribution is session memory: saved files and local history do not say an agent wrote the change | `core/mod.rs:538`; `vcs/local_history.rs:236` (`commit_snapshot` has no caller on the MCP save path that I found; NV) | A7b |
| AG-09 | S2 | No cumulative change list, no before and after picture and no checkpoint for a session; undo is one step per call | `ax/edit.rs:607`; `ax/diff.rs`; `diff.rs:87` | A7b |
| AG-10 | S1 | No permission levels: agent code runs with every permission; `do {path}` opens any path the process can read | `plugins/src/run.rs:51`; `cli/src/surface.rs:139` `do_local` | A7c |
| AG-11 | S1 | In the app every changing call is its own proposal: a 40-call job is 40 decisions; there is no "apply, review at the end", and no undo of a whole run | `attach.rs:632`; `core/mod.rs:890` (`merge_undo_since` exists, used only by the plugin runner) | A7d |
| AG-12 | S3 | The presence line shows the tool's name ("execute"), not what the agent is doing | `attach.rs:213`; `agent.rs:34` | A7d |
| AG-13 | S2 | Errors do not reliably teach: of 30 sampled error strings, 12 are A, 6 B, 7 C and 5 D; 57 of 180 `Failure::new` sites have an empty hint | section 4 | A8a |
| AG-14 | S2 | A retried call applies twice: `board.place_footprint` has no duplicate-reference check and `do` has no call key | `core/pcb_create.rs:137-190` | A8b |
| AG-15 | S3 | The same call twice gives different file bytes and different `#handles` | `kiid.rs:12` (352 `Kiid::random()` call sites) | A8b |
| AG-16 | S2 | No cursor on `find`, `check`, `search` or script results; a result over 6 KB is cut with no way to the rest; reply sizes are not guarded | `plugins/src/report.rs:11,155`; `ax/surface.rs:73` | A8c |
| AG-17 | S2 | The review verb has five checks, no stable ids, no evidence value, no picture per finding, no statement of what the review did not cover | `engine/src/ax/review/mod.rs:34` `CHECKS`, `:50` `Finding` | A9a |
| AG-18 | S2 | The review finds a decoupling capacitor that sits too far from its pin; nothing moves it. No verb places a group of parts around a part | `review/mod.rs:24` `DECOUPLING_REACH_MM`; `core/pcb_autoplace.rs` | A9b |
| AG-19 | S2 | No standing gate: the unseen jobs run by hand, the scoreboard is hand-written, nothing fails when product text names a benchmark part, nothing pins the text that every session pays for | A1a, `docs/ax/scoreboard.md` | A9c |
| AG-20 | S2 | The matrix has 12 domains that no benchmark job touches (setup, rules, library work, simulation, panelization, import, stackup, text variables) | matrix column g | A9d |
| AG-21 | S3 | The output of each command is untyped (`Applied.output?: any[]`); the argument types come from `search` after A3c, the result shapes do not | `kelvin.d.ts` `Applied` | deferred (D5) |
| AG-22 | S3 | Reads and writes share the tool `do`: a client that gates by tool cannot allow reads alone | `surface.rs` `DO`; `ax-research.md` A4 | deferred (D4) |
| AG-23 | S3 | `kelvin ax setup` writes a skill for 3 of 9 clients; the other 6 depend on MCP `instructions` being shown; whether they show them is NV | `clients.rs:221` `skill` | deferred (D7) |
| AG-25 | S2 | 14 schematic commands need a `document` argument (`DOCUMENT.required()`) that the session can infer when the design has one schematic document; three of the five post-tuning tool errors are this | `crates/engine/src/core/sch_create.rs:49,79,93,107,168,195`; transcripts `axeff8-r1/t10` call 6 | A8d |
| AG-24 | S2 | A person and an unattended `kelvin mcp` session on the same files: S1a stamps and the project lock stop a silent overwrite; no path merges two edits, though `merge_boards` exists | `vcs/pcb_merge.rs:318`; S1a | A7c (decision D3) |

## 4. Thirty error strings, graded

Read from the source, not produced by running bad calls. Rubric: **A** cause, fix and valid choices or a working example; **B** cause and fix in words, no example or choices; **C** cause only, or restates itself, or names a tool the default surface lacks; **D** dead end or misleading.

| # | Where | Text (shortened) | Grade |
| --- | --- | --- | --- |
| 1 | `engine/src/ax/names.rs:255` | "a pad is written REF.PAD, such as U3.14" / "write the reference, a dot, and the pad number" | B |
| 2 | `names.rs:265` | "U3 has no pad 15" / "its pads include 1, 2, ..." | A |
| 3 | `names.rs:333` | "no enabled layer of this name" / "its copper layers are ..." | A |
| 4 | `ax/edit.rs:53` | "no engine command has this name" plus nearest name and a `search` call | A |
| 5 | `ax/handles.rs:60` | "3 items have an id that starts with ..." plus the longer handles as choices | A |
| 6 | `handles.rs:57` | "no item has an id that starts with these digits" / "check lists the handles...; find with fields [id]" | B |
| 7 | `ax/find.rs:316` | "x is not a field of a part row" / "the fields are ..." | A |
| 8 | `find.rs:397` | "net does not apply to a symbol" / "a symbol takes ref, value, ..." | A |
| 9 | `find.rs:320` | "the limit is 1 or more" / "leave it out for 50" | B |
| 10 | `find.rs:492` | "a part sits on F.Cu or B.Cu" / "pass layer: F.Cu or layer: B.Cu" | A |
| 11 | `ax/check.rs:352` | "no check ran on revision 101" / "check numbers the violations; run it first" | C |
| 12 | `check.rs:425` | any refused command / "summary shows what the open design holds" (unrelated to the cause) | D |
| 13 | `ax/units.rs:81` | "x is not a length" / "write ... a length with its unit such as 2.54mm, 10mil or 0.1in" | A |
| 14 | `units.rs:149` | "x is not a whole number" / "pass a whole number" | C |
| 15 | `ax/edit.rs:124` | "n is not a whole number of nanometres" plus the millimetre form | A |
| 16 | `edit.rs:607` | "there is nothing to take back" / "edit makes a change that undo can take back" (names a tool the default surface lacks) | C |
| 17 | `edit.rs:618` | "the last change is by the user, not by this agent" / "ask the user to take back theirs" | B |
| 18 | `ax/src/do_tool.rs:96` | "do takes one of code, plan, plugin or undo; got none. Example: do {code: ...}" | A |
| 19 | `do_tool.rs:114` | "preview goes with plugin action run or list; the other actions write files" | B |
| 20 | `do_tool.rs:387` | "Nothing was written; fix what is named, or leave it unsaved" (teaches `verify: "none"`, AXT-10) | C |
| 21 | `cli/src/surface.rs:88` | "unsaved changes. Save them (do {save: true}), take them back (do {undo: \"undo\"}), or open with discard: true" | A |
| 22 | `plugins/src/host.rs:363,395,400` | "not allowed in a script": "it reads or writes a file, and scripts have no file system", hint empty | D |
| 23 | `host.rs:388` | "nothing to apply": "the list of calls is empty", hint empty | C |
| 24 | `host.rs:116` | "bad arguments": the raw serde error text, hint empty | D |
| 25 | `host.rs:339` | "unknown operation": "the kelvin object has no such operation", hint empty, no list | D |
| 26 | `plugins/src/outputs.rs:88` | "bad output path" / "name a path inside the project folder, such as fab/jlcpcb" | A |
| 27 | `outputs.rs:47` | "cannot replace the file": the operating system's text, hint empty | C |
| 28 | `plugins/src/stitch.rs:39` | "name the net of the vias" | B |
| 29 | `plugins/src/invoke.rs:120` | "missing parameter": "it is a text without a default", hint empty | C |
| 30 | `cli/src/mcp.rs:85` | "unknown tool: x" as a protocol error (-32602), no list of tools | D |

12 A, 6 B, 7 C, 5 D. The common cause of C and D: a failure type with an empty `hint` field (`Failure::new(.., "")`: 57 of 180 sites in `crates/plugins/src` and `crates/ax/src`), and refusals that name a rule but not the route. A8a fixes it with one contract and a sweep.

## 4b. What 163 benchmark transcripts show

Source: the run folders under `~/kelvin-build/audit/bench-runs/runs/` (163 transcripts), read and tallied by script on 2026-12-09. Three Kelvin groups and one KiCad group:

| Group | Runs | Calls | Tool errors | Cost | Passed |
| --- | --- | --- | --- | --- | --- |
| `v02` Kelvin (0.2.0, before tuning) | 36 | 544 (`do` 243, `search` 85, `open` 50, `render` 37, Bash 108, Read 18, Grep 1, Glob 2) | 79 (`do` 61, Bash 12, `open` 4, `render` 2) | 6.50 USD | 34 of 36 (task 7 failed 2 of 3) |
| `v02` KiCad arm (bare `kicad-cli`, `pcbnew`, Python) | 36 | 269 (Bash 235, Read 31, Edit 3) | 10 | 6.06 USD | 35 of 36 (task 4 2 of 3) |
| `axeff8` Kelvin (after tuning, 3 repeats) | 36 | 210 (`do` 136, `render` 19, Bash 32, `search` 16, Read 3, Grep 1, `open` 3) | 7 | 2.88 USD | 35 of 36 (task 9 2 of 3) |
| `axeff9` Kelvin (one repeat of a later build) | 6 | 39 | 1 | not tallied | not tallied |

The four groups are 114 of the 163 transcripts. The other 49 belong to other groups (earlier or partial runs) that no number below uses; what they hold is not verified.

**Read this first.** The twelve tasks are the tuned set. The text that every session pays for, the recipes, the hints and the repairs of `axeff8` were written while looking at these same transcripts (`ax-research.md` 3.3 measured about 1.3x on four held-out tasks, not the gain that the twelve show). 544 calls falling to 210 is what tuning on the test does; it is not the product's number. A clean result on these twelve proves little. This section is evidence of where agents lose time, not the source of the work: every package of the track is anchored in the code and in the three real jobs; the transcripts only decide what is worth doing first and which findings are real.

### Tally 1: tool errors by cause (MCP calls only; Bash exit errors are tally 2)

| Cause | `v02` | `axeff8` | `axeff9` | What removes it |
| --- | --- | --- | --- | --- |
| a `find` result used as an array, or in the wrong shape | 15 | 1 | 0 | A3c typed reads and shapes; A8a reply that shows the shape |
| `find` called with a kind string first (`kelvin.find("pad", {...})`) | 16 | 0 | 0 | A2b (guessed arguments work) |
| wrong argument name or a missing required argument (`ids`, `selection`, `document`, `net`) | 8 | 3 | 0 | A8d for `document`; A8a for the rest |
| `find` with an unknown option or field | 9 | 0 | 0 | A8a (lists the valid options) |
| an unknown query or command name | 6 | 0 | 0 | A8a (nearest names), `search` |
| `open` given a folder | 4 | 0 | 0 | A3a |
| router or DRC geometry refusal | 2 | 1 | 0 | router track |
| the 30 s time limit | 3 | 0 | 0 | A4b |
| `render` with `focus` and a box together | 2 | 0 | 0 | A8a |
| script syntax error | 1 | 0 | 0 | none |
| a command called as a query | 1 | 0 | 0 | A8a |
| `require is not defined` | 0 | 0 | 1 | A8a |
| **Total** | **67** | **5** | **1** | |

The `v02` total of 79 is these 67 plus 12 Bash exits. Examples: `v02-r1/t01` call 4 (`kelvin.find("pad", {part: "C50"})`); `axeff8-r1/t10` call 6 (`wire.add` without `document`). After tuning, 3 of the 5 `axeff8` errors are one cause: `wire.add` (and its neighbours) without `document` in task 10. That is AG-25 and package A8d: 14 schematic commands need a `document` argument that the session can always infer when the design has one schematic document.

### Tally 2: shell calls, and the verb that removes each (Bash calls of the Kelvin arm)

| What the shell call did | `v02` | `axeff8` | `axeff9` | Removed by |
| --- | --- | --- | --- | --- |
| its own parser over `.kicad_pcb` or `.kicad_sch` text | 46 | 5 | 0 | A3a shapes, A3c reads, A3d `measure` |
| before and after file comparison (all in task 8) | 16 | 0 | 0 | A7b `kelvin.changes()` |
| 3D render with `kelvin pcb render` | 9 | 5 | 0 | A6c `render {view: "3d"}` |
| fab files with `kelvin pcb export` | 8 | 5 | 0 | A3e `kelvin.fab` |
| rules read from `.kicad_pro` or `.kicad_dru` | 6 | 6 | 0 | A3c `kelvin.rules()`, A6f |
| CLI `--help` | 6 | 0 | 0 | A5 and `search` |
| stray `layers/*.png` removed after `kelvin.export.layers` | 0 | 3 | 1 | A6c `render {layers}` (a picture with no file left behind) |
| PIL drawing of a mark on a picture | 2 | 0 | 0 | A3d marks |
| reading fab output back | 2 | 0 | 0 | A6c `fab.check` |
| deliverable files (a report written by the agent) | 5 | 6 | 0 | none (the task asks for them) |
| `ls` and other housekeeping | 8 | 2 | 0 | none |
| total | 108 | 32 | 1 | |

By task in `v02`: task 4 had 21 shell calls, task 8 had 24, task 7 had 20, task 6 had 14, task 12 had 12. In `axeff8`, about 24 of the 32 shell calls would go with the planned verbs; the tuning did not remove them, it made the model use them less. Shell calls matter beyond count: the agent bar of the app runs with no shell (`agentbar/agents.rs:244`), so each of these is a dead end there (AG-07).

### Tally 3: search queries and first-result hit rate

`v02` had 85 `search` calls: 37 exact-name lookups of a signature (`board.stitch_vias`) and 48 discovery queries ("export fab; export bom..."). Median reply 1,172 B, total 106 KB.

- Discovery, 48 queries: the first result was the one the agent used next in 11, any result was used in 17, none was used in 31. Bad first hits: "export fab; export bom..." found nothing, "render layer to png" returned `board.export_specctra_dsn`.
- Exact name, 37 queries: the first result was used in 17.
- `axeff8`: 16 queries, 12 exact and 4 discovery; the first result was used in 0 of the 4 discovery queries. `axeff9`: 7.

"Used next" is approximate: I counted a result as used when its name appears in the next four calls, before the next `search`. After tuning, `search` is mostly signature lookup of verbs the agent already knows from the text (`board.stitch_vias`, `wire.add`, `board.repeat_sheet`, `schematic.annotate`, `board.route_diff_pair`, `board.autoroute`). So discovery by `search` works when the agent already knows the name; it fails when the agent has a task and no name, and 122 operations cannot be found at all (AG-01). A3c (`recipes.tsv` with task-shaped rows) and A6a (index the project and Git operations) target exactly that.

### Tally 4: where the KiCad arm needs fewer calls, and why

Median calls per task (`v02` Kelvin / `v02` KiCad / `axeff8` Kelvin):

| Task | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Kelvin before | 9 | 15 | 8 | 23 | 8 | 37 | 13 | 27 | 16 | 9 | 13 | 9 |
| KiCad arm | 4 | 5 | 6 | 12 | 3 | 17 | 9 | 11 | 4 | 3 | 4 | 8 |
| Kelvin after | 6 | 6 | 4 | 9 | 2 | 7 | 5 | 6 | 5 | 8 | 5 | 4 |

Cost: task 6 was 2.32 USD (Kelvin before), 1.80 (KiCad), 0.45 (Kelvin after); task 4 0.80, 0.49, 0.28.

The KiCad arm used 235 Bash calls: 107 with `kicad-cli`, 96 with `pcbnew`, 120 heredoc scripts, 166 Python, and 32 that edit a KiCad file as text. Why it needs fewer calls: it reads and edits plain text files in one Python heredoc, and a heredoc is a script, a loop and a check in one call. Task 9 is 4 calls (read the schematic, annotate by regex, run DRC, save); task 10 is 3 calls (run ERC, script the fix, check). The `v02` Kelvin agent explored the API by trial and error: wrong `find` shapes, unknown names, a missing `document`. After tuning, Kelvin needs fewer calls than the KiCad arm on 7 of 12 tasks (3, 4, 5, 6, 7, 8, 12) and more on 5 (1, 2, 9, 10, 11; task 10 is 8 against 3, the `document` errors). The KiCad arm does not need `search`, `open` or `render` as separate calls. After tuning, Kelvin still has no way to do what a heredoc does: one call that reads, decides, changes and checks. `do {code}` is that call; what stops agents from using it fully is a `find` that returns a shape they cannot guess (A3c) and errors that do not name the fix (A8a).

Overhead by call kind: in `v02`, 306 of 544 calls (56 %) were `search`, `open`, a tool error or a shell call (a call can be in two classes, so the sum is rounded); in `axeff8` 56 of 210 (27 %).

### What the transcripts changed in this track

1. AG-25 and package A8d (the `document` argument) are new; they come from tally 1 and nothing else.
2. A6c step 5 adds `render {layers}`, a picture with no file left behind (tally 2, the `layers/*.png` removals).
3. The order of wave 2 puts A8d beside A8a: both remove errors that cost a call each.
4. Findings AG-01, AG-02, AG-04, AG-05 and AG-06 are not in the transcripts at all (the twelve tasks never ask for a simulation, a datasheet page or a net rename). They stay because the code shows the gap, and this is the point of a track that does not start from the benchmark.

## 5. Flagship proposals, checked against the code

What each one rests on today, and the decision.

**5.1 The agent visible in the app.** Exists: presence pill with elapsed time (`agent.rs:34`), a proposal card (`agent.rs:72`), a ghost of the proposed change on the canvas (`attach.rs:578` `start_ghost`, `ghost_diff.rs`), History with the author (`history.rs:44,134`), Stop Agent (`keymap.rs:995`), an agent takes back only its own change (`ax/edit.rs:618`), conversations kept per project (`agentbar/store.rs`). Missing: the right surface for the agent the app starts (AG-07), what it is doing (AG-12), a run as a unit (AG-11). Packages A7a, A7d. Not proposed: a second live view of reads; the presence line and a highlight of the item being read are enough.

**5.2 Try on a copy.** Today a session is already a copy: nothing reaches the disk until `save` (`do_tool.rs:12`, "Without save a change stays in memory for the next call"), `preview: true` returns the diff of one call, `kelvin.attempt|mark|rewind` roll back inside one script (`plugins/src/host.rs:323`), and the app turns every call into a proposal. Missing: the session's cumulative change list, a before and after picture, a named checkpoint, and "undo all". Package A7b adds those on the in-memory session. No scratch Git branch: it would add a second file set and a merge for no new safety. Decision D2.

**5.3 Permission levels.** `Permission` and `Permissions::within` exist (`plugins/src/policy.rs:10-92`); the agent runs with `Permissions::all()` (`plugins/src/run.rs:51`). Package A7c: four levels `read`, `design`, `project`, `all`, a flag, an environment variable and a project pin that can only lower the level. Decision D1.

**5.4 Intent verbs.** Candidates from `friction-research.md`: decouple an IC (FRIC-32), place a group by the schematic (FRIC-15, 51), length-match nets (FRIC-48), differential pair helper (FRIC-49), teardrops (FRIC-58), ground fence (FRIC-53), test points (FRIC-30), widths from current (FRIC-16), fan out a part (FRIC-61), rename a net (FRIC-29). What exists: teardrops is one command (`board.edit_teardrops`), a ground fence is `board.stitch_vias`, rename has no command, length-matching lives in the router's interactive steps (`ROUTE_STEPS`, owner R1-S4a), fan-out is "not building" in C0. The three that give the most to agents: (1) decouple, because every design has it and the review check already finds the faults; (2) place a group around a part, composed from `board.autoplace_selected` and `board.place_footprint {near}`, because placement of 20 or more parts is the largest part of a design job; (3) rename a net, because a change request after a design needs it and it has no command at all (A6e). Length-matching goes to the router track as a request. A9b ships (1) and (2) only if the traces of the A1a `design` runs show the chain, which is the rule of `ax-research.md` F5: a verb comes from real traces, not from the benchmark's own tasks. Benchmark task 1 is a decoupling capacitor, so A9b proves its verb on boards that are not task 1's.

**5.5 A review verb with a rubric.** `check {review}` exists with five checks (`review/mod.rs:34`). A9a turns it into `kelvin.review()`: findings with stable ids, evidence from `kelvin.measure` (A3d), a picture per finding (A3d marks), and a rubric that says which areas were checked, skipped or not applicable. Its output has the shape that the A1a `review` family scores: `{refs, nets, at_mm, severity, what}`.

**5.6 A datasheet-page verb.** A6d: `kelvin.datasheet({file, find?, page?})`, built on the text extractor that exists. No page picture: no PDF rasteriser exists in the engine that I found (NV; the executor checks first).

**5.7 Byte budgets and cursors.** A8c. The pattern is router spec 10.7 (`router-spec.md:1106`: a hard byte budget per verb and an opaque cursor). A8c applies it to `find`, `check`, `search` and script results, and stores a cut result as a kept reply that A4b's `do {job}` pages.

**5.8 Errors that teach.** A8a, with the contract: every failure has a cause, a fix, and either valid choices or a callable example in the syntax of the surface.

**5.9 Determinism and idempotency.** A8b: an existing reference is refused by `board.place_footprint`; `do {key}` makes a retry safe; an opt-in deterministic mode makes ids a function of the session seed. Decision D8.

**5.10 A person and an agent on the same board.** Attached: serialised by the proposal; a stale proposal is shown again against the new design (`attach.rs:632-660`). Unattended `kelvin mcp` next to the app: S1a decides (stamps and lock); no merge. `merge_boards` exists but a three-way merge of a running session is a product decision. Decision D3: no merge in 0.2.

**5.11 More than one client.** `kelvin ax setup --install` supports nine: `claude-code codex droid cursor claude-desktop vscode windsurf gemini zed` (`crates/ax/src/ax/clients.rs:140`), with two config shapes (`:197` `config`, `:216` `shape`) and a skill for three (`:221`). I cannot name a tenth client: neither the code nor `ax-research.md` cites another config format. The measurement that decides whether the six without a skill work is the stub-server probe of research rule B5; D7.

**5.12 The benchmark as a standing gate.** A9c: a nightly plan, a scoreboard that is written from result files and checked by a gate, a deny list that fails when product text names a benchmark part, and a hash of `tools/list` plus instructions.

## 6. Owner decisions

| Id | Question | Recommendation and default |
| --- | --- | --- |
| D1 | The default permission level for an unattended `kelvin mcp` session | `project`: design, files inside the project folder, the simulator, Git reads. Network (LCSC), Git writes, other programs and paths outside the project need `--level all`. Today's behaviour is `all`. Default: `project`, and `kelvin ax setup` prints how to raise it. |
| D2 | A scratch Git branch for agent work | No. A session in memory plus checkpoints (A7b) gives the same safety. Default: none. |
| D3 | Merge an agent's file edits with a person's later edits | No in 0.2; S1a refuses and names the file. Default: none. |
| D4 | A fifth tool `read` that cannot change anything | No. Levels (A7c) give read-only sessions; a fifth tool costs about 150 tokens in every session. Default: none. |
| D5 | Typed result shapes for all 645 commands | Not now. Default: deferred (AG-21). |
| D6 | Agent access to the app's own preferences | No. Project settings are reachable (rows 5, 10, 19, 20); preferences are the person's. Default: none. |
| D7 | Which clients to add to `kelvin ax setup` | None until a client's config format is cited. First run the instructions probe on the six clients without a skill. Default: none. |
| D8 | Deterministic ids on by default | No: random ids keep two independent sessions from colliding when their files are later merged. On for benchmark runs and by `KELVIN_DETERMINISTIC=<seed>`. Default: opt-in. |

## 7. Rules for every package of this track

1. A new verb reaches agents through `search` (a row in `crates/engine/src/ax/recipes.tsv`, the file A3c creates) and the typed API, not through `INSTRUCTIONS`. A5 names only what every job uses, so A5 does not wait for the whole track.
2. No example, recipe or test fixture in product text uses a part, net or footprint of a benchmark task (A9c enforces it).
3. A test stays only under the bar of `AGENTS.md` "Verification". Each package names its tests, their kind, and the one line to break.
4. Replies obey the budgets of A8c from the day a package lands.
5. A package that changes `crates/app` meets `docs/design-bar.md` and lists the scenes re-rendered with `--snap`.

## 8. Order

Every agent package, in waves. Dependencies on packages of other tracks are in each file. A wave ends when its measurements can be taken; the numbers come from the A1a runner (`cargo xtask bench-agent`), on unseen seeds.

| Wave | Packages | What the owner can measure afterwards |
| --- | --- | --- |
| 1 Honest baseline | A1a, A1b, A9c | The first number that is not tuned: pass rate, tool calls, shell calls, tool errors and cost per run on `design`, `route`, `review`, `change`, against `kicad-skill`. The gate fails if product text names a benchmark part. This replaces 0.42x. |
| 2 No dead ends | A2b, A2a, A3e, A3a, A8a, A8d, A8b, A7c | j1's project creation (calls 12 to 15) is one call; fab files come from Kelvin (calls 93, 94); the 30 seeded bad calls of A8a are corrected in one retry; a schematic command without `document` runs on a one-schematic design; a retried call changes nothing; a session can be started `--level read`. |
| 3 Read and build | A3c, A3d, A3b, A3f, A6f | Shell calls per job (j1 had 20, j3 had 17); calls of a design from a spec (j1: 77 Kelvin calls); pictures cost one call (j3: about 15); the plot settings, layer presets and title block read back. |
| 4 Long jobs, reach and budgets | A4a, A4b, A8c, A6d, A6a, A6e, A6b, A6c | An autoroute over 45 s is a job that survives; bytes per reply at the 95th percentile and a cursor on every cut reply (A8c needs A4b's kept reply for script results); the 122 refused operations have a route (about 523 of the 645 are reachable today); a datasheet page, a simulation and a fab read-back are one call each. |
| 5 In the room | A7a, A7b, A7d | The in-app agent runs the A1a jobs on the default surface; decisions per run in the app (40 to 1 in apply-and-review mode); undo of a whole run is one step; History names the run. |
| 6 Intent and review | A9a, A9b, A9d, then A5 | Recall and precision of the review on injected defects; calls for a decoupling pass; the new families (`setup`, `library`, `sim`) have first numbers; the always-on text is at most 7,000 bytes and A1b's no-instructions arm shows which sentences earn their place. |

Rules of the order: A1a step 1 (the leak removal) is the first edit of the track. A2a is after A1a step 1. A5 lands last and is re-measured on the suite of wave 6. A7a needs the default surface to be stable (A2a, A3a) and the attached syntax of A2a. A6a needs A7c. A8c comes after A4b (its step 4 stores a cut result in A4b's job table; steps 1 to 3 can start earlier). A9d needs A6b and A6c for two of its families. External packages that gate this track: R0b, R0e (router job and result), S1a, S1b (lock, recovery), S3a, S3d, S3f (plugin trust, run lifecycle, attached cancel), S2b (UTF-8 and batch handling in the MCP loop).

## 9. What I did not verify

- The 645 versus 489 count (method differs).
- Whether `footprint.new` and the footprint editor commands work from `kelvin.apply` (row 4).
- Whether an ERC violation can be drawn by `render` (row 12), and whether the drawing sheet shows in a schematic render (row 19).
- Whether `do {save: true}` on the MCP path writes a local-history snapshot (AG-08): `rg commit_snapshot` finds callers only in `project/first_save.rs` and tests.
- Whether the verdicts of scoped DRC were fixed since the critics found false negatives (research E3).
- Whether any PDF rasteriser exists in the engine (A6d).
- The cost of running the A1a runner nightly: A1a's estimate is 15 USD for one arm of 12 runs and it is not measured.
- Which clients show MCP `instructions` (AG-23).
- The transcript tallies are scripted counts over the run folders, classified by pattern (tool name, error text, the first words of a shell command). A call can fall in two classes, and "used next" in tally 3 means the result's name appears in the next four calls. Treat each count as within a few calls of the truth, not exact.
- The permission model for `save`, `undo` and `open` (A7c): whether those tools check any permission today is not verified; A7c step 3 starts by reading them.
- Whether the in-app agent's "legacy" setting has a reason beyond the brief that names old tools (A7a): no written reason found.
- Whether an agent that sees the cut of a script result (A8c) lost data in a real run: not measured; 8 of 136 `axeff8` `do` replies were over 6,000 B.
- The `Side::from_text` constructor of A7b and the single-document inference of A8d are designs read from the types, not tried.
