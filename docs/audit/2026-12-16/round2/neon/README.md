# Independent Round-2 Audit: Path to 1/4 KiCad Total Tokens

**Reviewer:** Gemini 4 Neon (independent second sweep)
**Binary audited:** `/Users/hridyaagrawal/kelvin-build/tmp-tokens16/first-checked` (SHA-256 `f05cb5ad1419f66ffa9574c2a0a5af603943d19025ef984c2b43f87792add07a`, compiled 2026-12-16 22:30:59)
**Source tree inspected:** shared uncommitted `v02` working tree at `/Users/hridyaagrawal/Honey/kelvin` (HEAD `12f238116`). Where shared `v02` received post-`22:30:59` edits not yet compiled into `first-checked`, this report states both the measured `first-checked` behavior and the current `v02` source state.
**Proof artifacts (rerunnable offline):**
- [probe.py](/Users/hridyaagrawal/Honey/kelvin/docs/audit/2026-12-16/round2/neon/probe.py)
- [findings.json](/Users/hridyaagrawal/Honey/kelvin/docs/audit/2026-12-16/round2/neon/findings.json) (`9/9` findings reproduced, `8/8` negative controls passed)
- [measurements.json](/Users/hridyaagrawal/Honey/kelvin/docs/audit/2026-12-16/round2/neon/measurements.json)

---

## 1. Executive Verdict and the 1/4-KiCad Token Math

**Verdict.** `first-checked` (`f05cb5ad`) closed most Round-1 Opus journey blockers (12 of 14 verified fixed) and several Round-1 Neon blockers (`" git"` ranking, `job.run` + `save` composition, schematic `look`, `fab.check` subfolder resolution, `SW_Push` candidates, `kelvin sch sim --brief`). It still misses the **<= 25% of KiCad total tokens including cache** target by **~1.7x** (projected **~1.04M tokens = 0.42x KiCad** on the 4-task pilot workload, down from Round-1 Kelvin's **5.02M = 2.03x KiCad**, against KiCad's **2.47M**).

Hitting **<= 618,143 total tokens (0.25x KiCad)** at equal or better correctness is mathematically impossible through payload trimming alone. In the 16 December pilot ([token-results.md:9-17](/Users/hridyaagrawal/Honey/kelvin/docs/audit/2026-12-16/token-results.md:9-17)), cache reads were **94.6% of Kelvin's tokens** (`4,746,134 / 5,017,867`, ~59.3k cached tokens per response across 80 responses) and **88.5% of KiCad's** (`2,187,839 / 2,472,572`, ~47.6k per response across 46 responses). Every extra model response rereads the entire conversation prefix:

$$\text{Total tokens} \approx \sum_{t=1}^{T} \left(C_{\text{base}} + \sum_{k=1}^{t-1} \Delta_k\right) + \sum_{t=1}^{T} O_t$$

To beat `<= 618k` total tokens across the 4-task benchmark (average `<= 155k` per task), Kelvin must drive:
1. **Total model responses $T$ from 80 (Round 1) / ~29 (`first-checked`) down to 9-12 across 4 tasks** (1-3 turns per routine task; <= 5 turns for full board design + route + pour + verify + deliver).
2. **Zero context-poisoning events:** no accidental reads of `kelvin-operations.d.ts` (687 KB), no unrequested PNGs on part creation, no parallel-tool `-32000` rejections, no forced rule-approval round trips, no 45 s job polls, and no deadlocked `zone.fill` loops.

### Modeled Token Trajectory (4-Task Workload, Including Cache Reads)

Numbers from [measurements.json:242-304](/Users/hridyaagrawal/Honey/kelvin/docs/audit/2026-12-16/round2/neon/measurements.json:242-304) and [token-results.md:9-17](/Users/hridyaagrawal/Honey/kelvin/docs/audit/2026-12-16/token-results.md:9-17):

| Scenario | Responses (4 tasks) | Avg base prefix | Delta / turn | Est. cache reads | Est. other tokens | Total tokens | Ratio vs KiCad | <= 0.25x KiCad? |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| KiCad pilot (observed) | 46 | ~28k | ~1.5k | 2,187,839 | 284,733 | 2,472,572 | 1.000x | baseline |
| Kelvin Round-1 pilot (observed) | 80 | ~28k | ~1.9k | 4,746,134 | 271,733 | 5,017,867 | 2.029x | no |
| `first-checked` projected | 29 `[14,5,5,5]` | 26,000 | 1,800 | 940,600 | 97,900 | 1,038,500 | 0.420x | no |
| **Round-2 structural target** | **12 `[5,3,2,2]`** | **22,000** | **1,100** | **254,096** | **45,000** | **299,096** | **0.121x** | **yes (2x margin)** |
| **Round-2 stretch (one-shot)** | **9 `[3,2,2,2]`** | **20,000** | **900** | **161,400** | **35,700** | **197,100** | **0.080x** | **yes (3x margin)** |

*Limit of model:* This is a deterministic accounting model of cache-read re-exposure, not a paid Sonnet rerun. The 2x safety margin (`0.121x` vs `0.25x`) absorbs real-world harness prompt variance and 1-2 extra visual inspection turns on hard boards.

---

## 2. Reconciliation of Round-1 Audits and Sweeps on `first-checked` (`f05cb5ad`)

All Round-1 Opus checks (`opus-journeys/findings.py`), approval sweep (`sweeps/approval.py`), and Neon Round-1 findings (`neon-journeys`) were re-verified live on `first-checked`.

| Source Item | Round-1 Status | `first-checked` (`f05cb5ad`) Measured Status | Remaining Gap / Regression |
|---|---|---|---|
| `sweeps/approval.py` (`exact`, `stale`, `changed`) | New sweep | **Fixed (3/3 pass)** | `checkpoint` still refused with `expected_rules`; `accept: ["rules"]` still open; dead `rule_id` still printed on success. |
| Opus `rule_approval` | Reproduces | **Fixed (partial)** | `rule_id` now rides with `code`, but `build({board:{holes:2}, finish:true})` + `save: true` still holds on `rules_changed` (forces turn 2). |
| Opus `stale_fill` | Reproduces | **Fixed (partial)** | Auto-refill clears damaged pours at script end, but `in-script kelvin.drc()` contradicts `verify.drc` (5 errors vs 1), `zone.fill` reads `.kicad_pro` from disk (deadlocks `setup` clearance tightening), and `changed` leaks raw 36-char zone UUIDs. |
| Opus `default_wait` | Reproduces | **Fixed when `limit` set** | `limit: 180` raises wait to 180 s (no poll on `pic_programmer`), but `wait_of(None)` still defaults to **45 s** despite `LIMIT_SECONDS = 120` and `finish.max_seconds = 60`, AND `pic_programmer` still ends `stopped: time_limit` with 3 `plane_split`s. |
| Opus `code_and_plan` | Reproduces | **Fixed** | `code|setup + save: true + plan: [job.run]` returns 202 B relative receipt (`0` abs paths). Standalone `do {plan: [job.run]}` still dumps **1,570 B** with 6 abs paths and creates side-effect `*.kicad_prl`. |
| Opus `title_block`, `git_first_commit`, `undo_after_noop`, `lookup_gaps`, `label_identity`, `hint_direction`, `deliver_folder` | Reproduces | **Fixed (7/7 pass)** | `deliver` default (`house: "kicad"`) still fails full preflight in `fab.check` (`board_preflight: unchecked`). |
| Opus `build_silk` | Reproduces | **Still reproduces** | Plain `kelvin.build(spec)` without `finish` still leaves `silk_overlap: 3`. |
| Opus `level_split` | Reproduces | **Still reproduces** | MCP default level blocks `kelvin.sim.run` without mentioning `kelvin sch sim --brief`; CLI `--signal`/`--brief` fails without `--command`. |
| Neon `N-02` (`" git"` space bug) | Open | **Fixed** | Word-boundary match works (`vcs.status` #1, `vcs.log` #1). |
| Neon `N-06` (schematic `look`) | Open | **Fixed** | `look: "R1"` on schematic edits renders `view: schematic`. |
| Neon `N-16` (`ax query --from`) | Open | **Fixed** | Measured `patterns[2]` preserved on `ax query setup --args '{"page":"net_classes"}' --from 1`. |
| Neon `N-04`, `N-05`, `N-07`, `N-08`, `N-09`, `N-11`, `N-12`, `N-15`, `N-17`, `N-19` | Open | **Partial / Still open** | Detailed in Sections 3-5 below. |

**Post-`22:30:59` edits already in shared `v02` (not yet in `first-checked`):** `find -newer first-checked` shows 41 files edited between `22:32:46` and `23:02:33`. Two specifically overlap `first-checked` measurements: (1) [do_tool.rs:541-547](/Users/hridyaagrawal/Honey/kelvin/crates/ax/src/do_tool.rs:541-547) now wires `look` on live reads and `look_failed` on previews (though `png_base64.is_empty()` still drops `look` after `lib.create`), and (2) [build.js:886-891](/Users/hridyaagrawal/Honey/kelvin/crates/plugins/src/build.js:886-891) removed the hardcoded `render`/`save` `next` strings (while keeping all four deeper `build.js` defects listed in R2-02).

---

## 3. Overlooked Systemic Issues Ranked by Cached-Token and Turn Impact

Every finding below is backed by a live probe (`reproduces: true`) in [findings.json](/Users/hridyaagrawal/Honey/kelvin/docs/audit/2026-12-16/round2/neon/findings.json) or direct source verification on files untouched after `22:30:59`.

### Tier 1: Direct Multi-Turn & Wrong-First-Call Multipliers (Highest Token Impact)

#### S-01. MCP Rejects Pipelined Parallel Tool Calls (`-32000: a call is in progress`)
- **Measured (`first-checked`):** Sending two read-only `search` calls back-to-back in one batch causes the second call to fail immediately with `{"code": -32000, "message": "a call is in progress"}` ([measurements.json:123-129](/Users/hridyaagrawal/Honey/kelvin/docs/audit/2026-12-16/round2/neon/measurements.json:123-129)).
- **Source:** [mcp.rs:291-304](/Users/hridyaagrawal/Honey/kelvin/crates/cli/src/mcp.rs:291-304) waits only 20 ms for an active synchronous call before rejecting the next JSON-RPC message, even though `pending: VecDeque<Incoming>` already exists at line 297.
- **Impact:** Modern agents routinely emit 2-4 parallel tool calls in one response (e.g., `open` + `search`, `do` + `render`, two `search` calls). Every call after the first fails whenever call #1 takes >20 ms, forcing a full extra cached-context turn (~30k-60k tokens) on every parallel turn.
- **Fix:** Queue incoming requests into `pending` (bounded, e.g. 16) while a foreground synchronous call runs, and answer stateless calls (`search`, `tools/list`, `ping`) immediately without blocking. Reject with `-32000` only when a long-running background job has actually detached (`detached.is_some()`) and the incoming request needs the engine.

#### S-02. `do {setup}` + `zone.fill` Clearance Deadlock and Unrefilled Rule Saves (`R2-01`)
- **Measured (`first-checked`):** On a clean 2-header poured board (`z.kicad_pro`):
  1. `do {setup: {constraints: {min_clearance_mm: 0.50}}, save: true}` returns `persisted: true` (`written[1]: z.kicad_pro`) **without refilling the poured zone** on `z.kicad_pcb`.
  2. Tightening to `min_clearance_mm: 0.80` holds (`persisted: false`, `clearance: 3 more`, `rules_changed`) while reporting `coverage.zones: as_filled`.
  3. Following up with `kelvin.apply("zone.fill", {})` returns **`changes: none`** (`zone.fill,0,1`) and remains deadlocked (`clearance: 3 more`, `persisted: false`) ([findings.json:9-22](/Users/hridyaagrawal/Honey/kelvin/docs/audit/2026-12-16/round2/neon/findings.json:9-22)).
- **Root cause (Source):** `zone.fill` and auto-refill load `BoardDesignSettings` from the **saved `.kicad_pro` on disk** ([sweeps/refill.md:39](/Users/hridyaagrawal/Honey/kelvin/docs/audit/2026-12-16/sweeps/refill.md:39)), whereas DRC checks against the unsaved in-memory `engine.project`. Further, `constraints.set` and `net_classes.*` never mark copper zones dirty.
- **Impact:** Impossible-to-resolve multi-turn loop whenever a user tightens clearances or net classes on a poured board.
- **Fix:** (1) Pass the live in-memory `engine.project` settings (not disk `.kicad_pro`) into `zone.fill` / `refill_damaged`. (2) Mark all copper zones dirty whenever `constraints.set`, `net_classes.*`, or `board_stackup.*` changes clearances/copper layers, and auto-refill them before DRC in the same `do` call (including inside `do {setup}`).

#### S-03. Five Systemic Defects in `kelvin.build({..., finish})` (`R2-02`)
- **Measured (`first-checked`) & Source ([build.js:790-885](/Users/hridyaagrawal/Honey/kelvin/crates/plugins/src/build.js:790-885)):**
  1. **Order inversion (routes GND tracks before pouring GND):** `build({..., finish: {pour: {net: "GND", layers: ["F.Cu"]}}})` runs `board.autoroute` at line 857 **before** `kelvin.board.pour` at line 871, laying **27 redundant `GND` copper tracks** on the 8-part lamp (`gnd_tracks: 27, zones: 1`) and 1 redundant GND track on the 2-header board ([findings.json:23-32](/Users/hridyaagrawal/Honey/kelvin/docs/audit/2026-12-16/round2/neon/findings.json:23-32)). Those unnecessary GND tracks congest signal channels and create avoidable clearance violations when rules tighten.
  2. **Explicit `shove: false` disables retry ladder rungs 3-4:** [build.js:856-857](/Users/hridyaagrawal/Honey/kelvin/crates/plugins/src/build.js:856-857) passes `shove: false` explicitly whenever any track or via already exists (`incremental_finish_sets_shove_false: true`), tripping `caller_set(args, "shove")` in [ladder.rs:45](/Users/hridyaagrawal/Honey/kelvin/crates/engine/src/core/pcb_route_auto_job/ladder.rs:45) and silently disabling shove rungs in the retry ladder.
  3. **Mounting holes break 1-call `build + save`:** [build.js:793](/Users/hridyaagrawal/Honey/kelvin/crates/plugins/src/build.js:793) sets `board_only: true` on `H1`/`H2`. On `design_with_holes`, `do {create: true, save: true, code: "return kelvin.build({...holes:2, finish:true})"}` holds on `rules_changed` despite 0 DRC/ERC errors, doubling turns (1 -> 2) and reply bytes (`1,880 B` -> `4,004 B`, [measurements.json:130-186](/Users/hridyaagrawal/Honey/kelvin/docs/audit/2026-12-16/round2/neon/measurements.json:130-186)).
  4. **Plain `kelvin.build` skips silkscreen tidy:** Without `finish`, `silk_overlap` stays at `3` (`plain_build_silk_overlaps: "result: 3"`).
  5. **Stale `next` hints in `first-checked`:** `design_no_holes` returns `persisted: true` yet still emits `next[2]: "render {view: \"board\"}", "do {save: true}"` (removed in post-`22:30:59` `v02` `build.js`, still live in `first-checked`).
- **Fix:** (1) When `finish.pour` is set, pour `finish.pour` zones **before** `board.autoroute` (so the router skips pads already connected by the pour and routes signal nets cleanly around thermal reliefs), then refill damaged pours at the end. (2) Omit `shove` instead of passing `shove: false` on existing boards so `ladder.rs` can escalate to shove only when pass 1 fails. (3) Exempt newly created non-electrical mechanical mounting holes (0 copper pads) declared in `build({board:{holes}})` under `create: true` from `rules_changed` holds while keeping `board_only: true` strictly gated on any electrical footprint or existing part. (4) Tidy silkscreen for newly placed parts inside `build` by default (opt-out via `tidy: false`).

#### S-04. Router Retry Ladder Sort Inversion and Coverage Gaps
- **Source ([ladder.rs:206-214](/Users/hridyaagrawal/Honey/kelvin/crates/engine/src/core/pcb_route_auto_job/ladder.rs:206-214)) & Measured (`task-130` `default_wait`):**
  1. **Inverted sort key on `plane_split`:** Line 213 sorts strategies by `(!strategy.cross_planes, !strategy.shove)`. In Rust `false < true`, so `{cross_planes: true, shove: true}` gets key `(false, false)` and runs **before** `{cross_planes: true, shove: false}` `(false, true)`. Because `climb()` stops once `gain >= wanted`, the ladder aggressively shoves existing copper on the first retry instead of trying `plane_cost: false` alone, directly violating [sweeps/routing.md:24](/Users/hridyaagrawal/Honey/kelvin/docs/audit/2026-12-16/sweeps/routing.md:24).
  2. **Ladder skipped on `time_limit` and `moved`:** Line 206 exits early if `!first.output["stopped"].is_null()` or `plan.repair.is_some()`. On stripped `pic_programmer` (`task-130`), `autoroute {max_seconds: 120, retry: true}` spent 124 s and ended `stopped: time_limit` with 3 `plane_split`s and never ran the ladder.
  3. **Default `retry: false` and stale docs:** `retry` still defaults to `false`; [shell.rs:775](/Users/hridyaagrawal/Honey/kelvin/crates/ax/src/ax/shell.rs:775) still describes the obsolete 1-step retry ("one extra search order").
  4. **Default `wait_of(None)` is 45 s:** [jobs.rs:20](/Users/hridyaagrawal/Honey/kelvin/crates/cli/src/jobs.rs:20) clamps wait to `45 s` whenever `limit` is omitted, even though `do_tool::LIMIT_SECONDS` is `120` and `finish.max_seconds` defaults to `60`, forcing a poll turn on medium `build({finish})` runs that omit `limit`.
- **Fix:** (1) Change line 213 to `(!strategy.cross_planes, strategy.shove)`. (2) Default `retry: true` on `board.autoroute` (and reserve 20% of `max_seconds` when `retry: true` so pass 1 leaves budget for a `plane_split` retry instead of burning 100% into `stopped: time_limit`). (3) Enable ladder on `moved` repairs when open connections remain. (4) Raise default `WAIT_SECONDS` in [jobs.rs:16](/Users/hridyaagrawal/Honey/kelvin/crates/cli/src/jobs.rs:16) from `45` to `120` (matching `LIMIT_SECONDS`), keeping explicit `wait` honored.

#### S-05. Setup Schema Traps, Guide Mismatch, Case-Collision Leak, and Wrapper Bloat (`R2-04`)
- **Measured (`first-checked`):**
  1. **Naming cliff + dangerous suggestion:** `do {setup: {constraints: {min_track_width_mm: 0.2}}, save: true}` fails with a **2,345 B** error suggesting **`did you mean min_track_width?`** (the **nm** key, where `0.2` rounds to `0 nm`!) instead of `min_track_mm` ([findings.json:42-54](/Users/hridyaagrawal/Honey/kelvin/docs/audit/2026-12-16/round2/neon/findings.json:42-54)). `constraints.set` pairs `min_track_width` (nm) with `min_track_mm` (mm, dropping `_width`) while keeping `_clearance` in `min_clearance_mm` ([setup.js:78](/Users/hridyaagrawal/Honey/kelvin/crates/plugins/src/setup.js:78)).
  2. **Guide's own JS example fails `exact_setup` AND collides on `pic_programmer`:** Running [shell.rs:644-650](/Users/hridyaagrawal/Honey/kelvin/crates/ax/src/ax/shell.rs:644-650) with a non-colliding class (`"Rail5V"`) holds on `rules_changed` (`guide_js_example_blocked_by_rules_changed: true`) because `literal_code` rejects the trailing `return "Setup applied in memory";`. Running it verbatim (`"Power"`) on `pic_programmer` crashes with `Netclass name already in use.` without naming existing `"POWER"` and leaks internal wrapper `globalThis.__kelvinSetupBrief(...)` ([setup.js:125](/Users/hridyaagrawal/Honey/kelvin/crates/plugins/src/setup.js:125)).
  3. **`checkpoint` refused with `expected_rules`:** [saving.rs:163](/Users/hridyaagrawal/Honey/kelvin/crates/ax/src/do_tool/saving.rs:163) blocks `do {save: true, checkpoint: "cp1", expected_rules: rule_id}` (`checkpoint_refused_with_expected_rules: true`), contradicting [shell.rs:569](/Users/hridyaagrawal/Honey/kelvin/crates/ax/src/ax/shell.rs:569).
  4. **Tiny `do {setup}` wrapped in `result_id` envelope:** Setting a single title block revision produces an **822 B** reply containing `result_id: r1`, `detail_bytes`, and a paging `hint` larger than the 65 B payload ([setup.js:236-263](/Users/hridyaagrawal/Honey/kelvin/crates/plugins/src/setup.js:236-263)).
  5. **Blanket `accept: ["rules"]` still exposed:** Still present in [surface.rs:60](/Users/hridyaagrawal/Honey/kelvin/crates/cli/src/surface.rs:60) and [saving.rs:52](/Users/hridyaagrawal/Honey/kelvin/crates/ax/src/do_tool/saving.rs:52), allowing unreviewed rule bypasses.
- **Fix:** (1) Accept `min_track_width_mm` as an alias for `min_track_mm` in `constraints.set` (and prefer `_mm` suggestions whenever the bad key ends in `_mm`). (2) Match net classes case-insensitively in [setup.js:125](/Users/hridyaagrawal/Honey/kelvin/crates/plugins/src/setup.js:125) (updating `"POWER"` in place or naming `"POWER"` cleanly before Rust). (3) Inline `do {setup}` result directly when serialized bytes `<= 512 B` instead of calling `k.brief()`. (4) Allow `checkpoint` alongside `expected_rules` in [saving.rs:163](/Users/hridyaagrawal/Honey/kelvin/crates/ax/src/do_tool/saving.rs:163), drop dead `rule_id`/`rule_source` on saved replies, and remove blanket `accept: ["rules"]` once `exact_setup` and `rule_id` cover every valid flow.

#### S-06. In-Script `kelvin.drc()` Contradicts Auto-Refill (`R2-03`)
- **Measured (`first-checked`):** Moving `R1` + calling `kelvin.drc()` in one script on `pic_programmer` returns `in_script_drc_errors: 5` with `zones: as_filled`, while `verify.drc` in the exact same reply reports `errors: 1` after auto-refill ([findings.json:33-41](/Users/hridyaagrawal/Honey/kelvin/docs/audit/2026-12-16/round2/neon/findings.json:33-41)). `changed` also prints a raw 36-char UUID (`00000000-0000-0000-0000-00005b22134f (GND)`) instead of `GND on B.Cu`.
- **Impact:** In the 13 Dec transcripts, 187 of 205 `kelvin.drc()` calls ran inside the edit script. Returning 4 phantom pour errors with `zones: as_filled` teaches the model to branch into bogus recovery edits or extra `zone.fill` calls.
- **Fix:** Refill damaged zones lazily right before `kelvin.drc()` when `zones` were dirtied earlier in the same script (or default `kelvin.drc()` to `refill: "dirty"`), and format zone changes as `<net> (<layers>)` instead of raw UUIDs. Default `kelvin.inspect()` to `refill: true` so read-only review does not invite a second call via `fill_note`.

---

### Tier 2: Context-Window Cliffs, Vision Bloat, and Cross-Surface Friction

#### S-07. 824 KB Skill Install, 763 KB Plugin Scaffold, and 814 KB `--full-tools` Cliff
- **Measured (`first-checked`):**
  - `kelvin ax setup --install droid` writes **15 files / 823,866 B**: `kelvin-operations.d.ts` (**687,444 B**), `kelvin.d.ts` (**74,791 B**), `kelvin-workflows.md` (29,390 B), plus 11 topic pages ([measurements.json:84-122](/Users/hridyaagrawal/Honey/kelvin/docs/audit/2026-12-16/round2/neon/measurements.json:84-122), [install.rs:108-114](/Users/hridyaagrawal/Honey/kelvin/crates/ax/src/ax/install.rs:108-114)).
  - Every `kelvin plugin scaffold` copies **763,411 B** (`687,444 B` `kelvin-operations.d.ts` + `74,791 B` `kelvin.d.ts`) into `.kelvin/plugins/<id>/` ([findings.json:104-105](/Users/hridyaagrawal/Honey/kelvin/docs/audit/2026-12-16/round2/neon/findings.json:104-105)), polluting workspace `rg`/context indexers.
  - `kelvin mcp --full-tools` serves **686 tools across 22 pages = 814,034 B** (`first_page_bytes: 53,579 B`), omits both `do` and `job.run`, and still has **49 operations > 700 chars** (longest: `board_autoroute` 2,358 chars, `board_stackup_impedance_targets` 1,639 chars, [measurements.json:53-83](/Users/hridyaagrawal/Honey/kelvin/docs/audit/2026-12-16/round2/neon/measurements.json:53-83)).
  - `SKILL.md` ([shell.rs:524](/Users/hridyaagrawal/Honey/kelvin/crates/ax/src/ax/shell.rs:524)) actively invites models to read `kelvin-operations.d.ts`; a single Read call adds ~180k tokens to every subsequent turn.
- **Fix:** Stop installing `kelvin-operations.d.ts` and `kelvin.d.ts` beside `SKILL.md` (keep `kelvin plugin api` on demand) and stop copying `687 KB` `kelvin-operations.d.ts` into every scaffolded plugin (generate only a minimal `kelvin.d.ts` stub or point to a shared cache path outside the project). Remove the `kelvin-operations.d.ts` pointer from `SKILL.md`, and cap every operation description under 500 chars.

#### S-08. Vision Defaults, Dropped `look`, and `render {view: "3d", side: "back"}` Trap (`R2-07`)
- **Measured (`first-checked`):**
  - `kelvin.lib.create({register: true})` attaches a **47,412 B base64 PNG** (~1.2k-1.6k vision tokens) by default ([parts.rs:118](/Users/hridyaagrawal/Honey/kelvin/crates/plugins/src/parts.rs:118) `unwrap_or(true)`), contradicting `do_tool/text.rs` ("with `picture: true`"). Even when `picture: false` is passed with `checked: true`, [parts.rs:119](/Users/hridyaagrawal/Honey/kelvin/crates/plugins/src/parts.rs:119) renders both symbol and footprint panes and discards the PNG.
  - Default `render {view: "board"}` uses `DEFAULT_SIZE = 800` ([picture.rs:34](/Users/hridyaagrawal/Honey/kelvin/crates/ax/src/ax/picture.rs:34)): **306,676 B base64** vs **146,784 B base64** at `size: 480` (**2.09x larger**).
  - `render {view: "3d", side: "back"}` fails (`bad_argument`, [views.rs:111](/Users/hridyaagrawal/Honey/kelvin/crates/ax/src/ax/picture/views.rs:111)) even though [surface.rs:142](/Users/hridyaagrawal/Honey/kelvin/crates/ax/src/ax/surface.rs:142) puts `["front", "back", "top", "bottom"]` in one schema enum.
  - `do {look: "R1"}` is silently dropped on read-only and preview calls in `first-checked` (patched in post-`22:30:59` `v02` `do_tool.rs:541-547`), and STILL dropped in `v02` whenever `lib.create` already filled `png_base64` (`png_base64.is_empty()` at [do_tool.rs:543](/Users/hridyaagrawal/Honey/kelvin/crates/ax/src/do_tool.rs:543)).
- **Fix:** (1) Default `picture` to `false` in [parts.rs:118](/Users/hridyaagrawal/Honey/kelvin/crates/plugins/src/parts.rs:118) and skip `planned_sheet` rendering when `picture == false`. (2) Treat `front`/`top` and `back`/`bottom` as synonyms across both 2D and 3D views in [views.rs:111](/Users/hridyaagrawal/Honey/kelvin/crates/ax/src/ax/picture/views.rs:111). (3) Lower `DEFAULT_SIZE` in [picture.rs:34](/Users/hridyaagrawal/Honey/kelvin/crates/ax/src/ax/picture.rs:34) to `480` (with `size` override up to 1000) and allow `render` to accept `views: [...]` for multi-side inspection in 1 call. (4) Make `do {look}` honor explicit `look` even after `lib.create`.

#### S-09. Default `deliver` vs `fab.check` Self-Contradiction and STEP `.kicad_prl` Side Effect (`R2-05`)
- **Measured (`first-checked`):**
  - Default `do {save: true, deliver: {folder: "fab_kic"}}` (`house: "kicad"`) writes `delivery.json` (no `*-report.json`, no `.zip`). Immediately calling `kelvin.fab.check({folder: "fab_kic", compact: true})` reports **`board_preflight: unchecked`** and `not_checked: 3`, whereas `house: "jlcpcb"` reports `board_preflight: passed` and `export_drc_run: true` (at 14.5 s vs 0.9 s, [findings.json:55-64](/Users/hridyaagrawal/Honey/kelvin/docs/audit/2026-12-16/round2/neon/findings.json:55-64), [measurements.json:211-218](/Users/hridyaagrawal/Honey/kelvin/docs/audit/2026-12-16/round2/neon/measurements.json:211-218)).
  - Standalone `do {plan: [job.run]}` for STEP export returns **1,570 B** with **6 absolute path mentions** (vs 202 B relative when combined with `save: true`), and silently creates an untracked side-effect `pic_programmer.kicad_prl` in the project folder.
- **Source:** [fab_check.rs:325-327](/Users/hridyaagrawal/Honey/kelvin/crates/plugins/src/export/fab_check.rs:325-327) only recognizes `*-report.json` and ignores `delivery.json` written by [delivery.rs:18](/Users/hridyaagrawal/Honey/kelvin/crates/plugins/src/export/delivery.rs:18). Standalone `plan: [job.run]` bypasses [exports.rs:71](/Users/hridyaagrawal/Honey/kelvin/crates/ax/src/do_tool/plan/exports.rs:71).
- **Fix:** Teach `fab_check.rs` to verify `delivery.json` (reading its `readiness`, `files` hashes, and export DRC status) so default `deliver` verifies cleanly in 1 check. Route standalone `do {plan: [job.run]}` through `exports::receipt()` and stop STEP export from creating `.kicad_prl` on read-only exports.

#### S-10. Simulation Surface Splits, Broken Hints, and Unused Signal Bloat (`R2-06`)
- **Measured (`first-checked`):**
  - Default `--level project` MCP refuses `kelvin.sim.run` without mentioning `kelvin sch sim --brief` (which runs live in **0.051 s** and **260 B**!).
  - `SKILL.md` top table ([shell.rs:518](/Users/hridyaagrawal/Honey/kelvin/crates/ax/src/ax/shell.rs:518)) omits `kelvin sch sim --brief`. Worse, `search {query: "run spice simulation"}` recommends `kelvin sch sim FILE --brief`, which **fails with exit 1** (`--brief, --at and --cross need --command and --signal`).
  - `kelvin sch sim sallen_key.kicad_sch --signal 'V(/lowpass)' --brief` fails (`rc=1`, `--signal: needs --command`, [cli/sim.rs:108,212](/Users/hridyaagrawal/Honey/kelvin/crates/ax/src/cli/sim.rs:108)) even though the schematic embeds `.ac dec 10 1 1Meg`.
  - MCP `--level all` `kelvin.sim.run({signals: ["V(/lowpass)"], brief: true})` without `command` returns **`ok: true, measurements: [], traces: []`** with `problems[1]: "no signal V(/lowpass)..."` because [plugins/sim.rs:461](/Users/hridyaagrawal/Honey/kelvin/crates/plugins/src/sim.rs:461) checks `args.command` instead of the resolved schematic command.
  - MCP `kelvin.sim.run({..., brief: true})` on success still dumps **`signals[36]`** (~700 B = **~70%** of the 1,020 B reply, [plugins/sim.rs:312,377](/Users/hridyaagrawal/Honey/kelvin/crates/plugins/src/sim.rs:312)).
- **Fix:** (1) In both CLI `sch sim` and `plugins/sim.rs`, resolve the schematic's embedded directive before checking `--signal`/`--brief` and before appending `" (gain)"` for AC sweeps. (2) Omit `signals` when `brief: true` and all requested traces matched (emit `signals_count` only, keeping full `signals` only when a requested signal is missing or `signals` was empty). (3) Include the exact working `kelvin sch sim` shell fallback in the default-level refusal, `SKILL.md` top table, and search description.

#### S-11. Python, Plugin Gate, and IPC API Systemic Gaps (`R2-08`)
- **Measured (`first-checked`) & Source:**
  - **Empty `KELVIN_BINARY` & debug-only `PYTHONPATH`:** Inside a trusted Python plugin, `KELVIN_BINARY` is **`""`** ([findings.json:102](/Users/hridyaagrawal/Honey/kelvin/docs/audit/2026-12-16/round2/neon/findings.json:102)) because [python.rs:63-66](/Users/hridyaagrawal/Honey/kelvin/crates/plugins/src/python.rs:63-66) looks for `<exe_dir>/kelvin` instead of `std::env::current_exe()` (identical bug in IPC [common.rs:52-59](/Users/hridyaagrawal/Honey/kelvin/crates/api/src/common.rs:52-59)). `PYTHONPATH` falls back to `CARGO_MANIFEST_DIR` only under `cfg!(debug_assertions)` ([python.rs:58](/Users/hridyaagrawal/Honey/kelvin/crates/plugins/src/python.rs:58)), breaking release binaries moved outside the source tree.
  - **Python helper parity:** `worker.py` expanded to 64 methods with good uncaught hints (`kelvin.build` -> JS-only hint, `kelvin.tryLabels` -> `kelvin.try_labels`, `import pcbnew` -> `pip install kicad-python`), but still lacks 10 high-level helpers (`build`, `setup`, `inspect`, `connections`, `board.pour`, `board.set_outline`, `board.opens`, `lib.create`, `lib.resolve`, `shape.set_points`) + `brief`, and `search` / `kelvin plugin api` never document `worker.py`.
  - **`kelvin plugin run --json` refusal leaks raw MCP TOON & hits stale pours:** Exit code 3 embeds raw multi-line MCP TOON (`"blocked: true\npersisted: false..."`) inside JSON `"not_saved"` ([gate.rs:19,26](/Users/hridyaagrawal/Honey/kelvin/crates/ax/src/cli/gate.rs:19)), fails on stale pours (no auto-refill for plugins), and offers no approval/override flag.
  - **IPC API blind spots:** `kelvin api serve` accepts `.kicad_sch` and prints `KELVIN_API_READY=1` ([findings.json:110](/Users/hridyaagrawal/Honey/kelvin/docs/audit/2026-12-16/round2/neon/findings.json:110)) even though [sch.rs:24-45](/Users/hridyaagrawal/Honey/kelvin/crates/api/src/sch.rs:24-45) has zero working read/edit/save handlers. `KelvinCheckedSave` ([checked_save.rs:10](/Users/hridyaagrawal/Honey/kelvin/crates/api/src/pcb/checked_save.rs:10)) is missing from [pcbnew/_kelvin.py](/Users/hridyaagrawal/Honey/kelvin/crates/api/python/pcbnew/_kelvin.py:1), returns raw MCP TOON on hold via `gate::holds`, and has no way to approve `rules_changed`, forcing callers back to unchecked `SaveDocument`. Meanwhile `SetTextVariables` ([common.rs:192](/Users/hridyaagrawal/Honey/kelvin/crates/api/src/common.rs:192)) writes `.kicad_pro` immediately to disk bypassing any save gate.
- **Fix:** Use `std::env::current_exe()` in `python.rs:64` and `common.rs:52`; bundle `pcbnew` next to release binaries; return structured JSON from `gate::holds` for CLI/IPC callers and add `expected_rules` to `KelvinCheckedSave` + `_kelvin.py`; fail fast or warn explicitly when `kelvin api serve` is passed a schematic-only file.

#### S-12. MCP Tool Annotations, Attached Mode Parity, Units, Silent No-Ops, and CLI Papercuts (`R2-09`)
- **Measured (`first-checked`) & Source:**
  - **MCP `destructiveHint: true` on `render` and `open`:** [surface.rs:91,99](/Users/hridyaagrawal/Honey/kelvin/crates/cli/src/surface.rs:91) omits `destructiveHint: false` / `readOnlyHint: true` on `render` and `open` ([measurements.json:19-34](/Users/hridyaagrawal/Honey/kelvin/docs/audit/2026-12-16/round2/neon/measurements.json:19-34)). Under MCP 2025-03-26 defaults, omitted `destructiveHint` means `true`, triggering user approval prompts in strict MCP hosts on read-only opens and renders.
  - **1,000,000x nm/mm collision on identical field names:** `kelvin.footprints()[0].x` returns `110490000` (nm) while `kelvin.find({kind: "part", ref: "C1"})[0].x` returns `110.49` (mm) — identical field names `x`/`y`, zero unit suffix ([findings.json:118](/Users/hridyaagrawal/Honey/kelvin/docs/audit/2026-12-16/round2/neon/findings.json:118)). `tryLabels` mixes `positions_mm` (mm) with `at`/`size`/`thickness` (nm) in one API.
  - **Silent no-op defaults:** `board.fanout` (`preview: true`), `board.tidy_silkscreen` (`apply: false`), and `fab.apply_house` (`apply: false`) all return `changes: none` when called directly without opting out of dry-run ([findings.json:119-121](/Users/hridyaagrawal/Honey/kelvin/docs/audit/2026-12-16/round2/neon/findings.json:119-121)).
  - **Attached mode gaps:** Still omits `do {setup}`, `deliver`, `job.run`, and `exact_setup` ([ax/surface.rs:183-184](/Users/hridyaagrawal/Honey/kelvin/crates/ax/src/ax/surface.rs:183-184)), while [attach.rs:195-200](/Users/hridyaagrawal/Honey/kelvin/crates/app/src/shell/attach.rs:195-200) exposes 600+ unadvertised raw tools over the wire.
  - **CLI & discovery papercuts:** `kelvin mcp --attach=49999` (and any unknown `--flag`) is treated as a project filename ([cli/main.rs:63,70](/Users/hridyaagrawal/Honey/kelvin/crates/cli/src/main.rs:63)); `mcp --help` omits `--full-tools` and `KELVIN_MCP_TOOLS`; `TAKES` ([parse.rs:28](/Users/hridyaagrawal/Honey/kelvin/crates/ax/src/do_tool/parse.rs:28)) still advertises `discard` and omits `path`/`create`/`recover`; repeat `open {path}` returns **750 B** (larger than first open's 657 B); `find({kind: "wire"})` fails; macOS with KiCad.app installed returns `hits: []` with zero diagnostic if `KICAD_STOCK_DATA_HOME` is unset ([paths.rs:90-108](/Users/hridyaagrawal/Honey/kelvin/crates/engine/src/project/paths.rs:90-108)).
- **Fix:** Split or annotate read-only `render` cleanly (`destructiveHint: false` when not overwriting); make `open` repeat reply 1 line (`already_open: true, revision: N`); accept `at_mm` everywhere `at` is accepted (or emit `_nm`/`_mm` suffixes consistently); check `/Applications/KiCad/KiCad.app/Contents/SharedSupport` on macOS as fallback in `paths.rs:93` and emit an actionable diagnostic when zero stock libraries exist; reject unknown `--*` flags in `cli/main.rs` before `Engine::open`.

---

## 4. Complete 7-Family Workflow Audits and Negative Controls

Measured live on `first-checked` (`f05cb5ad`) in [measurements.json:129-241](/Users/hridyaagrawal/Honey/kelvin/docs/audit/2026-12-16/round2/neon/measurements.json:129-241) and `task-130`:

| Family | `first-checked` Live Baseline | Dominant Friction | Round-2 Target | Core Structural Fix |
|---|---|---|---|---|
| **Design** | 1 call / 1,880 B (no holes); **2 calls / 4,004 B** (`holes: 2`); 27 GND tracks routed before pour | `holes: 2` `rules_changed` hold; pour-after-route; plain `build` skips silk tidy; 45 s default wait | **1 call / <= 1.2 KB** (build + pour + route + tidy + save + optional deliver) | S-03 + S-04 (`WAIT_SECONDS=120`) |
| **Route** | Stripped `pic_programmer`: 1 call / 124 s, `stopped: time_limit`, 3 `plane_split`s (ladder skipped) | Ladder skipped on `time_limit` & `moved`; inverted `shove` sort on `plane_split`; `retry: false` default | **1 call** auto-escalates `plane_cost: false` -> `shove: true` within budget | S-04 |
| **Review** | `video`: 1 call / 2,228 B / 7.6 s (`kelvin.inspect({refill:true})`) | `inspect()` defaults `refill: false`; in-script `kelvin.drc()` contradicts auto-refill | **1 call / <= 1.8 KB** with `refill: true` default | S-06 |
| **Setup** | Clean `do {setup}`: 1 call / 822 B; wrong key: **2,345 B error**; poured tighten: **deadlock** | `zone.fill` disk-settings deadlock; `min_track_width_mm` -> nm suggestion; case collision; `r1` wrapper on 65 B | **1 call / <= 400 B** including automatic zone refill on clearance changes | S-02 + S-05 |
| **Library** | `lib.create({register:true})`: 722 B + **47.4 KB b64 PNG**; `picture:false`: 359 B, 0 PNG, 1.7x faster | `picture: true` default burns ~1.4k vision tokens/part & drops `look`; `checked: true` renders+discards | **1 call / <= 350 B / 0 PNG** (opt-in `picture: true`) | S-08 |
| **Fabcheck / Deliver** | `kicad` deliver 1,011 B + `fab.check` 379 B (`unchecked`); `jlcpcb` deliver 1,245 B (14.5 s) + `fab.check` 421 B (`passed`) | Default `deliver` writes `delivery.json` which `fab.check` ignores -> `board_preflight: unchecked`; standalone STEP 1,570 B + `.kicad_prl` | **1 call** (`save + deliver`, verified `passed` by `fab.check`) | S-09 |
| **Sim** | MCP default: **refused (535 B)**; MCP `--level all`: 1,020 B (36 unused signals); CLI `--brief`: **260 B / 0.051 s** | MCP default omits CLI route; CLI & MCP break without `--command` on embedded `.ac`; 70% signal bloat; search cites broken CLI command | **1 call / <= 300 B** (auto-resolve embedded directive + trim `signals`) | S-10 |

### Negative Controls (8/8 Passed on `first-checked`)

Every proposed autonomous shortcut (auto-refill on setup, mounting-hole parity exemption, router retry ladder, parallel MCP queueing) must keep all 8 safety invariants green ([findings.json:128-159](/Users/hridyaagrawal/Honey/kelvin/docs/audit/2026-12-16/round2/neon/findings.json:128-159)):

| Control | What It Proves | Measured Result on `first-checked` |
|---|---|---|
| `nc_held_save_skips_job_run` | Held `save: true` never runs `plan: [job.run]` and leaves `.kicad_pcb` SHA-256 identical on disk | **PASS** (`persisted: false`, `no.step` absent, disk unchanged) |
| `nc_rule_mismatch_held` | Stale/wrong `expected_rules` token is rejected (`rule_mismatch`), nothing written | **PASS** (`no: rule_mismatch`, `persisted: false`) |
| `nc_preview_zero_mutation` | `do {preview: true, code}` leaves `.kicad_pcb` SHA-256 identical on disk | **PASS** |
| `nc_fab_tamper_fails` | Corrupting a delivered Gerber zip makes `kelvin fab check` fail (`rc=5`, `zip_differs`) | **PASS** (`ok_rc: 0`, `tampered_rc: 5`) |
| `nc_sim_netlist_include_refused` | `.include /etc/hosts` in `kelvin sim netlist` is blocked at parse time | **PASS** (`rc: 3`, `line 2: '.include' is refused`) |
| `nc_untrusted_python_refused` | Untrusted project Python plugin cannot execute | **PASS** (`rc: 2`, `plugin not trusted`) |
| `nc_offline_python_network_refused` | `socket.getaddrinfo` under `KELVIN_OFFLINE=1` raises `OSError` | **PASS** (`rc: 1`, `network access is off`) |
| `nc_plugin_gate_preserves_disk` | `kelvin plugin run` holding on DRC errors leaves board unchanged on disk | **PASS** (`rc: 3`, SHA-256 identical) |

*Additional negative controls to add alongside Round-2 fixes:*
- Setting `board_only: true` on an **existing** footprint or any footprint with `>= 1` copper pad MUST still hold on `rules_changed`.
- Auto-refilling zones on `do {setup: {constraints}}` MUST still hold (`new_error`) if a tighter clearance causes an unresolvable track-to-pad or pad-to-pad DRC error.
- Router retry ladder MUST still refuse any rung that drops a pass-1 connection, disturbs protected/locked copper, or adds a DRC violation.

---

## 5. Separated Section: Discovery and In-Flight Search Boundary

> **Quarantine notice:** The new search implementation is actively in flight in shared `v02` (`crates/engine/src/ax/reference/{discovery.rs,index.rs,discovery/structure.rs}` and `reference.rs` were modified between `22:53:36` and `23:02:06`, after `first-checked` compiled at `22:30:59`). All measurements below are isolated from Sections 3-4 and measured strictly on `first-checked` (`f05cb5ad`) using only developer TSVs (`search_needs_dev.tsv`, `search_needs_script_dev.tsv`) and 10 synthetic OOD queries. No held-out or benchmark files were read.

### Measured `first-checked` (`f05cb5ad`) Discovery Baseline ([measurements.json:313-445](/Users/hridyaagrawal/Honey/kelvin/docs/audit/2026-12-16/round2/neon/measurements.json:313-445))

| Suite | Queries | Top-1 | Top-3 | Top-5 | Notes |
|---|---:|---:|---:|---:|---|
| `search_needs_dev.tsv` | 60 | **58 (96.7%)** | **60 (100.0%)** | **60 (100.0%)** | Major jump from Round 1. |
| `search_needs_script_dev.tsv` | 74 | **53 (71.6%)** | **74 (100.0%)** | **74 (100.0%)** | 100% top-3 recall across all 74 script APIs. |
| 10 OOD natural phrasing queries | 10 | **7 (70.0%)** | **8 (80.0%)** | - | Misses: `"add decoupling capacitor"` (`board.place_footprint` instead of `kelvin.build`/`sch.add_symbol`), `"change track width rules"` (`board_item.change_track_width` instead of `kelvin.setup`/`constraints.set`), `"check board errors"` top-1 (`drc.report` instead of `kelvin.inspect`). |

### Non-Ranking Discovery Hygiene Still Needed Alongside In-Flight Search
1. **Stale `recipes.tsv` ([recipes.tsv:1-46](/Users/hridyaagrawal/Honey/kelvin/crates/engine/src/ax/recipes.tsv:1-46)):** Still teaches legacy removed MCP tools (`check {review:true}`, `summary {of}`, `save`) and redundant `kelvin.drc; save` / `board.add_zone; zone.fill` on lines 3, 9, 11, 20, 24, 43, 46 — directly encouraging the high-turn habits from the December pilot. Update all 46 rows to the compact v2 idioms (`kelvin.build({...finish})`, `kelvin.inspect({refill:true})`, `do {setup, save:true}`, `do {save:true, deliver}`, `kelvin.board.pour`, `kelvin sch sim --brief`).
2. **Broken command inside `kelvin.sim.run` search doc:** `search` output for `"run spice simulation"` currently says `kelvin sch sim FILE --brief`, which exits 1. Fix both the CLI auto-command detection (S-10) and the doc snippet.
3. **49 oversized op descriptions (`K-OP-LONG > 700` chars):** Trim the top 49 verbose descriptions (led by `board_autoroute` at 2,358 chars) to keep both search replies and `--full-tools` pages compact.

---

## 6. Prioritized Implementable Fix Roadmap

Ordered by expected reduction in **total cached tokens** (turns x prefix):

| Priority | Fix | Exact Files / Symbols | Verification Contract (Mutation-Tested) |
|---|---|---|---|
| **P0-1** | Queue pipelined MCP calls instead of rejecting with `-32000` | [crates/cli/src/mcp.rs:291-304](/Users/hridyaagrawal/Honey/kelvin/crates/cli/src/mcp.rs:291-304) | Send 2 pipelined `search` + `do` calls; both succeed in order; detached job still rejects conflicting engine call. |
| **P0-2** | Fix `zone.fill` / auto-refill to use live in-memory `engine.project` settings and dirty zones on rule edits | `crates/engine/src/core/pcb_zone_tools.rs`, `pcb_zone_damage.rs`, `constraints.set` / `net_classes.*` | `R2-01` flips `reproduces: false`; tightening clearance to `0.80 mm` refills pour cleanly; unresolvable pad-to-track clearance still holds `new_error`. |
| **P0-3** | Fix `kelvin.build({finish})`: pour before route, drop `shove: false`, exempt 0-pad new mounting holes from `rules_changed`, tidy silk by default | [crates/plugins/src/build.js:790-885](/Users/hridyaagrawal/Honey/kelvin/crates/plugins/src/build.js:790-885), `crates/ax/src/do_tool/saving.rs` | `R2-02` flips `reproduces: false`; `gnd_tracks == 0` when poured; `design_with_holes` saves in **1 call**; setting `board_only: true` on `R1` still holds `rules_changed`. |
| **P0-4** | Fix router retry ladder sort key (`strategy.shove`), reserve retry budget, default `retry: true`, raise `WAIT_SECONDS` to `120` | [crates/engine/src/core/pcb_route_auto_job/ladder.rs:206-214](/Users/hridyaagrawal/Honey/kelvin/crates/engine/src/core/pcb_route_auto_job/ladder.rs:206-214), [crates/cli/src/jobs.rs:16-21](/Users/hridyaagrawal/Honey/kelvin/crates/cli/src/jobs.rs:16-21) | On `plane_split`-only failure, `plane_cost: false` (no shove) runs before `shove: true`; `pic_programmer` completes within 1 call without `time_limit` skipping ladder. |
| **P0-5** | Remove `687 KB` `kelvin-operations.d.ts` & `75 KB` `kelvin.d.ts` from `ax setup --install` and `plugin scaffold` | [crates/ax/src/ax/install.rs:113-114](/Users/hridyaagrawal/Honey/kelvin/crates/ax/src/ax/install.rs:113-114), [crates/ax/src/ax/shell.rs:524](/Users/hridyaagrawal/Honey/kelvin/crates/ax/src/ax/shell.rs:524), plugin scaffold | `skill_install.total_bytes < 65 KB`, `js_scaffold_total_bytes < 5 KB`. |
| **P1-1** | Fix setup schema traps: alias `min_track_width_mm`, case-insensitive net-class merge, inline tiny `setup` replies (`<= 512 B`), allow `checkpoint` + `expected_rules`, retire `accept: ["rules"]` | [crates/plugins/src/setup.js:78,125,236-263](/Users/hridyaagrawal/Honey/kelvin/crates/plugins/src/setup.js:78), [crates/ax/src/do_tool/saving.rs:52,163](/Users/hridyaagrawal/Honey/kelvin/crates/ax/src/do_tool/saving.rs:52) | `R2-04` flips `reproduces: false`; `nc_rule_mismatch_held` stays green. |
| **P1-2** | Auto-refill dirty pours before in-script `kelvin.drc()`, default `inspect({refill: true})`, format zone names instead of raw UUIDs | `crates/plugins/src/host.rs`, `inspect.js`, `changed.rs` | `R2-03` flips `reproduces: false`; in-script `kelvin.drc()` equals `verify.drc`. |
| **P1-3** | Default `lib.create` `picture: false` (skip `planned_sheet` render), lower `DEFAULT_SIZE` to `480`, accept `front`/`back` in 3D `render`, fix `look` after `lib.create` | [crates/plugins/src/parts.rs:118-128](/Users/hridyaagrawal/Honey/kelvin/crates/plugins/src/parts.rs:118-128), [crates/ax/src/ax/picture.rs:34](/Users/hridyaagrawal/Honey/kelvin/crates/ax/src/ax/picture.rs:34), [views.rs:111](/Users/hridyaagrawal/Honey/kelvin/crates/ax/src/ax/picture/views.rs:111), [do_tool.rs:543](/Users/hridyaagrawal/Honey/kelvin/crates/ax/src/do_tool.rs:543) | `R2-07` flips `reproduces: false`; `lib.create` returns 0 PNGs by default and <0.2 s cold. |
| **P1-4** | Teach `fab_check.rs` to verify `delivery.json`; compact standalone `job.run` via `exports::receipt()`; stop STEP `.kicad_prl` side effect | [crates/plugins/src/export/fab_check.rs:325-327](/Users/hridyaagrawal/Honey/kelvin/crates/plugins/src/export/fab_check.rs:325-327), [exports.rs:71](/Users/hridyaagrawal/Honey/kelvin/crates/ax/src/do_tool/plan/exports.rs:71) | `R2-05` flips `reproduces: false`; `nc_fab_tamper_fails` stays `rc=5`. |
| **P1-5** | Resolve embedded SPICE directive in CLI `sch sim` & MCP `sim.run`, omit `signals[36]` on matched `brief: true`, add CLI route to default refusal & `SKILL.md` | [crates/ax/src/cli/sim.rs:108,212](/Users/hridyaagrawal/Honey/kelvin/crates/ax/src/cli/sim.rs:108), [crates/plugins/src/sim.rs:312,461](/Users/hridyaagrawal/Honey/kelvin/crates/plugins/src/sim.rs:312), [shell.rs:518](/Users/hridyaagrawal/Honey/kelvin/crates/ax/src/ax/shell.rs:518) | `R2-06` flips `reproduces: false`; `nc_sim_netlist_include_refused` stays `rc=3`. |
| **P2-1** | Fix `KELVIN_BINARY` (`current_exe()`), bundle `pcbnew` for release builds, return structured JSON from `cli::gate::holds`, add `KelvinCheckedSave` to `_kelvin.py`, guard schematic-only `api serve` | [crates/plugins/src/python.rs:58,64](/Users/hridyaagrawal/Honey/kelvin/crates/plugins/src/python.rs:58), [crates/ax/src/cli/gate.rs:19](/Users/hridyaagrawal/Honey/kelvin/crates/ax/src/cli/gate.rs:19), [crates/api/src/common.rs:52,192](/Users/hridyaagrawal/Honey/kelvin/crates/api/src/common.rs:52), [crates/api/python/pcbnew/_kelvin.py](/Users/hridyaagrawal/Honey/kelvin/crates/api/python/pcbnew/_kelvin.py:1) | `R2-08` flips `reproduces: false`; `nc_untrusted_python_refused` and `nc_offline_python_network_refused` stay green. |
| **P2-2** | Fix MCP `destructiveHint` on `render`/`open`, shrink repeat `open`, reject unknown `--*` flags in `kelvin mcp`, add macOS stock fallback, align silent no-op defaults & `recipes.tsv` | [crates/cli/src/surface.rs:91](/Users/hridyaagrawal/Honey/kelvin/crates/cli/src/surface.rs:91), [crates/cli/src/main.rs:63](/Users/hridyaagrawal/Honey/kelvin/crates/cli/src/main.rs:63), [crates/engine/src/project/paths.rs:90](/Users/hridyaagrawal/Honey/kelvin/crates/engine/src/project/paths.rs:90), [recipes.tsv](/Users/hridyaagrawal/Honey/kelvin/crates/engine/src/ax/recipes.tsv:1) | `R2-09` flips `reproduces: false`; `open` repeat `<= 120 B`. |

---

## 7. How to Rerun All Proofs

Runs completely offline in isolated temp directories (deleted on exit) and writes updated `findings.json` and `measurements.json` under the chosen output directory (~70 s):

```sh
KELVIN_OFFLINE=1 \
KELVIN_REF="$HOME/kelvin-ref" \
KICAD_STOCK_DATA_HOME=/Applications/KiCad/KiCad.app/Contents/SharedSupport \
python3 -I docs/audit/2026-12-16/round2/neon/probe.py \
  /Users/hridyaagrawal/kelvin-build/tmp-tokens16/first-checked \
  docs/audit/2026-12-16/round2/neon
```

A patched binary is ready for a paired token benchmark when `findings_reproduced` drops from `9/9` to `0/9` while `negative_controls_passed` remains `8/8` (plus the 3 new safety controls above).
