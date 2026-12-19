# 0.2.1 lane attach-text

Plan: `docs/plans/2026-12-18-attach-agent-efficiency.md` (ranks 7, 8, section 5.3, rank 5, then 2 and 1). Branch `021-attach-text`, PC seat `seat-ax` (the orchestrator moved the lane there from `seat-router` at 20:5x). Another lane, `attach-live`, owns ranks 3, 4, 9 and 6 (stalls, double execution, checks, renders); no code path of those is touched here.

## Measure

`tools/ax/attach_text_cost.py` (new) drives `kelvin mcp` over stdio on a copy of a demo board and prints bytes per item, with tokens as bytes/4 (the measure `tools/ax/mcp_session.py` and `docs/ax/scoreboard.md` use). It reports the startup text of the local surface and of the attached surface (`kelvin mcp --attach` against a socket that only accepts), and the reply size of a fixed call sequence: `open`, four exact `search` calls, a layout `search`, a need `search`, `guide:design`, `guide:settings`, a track-width edit, a `net_classes.set` call, `save`, `save + deliver`. No model runs.

```
python tools/ax/attach_text_cost.py --kelvin KELVIN.exe --project D:/kelvin/ref/kicad/demos/pic_programmer/pic_programmer.kicad_pro [--json out.json] [--show]
```

The baseline binary is the head of main when the lane started (`c9e26b319`), built on the same seat in the same job as the new one, so both numbers come from one machine state.

## Decisions

- The MCP layer never validates arguments against `inputSchema` (checked: `crates/cli/src/mcp.rs` only lists it), so a property can leave the schema without any client breaking. Names the model needs stay in the tool description. Every argument that `do` took before still works.
- `delivery.layout`: the owner's plan said flat by default. The existing contract tests say Kelvin never replaces an earlier package, and `deliver:{folder:"."}` or any folder with other files must keep working, so the `do` surface sends `layout: "auto"`: flat for a folder that is absent, empty or already holds a Kelvin flat package; the old stamped subfolder otherwise. `kelvin.export.deliver` and the CLI keep their default (stamped); `"stamped"` and `"auto"` are new accepted values, so nothing an external client sends changes meaning. A stale flat package is still refused, and the refusal now names `layout: "stamped"`.
- `kelvin.setup({net_classes: {replace: true, ...}})`: Default and `patterns` may be left out (Default stays as it is, patterns are kept; a pattern whose class is removed is still refused by name). Replacement stays non-declarable: a rule review is still needed for it. That gate was a deliberate design (guide:settings says so) and the plan's "self-approve declared rules" is already the behaviour for merge patches in a local session; I did not widen it. The attached session never claims approval (existing test `an_attached_setup_forwards_data_without_putting_settings_into_source_or_claiming_approval`); that belongs to the app's trust mode, which is the attach-live lane's.
- `net_classes.set` with `preserve: true`: classes left out stay, omitted `patterns` stay. Without `preserve` nothing changes except the refusal text, which now names `net_classes.merge` and `preserve`.
- Exact `search` of a bulky engine command (an edit or query with more than 8 arguments or more than 700 characters of text) lists every argument by name and type, with a one-line meaning only for required and `json` arguments, plus the call line; `prose: true` returns the old full contract. Argument-error hints now point to `prose: true`, so the error path gets exactly the text it got before.
- `rule_source` (an absolute project path the model never used) is gone from `do` replies; `rule_id` is `rules-` plus 8 hex instead of a UUID. A call that an earlier reply of the same session already offered is not offered again in `next` (twelve calls remembered per project).

## Done

### Section 5.3: a cold agent reaches for Kelvin (the orchestrator's first item)

Text change (final form): the first 247 characters of the MCP instructions (all that Codex shows before it loads a tool) say "Kelvin places, routes, checks and delivers KiCad boards", "Never script pcbnew or type tracks (that skips DRC and ERC)" and the two commands `board.autoplace_offboard` and `board.autoroute`; the rest names `kelvin.build` for a new board and the one-call layout `do {dsl:"route all max=60; pour GND layers=F.Cu,B.Cu; stitch GND; check"}` for an existing one, and ends with "Stop when the checks pass". The `do` description starts with the same steer and shows `autoplace; route all max=60; pour GND layers=F.Cu,B.Cu; stitch GND; check` as one call; `render` names `look:"text"`. The Agent Bar brief (`crates/ax/src/attach.rs`) names the same commands. Instructions are 1,206 B (local, was 892 B); the tools/list shrank in the same change (numbers below).

Test: `the_instructions_send_a_cold_agent_to_kelvin_for_layout_and_away_from_pcbnew` (crates/ax, do_tool) and the `do` description check in `every_name_in_the_always_on_text_exists` (crates/cli). Harness: `tools/ax/attach-small/analyze.py` now counts Kelvin MCP and CLI calls and prints `KELVIN AUDIT FAIL: zero Kelvin calls` (exit 3) for run A when there are none; checked against the baseline transcript (34 commands, 0 matches, so it fails as it should) and against the new run (ok). `harness.py` takes `KELVIN_BIN` (a binary other than the installed one); `tools/ax/attach-small/text_proxy.py` + `kelvin-text-proxy` run the installed `kelvin mcp` with the instructions and `do` description of this checkout, so the new text could be measured on the Mac without a Mac build (the PC builds Windows binaries only).

Astra runs, `tools/ax/attach-small/run.sh A`, buck kit, gpt-6.3-astra high, the installed Kelvin 0.2.0 server behind `kelvin-text-proxy` (0.2.0 tools, this checkout's instructions and `do` description; the proxy cannot test the new search intents, the annotations, the DSL or the compact search, which live in Rust that only a Windows build holds):

| | baseline A (old text) | run 1: steer after char 247, Codex blocks `do` | run 2: hint after char 247 | run 3: 247-char steer |
|---|---:|---:|---:|---:|
| Kelvin MCP calls | 0 | 9 | 0 | 66 (16 `search`, 31 `do`, 19 `render`) |
| `kelvin` CLI calls | 0 | 7 | 0 | 0 |
| Tool calls in all | 34 | 58 | n/a | 77 |
| pcbnew scripts | 17 | 0 | 8 | 0 |
| Wall time | 510 s | 425 s | 488 s | 440 s (-14 %) |
| Cost at list price | $2.69 | $2.65 | $2.77 | $2.91 (+8 %) |
| Output tokens | 20,094 | 15,881 | n/a | 16,363 (-19 %) |
| Input tokens (cached) | 3,105,980 (3,020,843) | 3,406,994 (3,321,077) | n/a | 3,920,145 (3,829,950) |
| Judge, DRC, unconnected | PASS, 0, 0 | PASS, 0, 0 | PASS, 0, 0 | PASS, 0, 0 |

What the runs show:

- **The 247-character rule.** Codex 0.177.3 defers every MCP tool: the model sees one namespace whose description is the server instructions cut to 247 characters plus "...". Run 2 put the autoroute hint after that cut and got 0 Kelvin calls and 8 pcbnew scripts. Run 3 has the same steer inside the cut and made 66 Kelvin calls and no pcbnew script. The first 247 characters of both instruction texts therefore say who places and routes, what never to do, and the two commands (`board.autoplace_offboard`, `board.autoroute`); a test pins that.
- **Codex approval.** Codex under `approval_policy=never` blocked `do` in run 1 ("MCP tool call requires approval, but approval policy is never"), so its `do` result was null. Measured with `codex exec` against the 0.2.0 server: default auto mode blocks `do`; `default_tools_approval_mode = "approve"` runs it; `"writes"` blocks it too; auto mode runs it when the tool carries `destructiveHint:false` and `openWorldHint:false` (through a rewriting proxy). 0.2.0 sent `do` with no annotations (destructive by default) and `open` and `render` destructive. 0.2.1 sends `open`, `do` and `render` with `destructiveHint:false`, `openWorldHint:false` (`open` also `idempotentHint:true`); only `search` is read-only. The harness config, `kelvin mcp --help`, README and the site's /mcp page also carry the `default_tools_approval_mode = "approve"` line for 0.2.0 and for users who want every call approved.
- **Cost moved the wrong way in run 3 because the call count doubled (34 -> 77), not because anything got longer.** Each call re-reads the whole context, so cost follows calls times context: calls rose 126 % and cached input 27 %. Over the 66 Kelvin calls the model sent 26 KB of code and got 107 KB of text back (`search` 41.7 KB over 16 calls, `do` 65.6 KB over 31) but 2.4 MB of base64 PNG over 19 `render` calls (131 KB each). By a rough estimate text replies carry about 14 % of the cached re-reads, the images about as much; cutting reply text by a third is worth about 5 % of cost, one avoided call is worth about 1.3 %. The lever is fewer calls, so the layout has to take fewer, larger steps: the DSL (one `do` for a whole placement, routing and pour list), the exact-argument lookups that avoid `search` calls (16 of the 66), and rank 1's intent-level placement. The render images are the attach-live lane's rank 6.
- **What run 3 still did by hand.** It placed with `board.place_footprints` (6 `do` calls), added 8 ground vias by hand, used `board.autoroute` in 4 `do` calls, and filled zones 5 times; it never called `board.autoplace_offboard`, `kelvin.build` or the DSL (not in 0.2.0). Its first searches asked for argument shapes (`board.place_footprints`, `board.add_zone`, `board.edit_zone`, `board.add_via`, `board.edit_footprint_fields`, `board.route`), which the DSL line and the compact lookup answer in one reply.
- **Not measured.** No Astra run exists for the real 0.2.1 surface (DSL, intent search, compact lookups, annotations): the Mac cannot build Kelvin and the PC cannot run the harness. The next paid run needs a Mac binary of this branch (`KELVIN_BIN=... tools/ax/attach-small/run.sh A`).

### Rank 7: the startup tax and the exact `search` replies

Bytes from `tools/ax/attach_text_cost.py` on the PC (seat-ax), both columns measured the same way on the same machine state: baseline = binary of `c9e26b319`, now = this branch (`4351c892`); tokens = bytes / 4. The pin in `xtask/checks/agent-text-hash.txt` (xtask counts 44 B less per tools/list than the harness): tools/list 3,424 B, instructions 1,206 B, ceilings 3,450 (main's is 3,800) and 4,700 (main's).

| Item | Baseline | Now | Change |
|---|---:|---:|---:|
| local instructions | 892 | 1,206 | +314 (the layout steer) |
| local tools/list | 3,824 | 3,468 | -356 |
| startup, local | 4,716 | 4,674 | -42 (-0.9 %) |
| attached instructions | 799 | 1,060 | +261 |
| attached tools/list | 3,565 | 3,280 | -285 |
| startup, attached | 4,364 | 4,340 | -24 (-0.6 %) |
| `do` tool entry | 1,760 | 1,551 | -209 (and it now carries the dsl) |
| `render` tool entry | 1,156 | 912 | -244 (and it now names `look:"text"`) |
| exact search: track props | 5,979 | 1,961 | -67 % |
| exact search: `board.edit_zone` | 4,955 | 1,390 | -72 % |
| exact search: `board.autoroute` | 9,065 | 1,283 | -86 % |
| exact search: `net_classes.set` | 2,341 | 667 | -72 % |
| `guide:design` | 6,230 | 5,721 | -8 % |
| `guide:settings` | 5,539 | 4,989 | -10 % |

Not reached: the plan's smaller startup text (tools/list near 2,700 B). The layout steer, the dsl and the annotations cost about what the cuts to the tool schemas and descriptions saved, so the startup text is 1 % smaller than before, not 40 % smaller. That is the right trade: a Codex agent sees only 250 characters of it until it loads a tool, and run 3 shows that the number of calls drives the cost, not these 4.7 KB. The exact-search replies did shrink by two thirds or more. An exact lookup of a wide command (an edit or query with more than 8 arguments or 700 characters of text) lists each argument by name and type and keeps `read`, `example`, `effect` and `call`; `prose: true` returns the old text, and an argument error still shows the old text. The `do` schema keeps `limit` and `wait` with their bounds (an existing contract test pins them); the other `do` arguments (`plan`, `plugin`, `preview`, `verify`, `accept`, `job`, `select` and so on) are named in the description and no longer in the schema. Kelvin's server never checked arguments against the schema (only `parse.rs` decides), so every call that worked still works; whether a client or model that reads only the schema still finds them is unmeasured (the Astra runs went through the 0.2.0 schema). To undo it, restore the properties that `git diff c9e26b319 -- crates/cli/src/surface.rs` removes from `do_schema`, and re-pin.

### Rank 8: the rule-approval, `net_classes` and deliver traps

- `net_classes.set` with `preserve: true` keeps the classes and patterns it leaves out; the Default error names `net_classes.merge` and `preserve`. `kelvin.setup({net_classes: {replace: true}})` adds Default itself and keeps the patterns when they are left out.
- `kelvin.board.pour` is an upsert: a layer that already has a zone of the net keeps it (given sizes are applied to it), only missing layers get new zones; the reply says `added` and `kept`.
- `deliver` with `layout: "auto"` (what `do` sends) writes flat into a folder that is absent, empty or holds a Kelvin flat package, and stamps a subfolder otherwise; `"stamped"` and `"auto"` are new accepted values and the refusal names `layout: "stamped"`.
- `rule_source` is no longer in `do` replies; `rule_id` is `rules-` plus 8 hex; a hint that an earlier reply offered is not offered again (twelve remembered per project).

### Rank 2: a board DSL in `do`

`do {dsl: "..."}` takes one statement per line (or after `;`), in mm: `class`, `width`, `ripup`, `route`, `pour`, `place`, `autoplace`, `stitch`, `check`, `track`, `via`, `zone`, `fill`, `lock`, `unlock`. `crates/ax/src/do_tool/dsl.rs` turns it into the same `kelvin.*` script that `code` takes, so it works in the local and the attached session with no app change, and a net name stays data (never script text). A mistake reads `do: dsl line N: <problem>. Use: <form>`. A layout that took Astra's 7,419 B `layout.js` (97 statements) is 4,059 B of DSL (loop forms not counted), and a whole pass is `autoplace`, `route all max=60`, `pour GND layers=F.Cu,B.Cu`, `stitch GND`, `check` in one call.

### Rank 5: partly

Done: compact lookups, no repeated hints, no `rule_source`. Not done: content-addressed state handles and a warm Agent Bar session (app code in `agentbar/` and `attach.rs`; the Mac cannot build it and the PC lane is busy). The measured run says the wins there are small: a `do` reply is about 600 B, of which the `verify` block is 340 B, and the text replies of a whole run carry about 14 % of the cached re-reads (a rough estimate).

### Compatibility notes (MCP, CLI and plugin contracts)

- New `do` argument `dsl`; `kelvin.board.pour` can now return `added` and `kept` and `zones[].layer` lists the layers of a reused zone; `deliver.layout` accepts `"stamped"` and `"auto"`; `net_classes.set` accepts `preserve`.
- Removed from `do` replies: `rule_source`. Changed: `rule_id` format.
- Exact `search` of a wide command gives the compact form unless `prose: true`.
- Tool annotations: `open`, `do` and `render` are `destructiveHint:false`, `openWorldHint:false` (`open` also `idempotentHint:true`); only `search` is read-only.
- No ported KiCad behaviour changed (everything is in Kelvin's agent surface), so no `docs/deviations.md` entry.

## Verification (PC seat-ax, debug profile; the head of this file's commit)

Last run, snapshot of the head after the second merge of main (`d5d5d221d`):

| Run | Result |
|---|---|
| `cargo xtask agent-text` | ok, hash `4351c892`, tools/list 3,424 B, instructions 1,206 B, no denied names |
| `cargo xtask file-size`, `dead-pub` | 0 problems each (run once by mistake of mine; they are read-only) |
| `kelvin-ax` lib (all) | 287 passed, 1 failed: `ax::ipc_docs::tests::contract_each_handled_kelvin_message_has_a_doc_with_the_fields_of_the_schema` (main's `KelvinOptimizeTracks` from the optimize lane has no IPC doc; no file of that test is in this branch's diff) |
| `kelvin-cli` (bin and every `tests/` target) | 141 passed in the bin, every integration target ok |
| `kelvin-plugins` lib (all) | 440 passed |
| `kelvin-engine` lib, `ax::`, `setup`, `net_classes` (earlier snapshot, same engine code) | 249 passed, 2 failed: `ax::tests::coverage::every_asked_check_runs_the_engine_and_a_violation_number_runs_none` and `...the_saved_check_sees_a_footprint_library_that_changed_beside_unchanged_design_files`, both in `crates/engine/src/ax/saved.rs` territory that attach-live's rank 4 commit (`3c93a97f3`, "unbuilt") changed; `git diff main HEAD` shows no change of mine in `saved.rs`, `ipc_docs.rs` or the tests of either |

Red/green (one changed line, test fails, line restored), every new test: the steer words and the 247-character window (instructions test), `dsl` error line number, net name as data, layout line compiles, compact lookup, route-intent order, intent score kept against the phrase guide (this was the real bug: a phrase score overwrote the intent score and `board.autoroute` came last), pour upsert, `replace` adds Default, `net_classes.set preserve`, automatic delivery layout, MCP annotations, `dsl_lines` (width, stitch, place and via, each by its own break). Two breaks first passed and were replaced by stronger ones (net name, width: `0.3` is a prefix of `0.300001`).

## Remaining

- Rank 5: content-addressed state handles and a warm Agent Bar session (app code).
- Rank 1: an intent-level placement op and a converge loop. `board.autoplace_offboard` is KiCad's grid placer ("a 1 mm grid of cells inside the board edges"), so Astra rightly places the switching loop by hand; a placer that respects a hot loop is new engine work, and a loop that places, routes, checks and repairs needs real boards to tune. The DSL's `autoplace`, `route`, `pour`, `stitch` and `check` are the call-count part of it.
- A paid Astra run on a Mac binary of this branch (the DSL and the intent search could not be on the proxy).
- The render images (19 calls, 2.4 MB of base64 in run 3) are rank 6, the attach-live lane's.
