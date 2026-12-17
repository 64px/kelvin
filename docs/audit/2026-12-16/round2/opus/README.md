# Round 2: an independent sweep on `first-checked`

Opus 5.5, 16 December 2026. A second sweep, after the first wave in [opus-journeys](../../opus-journeys/README.md), [neon-journeys](../../neon-journeys/README.md) and [sweeps](../../sweeps/README.md). The binary is `~/kelvin-build/tmp-tokens16/first-checked`, sha256 `f05cb5ad1419f66ffa9574c2a0a5af603943d19025ef984c2b43f87792add07a`, run from a pinned copy. Source references are to the shared v02 tree as I read it at 23:17 GMT, including uncommitted work by other sessions.

**Verdict.** On f05cb5ad the engine reaches a valid result in one or two calls for every family I tested except a mid-size route, and KiCad's own `kicad-cli` passes every board Kelvin built. The tokens that remain are in the number of model responses, not in reply bytes. Every response rereads a base of about 11,300 tokens. The largest one-call reply is 4,730 B. Three causes still add responses:

- Kelvin's own build makes boards that its own save gate holds (4 of 4 default designs).
- The hints on a held save never lead to a save (0 of 4 after three hinted calls each).
- Two failed builds report `persisted: true`.

My model uses measured call sizes and assumes no exploratory calls. On it, the eight pilot tasks come to 5.4% to 9.0% of KiCad's metered 3.81 M tokens, so the aggregate 1/4 target is within reach of the engine. Per family it is not. Simulation and fab check cannot reach 1/4 on this harness. KiCad already finishes them in two and six responses, and Kelvin's floor is two responses at a larger base.

## Target, invariant, floor

- **Target.** Total tokens, cache reads included, at most 1/4 of KiCad's in each of the seven families, with fewer responses and fewer repeated calls.
- **Invariant.** A result counts only when a check outside Kelvin passes it. For boards that check is KiCad 10.0.7 `kicad-cli pcb drc --schematic-parity --refill-zones --severity-all` and `sch erc --severity-all`, with the stock libraries and a private settings folder ([r2.py](r2.py) `kicad_check`). Simulation uses hand-computed values, review uses faults I injected, and fab check uses files I damaged.
- **Floor.** A task that needs one tool call needs two responses, and each response rereads the base. KiCad's arm base is 9,201 tokens, metered in [agent-paths-1215.md](../../../../progress/agent-paths-1215.md). Kelvin's was 11,965 metered on 15 December with 6,532 B of MCP text. Today the MCP text is 4,678 B, which gives about 11,347 tokens at 3 B per token.

## Method

Each script drives a real `kelvin mcp` (or `kelvin` shell) process from the pinned copy. Settings and HOME are isolated with `KELVIN_OFFLINE=1` ([harness.py](../../opus-journeys/harness.py) `isolated_env`). Demos are copied from `$HOME/kelvin-ref`, and the stock data comes from KiCad.app. The harness passes no `KELVIN_REF` to the child process; only tests and app scenes read it.

The scripts act as an agent that follows the tool contract and the `next` hints exactly as written. Every workload is new and mine:

- four small designs: an NE555 blinker, an RS-485 node, a dual op-amp and a USB LDO;
- two counterexample specs;
- a 14-pin library part, RC and RLC netlists, three injected review faults and two damaged fab files.

I used no paid prompts and no pilot or sealed samples.

Tokens are modelled as T = Σ over responses of (base + context so far + output), with 600 output tokens per response and 3 B per token. [tokens.json](evidence/tokens.json) also has the 2.5 and 4.0 B results. On the 15 December simulation pair the model lands 4.3% under Kelvin's metered total and 1.6% under KiCad's. The call sizes in that check are my assumptions, not values read from those transcripts. Read every token figure here as the cost of the shortest valid path, not as a meter reading.

## What the first sweep fixed

The wave-1 suite, unchanged ([findings.py](../../opus-journeys/findings.py), [wave1-recheck.json](evidence/wave1-recheck.json)): 11 of 13 friction checks no longer reproduce, and both controls pass. Two of the flips come from replies that now report a hazard, not from a change in behaviour.

| Check | On f05cb5ad |
|---|---|
| `rule_approval`, `stale_fill`, `label_identity`, `deliver_folder`, `default_wait`, `code_and_plan` | fixed |
| `hint_direction` | fixed for holds that are only `rules_changed`; other holds still get render and undo (finding 2) |
| `lookup_gaps` | half: symbol misses list candidates; rendering a created part by its symbol name still fails, but `lib.create` now returns the picture |
| `git_first_commit` | half: status no longer claims writes; a first commit without paths still fails, with an error that says to pass paths |
| `title_block` | reported, not changed: `board.set_title_block({revision})` still clears the title and now says so (`title: "SERIAL PIC PROGRAMMER" -> ""`); `do {setup: {title_block: {revision}}}` keeps it ([titleblock.json](evidence/titleblock.json)) |
| `undo_after_noop` | reported, not changed: the undo still removes 113 items, but the retry reply now says `changes: none` and "Undo would affect the earlier step" |
| `build_silk` | still reproduces: the guide's tidy with `refs: ["H1","H2"]` leaves `silk_overlap:3` |
| `level_split` | still reproduces: `kelvin.sim.run` needs level `all` at the default level `project`; the shell runs |
| `rails_build`, `review_one_call` | controls pass |

[sweeps/approval.py](../../sweeps/approval.py) passes its exact, stale and changed cases.

## Seven families on f05cb5ad

| Family | Workload | Calls | Outcome | Independent check | Largest reply |
|---|---|---:|---|---|---:|
| Design | 4 specs, guide defaults (pour with thermal reliefs) | 2 each | saved after one recovery call | KiCad DRC 0/0, unconnected 0, parity 0, ERC 0/0, all 4 | 4,730 B |
| Design | same specs, pour with `pad_connection: "full"` | 1 without holes, 2 with | saved | same, all 4 | 3,952 B |
| Route | `ecc83` with 59 segments stripped, 14 connections | 1 | 14/14, saved | 0 errors, unconnected 0; the demo's own 2 silk warnings and parity 6 | 1,086 B |
| Route | `interf_u` stripped of 731 segments and 84 vias, 162 connections | 2 | 134/162, held `route_stopped` | not valid | 4,527 B |
| Review | `interf_u` with an open net, a 0.15 mm via drill, two overlapping resistors | 1 | 3/3 found, parts named | KiCad reports the same rules and 3 unconnected | 4,531 B |
| Setup | `stickhub`: JLC 4-layer stackup, Power class, minimum track, title block | 1 | saved, `approval: exact_setup` | 0/0 | 1,190 B |
| Fab check | `opamp2` built, saved and delivered in one call; then a PTH drill hit moved 1 mm and `F_Mask` deleted | 1 + 1 + 1 | clean set passes (exit 0), both faults named (exit 5) | the damage is mine | 1,127 B |
| Simulation | RC low pass, series RLC, `sallen_key` | 1 each | f_c 1,025.97 Hz against 1,026.14 computed; RLC centre 5,032.8 Hz against 5,032.9 | hand-computed | 260 B |
| Library | SN74HC14PW: TSSOP-14 at 0.65 mm, symbol, footprint and picture | 1 | 14 pins, 14 pads, no mismatch | `kicad-cli` exports both | 1,652 B + 1,303 image tokens |

## Where the tokens are now

In every one-call session the base is 85% to 91% of the total: three responses at 11,347 tokens in a 40,164-token setup session, or two in a 24,991-token one. The setup reply, 1,190 B, is about 1%. Even in a held design session the replies are about 5%. One more response costs more than every reply byte in the session, so further reply compression has little left to gain. The levers are the number of responses and the size of the base.

| Family | KiCad metered (responses) | Kelvin metered, older builds | f05cb5ad modelled, with a guide read / without | After fixes 1 to 3 / plus fix 4 | 1/4 |
|---|---|---|---|---|---|
| Design | 1,739,215 (24) | 4,184,725 (51) | 57.2K to 58.8K (3.3% to 3.4%) / 40.4K to 42.1K | 40.7K to 41.3K / 25.5K to 26.2K (1.5%) | met |
| Route | 503,314 (12) | 511,147 (15) | `ecc83` 41.2K (8.2%) / 26.0K (5.2%) | same | met on the small board; `interf_u` has no valid result |
| Review | 1,129,938 (24) | 402,966 (14) | 41.2K (3.6%) / 26.0K (2.3%) | same | met |
| Setup | 128,908 (5) | 206,797 (8) | 40.2K (31.2%) / 25.0K (19.4%) | same | only without the guide read |
| Fab check | 77,204 (6) | 96,595 (6) | 40.1K (51.9%) / 24.9K (32.2%) | same | not met |
| Simulation | 21,579 (2) | 27,330 (2) | 39.8K (184%) / 24.6K (114%) | same | not met |
| Library | 101,135 (5) | 115,198 (6) | 41.7K (41.3%) / 26.6K (26.3%) | same | not met; 25.0% without the picture |
| Eight pilot tasks | 3,812,811 | 5,615,157 (147%) | 342.6K (9.0%) / 219.6K (5.8%) | 325.4K (8.5%) / 204.0K (5.4%) | met |

The eight tasks are the two setup sessions (15 and 16 December, 111,518 and 128,908 for KiCad) and one session of each other family. A model that follows the hints on a held design instead of the forced path spends 75.6K to 78.1K and still has no save after three hinted calls.

My workloads are not the pilot tasks: my designs have 5 to 9 parts, fewer than the pilot's field logger. The ratios bound what the engine needs; they do not replace the paired run. The distance between the metered 147% and the modelled 5% to 9% is the model's own path: exploration, guide reads, renders and repeated checks. On older builds the field logger took 51 responses; the same family takes 3 or 4 here. Fixes 2 and 4 work on that path.

## Fixes, ranked by responses and decisions removed

### 1. Kelvin's own steps must produce a board that its save gate accepts

**Observed.** Four of four default builds were held on the first save ([design.json](evidence/design.json)):

- `starved_thermal` from finish's own pour, 4 of 4. On `opamp2` the spot is "Thermal relief connection to zone incomplete (layer B.Cu; 4 spokes connected to isolated island)" at J1.6.
- `rules_changed` from the build's own mounting holes, 3 of 4: "H1 carries check settings that its library footprint does not".
- With a zone-level `pad_connection: "full"`, the thermal hold disappears on all four and KiCad still reports 0/0. `opamp2`, which has no holes, then saves in one call.
- An incremental `kelvin.build` on a saved design adds a second PWR_FLAG to each rail, so `#FLG01` and `#FLG02` become four flags. That makes 2 ERC errors, "Pins of type Power output and Power output are connected", and holds the save ([change.json](evidence/change.json)).

**Cause.**

- The pour helper (`pour`, `crates/plugins/src/prelude.js:503-538`, called by finish at `crates/plugins/src/build.js:939`) checks that the fill converged. It never runs the zone rules that the gate runs.
- The hole step sets `board_only: true` on the stock MountingHole footprint (`build.js:799`). That footprint carries only `exclude_from_pos_files exclude_from_bom`. `crates/engine/src/core/rule_state.rs:301` counts `FP_BOARD_ONLY` as a check setting, so `rule_state.rs:211` reports the new part.
- f05cb5ad embeds the old `unflagged` test, which looks only at the spec's pins (checked with `grep -c` on the binary). The uncommitted source at `build.js:543-554` now adds the `power_out` pins of existing `#` symbols to `drivers`. I could not build it; [change.py](change.py) is its acceptance test.

**Fix.**

- Finish checks its own pour with the gate's zone rules and repairs it before it returns. The repair stays at zone level: the zone's `pad_connection`, its spoke width, or a stitching via to the island. A pad-level override would only trade this hold for `rules_changed`, because `rule_state.rs:312` counts a pad's zone connection as a check setting. Finish reports the repair under `done.pour`.
- Holes are placed as `Mechanical:MountingHole` symbols with the MountingHole footprint, as KiCad users place them. The stock symbol is `in_bom no, on_board yes`, so parity holds without `board_only` and the footprint keeps its library settings. The gate needs no exception.

**Accept when** [design.py](design.py) saves the guide variant on its first call for all four specs (today none) and KiCad still reports 0/0, unconnected 0, parity 0 and ERC 0/0 on each (control). [change.py](change.py) must save on its first call with `#FLG01` and `#FLG02` only and ERC 0 (today it is held with 2 errors). The fix removes one response and one five-way decision per design; modelled, `blink555` goes from 58.3K to 41.1K.

### 2. A hold's first hint must be the call that clears it

**Observed.** [hints.py](hints.py) runs the first `next` call of each held build exactly as written and then saves again ([hints.json](evidence/hints.json)). Every first hint, 4 of 4, was `render {violation: 1}`, an 800×800 PNG of about 854 image tokens. The save after it was held with the same holds, and after three rounds none of the four had saved. On [change.py](change.py) the hints were a schematic render and `do {undo: "undo"}`; the undo would take back the whole incremental build ("2 documents, 137 items").

**Cause.** `next_hints` (`crates/ax/src/do_tool/feedback.rs:41-72`) builds the same list for every rule: render the first violation, check around the part, undo. It ignores the rule name and which call made the item, though the reply carries both, along with the `rule_id` for `rules_changed`.

**Fix.** Choose the hint by rule and by origin:

- For an error that the current call's own helper made (pour, holes, flags), the hint is the repairing call.
- For `rules_changed` on rows the build declared, the hint is the save with `expected_rules` set to the offered `rule_id`. The gate already offers that id, in prose, not as `next`.
- Render only when no remedy is known. Offer undo only when the call holds a single change.

With fix 1 these holds stop on the default path, and fix 2 covers boards the agent changed by hand.

**Accept when** each held build in [hints.py](hints.py) saves after its first hinted call, 4 of 4 (today 0 of 4 after three). Modelled, the hinted design path falls from 77.3K with no save to at most 58.3K with one.

### 3. `persisted` must describe the change that was asked for

**Observed.** Two counterexample specs ([design.json](evidence/design.json), runs `rs485_badfp` and `blink555_tight`):

- `rs485` with a stale footprint name, `TerminalBlock:TerminalBlock_bornier-3_P5.08mm`: `result.error: spec`, "library "TerminalBlock" has no item …", no near names, and `persisted: true`.
- `blink555` on an 18×14 mm board: finish returns `applied: false` and "did not fit: U1", with `changes: none` and `persisted: true`.

The MCP instructions say "Only persisted:true means saved". An agent that follows them reports a saved design for a build that never ran.

**Cause.** `crates/ax/src/do_tool.rs:528` sets `persisted` from `save_ok` alone, and the save writes the files whatever the build returned. Footprint misses list no candidates because `closest` (`crates/engine/src/ax/library.rs:551-553`) searches with the whole bad id, which matches nothing. A symbol miss in the same call does list candidates (MAX485 gives `Interface_UART:MAX485E`).

**Fix.** When a call's build returns `result.error` or `applied: false`, reply `persisted: false` with a hold such as `no: build_failed` that names the part. `deliver` already reports `skipped` when the save is refused. For footprint misses, `closest` falls back to the library name plus the pin count and pitch parsed from the bad id.

**Accept when** both counterexamples report that nothing persisted and name the failed part (today neither does), while the eight valid builds still report `persisted: true` (control). The `rs485_badfp` reply must list at least one 3-pin, 5.0 or 5.08 mm terminal block from the stock library, so that no lookup call is needed.

### 4. Shrink the per-response base and make the guide read unnecessary

**Observed.** Every response rereads 890 B of instructions and four tool schemas of 3,788 B: `do` 1,757, `render` 1,153, `open` 448 and `search` 418 ([startup.json](evidence/startup.json)). The modelled base is 2,146 tokens above KiCad's. That difference, counted over the two responses of a session, is larger than the whole simulation gap (24.6K against 21.6K).

A guide read is a whole response, about 15,200 tokens on every one-call family (setup: 40,164 with it, 24,991 without). Both arms are told "Your tool guide is installed as a project skill." (`xtask/src/bench_agent/arms/mod.rs:114`). The instructions already give the one-call forms for setup, review, fab check, simulation (shell) and build finish. Routing is missing from them. The argument shapes for `kelvin.build` and `kelvin.lib.create` are in neither the instructions nor SKILL.md (3,000 B); they sit in topic files that cost another response.

**Fix.**

- Serve one MCP tool. `do` already takes `code`, `setup`, `plan` and `path`, so it can take `render` and `search` as well. That removes 1,300 to 2,000 B, about 430 to 670 tokens, from every response.
- Add the route form and compact argument shapes for `build` and `lib.create` to the instructions: about 700 B, against at least 11,000 tokens for each guide read it avoids.

**Accept when**, in the paired run, the first response is at most KiCad's 9,201 tokens plus 1,000, the setup, library, fab check, simulation and review sessions read no guide files, and every result still passes the oracle. Modelled: setup falls from 31.2% to 19.4%, library from 41.3% to 26.3%, fab check from 51.9% to 32.2%.

### 5. Mid-size routing spends its whole budget on the first pass

**Observed** on `interf_u` stripped to 162 connections ([route2-interf_u.json](evidence/route2-interf_u.json), [families.json](evidence/families.json)):

- Call 1, the guide form (`limit: 290, max_seconds: 240, retry: true`): 284 s, 132 of 162 routed, `stopped: time_limit`, and no retry block. The reply was held `route_stopped`. Its hints were a render of violation 2 and a check around U1, and `open_by.next` offered `{max_seconds: 240, retry: true}`, the call just made.
- Call 2, on the 31 open nets with `plane_cost: false, shove: true`: 247.5 s, 2 more routed, 28 failed (13 `plane_split`, 9 `blocked_channel`, 5 `unknown`, 1 `via_too_large`) and 32 opens.

**Cause.**

- `crates/engine/src/core/pcb_route_auto_job/ladder.rs:204` returns before the ladder when the first pass stopped. A budget the first pass uses up leaves the ladder nothing.
- PlaneSplit is an acceptance check on every candidate route (`crates/engine/src/core/pcb_route_verify.rs:710`), not a cost. `plane_cost: false` changes only the cost, so it cannot recover these nets.

**Proposal**, untested because it needs a build:

- Keep a share of `max_seconds` for the ladder, so that one call returns the ladder's result.
- Measure the refusals before changing the check. Route the refused nets with the check off, refill, and count GND pads that lose their connection in KiCad's report. If the count is 0 for most of them, the check should judge the refilled zone instead of the cut.

KiCad has no autorouter, and its route session cost 503,314 tokens over 12 responses, so a finished autoroute saves more here than in any other family. During both calls the MacBook ran at a load average of about 11 on 14 cores, because other sessions were building, so these times are pessimistic.

## Smaller findings

- An early draft of my change script passed `text` to `symbol.set_fields`, following "each edit names a reference, field and text value" in `kelvin-settings.md`. The key is `value`.
- The `lib.create` reply repeats each absolute path twice.
- After a successful build, f05cb5ad still offers `render {view: "board"}` and `do {save: true}` as `next` ([receipts.json](evidence/receipts.json)). The current `build.js` no longer does.
- `kelvin.sim.run` from MCP code is refused at the default level, so simulation goes through the shell, as the instructions say.

## Not tested here

- Python and the IPC API: `kipy` is not installed, and there is no network to install it.
- The attached app: no GUI.
- The separate search update, which is still in flight.
- Model behaviour: there were no paid runs, so every token figure is modelled from measured call sizes.
- Windows timings and the 16 December transcripts, which are on the PC.
- The oracle is KiCad 10.0.7 on this Mac, not 10.0.8.

## Reproduce

```sh
cd docs/audit/2026-12-16/round2/opus
SCRATCH=<an empty scratch folder>
cp ~/kelvin-build/tmp-tokens16/first-checked "$SCRATCH/kelvin-f05"
shasum -a 256 "$SCRATCH/kelvin-f05"     # f05cb5ad1419f66f…
sh run.sh "$SCRATCH/kelvin-f05" "$SCRATCH/r2-run"
```

[run.sh](run.sh) runs every script in order with isolated settings and writes compact evidence to `$SCRATCH/r2-run/evidence`. It takes about half an hour, most of it in the two `interf_u` routes. It needs `~/kelvin-ref/kicad/demos` (or `JOURNEY_DEMOS`), `/Applications/KiCad/KiCad.app` (or `JOURNEY_STOCK`), and `~/kelvin-build/kicad-install/bin/kicad-cli` (or `R2_KICAD_CLI`) for the oracle. Each script also runs alone as `python3 -I -B <script> KELVIN OUT_DIR`.

| Script | Shows | Evidence |
|---|---|---|
| [design.py](design.py) | four designs in both pour variants, two counterexamples, KiCad oracle | [design.json](evidence/design.json) |
| [hints.py](hints.py) | following the first hint of each held build | [hints.json](evidence/hints.json) |
| [change.py](change.py) | an incremental build on a saved design; PWR_FLAG count and ERC | [change.json](evidence/change.json) |
| [families.py](families.py) | review, fab check, simulation, library, setup, route | [families.json](evidence/families.json) |
| [route2.py](route2.py) | `interf_u` route and the follow-up with the ladder's options | [route2-interf_u.json](evidence/route2-interf_u.json) |
| [receipts.py](receipts.py) | reply size and hints after successful calls | [receipts.json](evidence/receipts.json) |
| [titleblock.py](titleblock.py) | the two title-block routes | [titleblock.json](evidence/titleblock.json) |
| [startup.py](startup.py) | MCP instructions and tool schema bytes | [startup.json](evidence/startup.json) |
| [tokens.py](tokens.py) | session model and floors from the files above | [tokens.json](evidence/tokens.json) |
| [compact.py](compact.py) | copies run output into `evidence/`, long replies cut at 1,800 characters, scratch paths as `$RUN` | |

[r2.py](r2.py) holds the shared helpers, the KiCad oracle and the token model.

## Against the bar

1. **Baseline and result.** The metered baseline, on older builds, was 5,615,157 tokens against KiCad's 3,812,811 over eight tasks (147%). On f05cb5ad the shortest valid paths model at 342.6K with a guide read per session (9.0%) and 219.6K without (5.8%). After fixes 1 to 4 they model at 204.0K (5.4%). The aggregate target of 953,203 is met with 2.8 to 4.7 times room. Per family it is met for design, review, the small-board route and setup (setup only without a guide read). It is not met for library (26.3%), fab check (32.2%) or simulation (114%).
2. **Invariant and outside proof.** KiCad's `kicad-cli` passes every board Kelvin built or changed: 8 of 8 designs at 0 errors, 0 warnings, 0 unconnected, parity 0 and ERC 0/0; setup at 0/0; the `ecc83` route at 0 errors and 0 unconnected. Review names all three injected faults, and KiCad reports the same rules. Fab check names both damaged files. The simulated cut-off is within 0.02% of the computed value. The library part loads in `kicad-cli`. Two counterexamples fail the reporting side of the invariant (`persisted: true` with no build), and fix 3 targets them.
3. **Floor.** A session with one tool call takes two responses, each at the base. KiCad's simulation session already takes two. Even with Kelvin's base cut to KiCad's 9,201, a simulation session models at 20,289 tokens, 94% of KiCad's metered 21,579. Reaching 1/4 would need a base under about 1,750 tokens, below the harness's own system prompt and tool list. The same arithmetic puts fab check at about 27% at best. Library reaches 1/4 only without a guide read, and then only with the base cut to KiCad's (22.0%) or the picture left out (25.0%). Mid-size routing is unproven: `interf_u` routed 134 of 162 connections in two calls, and finishing it needs the experiment in fix 5.
