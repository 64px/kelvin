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

Text change (commit `6fe796619`): the MCP instructions now open with "Kelvin lays out, places, routes, checks and delivers KiCad boards ... Scripting pcbnew or editing .kicad_pcb files skips its DRC, ERC and parity checks", name `kelvin.build`, `board.autoplace_offboard` (parts parked off the outline), `board.autoroute`, `kelvin.inspect`, `save:true` and `deliver:{folder:"fab"}`, and end with "Stop when the checks pass". The `do` tool description starts with the same steer. The Agent Bar brief (`crates/ax/src/attach.rs`) names the same commands. Instructions grew from 892 B to 1,266 B (local); the tools/list shrank in the same change (numbers below), so the always-on text is smaller overall.

Test: `the_instructions_send_a_cold_agent_to_kelvin_for_layout_and_away_from_pcbnew` (crates/ax, do_tool) and the `do` description check in `every_name_in_the_always_on_text_exists` (crates/cli). Harness: `tools/ax/attach-small/analyze.py` now counts Kelvin MCP and CLI calls and prints `KELVIN AUDIT FAIL: zero Kelvin calls` (exit 3) for run A when there are none; checked against the baseline transcript (34 commands, 0 matches, so it fails as it should) and against the new run (ok). `harness.py` takes `KELVIN_BIN` (a binary other than the installed one); `tools/ax/attach-small/text_proxy.py` + `kelvin-text-proxy` run the installed `kelvin mcp` with the instructions and `do` description of this checkout, so the new text could be measured on the Mac without a Mac build (the PC builds Windows binaries only).

One Astra run, `tools/ax/attach-small/run.sh A` with `KELVIN_BIN=.../kelvin-text-proxy` (Kelvin 0.2.0 tools, new text), buck kit, gpt-6.3-astra high:

| | baseline A (old text) | A with the new text | B plain KiCad |
|---|---:|---:|---:|
| Kelvin MCP calls | 0 | 9 (8 `search`, 1 `do`) | n/a |
| `kelvin` CLI calls | 0 | 7 (`kelvin do ... layout.js`) | n/a |
| pcbnew scripts | 17 | 0 | 20 |
| Wall time | 510 s | 425 s (-17 %) | 507 s |
| Cost at list price | $2.69 | $2.65 (-1.5 %) | $2.79 |
| Output tokens | 20,094 | 15,881 (-21 %) | 19,547 |
| Input tokens (cached) | 3,105,980 (3,020,843) | 3,406,994 (3,321,077) | 3,277,421 |
| Judge, DRC, unconnected | PASS, 0, 0 | PASS, 0, 0 | PASS, 0, 0 |

Verdict: the steer works for the choice of tool (0 -> 16 Kelvin calls, no pcbnew, no own router) and the run is faster, but the cost barely moves. Astra still placed every part with `board.place_footprints` at coordinates it computed, drew the copper with `board.add_track` and `board.add_via` at coordinates (8 and 16 calls, wrapped in one `layout.js`), and never called `board.autoroute`, `board.autoplace_offboard` or `kelvin.build`; its first messages say it wants to control the switching loop and the gate traces. The cost is then model time on coordinates, which is rank 2's target: the DSL (below) has `place`, `track` and `via` lines so the same hand layout is one short line per item instead of a script, and `route`/`pour` for the rest.

## Remaining

- Rank 5: content-addressed state handles and a warm Agent Bar session (needs app code in `agentbar/`, `attach.rs`).
- Ranks 2 and 1 (board DSL, intent-level layout, converge loop).
