# Live Attach Agent Efficiency Plan: Cutting Tokens, Turns, and Time by 5 to 10x

Date: 2026-12-18
Scope: `kelvin mcp --attach` interactive circuit design and PCB layout (Claude Code, Codex, and Agent Bar)
Target models: Claude Sonnet 5.5, Claude Fable 5.2, GPT-6.3 Astra

---

## 1. Verdict: Why Users See No Win Over KiCad in Live Layout

The user's report ("does not really reduce token count or time versus KiCad" in live design and layout) is accurate for the current `--attach` workflow. Four compounding mechanisms explain it, all visible in the code and in the raw `r5` benchmark traces (`~/kelvin-build/paired-isolated-1217/r5/`).

### 1.1 The published benchmark measured one-shot greenfield generation, not live layout

The published 56.3% token reduction and 4x speedup in `docs/ax/agent-tokens.md` came from file-mode `kelvin mcp` (`tools/ax/paired_client.py:43` refuses any argument other than `["mcp"]`). It never ran `--attach` (`docs/ax/agent-tokens.md:21`).

Even inside file mode, 75% of the total token advantage came from a single greenfield task (`02-design`, where one `kelvin.build({..., finish: true})` call created and routed the whole board: 131,162 tokens / 9 turns vs `kicad-skill`'s 926,352 tokens / 26 turns). Wherever a task left the `kelvin.build` greenfield path or stayed short, Kelvin lost or barely broke even:

| Task (`r5`) | Kelvin turns | Kelvin tokens | Kelvin wall | `kicad-skill` turns | `kicad-skill` tokens | `kicad-skill` wall | What happened |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `01-library` | 4 | 36,073 | 15.7 s | 5 | 48,855 | 18.5 s | Modest win; Kelvin paid +2,149 startup tokens/turn |
| `02-design` | 9 | 131,162 | 36.6 s | 26 | 926,352 | 355.9 s | One-shot `kelvin.build` golden path (75% of total savings) |
| `03-fabcheck` | 3 | 23,157 | 7.3 s | 3 | 16,931 | 6.1 s | **Kelvin lost (+36.8% tokens)**; never called MCP, still paid +2,147 tok/turn prefix |
| `04-design` | 25 | 589,201 | 78.0 s | 22 | 782,289 | 240.0 s | **Kelvin took MORE turns (25 vs 22)**; iterative layout exploded 4.5x over `02-design` |
| `05-sim` | 4 | 27,907 | 8.8 s | 4 | 28,354 | 6.5 s | **Tie (+35% slower)**; never called MCP, paid +2,149 tok/turn prefix |
| `06-route` | 5 | 45,572 | 12.4 s | 10 | 214,841 | 106.3 s | Strong win via `board.autoroute` |
| `07-setup` | 8 | 78,506 | 13.1 s | 5 | 70,070 | 16.1 s | **Kelvin lost (+12% tokens, 8 vs 5 turns)**; 5.5 KB guide + `net_classes` error + 4.6 KB `rule_diff` extra save turn |
| `08-review` | 9 | 89,137 | 27.1 s | 10 | 246,954 | 53.7 s | Win via structured inspection |

`04-kelvin` (`runs/04-kelvin/private/kelvin/design-sealed-4214772621284407583/transcript.jsonl`) is the closest trace in `r5` to real iterative board layout. `kelvin.build` finished the initial 12-part board in call C06 (0 opens, 21/21 routed). Then the agent had to do routine layout edits: widen power tracks (`VM`, `OUT1`, `OUT2`) to 0.5-0.6 mm via a `Power` net class, rip up and reroute, pour dual-layer `GND`, and resolve 2 starved thermals. Those layout edits alone burned **14 tool calls (C07 through C20)** and ~460K tokens because:
- `kelvin.build` refuses to move parts already on the board (`crates/plugins/src/build.js:1207-1211`).
- Kelvin has no intent-level live layout operations (no block placement, no net-class reroute-and-pour, no idempotent pour upsert, no thermal auto-repair).
- Exact `search` calls dumped 5-6 KB of KiCad dialog prose (`board_item.set_track_via_properties`: 5,979 B; `board.edit_zone`: 4,955 B; 6 searches totaled 22,020 B, re-read across 10-15 turns).
- `deliver: {folder: "fab"}` nested output under `fab/kicad-<hash>/`, forcing two extra Bash turns (C23-C24) at 39,000-token context (~78K cached input tokens).

### 1.2 Live `--attach` stacks approval stalls, double execution, 4x full checks, and 1440px PNG diffing onto every edit

Everything that hurt `04-kelvin` in file mode gets dramatically worse in `--attach`:
1. **Human click stalls by default:** `AgentMode::Review` is the default (`crates/app/src/shell/model.rs:250-260`, persisted per project in `crates/app/src/shell/agentbar/store.rs:39`). Every single edit stops and waits for an Accept click. Even after switching to `AgentMode::ApplyThenReview` ("Auto-apply"), `save` (`crates/app/src/shell/attach.rs:561`), `render {save}` (`attach.rs:466`), `vcs`/`project` writes (`attach/level.rs:101`), and in-script file writes (`plugins/run.rs:91, 228`) still block for human click approval. `do {setup}` also loses local exact-setup auto-approval in attach (`crates/ax/src/do_tool.rs:332`, `crates/cli/src/session/remote.rs:343-355`).
2. **4x full-design DRC/ERC + 2x disk `Engine::open()` on every edit:** `do` defaults to `verify: "both"` (`crates/ax/src/do_tool/parse.rs:189`). On every applied edit, `do_tool.rs:364-424` runs BOTH DRC and ERC on BOTH the live engine and the saved files on disk (`saved: true` and `saved: false`), even when a board-only edit never touched the schematic. `SavedFiles::read` (`crates/engine/src/ax/saved.rs:72-110`) has zero cache: it reads every project file from disk 4 times inside `stamp()` per check (8 full disk reads per edit), calls `Engine::open(path)` from scratch twice, and runs full board DRC + ERC (`per_rule: 1000`, `identities: true`). Kelvin's own incremental `Scene` DRC (`crates/engine/src/ax/scene.rs`) is bypassed whenever `Scope::Board` (`crates/engine/src/ax/check.rs:360`).
3. **Measured headless latency proves the multiplier** (measured with `r5-bin/kelvin mcp` on scratch copies, `KELVIN_OFFLINE=1`):
   - `pwm_dimmer_12v` (17 parts, no zones): `move (verify:none)` = **1.4 ms** vs default `move (verify:both)` = **133.6 ms** (**95x slower**) and **611.2 ms** on edit #2 (**436x slower** because `crates/cli/src/recovery.rs:182, 212` spawns a `.history` git baseline write after edit #1 and `before_write()` blocks edit #2 waiting on it).
   - `pic_programmer` (63 parts, 2L, zones): `drc.local` = 15.2 ms vs `move (verify:none)` = **98 ms** (forced synchronous zone refill: `crates/plugins/src/run.rs:64, 159`) vs `move (verify:both)` = **215-250 ms** (**990.6 ms** on edit #2).
   - `RoyalBlue54L-Feather` (4L, zones): `drc.local` = 66.6 ms vs `move (verify:none)` = **247.7 ms** vs `move (verify:both)` = **636.5 ms** (**1,266.2 ms** on edit #2).
   - `render {}` (640px): **450 ms cold** because `attach.rs:75` creates a second headless wgpu `Views` instance (`crates/ax/src/ax/picture.rs:573-579`), outputting **111-281 KB base64 PNG** (`motor-drv`: 132 KB, `StickHub`: 178 KB, `pic_programmer`: 224 KB, `RoyalBlue54L`: 281 KB).
4. **Attach-only wasted CPU/GPU work per edit:**
   - `propose()` (`crates/app/src/shell/attach.rs:732-799`) clones `engine.aside()` and executes the whole command batch in a background thread, then `proposed()` checks `auto_review` at line 797, discards the preview, and executes the entire batch a second time in `apply_agent_now()`.
   - `plugins/run.rs:260` computes a full before/after `ghost::inspect()` board diff (`plugins/ghost.rs:41`) BEFORE `plugin_finished` checks `auto_review` (`run.rs:228`) and throws it away.
   - `review_tick()` (`crates/app/src/shell/attach/review.rs:42, 124-155`) clones `engine.aside_for_changes()`, reloads the saved board from disk, diffs every item, and renders a **1440px PNG diff strip** on every mid-run revision increment.
   - Scripts in attach mode bounce the engine between UI and worker threads in `STEP = 1.5 ms` / `AWAY = 5 ms` / `BATCH = 50 ms` slices (`crates/app/src/shell/plugins/run.rs:17-18`, `crates/plugins/src/run.rs:29`).
   - `attach/observe.rs:36-50` builds all 4 check inputs synchronously on the UI thread, then runs them sequentially on one thread while blocking every other attach event (`attach.rs:264`).
   - `attach/wire.rs:346-350` polls `answer.recv_timeout(100ms)` + `poll_line(20ms)` per call.
   - Agent Bar spawns a brand-new `claude -p --resume` or `codex exec resume` AND a brand-new `kelvin mcp --attach` process on every user message (`crates/app/src/shell/agentbar/agents.rs:205-279`), wiping `Keys`, `result_id` snapshots, `last_check`, and `Views` GPU caches on every turn.

### 1.3 Strong-model dynamics (Claude Fable 5.2 and GPT-6.3 Astra): why KiCad closes the gap

In `r5`, Sonnet 5.5 lost badly on `02-kicad-skill` and `04-kicad-skill` largely because of avoidable Python/S-expr/CLI errors (6 errors in `02-kicad-skill`, 4 errors in `04-kicad-skill` such as BSD `sed -i` syntax and JSON key typos, and writing a custom Python A* router in `06-kicad-skill`).

Stronger models (Fable 5.2 and Astra 6.3) change the balance in three ways:
1. **They write clean `pcbnew`/`kipy`/S-expr Python on try 1.** A 20-turn Sonnet 5.5 KiCad loop collapses to 5-10 turns on Fable 5.2 or Astra 6.3, with zero MCP startup tax (`T0 ~ 3,850` vs Kelvin's `~6,057`), zero approval stalls, and zero 4x-DRC-per-edit overhead.
2. **They STILL hit every Kelvin structural tax.** Even a zero-error Fable 5.2 or Astra 6.3 agent in Kelvin `--attach` still pays:
   - +2,149 startup tokens on every turn;
   - 5-6 KB exact `search` responses to discover low-level KiCad-era command schemas (`board_item.set_track_via_properties`, `board.edit_zone`, `board.place_footprints`);
   - multi-turn read -> edit -> DRC -> ripup -> reroute -> pour -> thermal-fix ping-pong because Kelvin exposes low-level geometry primitives instead of intent-level layout solvers;
   - synchronous refill + 4x full DRC/ERC + attach approval/preview/PNG-strip stalls on every edit;
   - verbose JS/JSON/UUID/nm arguments that inflate output tokens (which dominate both latency and cost on frontier reasoning models).
3. **Where Kelvin can beat KiCad by 5 to 10x regardless of model:** Even a superhuman model in KiCad cannot escape writing hundreds to thousands of output tokens of raw geometric Python/S-expr coordinates and iterating through `kicad-cli` / `kipy` DRC cycles, because KiCad has no transactional intent-level layout engine, no courtyard-legalizing block placer, no integrated route+pour+thermal convergence solver, and no delta-only spatial wire protocol.

### 1.4 Theoretical minimum vs current reality (20-part live layout ECO or block floorplan)

| Metric | Current Kelvin `--attach` | KiCad + Fable 5.2 / Astra 6.3 | Theoretical floor | Target Kelvin `--attach` (after plan) |
| --- | --- | --- | --- | --- |
| Turns | 18-25 | 6-12 | 2 | **2-3** (3-5x fewer than KiCad, 7-10x vs today) |
| Total tokens | 450K-650K | 120K-300K | 12K-20K | **18K-35K** (5-10x fewer than KiCad, 15x vs today) |
| Output tokens | 5K-8K | 8K-25K | 400-1,000 | **600-1,500** (10-15x fewer than KiCad) |
| Wall-clock time | 75-180 s + human stalls | 45-150 s | 6-12 s | **8-18 s** (4-8x faster than KiCad, 0 approval stalls) |

---

## 2. Ranked List of Improvements

Ranked strictly by combined impact on tokens, turns, and wall-clock time in live `--attach` layout across Sonnet 5.5, Fable 5.2, and Astra 6.3.

---

### Rank 1: Intent-Level Live Layout Primitives and Server-Side Convergence Loops (`kelvin.layout`, `kelvin.decouple`, `kelvin.fanout`, `kelvin.converge`)

- **Problem:** Kelvin automates greenfield creation (`kelvin.build`) but drops the agent onto 318 low-level KiCad-era geometry commands the moment a board already exists. Every live layout goal (floorplanning a functional block, placing bypass capacitors on IC power pins, aligning connectors to a board edge, widening a power net class and rerouting cleanly through copper pours, or fixing starved thermals) forces 5 to 15 LLM turns of coordinate math, UUID lookups, error recovery, and trial-and-error DRC loops.
- **Evidence:**
  - `crates/plugins/src/build.js:1207-1211`: `kelvin.build` explicitly refuses to move parts already on the board (`"already on the board. Move with board.set_footprint_properties"`).
  - `crates/engine/src/core/pcb_autoplace.rs:168-195`: `board.place_footprints` demands raw UUIDs and nanometres, takes no rotation, and performs no courtyard legalization or ratsnest optimization.
  - `~/kelvin-build/paired-isolated-1217/r5/runs/04-kelvin/private/kelvin/design-sealed-4214772621284407583/transcript.jsonl` calls C07-C20: widening 3 power nets + dual-layer GND pour + fixing 2 starved thermals took **14 tool calls (~460K tokens)**, including 2 error rollbacks (`kelvin.board.pour` refusing existing zones at C11; `net_classes.set` rejecting missing `Default` at C15), a failed autoroute blocked by un-deleted zones at C16 (5 opens), manual ripup of tracks+vias+zones at C17, re-pour at C18, and manual zone edit at C20.
  - Even with 318 layout/board/item commands (`kelvin mcp --full-tools`), none combine placement legalization + routing + zone management + DRC repair in a single transactional step.
- **Proposed change (3-stage path):**
  - **Stage 1 (Core live-layout intent ops, M):**
    1. Make `kelvin.board.pour` idempotent/upsert (`mode: "upsert"` default) with `thermal: "auto"` (automatically upgrades starved pads to `solid` or increases spoke width/adds stitching vias within DRC rules when `starved_thermal` fires).
    2. Add `kelvin.board.reroute({nets|classes|box, suspend_zones: true, refill: true, fix_thermals: true})`: atomically updates net-class assignments if given, rips up only affected nets (or full board if `all: true`), suspends conflicting zones during routing, routes, refills zones, and repairs starved thermals in **one** call.
    3. Add `kelvin.layout.place_group({parts, anchor, side, edge, spacing_mm, align, rotate, legalize: true, lock_others: true})`: places a functional block relative to an anchor part, board edge, or bounding box using refdes (never UUIDs) and mm, minimizing ratsnest wirelength while guaranteeing zero courtyard overlap and zero board-edge violation via deterministic Rust legalization.
    4. Add `kelvin.layout.decouple({ic, caps, max_dist_mm, via_fanout: true})`: finds each capacitor's target power/ground pins on `ic`, places each cap oriented toward the nearest matching pin within `max_dist_mm` with courtyard clearance, and drops short power/GND fanout vias.
  - **Stage 2 (Bus/connector fanout and block floorplanner, L):**
    5. Add `kelvin.layout.fanout({part, style: "bga"|"qfn"|"connector", pitch_mm, layers, escape_dir})`: deterministic escape routing for dense ICs and edge headers (dogbone vias, staggered escape rows, length-matched bus stubs).
    6. Add `kelvin.layout.floorplan({blocks: [{name, parts, region|near|edge}], keepouts, objective: "ratsnest"|"compact"})`: force-directed + simulated-annealing / legalization block placer in Rust that lays out an entire 20-100 part board or re-packs an ECO region in <500 ms with zero overlaps and returns only the block bounding boxes and wirelength improvement.
  - **Stage 3 (Server-side convergence loop `kelvin.converge`, L):**
    7. Add `kelvin.converge({goals, budget_s: 15, max_iters: 8, lock: [...]})`: executes a deterministic **place/nudge -> ripup/reroute -> pour -> incremental DRC -> targeted repair** loop entirely inside Rust on a single tool call:
       - If autoroute leaves opens in a congested channel, automatically nudges unlocked non-anchor neighbors by 0.5-2.0 mm to open a channel and retries.
       - If DRC reports `clearance` or `silk_over_copper` or `starved_thermal` or `solder_mask_bridge`, applies deterministic local repairs (shove track, adjust silkscreen label box, widen/solidify thermal or drop stitching via) and re-checks incrementally via `Scene`.
       - Stops early as soon as `opens == 0 && drc_errors == 0`, or returns a minimal structured blocker report (`blocked_at_mm`, `congested_nets`, `tightest_gap_mm`) so the model only intervenes on real design trade-offs.
- **Expected saving:**
  - Collapses `04-kelvin` C07-C20 from **14 turns / ~460K tokens** to **1-2 turns / ~25K-40K tokens** (**~90% reduction on the layout phase**).
  - On a 20-50 part live layout/re-layout task, cuts **12-20 turns -> 2-3 turns** (5-8x fewer turns), **350K-550K tokens -> 25K-45K tokens** (10-15x fewer tokens vs current Kelvin; **5-8x fewer tokens than KiCad even on Fable 5.2 / Astra 6.3** because those models must emit and debug raw Python geometry scripts across multiple turns).
  - Wall-clock: replaces 10+ model round trips (~5-12 s each on frontier reasoning models = 50-120 s) with 0.5-6 s of native Rust solver time.
- **Effort:** `L` (Stage 1: `M`, Stage 2: `L`, Stage 3: `L`).
- **Risk:** Medium. Poorly bounded convergence loops could move user-locked parts or mask genuine electrical trade-offs. Mitigate by requiring explicit `lock` lists (defaulting to locking connectors/mounting holes/user-pinned parts), strict wall-clock and iteration caps (`budget_s`, `max_iters`), atomic undo/checkpoint per call, and returning exact moved-part deltas.
- **Files to change:**
  - `crates/engine/src/core/pcb_autoplace.rs` (legalizer, block floorplanner)
  - `crates/engine/src/core/pcb_place_near.rs`, `crates/engine/src/core/pcb_fanout.rs` (decouple + connector/IC fanout)
  - New `crates/engine/src/core/pcb_converge.rs` (bounded server-side repair loop using `crates/engine/src/ax/scene.rs`)
  - `crates/plugins/src/build.js` + new `crates/plugins/src/layout.js` (JS bindings `kelvin.layout.*`, upsert `kelvin.board.pour`, `kelvin.board.reroute`, `kelvin.converge`)
  - `crates/plugins/kelvin.d.ts`, `crates/ax/src/codemode.rs`
- **How to prove it:**
  - Replay `04-design` (`design-sealed-4214772621284407583`) and the 3 new live `--attach` benchmark tasks (Section 3) before and after Stage 1, Stage 2, and Stage 3 across Sonnet 5.5, Fable 5.2, and Astra 6.3. Pass bar: `04-design` drops from 25 turns / 589K tokens to <= 8 turns / <= 95K tokens; live layout tasks complete in <= 4 turns and <= 5x fewer tokens than `kicad-skill`/`kicad-ipc`.

---

### Rank 2: Compact Board Layout DSL (`do {dsl: "..."}`) Replacing Verbose JS, JSON, UUIDs, and Nanometres

- **Problem:** Even when an agent knows the exact intent, driving Kelvin requires writing JavaScript wrapped in JSON strings, fetching opaque UUIDs via `kelvin.find(...)`, converting every coordinate with `mm(...)`, and handling heterogeneous argument shapes across `kelvin.apply("board_item.set_track_via_properties", ...)` vs `kelvin.setup(...)` vs `kelvin.board.pour(...)`. Output tokens are the slowest and most expensive tokens on frontier models (5x input price on Claude; 30-80 tok/s generation latency), and boilerplate creates avoidable syntax/argument retries.
- **Evidence:**
  - `04-kelvin` C10 wasted an entire turn just probing the schema of `kelvin.find({kind:"track"})` to learn the field names `id`, `net`, `width`.
  - `04-kelvin` C11-C12 needed 4 lines of JS filtering, UUID extraction, `mm(0.6)` conversion, and `kelvin.apply("board_item.set_track_via_properties", {selection: ids, width: mm(0.6)})` just to widen 3 power nets (~140 output tokens + 5,979 B `search` call beforehand).
  - `crates/engine/src/core/pcb_autoplace.rs:177-195` requires UUIDs and integer nanometres in `board.place_footprints`.
  - `crates/ax/src/do_tool/parse.rs` accepts `code` (JS) or `plan` (verbose JSON array of `{command, args}`), neither of which is token-dense for spatial layout.
- **Proposed change (2-stage path):**
  - **Stage 1 (Write DSL compiled server-side in Rust, M-L):** Add a `dsl` parameter to `do` (`do {dsl: "..."}`) parsed directly in Rust into atomic engine transactions (no JS QuickJS startup, no frame-slicing, no UUID lookups, all dimensions in mm by default, all targets by refdes/net/class/pin/glob). Example covering ALL of `04-kelvin` C07-C20 in ~48 tokens instead of 14 turns / ~1,800 output tokens:
    ```text
    class Power w=0.5 clr=0.2 nets=/VM,/OUT1,/OUT2
    place J1 edge=left; place J2 edge=right
    decouple U1 caps=C1,C2 max=2.5
    ripup tracks,vias
    route all max=15s
    pour GND layers=F.Cu,B.Cu thermal=auto
    converge max=6
    ```
    Core grammar (about 18 verbs, fits in a 25-line cheat sheet):
    - Placement: `place <refs> at=(x,y[,rot]) | near=<ref>[.N|.S|.E|.W] [gap=mm] | edge=N|S|E|W [align=center] [side=F|B] [lock]`
    - Groups & spacing: `group <refs> pack [gap=mm] [orient=ratsnest]`, `align <refs> x|y|top|bottom|left|right`, `distribute <refs> x|y [gap=mm]`
    - High-level electrical layout: `decouple <ic> caps=<refs> [max=mm] [vias]`, `fanout <ref> [style=dogbone|escape]`, `class <name> w=<mm> [via=<d>/<h>] [clr=<mm>] nets=<globs>`
    - Copper & convergence: `ripup <nets|class:X|box|all>`, `route <nets|class:X|all> [w=mm]`, `pour <net> layers=<L,...> [thermal=relief|solid|auto]`, `keepout <box> layers=<L,...> forbid=<...>`, `converge [max=N] [lock=<refs>]`
    - Queries & control: `lock|unlock <refs>`, `silk tidy`, `save [deliver=fab]`.
    - Compile errors report the exact 1-based line and the valid grammar line in <120 bytes (never dumping a 5 KB doc).
  - **Stage 2 (Bidirectional DSL board-slice reads, M):** Add `open {format: "dsl"}` / `do {dsl: "read [box|block|summary]"}` that projects board state in the exact same line notation (~10-15 tokens per component vs ~80-120 tokens in JSON/TOON):
    ```text
    board 50x35mm 2L (F.Cu,B.Cu) opens=0 drc=0
    parts: U1(HTSOP-8)@25,17.5r0 J1(Term2)@5,17.5r0* C1(0805)@21,14r90 ...
    classes: Default(w=0.2,clr=0.2) Power(w=0.5,clr=0.2:VM,OUT1,OUT2)
    zones: GND[F.Cu,B.Cu,filled]
    ```
    Because read and write share one canonical representation, the model can read a 30-part board in ~450 tokens and emit a full re-layout in ~90 output tokens with zero schema discovery.
- **Expected saving:**
  - **4 to 8x fewer output tokens** on layout edits (e.g., 15-part placement + align + class + route + pour: ~90 output tokens in DSL vs ~900-1,400 tokens in JS/JSON or ~2,000-4,000 tokens in KiCad Python).
  - **Eliminates 90% of `search` calls** during layout (zero UUID probing, zero command-name hunting).
  - **Faster wall-clock on Fable 5.2 and Astra 6.3:** saving 1,500-3,000 output tokens saves 25-60 seconds of pure token generation time per task, plus skips QuickJS execution (`crates/app/src/shell/plugins/run.rs`).
- **Effort:** `L` (Stage 1 parser + compiler: `M`; Stage 2 bidirectional reader + full verb set: `M`).
- **Risk:** Low-Medium. Models already know JavaScript/Python; a bespoke DSL fails if its grammar is quirky or undocumented. Keep the grammar tiny (<= 20 self-evident `verb target key=val` statements), put the entire 15-line grammar directly in the compact skill/guide, keep `code` (JS) as the full escape hatch for arbitrary logic, and return exact line-level grammar corrections on syntax mistakes.
- **Files to change:**
  - New `crates/engine/src/ax/dsl.rs` (lexer, parser, compiler to `Call`/intent ops, bidirectional board-slice formatter)
  - `crates/ax/src/do_tool/parse.rs`, `crates/ax/src/do_tool.rs` (`dsl` field on `do`)
  - `crates/cli/src/surface.rs`, `crates/ax/src/ax/surface.rs` (schema + attached arg allowlist)
  - `crates/app/src/shell/attach.rs` (direct Rust execution of compiled DSL without QuickJS frame-slicing)
- **How to prove it:**
  - Measure token counts (input + output) and generation wall-clock on the 3 live layout benchmark tasks (Section 3) comparing `do {code}` vs `do {dsl}` on Sonnet 5.5, Fable 5.2, and Astra 6.3. Pass bar: >= 3x output-token reduction, <= 1 syntax error per 20 DSL lines, >= 40% fewer `search` calls.

---

### Rank 3: Zero-Stall Trusted Live Mode and Eliminating Attach Double-Execution, Frame-Slicing, and Per-Revision 1440px PNG Renders

- **Problem:** In `--attach` mode, the app itself stalls and multiplies latency on every agent edit through five independent attach-only bottlenecks that never appear in file-mode benchmarks:
  1. Approval click stalls on every edit (`Review` default) and on every `save`/`setup`/`render {save}`/file-write even in `Auto-apply`.
  2. Double execution of `plan`/`edit` batches when `auto_review` is active.
  3. Full board `ghost::inspect()` diff computed and immediately discarded in `auto_review`.
  4. Full `engine.aside_for_changes()` clone + disk reload + **1440px PNG diff strip render** triggered on every mid-run revision increment.
  5. Frame-sliced 1.5 ms / 50 ms JS execution bouncing the engine across UI frames, plus 100 ms / 20 ms wire polling jitter.
- **Evidence:**
  - Default approval stall: `crates/app/src/shell/model.rs:250-260` (`AgentMode::Review` default), persisted per project in `crates/app/src/shell/agentbar/store.rs:39`.
  - Remaining stalls in `ApplyThenReview`: `crates/app/src/shell/attach.rs:561` (`"save" if mode == ApplyThenReview => propose_file_call`), `attach.rs:466` (`render {save}`), `attach/level.rs:101` (writes outside board/sch), `plugins/run.rs:91, 228` (scripts writing files), `crates/ax/src/do_tool.rs:332` (`keys.local == false` in attach disables exact-setup auto-approval; verified in `crates/cli/src/session/remote.rs:343-355`).
  - Double execution of `plan`/`edit`: `crates/app/src/shell/attach.rs:732-744` clones `engine.aside()` and runs `aside.preview_batch_staged(...)` on a worker thread, then `attach.rs:797-798` checks `if self.auto_review(session) && in_memory_only(&calls)` and calls `self.apply_agent_now(...)`, discarding the preview and running the entire batch a second time.
  - Wasted ghost diff: `crates/app/src/shell/plugins/run.rs:260` calls `ghost::inspect(engine, parked)` (`crates/app/src/shell/plugins/ghost.rs:41-85`, full board snapshot + `ghost_diff::pieces`) unconditionally before `plugin_finished()` checks `auto_review` at `run.rs:228` and discards `seen`.
  - Per-revision 1440px PNG render: every edit calls `record_run_step()` (`attach/review.rs:92`), activating `RunCard`; on the next frame, `review_tick()` (`attach/review.rs:124-155`) sees the new revision, clones `engine.aside_for_changes()`, reads the saved files from disk, diffs every item, and renders `StripOptions { dark, crops: 1, longest: Some(1440) }` (`attach/review.rs:42`) on EVERY single edit during an active agent run.
  - Frame-sliced JS execution: `crates/app/src/shell/plugins/run.rs:17-18` (`STEP = 1500us`, `AWAY = 5ms`), `crates/plugins/src/run.rs:29` (`BATCH = 50ms`), yielding back to the UI frame loop every 50 ms even when the user is waiting on the agent.
  - Wire polling jitter: `crates/app/src/shell/attach/wire.rs:346-350` loops `answer.recv_timeout(100ms)` then `poll_line(20ms)`.
  - UI-thread work after every edit: `crates/app/src/shell/mod.rs:1425-1468` (`refresh_after`) synchronously runs `refresh_documents`, `rebuild_footprint`, `rebuild_symbol`, `net_navigator::refresh`, `net_inspector::refresh`, `search_pane::refresh` on the UI thread after every intermediate edit.
- **Proposed change:**
  1. **Add `AgentMode::TrustedLive` (or make `Auto-apply` truly zero-stall with reversible project checkpoints):**
     - When enabled (one-click toggle in Agent Bar, or `--trust-project` / project setting; reversible via existing single-click "Undo whole run" / `.history` checkpoint), allow in-memory edits, in-project `save`, in-project `render {save}`, and `do {setup}` (within declared rule bounds) without human click stalls. Keep approval gates strictly for out-of-project paths, external network/shell actions, and destructive overwrites outside the project folder.
     - Automatically take a lightweight in-memory + git/checkpoint baseline at run start so the user keeps full 1-click rollback authority after the run completes (satisfying `docs/design-bar.md` review authority without mid-turn stalls).
  2. **Eliminate double execution in `propose()` (`attach.rs:717-799`):** Check `self.auto_review(session) && in_memory_only(&calls)` BEFORE cloning `engine.aside()` and spawning `preview_batch_staged`. Go straight to `apply_agent_now`.
  3. **Skip `ghost::inspect()` when auto-applying (`plugins/run.rs:260`):** Pass `need_ghost: !self.auto_review(session)` into finish handling so `ghost::inspect` only runs in `AgentMode::Review`.
  4. **Defer `review_tick()` 1440px PNG diff strip (`attach/review.rs:42, 124-155`):** Never clone the engine or render a 1440px PNG while an agent turn/run is actively executing. Mark the review card dirty with cheap diff counts (`added/modified/removed` already produced by `Applied.diff`), and only render the 1440px PNG lazily when the agent run becomes idle (debounced >= 1.5 s) or when the user opens the Review drawer.
  5. **Run attach scripts/DSL off the UI frame loop without 50 ms ping-pong:** Execute agent scripts on a dedicated background worker holding a moved/swapped `Engine` (or fast snapshot+commit), posting lightweight progress events to the UI thread instead of `STEP = 1.5 ms` / `BATCH = 50 ms` frame yields. Only trigger full `net_navigator`/`net_inspector`/`search_pane` UI refreshes (`shell/mod.rs:1461-1463`) on a throttled cadence (e.g., max 4 Hz during a burst, plus once at turn completion).
  6. **Event-driven wire transport (`attach/wire.rs:346-372`):** Split `TcpStream` into a dedicated reader thread (handling `cancel` and pipelined calls immediately) and a response writer fed by a blocking `mpsc::Receiver`, eliminating the 100 ms / 20 ms poll timeout completely.
- **Expected saving:**
  - **Eliminates 100% of human approval stalls** during trusted interactive sessions (turns minutes of idle wait into 0 s).
  - **Cuts attach per-edit overhead by 200-800 ms per call** (removing 1440px PNG render, second `preview_batch_staged`, `ghost::inspect`, 50 ms script-yield jitter, and 100 ms wire-poll jitter). Over a 10-edit session, saves 3-8 seconds of pure app overhead and frees GPU/CPU contention on the user's desktop.
  - **Saves 1-2 turns per setup/save flow** in attach mode by unifying exact-setup approval with file mode.
- **Effort:** `M`.
- **Risk:** Medium for `TrustedLive` (trust boundary). Mitigate by keeping `TrustedLive` scoped strictly to files inside `engine.design().dir` (already enforced by `kelvin_plugins::inside` and `attach/benchmark.rs:47-48`), maintaining the run-level rollback card, and never relaxing out-of-project path checks.
- **Files to change:**
  - `crates/app/src/shell/model.rs`, `crates/app/src/shell/agentbar/menus.rs`, `crates/app/src/shell/agentbar/store.rs`
  - `crates/app/src/shell/attach.rs`, `crates/app/src/shell/attach/level.rs`, `crates/app/src/shell/attach/review.rs`, `crates/app/src/shell/attach/wire.rs`
  - `crates/app/src/shell/plugins/run.rs`, `crates/app/src/shell/mod.rs`
  - `crates/ax/src/do_tool.rs` (`exact_setup` policy in trusted attach)
- **How to prove it:**
  - Instrument `kelvin-app --bench-agent-host` (`crates/app/src/shell/attach/benchmark.rs`) to log per-call `wire_ms`, `exec_ms`, `ghost_ms`, `review_strip_renders`, and `approval_stalls`. Run a 10-step live placement+edit sequence on `pic_programmer` and `RoyalBlue54L-Feather`: verify `approval_stalls == 0`, `review_strip_renders <= 1` (at idle only), and per-call app overhead drops from >250 ms to <15 ms.

---

### Rank 4: Speculative Incremental Background DRC, Cached Saved-File Baseline, and Lazy Zone Refill

- **Problem:** Every single `do` edit pays a massive synchronous tax: 2x disk `Engine::open()`, 8x full-file `std::fs::read` hashing, 4x full-design DRC/ERC runs (including ERC on board-only edits), synchronous copper zone refill even when the next step rips up tracks or moves another part, and a 600-1,000 ms `.history` git baseline block on edit #2.
- **Evidence:**
  - `crates/ax/src/do_tool/parse.rs:189`: `verify` defaults to `Verify::All` (`"both"`).
  - `crates/ax/src/do_tool.rs:364-424`: loops over both `("drc", false, facts.board)` and `("erc", true, facts.schematic)` for every applied edit, calling `check(..., saved: true)` and `check(..., saved: false)` for each.
  - `crates/engine/src/ax/saved.rs:72-110`: `SavedFiles::read` calls `stamp()` 4 times (each hashing `std::fs::read(file)` for every project file), calls `Engine::open(path)` from scratch, and runs full DRC/ERC (`run_aside()`), with **zero cache** between edits even though the saved files on disk have not changed since open or last save.
  - `crates/engine/src/ax/check.rs:360`: `Scope::Board => None` explicitly bypasses Kelvin's incremental DRC `Scene` (`crates/engine/src/ax/scene.rs`), even though `Scene` already implements fast localized DRC updates.
  - `crates/plugins/src/run.rs:64, 159`: `Script::agent` hardcodes `refill: true`, forcing `engine.refill_damaged()` synchronously at the end of every script (`04-kelvin` C14 refilled 2 GND zones immediately after deleting all tracks to reroute!).
  - `crates/app/src/shell/attach/observe.rs:36-50`: calls `kelvin_ax::ax::start` synchronously on the UI thread for all 4 checks, then executes them sequentially on one `kelvin-agent-call` thread.
  - `crates/cli/src/recovery.rs:182, 212`: edit #1 spawns `autosave_write` (creating `.history` baseline commit), and edit #2 calls `before_write()` which blocks on `self.wait()` until the git commit finishes.
  - Measured headless timings (`r5-bin/kelvin mcp`, scratch copies, `KELVIN_OFFLINE=1`):
    - `pwm_dimmer_12v` (17 parts): `move (verify:none)` **1.4 ms** -> `move (default)` **133.6 ms** (edit #1), **611.2 ms** (edit #2: 436x slower).
    - `pic_programmer` (63 parts): `drc.local` **15.2 ms** -> `move (verify:none)` **98.0 ms** (zone refill) -> `move (default)` **215-250 ms** (edit #2: **990.6 ms**).
    - `RoyalBlue54L-Feather` (4L): `drc.local` **66.6 ms** -> `move (verify:none)` **247.7 ms** (zone refill) -> `move (default)` **636.5 ms** (edit #2: **1,266.2 ms**).
- **Proposed change:**
  1. **Cache `SavedFiles` baseline per `(project_path, mtime + size + blake3/sha256)` (`crates/engine/src/ax/saved.rs`):** Compute the saved-file DRC, ERC, and `RuleState` ONCE on project open (speculatively on a background thread right after `open`, before the first edit even arrives) and invalidate ONLY when a file's `(mtime, len)` changes or `save` writes. Replace the 4x `std::fs::read` in `stamp()` with fast metadata check + single read on miss. This alone removes 2x `Engine::open()` and 2x full checks from every edit after the first.
  2. **Scope default live `verify` to dirty documents + incremental `Scene` DRC (`crates/ax/src/do_tool.rs`, `crates/engine/src/ax/check.rs`, `crates/engine/src/ax/scene.rs`):**
     - Track `board_dirty` and `schematic_dirty` from `Applied.diff`. Never run ERC when `schematic_dirty == false` (unless explicitly asked via `verify: "erc"` or `save: true` when schematic is unsaved).
     - Maintain a persistent incremental `Scene` on the open engine (`crates/engine/src/ax/scene.rs`). For intermediate live edits (`save: false`), default `verify` to `"auto"` (incremental `Scene` DRC on the bounding box / changed items + their neighborhoods, returning exact delta violations in **5-25 ms** instead of 200-630 ms).
     - Launch full board-wide DRC + schematic parity + ERC **speculatively in the background** after each edit (cancelled automatically if a newer edit arrives before it completes). When the agent finally calls `save: true`, if the revision matches the already-completed speculative check, `save` commits immediately with **0 ms check wait**!
  3. **Lazy / deferred copper zone refill during layout bursts (`crates/plugins/src/run.rs:64, 159`):**
     - Do not synchronously refill copper zones after every placement move or track ripup (`refill: "lazy"` default for `do` edits). Instead, mark damaged zones dirty, report `zones_dirty: ["GND"]` in the compact delta, and schedule a cancellable low-priority background refill (for UI preview) that never blocks the next edit.
     - Automatically force synchronous refill before: `board.autoroute` (if zones are kept), copper-dependent full DRC, `render` (when copper layers shown), or `save: true`.
  4. **Decouple `.history` autosave baseline from edit #2 (`crates/cli/src/recovery.rs:182, 212`):** Snapshot the initial file bytes asynchronously at `open` (or write the `.history` baseline to a separate lock-free staging thread that only synchronizes on `save` or session shutdown, never inside `before_write()` of an in-memory edit).
  5. **Parallelize `observe` off the UI thread (`crates/app/src/shell/attach/observe.rs`):** Clone `Arc<Board>` / `Arc<Schematic>` on the UI thread (O(1) refcount bump), build check inputs off-thread, and run independent DRC/ERC jobs in parallel via `std::thread::scope`.
- **Expected saving:**
  - **Per-edit latency drops 10 to 50x:**
    - `pwm_dimmer_12v`: 133-611 ms -> **<5 ms**.
    - `pic_programmer`: 215-990 ms -> **~15-25 ms**.
    - `RoyalBlue54L-Feather`: 636-1,266 ms -> **~35-60 ms**.
  - **Save latency drops to near-zero** whenever the speculative background check finishes during the model's ~3-8 s thinking time between turns!
  - **Tokens saved:** Scoped incremental DRC deltas omit irrelevant pre-existing board-wide noise (saving 500-2,000 bytes per edit reply) and prevent false "stale copper" warnings mid-ripup.
- **Effort:** `L` (Stage 1: `SavedFiles` cache + skip untouched ERC + non-blocking `.history` baseline = `S/M`, already recovers ~70% of latency; Stage 2: persistent incremental `Scene` + speculative background full check + lazy zone refill = `L`).
- **Risk:** Low-Medium. Must guarantee that `save: true` NEVER bypasses full DRC, zone refill, and schematic parity checks (`do_tool.rs:365, 381`). Speculative results are keyed strictly by `(engine.revision(), saved_stamp)` so any intervening edit invalidates them cleanly.
- **Files to change:**
  - `crates/engine/src/ax/saved.rs` (cached `SavedFiles` baseline)
  - `crates/engine/src/ax/check.rs`, `crates/engine/src/ax/scene.rs` (persistent incremental `Scene` for live edits)
  - `crates/ax/src/do_tool.rs`, `crates/ax/src/do_tool/parse.rs` (`verify: "auto"`, dirty-doc ERC skipping, speculative check join on `save`)
  - `crates/plugins/src/run.rs` (lazy zone refill mode)
  - `crates/cli/src/recovery.rs` (non-blocking `.history` baseline)
  - `crates/app/src/shell/attach/observe.rs` (off-UI-thread parallel execution)
- **How to prove it:**
  - Re-run the exact headless microbenchmark (`move` x 5 + `save` on `pwm_dimmer_12v`, `pic_programmer`, `RoyalBlue54L-Feather`) plus attached `kelvin-app` timings. Pass bar: p50 live move < 25 ms on `pic_programmer` and < 60 ms on `RoyalBlue54L-Feather`; zero edit #2 spike (>500 ms eliminated); `save: true` after a 2 s think pause finishes in < 50 ms with full DRC + parity verified.

---

### Rank 5: Delta-Only Edit Replies, Content-Addressed State Handles, and Prompt-Cache-Stable Protocol

- **Problem:** Three context-churn patterns inflate token totals across multi-turn sessions:
  1. Edit responses return bare item counts (`changes: {modified: {segment: 30, zone: 2}}`) without spatial or electrical state deltas (new positions, courtyard margins, opens delta, affected net widths), forcing extra follow-up `do` read turns (e.g., `04-kelvin` C10, C21).
  2. Responses inject volatile fields (`rules-<random-uuid>` in `crates/ax/src/do_tool/saving.rs:151`, `took_ms` in `crates/engine/src/ax/check.rs:148, 836`, `run_id`, repeated `unsaved`/`revision`/`hint` boilerplate) and large truncated blobs (`result_id: r1` at 8,308 B in `04-kelvin` C12).
  3. Agent Bar spawns a brand-new `claude -p --resume` or `codex exec resume` AND a brand-new `kelvin mcp --attach` child process on every user turn (`crates/app/src/shell/agentbar/agents.rs:205-279`), destroying all server-side state (`Keys`, `kept` snapshots, `last_check`, `SavedFiles` cache, GPU `Views`) and forcing the agent to re-read board state across user prompts; in Codex, `agents.rs:245, 265` passes `--ignore-user-config` and prepends `BRIEF` into user stdin.
- **Evidence:**
  - `04-kelvin` C12 returned **8,308 B** (`applied: true`, verbose `hint`, truncated `result_id: r1`) and C16 returned **5,952 B**, growing the cached prompt by ~3,500 tokens that were re-read on every remaining turn (C13-C25 = ~45K cached tokens).
  - `crates/ax/src/do_tool/saving.rs:151`: `format!("rules-{}", Kiid::random())` generates a fresh non-deterministic UUID every time.
  - `crates/engine/src/ax/check.rs:148, 524, 537, 553, 836`: embeds wall-clock `took_ms` in direct `check`/`kelvin.inspect()` replies (only stripped in `attach/observe.rs:101`).
  - `crates/ax/src/do_keys.rs:16, 145-159`: `KEPT_LIMIT = 8` is stored only in ephemeral MCP process RAM, lost whenever Agent Bar finishes one message and spawns a fresh `kelvin mcp --attach` on the next (`crates/app/src/shell/agentbar/agents.rs:218, 255`).
  - `04-kelvin` C21 ran an extra full turn (`kelvin.find({kind:"graphic"})`) just to verify the board outline box because previous edit replies did not carry a compact board/delta summary.
- **Proposed change:**
  1. **Compact spatial & electrical delta replies on every write:** Replace verbose `changed`/`changes`/`hint` boilerplate with a deterministic ~150-400 byte delta block:
     ```yaml
     rev: b7e4a1 (from 9c210f)
     moved: [U1@(25.0,17.5,0) clr=0.38mm, C1@(21.2,14.0,90) clr=0.25mm]
     copper: +12 segs -8 segs (Power w=0.5mm) zones_dirty=[GND]
     opens: 5 -> 0
     drc_delta: +0 / -2 (remaining: 0 err, 0 warn)
     ```
     Include only fields that actually changed. When nothing else is needed, omit `unsaved`, `replayed: false`, `persisted: false`, and boilerplate `hint` prose.
  2. **Content-addressed state handles (`state:<hash8>` and persistent server-side registers):**
     - Assign deterministic short content hashes to board snapshots (`rev:<sha256[..6]>`) and named selections/blocks (`@power_stage`, `@unrouted`, `@drc_1`) stored inside the **app process** (not the ephemeral `kelvin mcp` stdio child), surviving across Agent Bar turns and reconnects.
     - Allow any tool or DSL call to reference `@handle` or `since: "b7e4a1"` to receive only the diff since the last handle the agent saw, so the agent never re-reads unchanged board state.
  3. **Prompt-cache stability discipline:**
     - Replace random `rules-<uuid>` (`saving.rs:151`) with a deterministic content hash `rules-<sha256(rule_diff)[..8]>`.
     - Strip `took_ms` and random `run_id` from all model-facing tool outputs (keep them only in internal telemetry/logs).
     - Keep `tools/list`, `instructions`, and static project header (board outline, stackup, net classes) strictly byte-identical across turns in the conversation prefix, putting dynamic edits strictly in append-only delta replies so Anthropic/OpenAI prefix prompt caching stays >95% hit rate across the whole session.
  4. **Persistent warm Agent Bar session & attach bridge:**
     - Keep one long-lived `kelvin mcp --attach` bridge (or persistent session state keyed by `run`/project inside `crates/app/src/shell/attach.rs`) across Agent Bar user turns, and use persistent streaming agent sessions (`claude` bidirectional stream / Codex persistent session) where supported so neither the model's prompt cache nor Kelvin's `SavedFiles`/`Scene`/`Views`/`@handle` caches reset between user messages.
- **Expected saving:**
  - Eliminates **2-5 pure re-read turns** per multi-step layout session (~60K-150K tokens saved on 15-25 turn tasks).
  - Shrinks average edit tool response from **1,500-8,300 B** down to **200-450 B** (4-15x smaller context growth per turn, saving 40K-100K cumulative cache-read tokens).
  - Preserves prompt-cache warm state across multi-message Agent Bar sessions (up to 90% cost reduction on follow-up user prompts in Claude/Codex).
- **Effort:** `M`.
- **Risk:** Low. Deterministic hashing and stripping volatile fields improves reproducibility and testability too. Must keep full structured detail available on demand via `do {job: "<id>", select: "..."}`.
- **Files to change:**
  - `crates/ax/src/do_tool/receipt.rs`, `crates/ax/src/do_tool/text.rs`, `crates/ax/src/do_tool/saving.rs`
  - `crates/ax/src/do_keys.rs` (move/mirror handle store into app `Agents` session state)
  - `crates/engine/src/ax/check.rs` (remove `took_ms` from model-facing output)
  - `crates/app/src/shell/attach.rs`, `crates/app/src/shell/agentbar/agents.rs`, `crates/app/src/shell/agentbar/run.rs`
- **How to prove it:**
  - Measure average bytes per `do` response, total `cache_write` tokens, and prompt-cache hit ratio (`cache_read / (cache_read + cache_write + input)`) across a 3-message multi-turn live layout session in Agent Bar and in the paired benchmark. Pass bar: median edit reply <= 450 B, zero re-read turns after placement/routing edits, prompt-cache hit rate >= 92% from turn 2 onward.

---

### Rank 6: Spatial Text-First Inspection (`look: "text"`) and Shared App GPU Render

- **Problem:** When an agent needs spatial awareness during live layout (checking where free space is, where a channel is congested, which side pads face, or where a DRC violation sits), Kelvin offers only raw tabular `kelvin.find(...)` lists or full base64 PNG `render` calls. A single `render {}` costs **111-281 KB of base64 PNG** (~1,000-2,000 vision tokens re-read on subsequent turns), takes **450 ms cold** because `attach.rs:75` spins up a second headless wgpu GPU device separate from the app's own canvas, and still forces the model to eyeball approximate coordinates from pixels.
- **Evidence:**
  - Measured `r5-bin/kelvin mcp` `render {}` (640px default): `motor-drv-12v` = **132 KB** base64, `StickHub` = **178 KB**, `pic_programmer` = **224 KB**, `RoyalBlue54L-Feather` = **281 KB**; cold start = **450 ms**.
  - `crates/app/src/shell/attach.rs:75`: `Agents` owns a private `views: Views` (`crates/ax/src/ax/picture.rs:573-579` calls `Headless::new()`), duplicating the entire wgpu `Device` and `BoardScene` already built by the live app at `crates/app/src/shell/mod.rs:1552` (`self.canvases[BOARD].scene`).
  - `crates/ax/src/ax/picture.rs:475-481`: every `layers` or `side`-filtered render rebuilds a fresh `BoardScene::build` from scratch instead of patching layers.
- **Proposed change:**
  1. **Add `kelvin.board.spatial({box|focus|violation, grid_mm})` / `do {look: "text"}`:** Return a ~400-900 byte exact spatial report instead of a PNG:
     - Exact bounding boxes and pin-side vectors of every part in the window (`U1 [22.1..27.9, 18.1..21.9] F.Cu pins: W=[1:GND,2:IN2,3:IN1,4:VREF] E=[5:OUT1,6:VM,7:GND,8:OUT2]`).
     - Free placement rectangles (`open_rects_mm: [[5,5,18,30], [32,5,46,28]]`) computed directly from courtyard + edge clearance R-tree.
     - Routing channel clearances, tightest bottleneck gaps, and ratsnest pull vectors (`U1.6(VM) -> J1.1(VM) 14.2mm @ 180deg`).
     - Optional compact ASCII occupancy grid (e.g., 32x16 chars = 512 bytes) for coarse floorplanning.
  2. **Share the app's existing wgpu `Device` and `BoardScene` for `--attach` PNG renders:** When visual inspection IS requested (final silkscreen/aesthetic review or ambiguous overlap), render directly from the app's existing GPU device and board scene (`crates/app/src/shell/mod.rs:1552`) via offscreen texture readback, eliminating the 450 ms cold `Headless::new()` + duplicate scene build.
  3. **Smart default crops and ephemeral image lifecycle:** Default `render` during layout to focused crops (`size: 448` or `512` around the edited bounding box + 3 mm margin, PNG quantized/indexed palette cutting byte size by 50-70%), and document clearly in the skill to use `look: "text"` during layout loops and `render` only once for final visual sign-off.
- **Expected saving:**
  - Replaces 2-5 intermediate `render` PNGs per layout session (~3,000-10,000 vision tokens × remaining turns = **30K-120K tokens saved**, plus **1-2 s** of render latency).
  - Exact mm coordinates + pin-side vectors prevent coordinate-guessing errors that cause 1-3 wasted tweak turns when models eyeball pixels.
  - Shared GPU device cuts cold `render` time in `--attach` from **450 ms -> <40 ms**.
- **Effort:** `M`.
- **Risk:** Low. Visual `render` remains available for final sign-off and silkscreen checks; `look: "text"` gives exact geometry that vision models actually prefer for placement math.
- **Files to change:**
  - New `crates/engine/src/ax/spatial.rs` (R-tree free rectangles, pin-side summaries, congestion channels, optional ASCII grid)
  - `crates/ax/src/do_tool.rs` (`look: "text"`), `crates/plugins/src/build.js` (`kelvin.board.spatial`)
  - `crates/app/src/shell/attach.rs`, `crates/ax/src/ax/picture.rs`, `crates/render/src/headless.rs` (share wgpu device / indexed PNG encoding)
- **How to prove it:**
  - Compare `look: "text"` byte size and placement accuracy vs `render {}` on `pic_programmer` and `RoyalBlue54L-Feather`. Pass bar: `look: "text"` <= 900 B (vs 224-281 KB PNG), shared-GPU `render` cold latency <= 50 ms, indexed PNG <= 70 KB on 640px board view.

---

### Rank 7: Slash the +2,149 Token/Turn Startup Tax and 5-6 KB Exact `search` Bloat

- **Problem:** Every Kelvin turn starts **+2,149 tokens heavier** than `kicad-skill`, guaranteeing losses on short tasks (`03-fabcheck`, `05-sim`, `07-setup`) and taxing every turn of long tasks (`+53,725` tokens on 25-turn `04-kelvin`). On top of that, exact `search` queries dump massive KiCad-dialog prose (5-6 KB per command), while `codemode.rs` omits almost every interactive layout/placement verb from `SYNONYMS`.
- **Evidence:**
  - `r5` Turn-1 context (`T0`): Kelvin = **5,838 to 6,134 tokens** vs `kicad-skill` = **3,689 to 3,984 tokens** (exact delta **+2,147 to +2,150 tokens/turn** across all 8 pairs).
    - On `03-fabcheck` (3 turns, zero MCP calls): Kelvin lost **23,157 vs 16,931** (+6,226 tokens, literally `3 × 2,147`!).
    - On `05-sim` (4 turns, zero MCP calls): Kelvin burned +8,596 prefix tokens across 4 turns, erasing its entire efficiency lead.
    - On `04-kelvin` (25 turns): `+2,150 × 25` = **~53,750 tokens** of pure prefix tax.
  - Measured MCP startup payload (`r5-bin/kelvin mcp`): `instructions` = **892 B**, `tools/list` = **4,115 B** (`do` = 1,887 B across 20+ properties, `render` = 1,270 B across 17 properties, `open` = 485 B, `search` = 465 B); `agent/tools.json` = **4,228 B** vs `2,135 B` for `kicad-skill`; `Skill` = **3,304 B**; `guide:design` = **6,230 B**; `guide:settings` = **5,533 B**.
  - `04-kelvin` `search` bloat (6 calls = **22,020 B**):
    - C03 `guide:design`: **6,230 B**
    - C09 `board_item.set_track_via_properties`: **5,979 B**
    - C19 `board.edit_zone`: **4,955 B**
    - C13 `assign net to net class; ripup tracks; autoroute track width`: **2,139 B** (and mis-recommended `board.add_track` for `"ripup tracks"`!)
    - C08: **1,405 B**; C07: **1,312 B**.
  - `crates/ax/src/codemode.rs:57-77`: `SYNONYMS` has only 19 entries and omits ALL layout/placement/ripup verbs (`board_item.align`, `board_item.distribute`, `board_item.position_relative`, `board_item.pack_footprints`, `board_item.move_exact`, `board_item.rotate`, `board_item.flip`, `board_item.swap`, `board.autoplace_selected`, `board.place_footprints`, `board.unroute_selected`, `board.edit_zone`). Searching `"align distribute place footprints"` returns `matches: 228, shown: 3` (1,321 B of irrelevant results).
- **Proposed change:**
  1. **Trim MCP `tools/list` + `instructions` by 55-65% (`crates/cli/src/surface.rs`, `crates/ax/src/ax/surface.rs`, `crates/ax/src/do_tool/text.rs`):**
     - Collapse rarely used `do` properties (`snapshot`, `from`, `select`, `checkpoint`, `expected_rules`, `accept`, `key`, `limit`, `wait`, `job`, `plugin`, `why`, `recover`, `deliver`, `drop_copper`, `replace_missing`) into a single optional `opts` object or concise schema without verbose per-field descriptions/enums, shrinking `do` schema from 1,887 B -> ~550 B and `render` schema from 1,270 B -> ~450 B.
     - Trim `instructions` from 892 B -> ~300 B (move rare recovery/edge-case rules into `search`).
     - Split the 3,304 B `SKILL.md` into a ~900 B core quick-reference (DSL + `do`/`open`/`search` essentials) + targeted sub-guides (`guide:layout` <= 1,000 B, `guide:design` <= 2,000 B, `guide:settings` <= 1,500 B).
  2. **Signature-first exact `search` responses (`crates/ax/src/codemode.rs`, `crates/cli/src/mcp/catalog.rs`):**
     - By default (even with `detail: true`), return ONLY a compact typed signature + valid enum values + 1-line example (~250-500 B instead of 5,000-6,000 B of KiCad UI dialog prose!). Move full prose behind `prose: true`.
     - Example: `board_item.set_track_via_properties` drops from **5,979 B -> ~380 B** (15x smaller); `board.edit_zone` drops from **4,955 B -> ~420 B** (12x smaller).
  3. **Complete layout synonym & intent index (`crates/ax/src/codemode.rs:57-77`):**
     - Index all layout, placement, alignment, distribution, ripup, unroute, net-class, pour, thermal, and fanout verbs in `SYNONYMS` and boost exact intent-verb matches (plus map `"ripup tracks"` -> `kelvin.board.reroute` / `board.unroute_selected`, never `board.add_track`).
- **Expected saving:**
  - Cuts startup `T0` overhead by **~1,200-1,500 tokens per turn**: saves **3.6K-4.5K tokens** on 3-turn tasks (flipping `03-fabcheck` and `05-sim` from losses to wins/ties) and **30K-37K tokens** on 25-turn tasks.
  - Cuts `search` context growth by **80-85%** (`04-kelvin`: 22,020 B -> ~3,000 B, saving ~4,800 cached tokens × 14 remaining turns = **~65K tokens**).
  - Eliminates 1-3 wasted `search` discovery turns per layout task.
- **Effort:** `S/M`.
- **Risk:** Low. Verify with `surface.rs` tests (`every_name_in_the_always_on_text_exists`) and confirm strong and mid-tier models still call parameters accurately without the verbose prose.
- **Files to change:**
  - `crates/cli/src/surface.rs`, `crates/ax/src/ax/surface.rs`, `crates/ax/src/do_tool/text.rs`
  - `crates/ax/src/codemode.rs`, `crates/engine/src/core/describe.rs` (compact signature formatter)
  - Skill/guide sources in `crates/ax/src/guides/` (or embedded guide files)
- **How to prove it:**
  - Run `kelvin mcp` `initialize` + `tools/list` byte check: `instructions + tools/list` drops from **5,007 B -> <= 1,800 B**.
  - Measure `search("board_item.set_track_via_properties", detail=true)` (<= 500 B), `search("board.edit_zone", detail=true)` (<= 500 B), and `search("align distribute place footprints")` (top-3 all exact placement commands).
  - Re-run `03-fabcheck`, `05-sim`, `07-setup` in `paired.py`: verify `T0` drops by >= 1,200 tokens and Kelvin beats `kicad-skill` on all three.

---

### Rank 8: Eliminate Rule-Approval, `net_classes`, and `deliver` Round-Trip Traps

- **Problem:** Three small UX/API traps deterministically add 1 to 3 unnecessary turns at peak context (the most expensive turns of a run):
  1. Saving a board after an explicit design-rule or net-class change blocks with a 4.6 KB `rule_diff` and forces a second turn passing `expected_rules: "rules-<uuid>"` (and in `--attach`, `keys.local == false` blocks auto-approval completely).
  2. `net_classes.set` with `preserve: true` and `kelvin.setup({net_classes: {replace: true, ...}})` error when `Default` or `patterns` is omitted, forcing an extra retry turn.
  3. `deliver: {folder: "fab"}` nests output into `fab/kicad-<hash>/`, causing 2 extra Bash turns at peak context (~39K tokens) to flatten the folder.
- **Evidence:**
  - `07-kelvin` C05: error (`"replacing net classes requires Default and the full pattern list or patterns: \"keep\""`, 465 B); C06: `blocked: true` with **4,628 B** `rule_diff` + `expected_rules: "rules-1c8b0d87-..."`; C07: extra save turn just to echo back the token -> caused Kelvin to lose `07-setup` (8 turns / 78,506 tokens vs `kicad-skill` 5 turns / 70,070 tokens).
  - `04-kelvin` C15: `net_classes.set({preserve: true, ...})` failed (`"the list holds the class Default once"`, 993 B), costing 1 full turn (~28K tokens).
  - `04-kelvin` C23-C24: `ls fab fab/*` + `mv fab/kicad-*/* fab/` at 39K context cost **~78,000 cached tokens** and 2 turns (also happened in `02-kelvin` C08-C09 at 19K context = ~38K tokens).
  - `crates/ax/src/do_tool.rs:332` and `crates/cli/src/session/remote.rs:343-355`: attached `do {setup}` cannot claim exact-setup approval.
- **Proposed change:**
  1. **Single-turn explicit rule saves:** When an edit explicitly invokes `kelvin.setup(...)`, `net_classes.merge`, `netclass.assign`, or DSL `class ...` in the same `do {..., save: true}` call (and no *unexpected* DRC severities were downgraded to `ignore`), treat the declared rule patch as self-approved in both file mode and `TrustedLive` attach mode. Keep the `expected_rules` / user-approval hold strictly for *unannounced* rule edits or DRC severity weakening (`error -> ignore/warning`).
  2. **Ergonomic `net_classes` defaults:** Make `net_classes.set` with `preserve: true` and `kelvin.setup({net_classes: ...})` automatically preserve `Default` and existing patterns when omitted (explicit `drop_patterns: true` to clear).
  3. **Flat `deliver` by default:** Make `deliver: {folder: "fab"}` write directly into `fab/` (`layout: "flat"` default; opt-in `layout: "stamped"` for hashed subfolders).
- **Expected saving:**
  - `07-setup`: drops from **8 turns / 78,506 tokens -> 4 turns / ~38K tokens** (beats `kicad-skill` by ~2x).
  - `04-design`: eliminates 3 wasted turns (C15, C23, C24) = **~106K tokens saved** directly from this `S` change alone.
  - `02-design`: eliminates 2 wasted Bash turns = **~38K tokens saved**.
- **Effort:** `S`.
- **Risk:** Low. Guarding DRC severity downgrades (`error -> ignore`) preserves the safety invariant against agents cheating DRC while removing false friction on legitimate net-class / stackup / title-block edits.
- **Files to change:**
  - `crates/ax/src/do_tool.rs`, `crates/ax/src/do_tool/saving.rs`
  - `crates/engine/src/core/` (`net_classes.set` / `setup` handler)
  - `crates/ax/src/do_tool/` or `crates/ax/src/deliver.rs` (`layout: "flat"` default)
- **How to prove it:**
  - Re-run `07-setup` and `04-design` in `paired.py`: verify zero `net_classes` argument errors, zero `expected_rules` extra round trip for non-weakening setup changes, and zero post-`deliver` `mv` Bash calls.

---

### Rank 9: Pipelined Read Concurrency and Live Progress Streaming Over the Attach Wire

- **Problem:** The attach transport and MCP loop enforce strict single-flight serialization: every second request while a call runs gets `BUSY`, read-only calls wait behind writes/renders/checks, and progress notifications only tick every 2 seconds with no intermediate partial-result streaming or early-abort when a solver stalls.
- **Evidence:**
  - `crates/app/src/shell/attach/wire.rs:345-372`: blocks inside `serve()` on a single `(reply, answer)` channel and replies `{"error": BUSY}` (line 365) to any concurrent request on the socket.
  - `crates/app/src/shell/attach.rs:264`: `while self.agents.running.is_none()` blocks the entire `agents.queued` deque behind a single `JoinHandle`.
  - `crates/cli/src/mcp.rs:18, 271-347`: `PROGRESS_TICK = Duration::from_secs(2)`, and `run()` spawns a single worker per `tools/call` while queuing all other calls in `queue.rs`.
  - Strong models (Fable 5.2, Astra 6.3) routinely emit **2 to 4 parallel tool calls in a single assistant turn** (e.g., `search` + `open {focus: "U1"}` + `render` or multiple `open {focus: ...}`). Today, those serialize sequentially through MCP + attach TCP + UI frame ticks.
- **Proposed change:**
  1. **Multiplexed attach wire with request IDs (`wire.rs`, `remote.rs`):** Tag wire messages with `id` and run separate reader/writer loops so multiple in-flight requests can coexist without `BUSY`.
  2. **Concurrent read pool on immutable `Arc<Board>` snapshots (`attach.rs`, `mcp.rs`):** Dispatch read-only tools (`search`, `open`, `summary`, `find`, `query`, `check`, `render`) concurrently on a small worker pool against `Arc<Board>` / `Arc<Schematic>` snapshots without blocking on each other or on a background `save`/check. Serialize only mutating writes (`execute`, `dsl`, `edit`, `undo`, `save`) in arrival order.
  3. **Fine-grained progress streaming & early stall cutoff (`mcp.rs`, `pcb_converge.rs`, `agentbar/run.rs`):**
     - Lower `PROGRESS_TICK` to 500 ms for long ops (`autoroute`, `floorplan`, `converge`) and emit structured milestone lines (`placed 24/24 | routed 19/21 | iter 2/6 drc=1`) to both MCP `notifications/progress` and the Agent Bar live activity feed.
     - Add stagnation detection in `autoroute` and `converge`: if 2 consecutive solver passes make zero progress on opens or DRC count, abort early in 2-3 s instead of burning the full 15-45 s `max_seconds` timeout.
- **Expected saving:**
  - Parallel tool turns emitted by Fable 5.2 / Astra 6.3 run in `max(t_i)` instead of `sum(t_i)` (cutting multi-read turn latency by 2-3x).
  - Early stagnation cutoff saves **10-35 seconds** whenever a routing geometry is genuinely impossible and needs a model-level floorplan change.
  - Eliminates `BUSY` errors that cause retries in multi-tool clients.
- **Effort:** `M`.
- **Risk:** Low-Medium. Snapshot isolation (`Arc<Board>`) is already immutable in `kelvin-engine`; keep strict write-barrier ordering so a read submitted *after* a write in the same batch sees the post-write revision.
- **Files to change:**
  - `crates/app/src/shell/attach/wire.rs`, `crates/app/src/shell/attach.rs`
  - `crates/cli/src/session/remote.rs`, `crates/cli/src/mcp.rs`, `crates/cli/src/mcp/queue.rs`
  - `crates/engine/src/core/` (autoroute stagnation cutoff)
- **How to prove it:**
  - Send a 4-call parallel JSON-RPC batch (`search` + 2x `open {focus}` + `check`) over `kelvin mcp --attach` against `RoyalBlue54L-Feather`: verify zero `BUSY` errors and total wall-clock <= 1.25x the slowest single call (vs ~3.5x serialized today).
  - Run `autoroute` on a deliberately unroutable pin trap: verify early exit in <= 4 s instead of waiting `max_seconds`.

---

### Summary Rollup & Sequencing

| Rank | Improvement | Primary Win | Effort | Dependencies |
| --- | --- | --- | --- | --- |
| **1** | Intent-level live layout ops & server-side `converge` loop | 5-10x fewer turns & tokens | L (staged M/L/L) | Incremental `Scene` (Rank 4) for Stage 3 |
| **2** | Compact Board Layout DSL (`do {dsl}`) + bidirectional reads | 4-8x fewer output tokens, zero UUID/JS boilerplate | L (staged M/M) | Wraps Rank 1 ops cleanly |
| **3** | `TrustedLive` zero-stall mode + remove attach double-run, ghost diff, 1440px PNG loop, 50 ms slicing | Zero approval stalls, -200 to -800 ms/edit | M | Independent (ship immediately) |
| **4** | Cached `SavedFiles` + incremental `Scene` DRC + speculative bg full check + lazy refill + async `.history` | 10-50x faster edits (15-60 ms vs 215-1,266 ms) | L (Stage 1: S/M) | Independent (Stage 1 ships immediately) |
| **5** | Delta-only edit replies + `@handle` state + cache-stable fields + persistent Agent Bar session | Eliminates re-reads, >92% prompt-cache hit | M | Independent |
| **6** | Spatial text-first `look: "text"` + shared app GPU render | Replaces 130-280 KB PNGs; 450 ms -> <50 ms render | M | Independent |
| **7** | Cut +2,149 tok/turn startup tax + compress 5-6 KB `search` + index layout `SYNONYMS` | -1,200 to -1,500 tok/turn, -85% search size | S/M | Independent (ship immediately) |
| **8** | Fix single-turn rule save, `net_classes` preserve, flat `deliver` | Eliminates 1-3 peak-context turns (~106K tok on `04`) | S | Independent (ship immediately) |
| **9** | Multiplexed attach wire + concurrent read pool + stagnation cutoff | 2-3x faster parallel turns, -10 to -35 s on stuck routes | M | Pairs with Rank 3 |

**Recommended execution waves:**
- **Wave 1 (Week 1-2, S/M quick wins with immediate 2-3x live speedup and zero stalls):** Rank 8, Rank 7, Rank 3, Rank 4 Stage 1 (`SavedFiles` cache + untouched-ERC skip + async `.history`), and Rank 5 (deterministic hashes + delta replies).
- **Wave 2 (Week 3-5, hitting 5x vs KiCad):** Rank 1 Stage 1 (live `pour` upsert, `reroute`, `place_group`, `decouple`), Rank 4 Stage 2 (incremental `Scene` DRC + speculative bg check + lazy zone refill), Rank 6 (`look: "text"` + shared app GPU), Rank 9.
- **Wave 3 (Week 6-8, hitting 5-10x vs KiCad even on Fable 5.2 and Astra 6.3):** Rank 1 Stages 2-3 (`floorplan`, `fanout`, `converge`), Rank 2 (full bidirectional Layout DSL).

---

## 3. Benchmark Extension: Live `--attach` Layout Across Sonnet 5.5, Fable 5.2, and Astra 6.3

The current paired benchmark (`tools/ax/paired.py`, `tools/ax/paired_client.py`, `tools/ax/paired.sb`, `xtask/src/bench_agent/`) cannot measure live `--attach` layout or multi-model scaling because of five concrete gaps in the harness:
1. `tools/ax/paired_client.py:43` refuses any Kelvin MCP command except `["mcp"]`.
2. `tools/ax/paired.sb:5` denies all `network*`, blocking loopback TCP to `kelvin-app`'s attach port.
3. `xtask/src/bench_agent/suite.rs:180` skips `family == "app"` for every arm except `"kelvin"`, preventing paired KiCad comparisons.
4. `crates/app/src/shell/attach/benchmark.rs:19-23, 85-88` only supports `app` `Review`/`Change` jobs, always runs in `AgentMode::Review` with instant synthetic accepts (`settle_proposal`), and does not record latency breakdown (`wire_ms`, `exec_ms`, `drc_ms`, `refill_ms`, `review_strip_renders`, `approval_stalls`).
5. `xtask/src/bench_ax/agent.rs:11, 143-150` and `tools/ax/paired.py:20` hardcode `claude` and `MODEL = "claude-sonnet-5-5"` with no Codex CLI runner/telemetry parser for GPT-6.3 Astra.

### 3.1 Three New Live `--attach` Layout and Placement Tasks

Add a new benchmark family `live-layout` (3 sealed/frozen tasks) where the project is ALREADY open in the live editor (schematic complete and synced; board exists with footprints/existing routes) so `kelvin.build` greenfield generation cannot short-circuit the task:

1. **`09-live-floorplan` (Functional block placement + decoupling + routing + dual-layer pour on an unplaced 24-part 2-layer board):**
   - **Starting state:** Complete schematic + `.kicad_pcb` with board outline (`60 x 40 mm`), 4 mounting holes locked in corners, and 24 unplaced footprints (USB-C receptacle `J1`, 5V->3.3V buck converter `U1` + inductor `L1` + 4 power passives, MCU `U2` QFN-32 + crystal `Y1` + 4 decoupling caps, 2x5 SWD header `J2`, status LEDs, 6-pin output header `J3`) piled outside the outline.
   - **Prompt requirements:** Place `J1` on the west edge centered, `J3` on the east edge, `J2` near north edge; place the buck stage near `J1` with `C_in`/`C_out` tight to `U1`; place decoupling caps within 2.5 mm of `U2`'s VDD pins and crystal `Y1` within 4 mm of `U2` XIN/XOUT; assign `Power` net class (0.5 mm width, 0.2 mm clearance) to `VBUS`, `+5V`, `+3V3`, `SW`; route 100% of nets; pour `GND` on `F.Cu` and `B.Cu` with no starved thermals; save with 0 DRC errors, 0 opens, 0 courtyard overlaps, 0 parity errors.
   - **Grader checks (objective, automated via `kicad-cli` + geometric assertions):** 0 DRC errors, 0 opens, 0 schematic parity errors, `J1`/`J3` edge alignment within 1 mm, buck & decoupling max pin-to-pad distance <= spec, `Power` track widths >= 0.5 mm, `GND` filled on both layers.
   - **What it tests:** Block floorplanning, decoupling placement, net-class routing, pour + thermal convergence, and DSL/intent leverage vs manual coordinate math.

2. **`10-live-eco-relayout` (Interactive ECO & re-layout on an already-routed 2-layer motor/power board with locked zones):**
   - **Starting state:** Routed 18-part board (similar to `motor-drv-12v` post-build, with existing `GND` pours and routed 0.25 mm tracks).
   - **Prompt requirements:** Keep `J1`, `J2`, and mounting holes locked at exact current coordinates; rotate and move `U1` + gate/sense passives (`R1`-`R4`, `C1`-`C3`) 8 mm east to clear a new 12 x 10 mm heatsink keepout on `F.Cu`; upgrade high-current nets (`VM`, `OUT1`, `OUT2`) to 0.6 mm width; add an `F.Cu` + `B.Cu` stitched `GND` pour; preserve all unaffected signal routes outside the moved region; resolve any resulting clearance or starved-thermal violations; save clean.
   - **Grader checks:** Locked parts moved 0.0 mm, keepout area has 0 copper/courtyard intrusion on `F.Cu`, `VM`/`OUT1`/`OUT2` tracks >= 0.6 mm, 0 DRC errors, 0 opens, 0 starved thermals, >= 70% of untouched outside-region tracks preserved.
   - **What it tests:** Iterative live ECO editing, zone-suspend-and-reroute, incremental DRC, delta-only context updates, and `TrustedLive` zero-stall speed (directly reproducing the user's reported pain point).

3. **`11-live-4layer-fanout` (Dense 4-layer IC/connector fanout, diff pair / bus routing, and silkscreen cleanup):**
   - **Starting state:** 4-layer board (`F.Cu`, `In1.Cu` GND, `In2.Cu` +3V3, `B.Cu`; ~35 parts based on an MCU + USB/SPI peripheral + 20-pin connector, pre-placed roughly in blocks with a 2 mm crowded zone around the main IC and overlapping refdes silkscreen).
   - **Prompt requirements:** Legalize all overlapping courtyards without moving locked connectors; fan out the 48-pin QFN / 20-pin header onto inner planes using power/GND vias within 1.5 mm of pads; route the `USB_DP`/`USB_DM` pair (0.2 mm width, 0.15 mm gap, length match within 0.5 mm) and the 4-wire `SPI_*` bus; route remaining nets; clean up all silkscreen-over-pad and silkscreen-overlap warnings; save with 0 DRC errors and 0 silkscreen warnings.
   - **Grader checks:** 0 DRC errors, 0 opens, 0 courtyard overlaps, 0 silkscreen-over-pad warnings, USB pair length mismatch <= 0.5 mm, all IC power/GND pads within 1.5 mm of a via to `In1.Cu`/`In2.Cu`.
   - **What it tests:** 4-layer latency (where current Kelvin hits 636-1,266 ms per edit on `RoyalBlue54L-Feather`), fanout primitives, spatial text-first inspection (`look: "text"`), and strong-model gap (even Astra 6.3 / Fable 5.2 struggle to write error-free 4-layer fanout + length-matched routing in raw `kipy`/Python).

### 3.2 Harness, Sandbox, and Multi-Model Integration

1. **Extend `kelvin-app --bench-agent-host` (`crates/app/src/shell/attach/benchmark.rs`, `xtask/src/bench_agent/app/host.rs`):**
   - Accept `family: "live-layout"` in `fixture()`.
   - Add `--agent-mode review|auto|trusted` flag so the benchmark can measure BOTH current default (`review` with realistic synthetic approval latency or stall count) and `trusted` (`TrustedLive`).
   - Emit structured host telemetry on shutdown: `calls`, `proposals`, `approval_stalls`, `wire_ms_total`, `exec_ms_total`, `drc_ms_total`, `refill_ms_total`, `render_ms_total`, `review_strip_renders`, `png_bytes_total`.
2. **Allow loopback attach port in macOS sandbox (`tools/ax/paired.sb`, `tools/ax/paired_client.py`, `tools/ax/paired.py`):**
   - Add `(param "ATTACH_PORT")` to `tools/ax/paired.sb` and allow ONLY `(allow network-outbound (remote ip (string-append "localhost:" (param "ATTACH_PORT"))))` when `ATTACH_PORT` is non-empty (keeping all external network denied).
   - In `tools/ax/paired_client.py:43`, permit `["mcp", "--attach", port]` when `port` matches `PAIRED_ATTACH_PORT` (passed from `paired.py` after starting `xtask/src/bench_agent/app/host.rs`).
3. **Fair paired KiCad arms (`xtask/src/bench_agent/arms/mod.rs`, `suite.rs`):**
   - Enable `live-layout` across TWO KiCad baselines:
     - `kicad-skill` (headless `kipython` + `kicad-cli`, runs in the exact same automated macOS sandbox as `kelvin --attach` for fast CI iteration).
     - `kicad-ipc` (live KiCad 10 PCB editor + `kipy` on the Mac mini GUI session, `arms/mod.rs:179`, `Host::Mini`, for true live-GUI apples-to-apples comparison on release gates).
   - Remove the `family == "app" && canonical != "kelvin"` skip in `xtask/src/bench_agent/suite.rs:180` for `live-layout`.
4. **Multi-model matrix (Sonnet 5.5, Fable 5.2, GPT-6.3 Astra):**
   - Parameterize `MODEL` in `tools/ax/paired.py:20` (`--models claude-sonnet-5-5,claude-fable-5-2,gpt-6.3-astra`) instead of a single constant.
   - Add a **Codex CLI runner** alongside `claude` in `xtask/src/bench_ax/agent.rs` (sharing the `codex exec --json` invocation flags already maintained in `crates/app/src/shell/agentbar/agents.rs:245-268`, with `--model gpt-6.3-astra`, sandboxed via `paired.sb`, and parsing Codex's JSONL event stream into the identical `run.json` schema: `tokens.{input,output,cache_read,cache_write,total}`, `turns`, `turns_usage`, `tool_calls`, `wall_s`, `cost_usd`).
   - Run all 3 models × 3 `live-layout` tasks × 2 arms (`kelvin-attach` vs `kicad-skill`, plus `kicad-ipc` confirmation on Mac mini) = 18 automated runs per evaluation sweep (plus 3 repeats for statistical confidence on release claims).
5. **Metrics reported in `report.rs` / `agent-tokens.md`:**
   - Pass rate (must be 100% on graded checks before claiming token wins).
   - **Total tokens**, **Output tokens** (critical for Fable 5.2 / Astra 6.3 cost & speed), **Uncached / cache-weighted cost USD**, **Turns**, **Prompt-cache hit rate**.
   - **Wall-clock breakdown:** `model_think_s` vs `tool_exec_s` (further split into `drc_s`, `refill_s`, `render_s`, `wire_s`) vs `approval_wait_count`.
   - **Target bar to declare victory:** Kelvin `--attach` wins on **all 3 models** (Sonnet 5.5, Fable 5.2, Astra 6.3) by **>= 5x fewer total tokens, >= 8x fewer output tokens, >= 3x fewer turns, and >= 4x faster wall-clock** vs `kicad-skill` and `kicad-ipc` across `09`, `10`, and `11`.

---

## 4. What NOT to Do

1. **Do NOT expose `--full-tools` (686 tools) to the model.**
   - `r5-bin/kelvin mcp --full-tools` enumerates 686 tools (318 layout tools alone), which bloats `tools/list` by tens of thousands of tokens on EVERY turn and causes tool-selection confusion even on Fable 5.2 and Astra 6.3. Keep the tiny 4-tool MCP surface (`open`, `do`, `render`, `search`) and solve discovery via the compact DSL + intent ops + concise signature-only `search`.
2. **Do NOT just crush `text-budget` (`REPLY_RESULT_BYTES`) further without fixing turn count.**
   - `docs/ax/text-budget.md` already caps replies around 4.7 KB and spills overflow into `result_id` pages (`do {job: "r1", from: 0}`). Tightening that cap further without delta replies or intent ops simply forces extra pagination turns (`do {job: "r1", select: ...}`), which *increases* total tokens because each extra turn re-reads the entire conversation context (15K-40K tokens) to fetch a 1 KB slice.
3. **Do NOT auto-attach PNG screenshots to every edit response.**
   - Every 640px board PNG adds 111-281 KB (~1,000-2,000 vision tokens) into the transcript that gets re-processed across every subsequent turn, plus 100-450 ms of GPU render latency. Vision tokens are also worse than exact mm geometry for placement math. Default to spatial text deltas (`look: "text"`) and render PNGs only on explicit request or final sign-off.
4. **Do NOT weaken or disable DRC, zone refill, or schematic parity checks on `save: true`.**
   - Removing safety checks would win benchmarks cheaply while letting agents silently save broken boards or copper-shorted stale zones. The right fix (Rank 4) is keeping full checks mandatory on `save`, while making intermediate live edits use incremental `Scene` DRC and running the full check speculatively in the background so it is already finished when `save` arrives.
5. **Do NOT replace `code` (JS) completely with the DSL or remove `kelvin.apply`.**
   - Arbitrary engineering scripts (custom math, CSV BOM parsing, unusual multi-sheet transforms, programmatic test-point arrays) still need a Turing-complete scripting escape hatch. The DSL should handle the 90% common spatial layout/routing/pour path at 5-8x lower token cost, while `code` remains the 10% escape hatch.
6. **Do NOT rely on prompt-engineering longer `SKILL.md` / `guide:*` documents to work around missing primitives.**
   - `04-kelvin` and `07-kelvin` prove the cost: loading `Skill` (3.3 KB) + `guide:design` (6.2 KB) or `guide:settings` (5.5 KB) adds ~2,500 tokens to the prompt on Turn 1-3 and STILL failed to stop the agent from hitting `net_classes` errors, `pour` existing-zone errors, and 14-turn layout loops. Fix the primitives (idempotent `pour`, preserving `net_classes`, intent-level `layout`/`reroute`/`converge`) so the shortest obvious call works on try 1.
7. **Do NOT optimize solely for Sonnet 5.5 error recovery.**
   - Anything whose only value is catching typos or guiding weak models through syntax adds prefix bloat that hurts Fable 5.2 and Astra 6.3. Every change in this plan must shrink the **minimum number of turns, output tokens, and wall-clock seconds for an omniscient, zero-error agent**.

---

## 5. Addendum (orchestrator, 2026-12-18): the public benchmark and the resource claim

### 5.1 The commenter's benchmark is public, and it is the bar

The commenter ran GPT-6.3 Astra on the `pd-hub` prompt of `github.com/mgwalkerjr95/ai-pcb-layout-boards` and reported results "nearly identical" with KiCad or Kelvin, "also in terms of RAM and CPU". That repository holds three layout kits with a starting board and a judge (`buck/start`, `iox32/start`, `nvme/start`; `python3 judge/referee.py --kicad <board> --finished`) and two prompt-start tasks (`nvme/prompt-start`, `pd-hub`). Its published results are the numbers to beat:

| Kit | Best published run | Time | Cost |
| --- | --- | ---: | ---: |
| `buck` (25 parts, 4 layers) | Cathode Pro | 7.7 min | $2.39 |
| `buck` | Fable 5.2, plain KiCad | 65.8 min | $21.17 |
| `iox32` (115 parts, 2 layers) | Cathode Pro | 11.7 min | $3.75 |
| `iox32` | Fable 5.2, plain KiCad | 128.8 min | $40.49 |
| `nvme` (58 parts, 10 Gb/s pairs) | Astra 6.3, plain KiCad | 34.7 min | $13.80 |
| `nvme` | Fable 5.2, plain KiCad | 113.5 min | $40.94 |
| `pd-hub` (≈300 parts, prompt start) | Astra 6.3, KiCad | 35.4 min | $13.19 |

In that repository the KiCad run of `pd-hub` wrote its own autorouter in C++ (`rt.cpp`) and its own pair routes. An agent with Kelvin that does the same has not used Kelvin. Section 3's three sealed tasks are replaced by these kits, unchanged, judged by their own referee, with Kelvin runs on Sonnet 5.5, Fable 5.2 and Astra 6.3 in their own harnesses (Claude Code, Codex CLI).

### 5.2 Measure what the agent's machine does, not only the editor

`docs/speed/scoreboard.md` measures single headless jobs on `pic_programmer` (for example `pcb drc`: 40 MiB vs 2,068 MiB). `docs/speed/scoreboard-app.md` has no memory row for the app, and nothing measures a whole agent session. In a prompt-start run, RAM and CPU are dominated by the agent's own Python, its own router and the agent CLI, so the editor's advantage disappears from the totals unless the agent hands that work to Kelvin. Each benchmark run records peak RSS and CPU seconds of the whole process tree (agent CLI, `kelvin mcp`, the app, every child) on both sides.

### 5.3 Make the agent use Kelvin

Add to the plan, before Rank 1:
- A first-call hint in the MCP `instructions` and the tool descriptions: "route with `board.autoroute`, pairs with the pair router; do not write a router or call `pcbnew`".
- A transcript check in the benchmark: count Bash/Python calls that write board geometry or import `pcbnew`. A nonzero count on the Kelvin side is a Kelvin bug.
- Codex setup verified end to end (`codex mcp add kelvin -- kelvin mcp`, `--attach` variant) and documented on `/mcp/`.
