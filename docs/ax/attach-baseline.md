# Attach baseline: Codex gpt-6.3-astra on `buck/start`, Kelvin vs plain KiCad (2026-12-18)

Two runs, one after the other, n = 1 each. Harness: `~/kelvin-bench/small/run.sh <A|B>` (re-runs with one command; the old folder is kept as `<A|B>.old-<timestamp>`). Raw data per run in `~/kelvin-bench/small/<A|B>/`: `transcript.jsonl`, `times.tsv` (seconds since start for each transcript line), `samples.csv` (1 Hz process-tree samples), `time.txt` (`/usr/bin/time -l`), `summary.json`, `judge.txt`, `slow_steps.txt`, `work/` (the final board).

## Verdict

**Run A (Kelvin registered) never called Kelvin.** 0 MCP calls, 0 `kelvin` CLI calls, across 34 shell calls and 8 messages. It hand-placed and hand-routed with a pcbnew script, exactly like run B. The two runs match in time, cost and tokens within 2 to 4 percent, which reproduces the user's report. Nothing in this baseline measures Kelvin's tools; it measures the cost of not using them.

Also: this task is already cheap for plain KiCad. B took 8.4 min and $2.79, against the repository's best published `buck` runs of 7.7 min / $2.39 (Cathode Pro) and 65.8 min / $21.17 (Fable 5.2, plain KiCad). To win on `buck`, Kelvin has to beat about 7 min and $2.4. A 25-part board may be too small to show a Kelvin gain at all; `iox32` or `nvme` are better targets for the next number.

## A vs B

| | **A: Kelvin MCP registered** | **B: plain KiCad** |
|---|---:|---:|
| Model / effort | gpt-6.3-astra, high | gpt-6.3-astra, high |
| Wall time | 510.3 s (8.5 min) | 506.9 s (8.4 min) |
| Hit the 20 min cap | no | no |
| Finished | yes, `REPORT.md` written | yes, `REPORT.md` written |
| Judge (`referee.py --finished`) | PASS | PASS |
| Same-rules DRC | 0 violations + 0 unconnected | 0 violations + 0 unconnected |
| Parts placed in outline | 25 / 25 (start: 2 / 25) | 25 / 25 |
| Connections routed | 58 / 58 open at start, 0 left | 58 / 58, 0 left |
| Copper | 83 tracks, 96 vias, 10 zones | 95 tracks, 129 vias, 9 zones |
| Input tokens (total / cached / uncached) | 3,105,980 / 3,020,843 / 85,137 | 3,277,421 / 3,185,394 / 92,027 |
| Output tokens (of which reasoning) | 20,094 (7,304) | 19,547 (8,425) |
| Cost at list price ($8 / $0.40 / $40 per M) | **$2.69** | **$2.79** |
| Peak RSS, whole tree (sum of `ps` rss, 1 Hz) | 495 MB (7 procs) | 418 MB (7 procs) |
| Largest single process RSS (`time -l`) | 308 MB | 233 MB |
| CPU seconds, whole tree (`time -l` user + sys) | 21.5 s (sampled sum 18.2 s) | 15.2 s (sampled sum 13.8 s) |
| Kelvin MCP calls | **0** (4 tools offered: `open`, `do`, `render`, `search`) | n/a |
| `kelvin` CLI calls | 0 | n/a |
| Shell calls | 34 | 53 |
| Shell calls that run pcbnew scripts (any form) | 19 | 20 |
| of those, calls that write board geometry (strict regex) | 8 (lines 29, 33, 37, 44, 55, 68, 72, 75) | 6 (lines 55, 57, 59, 65, 67, 108) |
| Own router written | no autorouter; yes, a hand-coded coordinate script: `build.py`, 106 lines, about 80 literal trace tuples (line 33) | same: `layout.py` 60 lines + `signals` 54 + `planes` 18 (lines 57, 67, 70) |

Cost note: `input_tokens` from Codex includes the cached part, so uncached = input - cached. `output_tokens` includes reasoning.

How to read the resource rows:
- Memory and CPU are the same size on both sides because the tree is Codex (a Node/Rust CLI at about 200 MB), KiCad's Python and `kicad-cli`. The sampled sum counts shared pages more than once, so treat it as an upper bound.
- The A minus B gap (77 MB, 6 CPU s) is not Kelvin. An idle `kelvin mcp` measured separately is 10.6 MB RSS and 0.01 s CPU after `initialize` and `tools/list`. The gap is run-to-run noise in what the agent happened to run.
- `time -l` CPU only counts descendants that the parent waited for. Both runs have the same blind spot.

## Where the time and tokens went in run A

94 % of wall time was model generation, not tools: 479 s of 510 s. All 34 commands together ran 30 s. A faster tool does not help; fewer and shorter model turns do. Line numbers below are lines of `A/transcript.jsonl`; `t=` is seconds since start (`A/times.tsv`).

1. **Kelvin was never tried (100 % of the run).** Kelvin is named in the task prompt (line 5, the `cat TASK.md` output) and its four tools were visible. At line 17 (t=36 s) the agent writes a `.layout/python` wrapper around KiCad's pcbnew and commits to hand-written scripts at line 18. Kelvin's MCP `instructions` (892 chars) and tool descriptions never say to place or route with Kelvin's own commands, never name `board.autoroute`, and never say not to script pcbnew. The agent had no reason to prefer an unfamiliar tool whose first sentence is about opening a project. This is the plan's section 5.3 failure, now measured.
2. **Placement and routing synthesized by hand: 161 s (32 % of wall), lines 22 to 33, t=48 to 209 s.** The model reasons out coordinates for 23 parts (t=77 to 124 s, line 27) and then emits 106 lines of literal `trace(net, width, (x,y), ...)` tuples in one 5,965-char command (line 33), after a 75 s generation gap (the longest in the run). A placer and router on the Kelvin side replaces all of this with one call.
3. **Polish after the board already passed: 190 s (38 % of wall) and 13 of 34 commands, lines 53 to 77, t=316 to 506 s.** The agent says the board passes the referee, parity and same-rules DRC at line 51 (t=316 s), then adds ground vias, parallel output copper, silkscreen labels, pin-one dots and renders (`silk.py` at line 66, a render at line 59, text rotation at lines 63 and 73). TASK.md asks for none of it. Because each call re-sends the whole context, these 13 calls carry an estimated 45 to 60 % of the input tokens (estimate: calls 22 to 34 of 34 on a context that grows every call). No Kelvin change fixes this directly; a finish rule in the tool text ("stop when the checks pass") would.
4. **Rebuild-from-script edit loop: 86 s, lines 35 to 50, t=209 to 295 s, plus the later `sed` passes at lines 42, 57, 70, 72.** The first check (line 37 output, about 20 KB of report) found 3 courtyard overlaps and several routing conflicts (line 38). Every fix is a `sed` on coordinates inside `build.py`, then a full rebuild of the board from `init.kicad_pcb`. A move-and-reroute command in the tool would turn this into one call per fix.
5. **pcbnew's save clobbered the project rules, and the agent had to find and repair it: 38 s, lines 37 and 40, t=209 to 247 s.** `SaveBoard` rewrote `buck.kicad_pro` with default rules (`min_clearance` 0.15 became 0.0, line 37 diff). The agent diffed against `judge/test_rules.json` and rewrote the file by hand (line 40), then kept a backup copy for the rest of the run. (Whether Kelvin's checked save leaves the project rules alone was not tested here.)

Runner-up: reading the judge source and large files into context early (lines 7, 9, 11 print 11.8 + 14.1 + 24.5 KB; the judge source is read again at lines 22 and 61). Tool output totalled 130 KB (about 33 k tokens) over the run and is re-sent on every later call, at cached price. B shows the same pattern (135 KB), so it is common to both.

## What B did differently (for the follow-up)

Same method: a pcbnew script with literal coordinates (`layout.py`, line 57), then `sed` edits (lines 74, 76, 99, 106). B ran 53 shell calls to A's 34, 15 of them `date -u` clock checks (lines 25 to 52, 80 to 103), and still finished in the same time. Its own `show` and `signals` helper scripts are small. B also had no router; it drew tracks by coordinate.

## Method notes and limits

- Sandbox: Codex `workspace-write`, no network, approval `never`, in `work/`; the per-run `kicad-home/` is writable. `KICAD_CONFIG_HOME` and `KICAD_CACHE_HOME` point into the run folder for the agent, the judge and the `kelvin mcp` server. `CODEX_HOME` holds `auth.json` and a minimal `config.toml` only (plus the `kelvin` MCP server in A). The user's KiCad and Codex settings were not touched.
- Prompt for both runs: "Read TASK.md in this folder and do the task it describes. Nobody will answer questions: decide for yourself and stop when the board is finished." TASK.md differs from the repo's only in the KiCad version (10.0.5 to 10.0.7, the installed one; all paths were already right on this machine) and, in A, one bullet saying Kelvin 0.2.0 is available as MCP tools and as the `kelvin` CLI, with `kicad-cli` for checking. No bullet tells the agent to prefer Kelvin; that is the thing to change and re-measure.
- One run per side. Run-to-run spread is unknown; 2 to 4 percent differences here are noise.
- Token and time per step: Codex reports usage only at the end of the turn, so per-step token numbers are estimates from call counts and output sizes. Wall time per step is exact (`times.tsv`).
- "Geometry write" is a regex over the command and over the script files it names: pcbnew plus `SaveBoard`, `PCB_TRACK`, `PCB_VIA`, `ZONE(`, `.Add(`, `SetPosition`, or `sed -i` on a `.kicad_pcb`. The 19 / 20 counts include re-runs of the build scripts. The agent deleted its scratch folder at the end of A, so scripts are read from the heredocs in the transcript.
- The user's own `kicad-cli` on PATH is `/opt/homebrew/bin/kicad-cli`, a symlink to the `/Applications` one.

## Follow-up runs (2026-12-18), same kit and model

| Run | Task change | Time | Cost | Input / output tokens | Peak RSS | CPU s | Kelvin calls | Judge |
|---|---|---:|---:|---|---:|---:|---:|---|
| B | plain KiCad | 507 s | $2.79 | 3.28M / 19.5k | 418 MB | 15.2 | n/a | pass |
| C (blocked) | "use the Kelvin MCP tools" | 522 s | $2.99 | 3.96M / 19.2k | 442 MB | 20.1 | 10 (edits refused by Codex) | pass |
| C | same, Kelvin tools pre-approved in Codex | 455 s | $2.50 | 3.17M / 17.3k | 540 MB | 18.6 | 52 | pass |
| D | C + "Kelvin places and routes for you: autoroute, don't type tracks" | 346 s | $2.45 | 3.34M / 12.8k | 422 MB | 25.6 | 62 | pass |

- Codex in `approval_policy = "never"` refuses every Kelvin tool that is not read-only. The blocked C run wrote its own stdio client to reach `kelvin mcp`. Fix: `default_tools_approval_mode = "approve"` under `[mcp_servers.kelvin]` (the harness sets it).
- Unblocked C still typed every track and via; `search` for "place; route" answered "no exact match" and pointed at `board.add_track`.
- D placed by hand, routed the gate drives by hand, then used `board.autoroute`, pours and `board.stitch_vias`: 32 % faster than plain KiCad, 35 % fewer output tokens, but only 12 % cheaper, because cost is cached input re-read every turn (3.3M tokens for ~60 turns).
