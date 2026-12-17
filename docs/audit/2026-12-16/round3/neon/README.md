# Round-3 Independent Audit: Path to <= 25% KiCad Tokens Across Entrypoints

**Reviewer:** Gemini 4 Neon (Round 3)
**Binary probed:** `/Users/hridyaagrawal/kelvin-build/target-tokens16/perf/kelvin` (SHA-256 `0e1340e0a59f0346bf5b0a36c58302a41119c8506b7122b94bb179c40396d50d`, built `2026-12-17T04:15:04Z`)
**Aggregate baseline:** [isolated-confirm.json](/Users/hridyaagrawal/Honey/kelvin/docs/audit/2026-12-16/sweeps/isolated-confirm.json)
**Repeatable offline proof:** [probe.py](/Users/hridyaagrawal/Honey/kelvin/docs/audit/2026-12-16/round3/neon/probe.py), [findings.json](/Users/hridyaagrawal/Honey/kelvin/docs/audit/2026-12-16/round3/neon/findings.json) (`9/9` reproduced), [measurements.json](/Users/hridyaagrawal/Honey/kelvin/docs/audit/2026-12-16/round3/neon/measurements.json) (`10/10` negative controls passed, 21 s runtime)

---

## 1. Executive Verdict: Aggregate <= 25% Is Achievable, Per-Family 1-Call Floors Are Not

In [isolated-confirm.json](/Users/hridyaagrawal/Honey/kelvin/docs/audit/2026-12-16/sweeps/isolated-confirm.json) (8 paired Sonnet 5.5 tasks), Kelvin passes `8/8` strict (`30.9%` wall time, `30.2%` output tokens, `39.9%` USD), yet spends **`38.47%` of KiCad's total tokens** (`2,548,352` vs `6,623,400`, median ratio `67.85%`, only `2/8` pairs `<= 25%`).

| Pair | Family | Kelvin resp/calls/err | KiCad resp/calls/err | Kelvin peak_in | KiCad peak_in | Kelvin total | KiCad total | Token ratio | USD ratio |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 01 | design | 11 / 11 / 0 | 37 / 36 / 1 | 22,172 | 104,817 | 168,300 | 2,460,309 | **6.8%** | 10.9% |
| 02 | library | 3 / 2 / 0 | 3 / 3 / 0 | 8,262 | 12,897 | 25,051 | 32,376 | **77.4%** | 60.2% |
| 03 | fabcheck | 5 / 4 / 0 | 4 / 3 / 0 | 16,536 | 8,609 | 64,965 | 30,375 | **213.9%** | 195.2% |
| 04 | review | 27 / 29 / 3 | 32 / 32 / 7 | 68,114 | 99,068 | 1,010,687 | 1,937,501 | **52.2%** | 70.9% |
| 05 | design | 31 / 36 / 4 | 33 / 32 / 1 | 63,250 | 87,213 | 1,146,716 | 1,784,958 | **64.2%** | 47.6% |
| 06 | route | 6 / 6 / 0 | 14 / 13 / 3 | 12,883 | 28,883 | 59,878 | 286,181 | **20.9%** | 18.8% |
| 07 | setup | 5 / 5 / 0 | 6 / 6 / 1 | 14,872 | 19,091 | 58,485 | 81,839 | **71.5%** | 60.2% |
| 08 | sim | 2 / 1 / 0 | 2 / 1 / 0 | 6,089 | 4,015 | 14,270 | 9,861 | **144.7%** | 112.7% |
| **ALL** | **8 pairs** | **90 / 94 / 7** | **131 / 126 / 13** | **68,114** | **104,817** | **2,548,352** | **6,623,400** | **38.5%** | **39.9%** |

Three structural truths govern getting to `<= 25%` (`<= 1,655,850` total tokens, aiming for `<= 1.0M` / `<= 15%` for margin):

1. **84.7% of Kelvin's tokens live in `04 review` (1.01M) and `05 design` (1.15M).** Even zeroing the other six pairs leaves `2,157,403 / 6,623,400 = 32.6%`. Hitting `<= 25%` aggregate requires cutting turns and errors in complex `design` and `review` sessions by more than half.
2. **Execution gains != token gains.** On `05 design`, Kelvin is `2.6x` faster (`181.0 s` vs `471.6 s`) and writes `3.45x` fewer output tokens (`16,096` vs `55,563`), yet spends `64.2%` of KiCad's total tokens because it still takes `31` model responses (`36` calls, `4` errors) rereading a `63k`-token prefix. Speeding up Rust engine execution saves wall time and zero tokens unless it eliminates a model response turn or shrinks the prefix carried into later turns.
3. **Hard mathematical floor on 1-call / 2-response families (`sim`, `fabcheck`, `library`).** On `08 sim`, both arms run `2` responses, `1` call, `0` errors. KiCad spends `9,861` tokens (`peak_input: 4,015`). Reaching `<= 25%` (`2,465` tokens across 2 responses) is physically below the host harness's own system prompt + Bash schema + user prompt + output floor (~`3,500-4,000` tokens/response). The same floor applies to `03 fabcheck` (`25% = 7,594`) and `02 library` (`25% = 8,094`). **However**, Kelvin is still leaving large, real wins on all four short families:
   - `08 sim` pays **`+2,074` tokens** at `peak_input` (`6,089` vs `4,015`) purely for Kelvin's `5,003 B` MCP startup (`tools/list` `4,122 B` + `instructions` `881 B`) + skill overhead on a shell-only task that called zero MCP tools.
   - `03 fabcheck` spent **`213.9%` of KiCad** (`64,965` vs `30,375`; `5` resp / `4` calls / `16.5k` peak) due to concrete product friction proved live below (`compact: false` default dumping `3.9 KB`, opaque `not_checked: 3` counts that force manual file reads, and external-folder refusals). Cutting it to 1 call (~`12k-15k` tokens) eliminates `~50k` wasted tokens.
   - `07 setup` (`58,485` = `71.5%`, `5` calls) CAN reach `<= 25%` (`<= 20,460` tokens) by eliminating setup envelope bloat, expanding `do {setup}` coverage beyond 6 pages, and removing case/retry friction.
   - `02 library` (`25,051` = `77.4%`, `2` calls) can drop to 1 call (~`12k` tokens, ~`37%` of KiCad) by fixing the `kelvin.lib.create` schema cliff.

**Overlap note:** The parent thread is already working on guide topics, naming collision pairs, and focused DRC/ERC rules. The proposals below target structural work-elimination fixes outside those three streams.

---

## 2. Reconciliation Against Round-1 and Round-2 Audits (`perf/kelvin` `0e1340e0`)

### Verified Fixed on `0e1340e0`
- **Pipelined MCP calls (Round-2 S-01):** `open` + two `search` calls sent concurrently all succeed in arrival order (`parallel_mcp.all_ok: true`).
- **`zone.fill` clearance deadlock (Round-2 S-02 / R2-01):** Tightening `min_clearance_mm` to `0.50` then `0.80` on a poured board auto-refills the zone in the same `do {setup}` call (`changed[1]: "zone fill: refilled 1 in this step (GND)"`, `persisted: true`).
- **JS `kelvin.setup` rule auto-approval:** `do {code: "return kelvin.setup({constraints: {min_track_mm: 0.35}})", save: true}` auto-approves via `exact_setup` and refills zones in 1 call.
- **In-script `kelvin.drc()` contradiction & raw zone UUIDs (Round-2 S-06 / R2-03):** Moving `R1` + `kelvin.drc()` matches `verify.drc`, and `changed` names `(GND)` instead of a 36-char UUID.
- **`build_failed` false `persisted: true` (Round-2 Opus #3):** Tight-board and bad-footprint counterexamples both return `persisted: false`, `blocked: true`, `build_failed`.
- **`delivery.json` verification in `fab.check` (Round-2 S-09):** Default `deliver {house: "kicad"}` now verifies `board_preflight: passed`, `export_drc_run: true` in `0.13 s`. STEP export no longer creates a stray `.kicad_prl`.
- **Simulation MCP `brief: true` signal bloat & embedded `.ac` (Round-2 S-10 partial):** MCP `--level all` `kelvin.sim.run({signals:["V(/lowpass)"], brief:true})` without `command` succeeds in `385 B` (no 36-signal list).
- **`lib.create({register: true})` default PNG (Round-2 S-08 partial):** Now defaults `picture: false` (`imgs: []`). `render {view: "3d", side: "back"}` works.
- **`checkpoint` + `expected_rules`, `query("setup", {})`, `min_track_width_mm`, `search "kelvin."` & `pcbnew.BOARD`, `KELVIN_BINARY`, macOS stock fallback, `plugin run --json` structured gate, `ladder.rs` sort key:** All verified fixed.

### Still Unaddressed or Regressed on `0e1340e0`
| Item | Status vs Round 2 | Live Measurement on `0e1340e0` | Source Pointer |
|---|---|---|---|
| MCP v2 startup size | **Regressed (+526 B vs R1)** | `4,122 B` tools + `881 B` instructions = **`5,003 B`** | [surface.rs:17-104](/Users/hridyaagrawal/Honey/kelvin/crates/cli/src/surface.rs:17-104), [text.rs:1-7](/Users/hridyaagrawal/Honey/kelvin/crates/ax/src/do_tool/text.rs:1-7) |
| MCP `open`/`render` annotations | **Unaddressed** | Both omit `destructiveHint: false` (default = `true`) | [surface.rs:91-99](/Users/hridyaagrawal/Honey/kelvin/crates/cli/src/surface.rs:91-99) |
| Skill install & JS plugin scaffold | **Regressed (+8 KB)** | Skill: **`832,010 B`** (`688 KB` ops `.d.ts`); JS scaffold: **`766,671 B`** | [install.rs:108-114](/Users/hridyaagrawal/Honey/kelvin/crates/ax/src/ax/install.rs:108-114) |
| Python `pcbnew` in release/perf builds | **Broken live** | `PYTHONPATH: null`, `ModuleNotFoundError: No module named 'pcbnew'` | [python.rs:54-63](/Users/hridyaagrawal/Honey/kelvin/crates/plugins/src/python.rs:54-63) |
| `build({holes, finish:{pour}})` | **Unaddressed** | `holes: 2` still holds `rules_changed` (`3,300 B`); **13 redundant GND tracks** routed before pour | [build.js:1100-1104](/Users/hridyaagrawal/Honey/kelvin/crates/plugins/src/build.js:1100-1104), [build.js:1224-1256](/Users/hridyaagrawal/Honey/kelvin/crates/plugins/src/build.js:1224-1256) |
| Bad footprint near candidates | **Unaddressed** | `TerminalBlock_bornier-3_P5.08mm` returns 0 candidates | [library.rs:551-553](/Users/hridyaagrawal/Honey/kelvin/crates/engine/src/ax/library.rs:551-553) |
| `feedback.rs` hint #1 | **Unaddressed** | First `next` hint is still `render {violation: 1}` | [feedback.rs:193-199](/Users/hridyaagrawal/Honey/kelvin/crates/ax/src/do_tool/feedback.rs:193-199) |
| `jobs.rs` default wait & `ladder.rs` budget | **Unaddressed** | `WAIT_SECONDS = 45`; ladder skipped on `stopped != null` or `repair` | [jobs.rs:16-20](/Users/hridyaagrawal/Honey/kelvin/crates/cli/src/jobs.rs:16-20), [ladder.rs:204](/Users/hridyaagrawal/Honey/kelvin/crates/engine/src/core/pcb_route_auto_job/ladder.rs:204) |
| `kelvin.inspect()` default `refill` | **Unaddressed** | Defaults `refill: false`, emitting `fill_note` | [inspect.js:22,65-67](/Users/hridyaagrawal/Honey/kelvin/crates/plugins/src/inspect.js:22) |
| `receipt.rs` repeated metadata | **Unaddressed** | Repeats `scope`, `coverage`, `library_checks` every turn | [receipt.rs:17-21](/Users/hridyaagrawal/Honey/kelvin/crates/ax/src/do_tool/receipt.rs:17-21) |
| `cli/sim.rs` embedded `.ac` & MCP default refusal | **Unaddressed** | `sch sim --signal --brief` fails (`rc=1`) without `--command`; MCP default omits CLI hint | [cli/sim.rs:105,212](/Users/hridyaagrawal/Honey/kelvin/crates/ax/src/cli/sim.rs:105) |
| Standalone `do {plan: [job.run]}` receipt | **Unaddressed** | `1,135 B` with 4 abs paths vs `290 B` / 0 abs paths when combined with `save` | [exports.rs:71](/Users/hridyaagrawal/Honey/kelvin/crates/ax/src/do_tool/plan/exports.rs:71) |
| `do {look}` dropped after `picture` | **Unaddressed** | `png_base64.is_empty()` silently drops explicit `look: true` | [do_tool.rs:557](/Users/hridyaagrawal/Honey/kelvin/crates/ax/src/do_tool.rs:557) |
| `setup.js` `INLINE_REPLY` & wrapper leak | **Unaddressed** | `constraints` (`533 B` > `512`) emits `r1` + paging hint (`1,028 B`); case error leaks `__kelvinSetupBrief` | [setup.js:7,135,257](/Users/hridyaagrawal/Honey/kelvin/crates/plugins/src/setup.js:7) |
| `kelvin ax query` nested array cap | **Unaddressed** | `board_stackup` dumps **`13,823 B`** unbounded | [ax/mod.rs:462-479](/Users/hridyaagrawal/Honey/kelvin/crates/ax/src/ax/mod.rs:462-479) |
| `ipc.pcbnew_gaps`, `cli/main.rs` flags, nm/mm `x`, attached parity, IPC `_kelvin.py` / `SetTextVariables` / `_shape_engine.py` | **Unaddressed** | `ipc.pcbnew_gaps` `2,690 B`; `--attach=49999` parsed as filename; `fp.x / find.x = 1e6`; `attached` omits `setup`/`deliver`/`job.run` | [ipc_docs.rs:105](/Users/hridyaagrawal/Honey/kelvin/crates/ax/src/ax/ipc_docs.rs:105), [main.rs:64-72](/Users/hridyaagrawal/Honey/kelvin/crates/cli/src/main.rs:64-72), [surface.rs:73-79,298](/Users/hridyaagrawal/Honey/kelvin/crates/cli/src/surface.rs:73-79), [common.rs:192](/Users/hridyaagrawal/Honey/kelvin/crates/api/src/common.rs:192), [_kelvin.py:1](/Users/hridyaagrawal/Honey/kelvin/crates/api/python/pcbnew/_kelvin.py:1) |

*(Note: 8 files in `crates/` were modified on disk after `perf/kelvin` compiled at `04:15Z`, including parent's in-flight edits in `inspect.js`, `shell.rs`, `surface.rs`, and `build.js`. All numbers above are measured directly on `0e1340e0` and checked against current source.)*

---

## 3. Concrete Blockers, Undiscovered Executable Examples & Minimum Viable Fixes

Ranked by expected work elimination and cached-token reduction across the real product.

### Priority 1: Eliminate High-Turn Leaks in Design & Review (`04` + `05` = 84.7% of tokens)

#### F-01 (`R3-04`). `kelvin.build({holes, finish:{pour}})` Self-Inflicts `rules_changed` and Routes GND Before Pouring
- **Observed live:** Building a brand new 6-part AMS1117 3.3 V breakout with `holes: 2` and `finish: {pour: {net: "GND", layers: ["F.Cu", "B.Cu"]}}` in one `do {create: true, save: true, code}` call:
  1. Holds with `blocked: true, persisted: false, rules_changed` (`3,300 B` reply) because [build.js:1103](/Users/hridyaagrawal/Honey/kelvin/crates/plugins/src/build.js:1103) places bare `MountingHole` footprints with `board_only: true` instead of `Mechanical:MountingHole` symbols (which carry `in_bom no, on_board yes` natively in KiCad).
  2. Routes **13 redundant `GND` tracks** before pouring ([build.js:1229](/Users/hridyaagrawal/Honey/kelvin/crates/plugins/src/build.js:1229) runs `board.autoroute` before `kelvin.board.pour` at line 1245), then burns 3 `zone.fill` passes and `leaveToPour` while still leaving 13 GND tracks behind.
  3. Bad-footprint counterexample (`TerminalBlock:TerminalBlock_bornier-3_P5.08mm`) returns 0 near candidates, forcing an extra `lib.find` turn.
- **Minimum viable fix:**
  1. Place mounting holes as `Mechanical:MountingHole` schematic symbols with the stock `MountingHole` footprint so parity holds with zero `board_only: true` override and zero `rules_changed` hold.
  2. When `finish.pour` is set, add and fill the pour zones *before* `board.autoroute` so the router skips pads already connected by the plane, then run one final refill only on damaged zones.
  3. In [library.rs:551-553](/Users/hridyaagrawal/Honey/kelvin/crates/engine/src/ax/library.rs:551-553), fall back to searching by library nickname + parsed pin count/pitch when exact footprint lookup misses.

#### F-02 (`R3-08`). Review & Recovery Turn Amplifiers: `render {violation: 1}` First, Double-Escaped `select`, `refill: false`, Repeated Check Boilerplate
- **Observed live:**
  1. `next_hints` ([feedback.rs:193-199](/Users/hridyaagrawal/Honey/kelvin/crates/ax/src/do_tool/feedback.rs:193-199)) still emits `render {violation: 1}` as hint #1 on every held/violating edit, luring agents into `640px` (`~600` vision tokens) turns that fix nothing.
  2. `do {job: "r1", select: "/review/findings"}` on `interf_u` returns a **JSON-escaped string inside TOON** (`result: "[{\"at_mm\":[123.825,...}]"`, `2,647 B`), wasting ~25% bytes on `\"` escapes and breaking human/model scanability.
  3. `kelvin.inspect()` defaults `refill: false` ([inspect.js:22](/Users/hridyaagrawal/Honey/kelvin/crates/plugins/src/inspect.js:22)), emitting `fill_note` that invites a redundant second DRC call.
  4. `receipt.rs:17-21` repeats `scope`, `coverage`, and `library_checks` on every single turn of a 30-turn session.
  5. `jobs.rs:16` still clamps default `WAIT_SECONDS` to `45 s` (below `finish.max_seconds = 60` and `LIMIT_SECONDS = 120`), and [ladder.rs:204](/Users/hridyaagrawal/Honey/kelvin/crates/engine/src/core/pcb_route_auto_job/ladder.rs:204) skips the retry ladder whenever pass 1 hits `time_limit` or `repair`.
- **Minimum viable fix:**
  1. Put deterministic repair hints (`opens`, `tidy_labels`, `expected_rules`, `drc.local`) *before* `render` in [feedback.rs:193-228](/Users/hridyaagrawal/Honey/kelvin/crates/ax/src/do_tool/feedback.rs:193-228); emit `render` only when no deterministic fix exists.
  2. Encode `do {job, select}` values as native TOON values rather than stringified JSON inside TOON.
  3. Default `refill: true` in `kelvin.inspect()` (with opt-out `refill: false`), and omit unchanged `scope`/`coverage`/`library_checks` in [receipt.rs:17-21](/Users/hridyaagrawal/Honey/kelvin/crates/ax/src/do_tool/receipt.rs:17-21) after the first check of a project.
  4. Raise `WAIT_SECONDS` to `120` in [jobs.rs:16](/Users/hridyaagrawal/Honey/kelvin/crates/cli/src/jobs.rs:16) and reserve 20% of `max_seconds` for the retry ladder in `ladder.rs`.

### Priority 2: Eliminate Short-Task Multipliers (`fabcheck` 213.9%, `library` 77.4%, `setup` 71.5%, `sim` 144.7%)

#### F-03 (`R3-05`). Why `fabcheck` Spent 213.9% of KiCad: Non-Compact Default, Opaque `not_checked` Counts, External-Folder Refusal, Verbose Standalone `job.run`
- **Observed live:**
  1. `kelvin.fab.check({folder: "fab_kic"})` (default `compact: false`, which `kelvin-delivery.md` still shows) dumps **`3,886 B`** (`3,640 B` on loose Gerbers) vs **`404 B`** (`366 B`) with `compact: true` — a **9.6x bloat**.
  2. Even with `compact: true`, clean deliveries report opaque `other_files: {not_checked: 3}` (JLCPCB: `not_checked: 7`, loose: `not_checked: 2`) **without listing the filenames**, while `SKILL.md` tells models to "Read unchecked items". That forces 2-3 follow-up calls to inspect `delivery.json`, PNGs, or run DRC on loose folders (`board_preflight: unchecked`).
  3. `kelvin fab check PROJECT FOLDER` refuses any folder outside the project directory (`rc=3`, ironic message `"bad output path (kelvin.fab.check)"` on a read-only check!), blocking a standard user workflow (`kelvin fab check . ../vendor-gerbers`).
  4. Standalone `do {plan: [{command: "job.run", ...}]}` for STEP returns **`1,135 B`** with **4 absolute paths**, vs **`290 B` / `0` absolute paths** when combined with `save: true`.
- **Minimum viable fix:**
  1. Default `compact: true` in [fab_check.rs](/Users/hridyaagrawal/Honey/kelvin/crates/plugins/src/export/fab_check.rs:279) (opt-in `all_files: true`).
  2. Replace opaque `not_checked: N` with `not_checked_files: ["delivery.json", ...]` (capped at 8) and add optional `board_drc: true` so a loose Gerber folder can run board preflight + Gerber/drill/assembly verification in **1 single call**.
  3. Allow read-only external `FOLDER` paths in [cli/fab_check.rs](/Users/hridyaagrawal/Honey/kelvin/crates/ax/src/cli/fab_check.rs:60) (CLI already runs outside MCP confinement).
  4. Route standalone `do {plan: [job.run]}` through [exports.rs:71](/Users/hridyaagrawal/Honey/kelvin/crates/ax/src/do_tool/plan/exports.rs:71) `receipt()`.

#### F-04 (`R3-01`). Shrinking the `5,003 B` Per-Response Base Tax & Fixing MCP `destructiveHint: true`
- **Observed live:** Default MCP v2 grew to **`5,003 B`** (`tools/list`: `4,122 B` across 4 tools + `instructions`: `881 B`). On 1-call shell tasks like `08 sim`, this accounts for most of the **`+2,074` token** `peak_input` penalty (`6,089` vs KiCad `4,015`). Across the 90 responses in `isolated-confirm.json`, every `1,000` tokens trimmed from the startup prefix saves **`~90,000` cache-read tokens** unconditionally. In addition, [surface.rs:91,99](/Users/hridyaagrawal/Honey/kelvin/crates/cli/src/surface.rs:91-99) omits `destructiveHint: false` on `open` and `render`, so strict MCP 2025-03-26 hosts treat both as destructive.
- **Minimum viable fix:**
  1. Fold `open` (already redundant with `do {path}`) and read-only `render` (or keep 2 tools: `do` + `search`, or 1 unified `do` accepting `render` and `search`) to cut `tools/list` by `1,500-2,300 B` (`~500-750` tokens/response).
  2. Set `destructiveHint: false` on `open` (when `discard != true`) and `render` (when `save` is absent or separate from overwrite), and add multi-view `render {views: [...]}` at `DEFAULT_SIZE = 480` ([picture.rs:34](/Users/hridyaagrawal/Honey/kelvin/crates/ax/src/ax/picture.rs:34)) to cut image tokens by 44% (`640 -> 480`).

#### F-05 (`R3-07`). `kelvin.lib.create` Five-Step Schema Cliff, Missing Auto-Registration, Path Repetition, and Dropped `look`
- **Observed live (executable example a model fails to discover):** Following `SKILL.md:515` (`kelvin.lib.create({library:"Local", name, package:dims, pins})`) on a new project hits a 5-error discovery wall:
  1. Passing `value` fails with `unknown part fields: value` and a manual-pad-only hint that omits `package` and `register`.
  2. Passing `library: "Local"` on a new project fails with `no footprint library table names the library "Local"`.
  3. Switching to `register: true` routes to `kelvin.parts.create`, which uses un-suffixed mm keys (`type`, `pins`, `pitch`, `body`, `span`, `lead_length`, `lead_width`), rejecting `kind`, `body_width`, and omitting `lead_length` one error at a time (`kelvin.help("kelvin.lib.create")` is `4,735 B`).
  4. On success, the reply repeats the full absolute project path **8 times** (`1,239 B`).
  5. Combining `picture: true` with `do {look: true}` silently drops `look` because [do_tool.rs:557](/Users/hridyaagrawal/Honey/kelvin/crates/ax/src/do_tool.rs:557) guards `look` on `png_base64.is_empty()`.
- **Minimum viable fix:**
  1. When `library` is not yet registered in `sym-lib-table`/`fp-lib-table`, auto-create and register `libs/<library>.kicad_sym` + `libs/<library>.pretty` (or default `library` to auto-registered `kelvin-parts`), removing the split between `library` and `register: true`.
  2. Accept `_mm` aliases (`pitch_mm`, `body_mm`, `span_mm`, `lead_length_mm`, `lead_width_mm`, `kind`) and compute standard IPC-7351 default `lead_length`/`lead_width` when omitted.
  3. Emit project-relative paths in `files` and `written`, and honor explicit `do {look}` even when `png_base64` is non-empty.

#### F-06 (`R3-06`). Simulation Surface Split: CLI Rejects Embedded `.ac`, Default MCP Omits Shell Fallback, `sim netlist` Refuses Active Circuits
- **Observed live:**
  1. `kelvin sch sim sallen_key.kicad_sch --signal 'V(/lowpass)' --brief` exits `1` (`--signal: needs --command`) even though the schematic embeds `.ac dec 10 1 1Meg` — while MCP `kelvin.sim.run` resolves the exact same embedded directive cleanly!
  2. At default `--level project`, `kelvin.sim.run` refuses (`507 B`) telling the agent only to restart with `--level all`, omitting the working shell command `kelvin sch sim --command ... --signal ... --brief` (`257 B`, `0.029 s`).
  3. `kelvin sim netlist` refuses any realistic semiconductor/analog circuit (`D1`, `.model`, `.param`, `.subckt`) with exit `3` (`only R, C, L, V and I elements are accepted`) and no hint pointing to schematic simulation.
- **Minimum viable fix:**
  1. In [cli/sim.rs:105,212](/Users/hridyaagrawal/Honey/kelvin/crates/ax/src/cli/sim.rs:105), resolve the schematic's embedded directive before validating `--signal`/`--brief`.
  2. Include the working `kelvin sch sim` shell fallback in the default-level refusal of `kelvin.sim.run` (or permit safe passive/embedded `kelvin.sim.run` at `--level project` when no `.include`/`.lib`/`.control` is present).
  3. When `sim netlist` refuses `.model`/active devices, hint `kelvin sch sim` for semiconductor/subcircuit schematics.

#### F-07 (`R3-09`). Setup Envelope Bloat (`INLINE_REPLY = 512`), Wrapper Leak, and Narrow `do {setup}` Coverage
- **Observed live:**
  1. Changing one constraint (`do {setup: {constraints: {min_track_mm: 0.20}}, save: true}`) produces a `1,028 B` reply with `result_id: r1` + paging `hint` because the `constraints` page is `533 B` (21 B over `INLINE_REPLY = 512` at [setup.js:7](/Users/hridyaagrawal/Honey/kelvin/crates/plugins/src/setup.js:7)).
  2. Case-colliding net class (`"Power"` vs `"POWER"`) leaks internal `globalThis.__kelvinSetupBrief(JSON.parse(...))` in the error trace.
  3. `do {setup}` covers only 6 of 28 setup pages (omitting `custom_rules` `.kicad_dru`, `predefined_sizes`, `board_severities`), forcing extra `search` + `code` turns on multi-rule configuration tasks.
- **Minimum viable fix:** Raise `INLINE_REPLY` to `2048` in [setup.js:7](/Users/hridyaagrawal/Honey/kelvin/crates/plugins/src/setup.js:7), strip `__kelvinSetupBrief` from error lines, and expose `custom_rules` + `predefined_sizes` through `kelvin.setup`.

### Priority 3: Cross-Entrypoint Context Bombs, Python Release Breakage, IPC, CLI & Attached Parity

#### F-08 (`R3-02`). `832 KB` Skill Install and `767 KB` JS Plugin Scaffold Context Bombs
- **Observed live:** `kelvin ax setup --install droid` drops **15 files / `832,010 B`** (`kelvin-operations.d.ts`: `687,999 B`, `kelvin.d.ts`: `77,492 B`, `kelvin-workflows.md`: `31,614 B`) into the skill directory. Every `kelvin plugin scaffold` copies **`766,671 B`** of those `.d.ts` files into `.kelvin/plugins/<id>/`. A single `Read` or workspace search adds `~180k` tokens to every remaining turn.
- **Minimum viable fix:** Stop writing `kelvin-operations.d.ts` and `kelvin.d.ts` in [install.rs:113-114](/Users/hridyaagrawal/Honey/kelvin/crates/ax/src/ax/install.rs:113-114) and in JS plugin scaffolds (keep `kelvin plugin api` on demand with `--filter <substr> --compact`).

#### F-09 (`R3-03`). Python `pcbnew` Broken in Non-Debug (`perf` / Release) Builds, Plus IPC, CLI & Attached Gaps
- **Observed live:**
  1. **Python release breakage:** On `/Users/hridyaagrawal/kelvin-build/target-tokens16/perf/kelvin`, a trusted Python plugin runs with `KELVIN_BINARY` set correctly, **but `PYTHONPATH: null` and `import pcbnew` crashes with `ModuleNotFoundError: No module named 'pcbnew'`** because [python.rs:60](/Users/hridyaagrawal/Honey/kelvin/crates/plugins/src/python.rs:60) gates the repo fallback on `cfg!(debug_assertions)` and no `python/pcbnew` sits next to the `perf` binary.
  2. **CLI unbounded dumps & flag bugs:** `kelvin ax query setup --args '{"page":"board_stackup"}'` dumps **`13,823 B`** (top-level-only pagination in [ax/mod.rs:462-479](/Users/hridyaagrawal/Honey/kelvin/crates/ax/src/ax/mod.rs:462-479)); `search {query: "ipc.pcbnew_gaps"}` dumps **`2,690 B`** in one string ([ipc_docs.rs:105](/Users/hridyaagrawal/Honey/kelvin/crates/ax/src/ax/ipc_docs.rs:105)); `kelvin mcp --attach=49999` and `--bogus` are parsed as project filenames ([main.rs:64-72](/Users/hridyaagrawal/Honey/kelvin/crates/cli/src/main.rs:64-72)); `kelvin.footprints()[0].x` (`87630000` nm) vs `kelvin.find({kind:"part"})[0].x` (`87.63` mm) still collides by `1,000,000x`.
  3. **IPC & Attached mode (source-verified):**
     - `KelvinCheckedSave` ([checked_save.rs:10](/Users/hridyaagrawal/Honey/kelvin/crates/api/src/pcb/checked_save.rs:10)) is still missing from [_kelvin.py](/Users/hridyaagrawal/Honey/kelvin/crates/api/python/pcbnew/_kelvin.py:1), returns raw TOON via `gate::holds`, and has no `expected_rules` field; `SetTextVariables` ([common.rs:192](/Users/hridyaagrawal/Honey/kelvin/crates/api/src/common.rs:192)) writes `.kicad_pro` immediately bypassing the save gate; `kelvin api serve` on `.kicad_sch` still prints `KELVIN_API_READY=1` (now with a stderr warning); [_shape_engine.py:26-35](/Users/hridyaagrawal/Honey/kelvin/crates/api/python/pcbnew/_shape_engine.py:26-35) spawns a hidden `kelvin api serve` for stateless geometry; [_board.py:959](/Users/hridyaagrawal/Honey/kelvin/crates/api/python/pcbnew/_board.py:959) does a full `_refresh()` after every `_flush()`.
     - Attached mode ([surface.rs:73-79,298-306](/Users/hridyaagrawal/Honey/kelvin/crates/cli/src/surface.rs:73-79), [attach.rs:478-510](/Users/hridyaagrawal/Honey/kelvin/crates/app/src/shell/attach.rs:478-510)) still lacks `setup`, `deliver`, `job.run`, and compact repeat `open_remote`, while dispatching 170+ unadvertised raw tools over the wire bypassing `do` compaction.
- **Minimum viable fix:** Bundle/stage `python/pcbnew` beside non-debug binaries (or embed/locate via build output); bound nested arrays recursively in `ax/mod.rs:trimmed()`; paginate `ipc.pcbnew_gaps`; reject unknown `--*` flags in `cli/main.rs`; expose `KelvinCheckedSave` + `expected_rules` in `_kelvin.py`; add compact repeat `open_remote` and `do {setup}` in attached mode.

---

## 4. Negative Controls (10/10 Passed) and Repeatable Proof

Every safety invariant holds on `0e1340e0` and must stay green after fixes (`findings.json` -> `negative_controls`):

| Control | Verified Behavior on `0e1340e0` | Status |
|---|---|---|
| `nc01_preview_zero_mutation` | `do {preview: true, code}` leaves `.kicad_pcb` SHA-256 identical | PASS |
| `nc02_held_save_skips_deliver_and_job` | Held `save: true` skips both `deliver` and `plan: [job.run]`, disk untouched | PASS |
| `nc03_rule_mismatch_held` | Wrong `expected_rules` returns `rule_mismatch`, `persisted: false` | PASS |
| `nc04_board_only_electrical_held` | `board_only: true` on `R1` still holds `rules_changed`, `persisted: false` | PASS |
| `nc05_fab_tamper_zip_fails` | Adding an extra Gerber to a delivered ZIP fails `kelvin fab check` (`rc=5`, `zip_differs`) | PASS |
| `nc06_fab_missing_mask_fails` | Deleting `B_Mask` from a loose Gerber set fails `kelvin fab check` (`rc=5`, `layer_missing`) | PASS |
| `nc07_sim_include_and_control_refused` | `.include /etc/hosts` and `.control` refused in `kelvin sim netlist` (`rc=3`) | PASS |
| `nc08_untrusted_python_refused` | Untrusted project Python plugin refused (`rc=2`) | PASS |
| `nc09_offline_python_network_refused` | `socket.getaddrinfo` blocked under `KELVIN_OFFLINE=1` (`rc=1`) | PASS |
| `nc10_plugin_run_drc_hold_preserves_disk` | `kelvin plugin run --json` DRC hold exits `3`, returns structured JSON, disk untouched | PASS |

### Reproduce Offline
```sh
python3 -I -B docs/audit/2026-12-16/round3/neon/probe.py \
  /Users/hridyaagrawal/kelvin-build/target-tokens16/perf/kelvin \
  /Users/hridyaagrawal/kelvin-build/tmp-tokens16/neon-round3-proof \
  docs/audit/2026-12-16/round3/neon
```
Expected on `0e1340e0`: `Findings reproduced: 9/9`, `Negative controls: 10/10`. As each fix lands, its `R3-*` entry flips `reproduces: false` while all 10 `nc*` controls remain `true`.

---

## 5. Limits of This Audit

- **No builds or production edits:** Probed the prebuilt binary `0e1340e0` (`04:15Z`); 8 files in `crates/` had subsequent working-tree edits (noted above) that could not be compiled or executed here.
- **No paid model runs or transcript reads:** Token projections rely on [isolated-confirm.json](/Users/hridyaagrawal/Honey/kelvin/docs/audit/2026-12-16/sweeps/isolated-confirm.json) aggregate totals and deterministic turn/byte accounting; no raw transcripts, benchmark harnesses, heldout specs, answers, or prompts were read.
- **No GUI / live attached app / live `kipy` / direct `kicad-cli`:** Attached mode and `pcbnew`/IPC internals (`_kelvin.py`, `_shape_engine.py`, `_board.py`, `attach.rs`) were verified from source and `kelvin api serve` startup rather than live GUI or `kipy` sessions, and `kicad-cli` was never invoked directly.
