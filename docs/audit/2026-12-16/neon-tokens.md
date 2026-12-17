# Kelvin Agent Token Efficiency Plan (Gemini 4 Neon, 2026-12-16)

**Verdict.** Kelvin does not have a startup-text problem; it has a **turn-amplification and late-session retry problem**, paired with **unbounded companion files and oversized render images**.

In the 16 December paired Sonnet 5.5 pilot ([access-pilot-1216.md](../../progress/access-pilot-1216.md)), Kelvin finished in half the wall time (923.2 s vs 1,846.8 s), wrote 44% fewer output tokens (45,207 vs 80,756), and spent less non-cache tokens (271,733 vs 284,733), yet consumed **2.03x total tokens** (5,017,867 vs 2,472,572). **94.6% of Kelvin's total tokens (4,746,134) were cache reads**, driven by **80 model responses vs KiCad's 46** (109 vs 51 tool calls; 11 vs 4 tool errors). Board design alone caused 96% of Kelvin's excess tokens (2,445,510 of 2,545,295): seven late responses adjusting silkscreen labels reread **809,562 tokens** — nearly matching the **834,088 tokens** reread across all 16 placement and routing responses earlier in the session.

Shaving another 500 bytes off the 4,477-byte MCP startup payload (`tools/list` + `instructions`) saves ~10,000 cache-read tokens over an 80-response run (0.2%). Eliminating one late retry turn, one accidental companion `.d.ts` read, or three oversized renders saves **100,000–1,000,000+ tokens**.

---

## 1. The Token Physics Driving Kelvin Sessions

In a multi-turn conversation of $N$ model responses where response $t$ adds $\Delta_t$ tokens (tool call arguments + tool text + image tokens + assistant reasoning/output) to the prompt prefix:

$$\text{Cache reads} \approx \sum_{t=1}^{N} \left(P_0 + \sum_{k < t} \Delta_k\right) = N \cdot P_0 + \sum_{t=1}^{N-1} (N - t)\,\Delta_t$$

Three consequences govern every engineering priority below:

1. **Late turns are quadratically expensive.** At turn 45–51 of a 100k–140k context design session, *every single extra model response* (an extra save approval, an Undo, a failed lookup, a single-view render, or an extra verification pass) costs **100k–140k cache-read tokens** regardless of how tiny its reply is.
2. **Early bulk payloads compound across the entire run.** Reading a 26 KB workflow file, a 68.5 KB `.d.ts` file, a ~472 KB generated operations `.d.ts` file, or an 800–1440 px image on turn 2–10 is billed $(N - t)$ times on every subsequent response.
3. **Output tokens cost 50x cache-read tokens.** On Claude pricing (input 1x, cache write 1.25x, cache read 0.1x, output 5x), Kelvin beat KiCad on reported USD ($1.8017 vs $1.8132) *despite* 2.03x raw tokens solely because Kelvin saved 35,549 output tokens. Any fix that pushes logic out of engine/prelude helpers back into model-written code will regress both USD cost and latency.

---

## 2. End-to-End Trace Across Every Entrypoint Family

All byte counts and source locations below were verified directly on the shared `v02` working tree (uncommitted edits included) and cross-checked against `docs/audit/2026-12-16/{opus,supplement,members}` (1,087 audited entry points + 3,595 `pcbnew` definitions).

| Lifecycle stage / Family | Code location | Measured size / limit in `v02` | How tokens & re-reads arise | Audit refs |
|---|---|---|---|---|
| **MCP default v2 startup** (`open`, `do`, `render`, `search`) | [surface.rs:15-112](../../../crates/cli/src/surface.rs#L15-L112), [do_tool/text.rs:1-7](../../../crates/ax/src/do_tool/text.rs#L1-L7), [agent-text-hash.txt](../../../xtask/checks/agent-text-hash.txt) | `tools/list` 3,770 B + `instructions` 707 B = **4,477 B** (~1.1k tok) | Already lean. Risk is *over-compression*: dropping constraints/defaults from prose causes extra `search` or error turns that cost 50–100x more than the saved bytes. | `K-MCP-05`, `S-DO-01..04` |
| **MCP `--full-tools`** (682 tools) | [session.rs:348-430](../../../crates/cli/src/session.rs#L348-L430), [catalog.rs:11,239-251](../../../crates/cli/src/mcp/catalog.rs#L239-L251) | **>570 KB** (~150k+ tok) unpaginated | Standard MCP clients never send `_meta["dev.trykelvin/tools"]`, so `tools/list` returns all 682 tools on turn 1, blowing context budgets immediately. | `K-MCP-01`, `K-OP-FULLROW`, `S-MCP-01` |
| **MCP legacy surface** (`KELVIN_MCP_TOOLS=legacy`) | [surface.rs:145-151](../../../crates/cli/src/surface.rs#L145-L151), [ax/surface.rs:11-50](../../../crates/ax/src/ax/surface.rs#L11-L50), [codemode.rs:15-25](../../../crates/ax/src/codemode.rs#L15-L25) | 10 local / 9 attached tools, ~6.0–6.9 KB | No `do` combining code+verify+save+select+snapshot+kept paging; forces separate turns for read, edit, check, and save; repeats full `rule_diff` on every save refusal (`efficiency-wide-1214.md:34`). | `K-MCP-14`, `K-MCP-04` |
| **App attach wire & dispatcher** | [attach.rs:421-560](../../../crates/app/src/shell/attach.rs#L421-L560), [surface.rs:103-112](../../../crates/cli/src/surface.rs#L103-L112) | 4 listed tools, but dispatcher answers **170+ raw names** | Raw `QUERIES` / `apply_batch` / `redo` bypass `do`'s 6 KB `REPLY_RESULT_BYTES` compaction, `select`, and `result_id` paging; `open` in attached mode ignores/refuses paths (`K-MCP-06`), and review/approval stalls require extra turns when proposals are split. | `S-ATT-01`, `K-MCP-06`, `K-MCP-10`, `K-MCP-12` |
| **Installed skill & generated `.d.ts` files** | [install.rs:100-119](../../../crates/ax/src/ax/install.rs#L100-L119), [shell.rs:499-822](../../../crates/ax/src/ax/shell.rs#L499-L822), [operation_types.rs:74-159](../../../crates/plugins/src/operation_types.rs#L74-L159) | `SKILL.md` **3,655 B**; `kelvin-workflows.md` **25,990 B**; `kelvin.d.ts` **68,560 B**; `kelvin-operations.d.ts` **~472 KB** (682 ops, 2,356 `ArgDef`s + 51,369 B `query_results.d.ts`) | **Largest static trap in Kelvin.** `SKILL.md` links all three giant companion files directly. An agent that calls `Read` on `kelvin-workflows.md` (+6.5k tok), `kelvin.d.ts` (+17k tok), or `kelvin-operations.d.ts` (+118k tok) early in a run multiplies that payload across every remaining turn. | `K-OP-DTS`, `K-JS-01..04` |
| **Discovery & search** (`search`, `kelvin.help`, `kelvin ax search`) | [ax/mod.rs:493-854](../../../crates/ax/src/ax/mod.rs#L493-L854), [search_names.rs:29-92](../../../crates/ax/src/ax/search_names.rs#L29-L92), [host.rs:890-957](../../../crates/plugins/src/host.rs#L890-L957), [ipc_docs.rs:105-159](../../../crates/ax/src/ax/ipc_docs.rs#L105-L159) | Top-3 recall: **426/673** engine ops (63.3%), **58/72** script calls (80.6%). Detail budget 1,400–2,900 B, batch cap 6,000 B. | 1) Missed recall triggers follow-up `search` calls or `.d.ts` file reads (4 searches on Field logger, 2 on DIP-10). 2) `search {query: "kelvin."}` / prefix lookup ([ax/mod.rs:734-742](../../../crates/ax/src/ax/mod.rs#L734-L742)) has **no `limit` and no total byte cap** (1,200 B per member x all members). 3) `ipc.pcbnew_gaps` ([ipc_docs.rs:105-108](../../../crates/ax/src/ax/ipc_docs.rs#L105-L108)) packs all 68 gap rows into one unbounded `about` string. 4) `kelvin.help` lacks parameter shapes for script calls (`K-JS-04`) and refuses `pcbnew.Class.method` ([host.rs:910-912](../../../crates/plugins/src/host.rs#L910-L912)). 5) `shell_docs` sets `args: Vec::new()` (`K-CLI-03`), forcing follow-up `--help` shell calls. | `K-OP-NEED`, `K-JS-04`, `K-JS-05`, `K-CLI-03`, `S-JS-06` |
| **Script API & `do` edit/verify/save loop** | [do_tool.rs:313-581](../../../crates/ax/src/do_tool.rs#L313-L581), [receipt.rs:16-50](../../../crates/ax/src/do_tool/receipt.rs#L16-L50), [saving.rs:74-201](../../../crates/ax/src/do_tool/saving.rs#L74-L201), [prelude.js:141-675](../../../crates/plugins/src/prelude.js#L141-L675), [try_copper.rs:18-235](../../../crates/plugins/src/host/try_copper.rs#L18-L235), [pcb_tidy_silk.rs:28-208](../../../crates/engine/src/core/pcb_tidy_silk.rs#L28-L208) | `SCRIPT_BYTES` 6,000 B; `KEPT_BYTES` 256 KiB; `KEPT_LIMIT` 8; `MAX_CANDIDATES` 8; `MAX_CALLS` 64; `LISTED` 1,000 | **#1 driver of excess turns (80 vs 46) and tool errors (11 vs 4):**<br>• **Setup/rule ceremony**: `query("setup", {})` fails without `page` ([setup.rs:361](../../../crates/engine/src/core/setup.rs#L361)); `exact_setup` auto-approval only works for `do {setup: ...}` on a clean design without `replace:true` ([surface.rs:322-340](../../../crates/cli/src/surface.rs#L322-L340)), not `kelvin.setup(...)` in `code` or board-only holes from `kelvin.build` — forcing preview -> apply -> approve `rule_id` (3 turns instead of 1).<br>• **Silkscreen label loop**: `board.tidy_silkscreen` ([pcb_tidy_silk.rs:82-126,192-208](../../../crates/engine/src/core/pcb_tidy_silk.rs#L82-L126)) triggers only on pad/label/edge collisions (not exposed vias/copper), tests only 8 fixed single-ring unrotated offsets, and skips `Value`/free text — causing 7 turns + 3 Undos (809k cache reads) on Field logger.<br>• **Avoidable errors**: `kelvin.find({kind:"text"})` rejected ([prelude.js:217](../../../crates/plugins/src/prelude.js#L217)); `tryCopper` cap of 8 candidates undocumented in workflows; `kelvin.pads()` (nm) vs `kelvin.find({kind:"pad"})` (mm) silent unit split (`K-JS-01`); `mm`/`toMm` silent overflow/misuse (`S-JS-01..02`); missing enum/unit/JSON schemas (`K-OP-ENUM/UNIT/JSON`).<br>• **No DRC-guarded script transaction**: `kelvin.attempt` ([prelude.js:192-209](../../../crates/plugins/src/prelude.js#L192-L209)) only rewinds on throw/`false`, not on DRC regression — causing 16 post-route cleanup/repair/verify calls on Sonde Xilinx.<br>• **Per-turn reply boilerplate**: `receipt.rs:17-21` repeats `scope`, `coverage`, `revision`, `library_checks` on every edit; `do_tool.rs:265-275` emits `render`/`check` `next` hints even for non-blocking warnings; redundant `open` on same project ([surface.rs:249-253](../../../crates/cli/src/surface.rs#L249-L253)) re-sends full `summary`. | `K-JS-01`, `K-OP-UNIT`, `K-OP-ENUM`, `K-OP-JSON`, `S-JS-01..02`, `M-OP-01..06` |
| **Visual / Render & auto-attached pictures** | [picture.rs:34-36,219-225](../../../crates/ax/src/ax/picture.rs#L34-L36), [parts.rs:25,85-87,118-120](../../../crates/plugins/src/parts.rs#L25), [export/render3d.rs:67-72](../../../crates/plugins/src/export/render3d.rs#L67-L72) | `DEFAULT_SIZE` **800 px** (~853 tok); `changes` **1,000 px** (~1,333 tok/doc); `parts.rs` pane `720x560` -> **1440x560** (~1,075 tok) | 1) Default 800 px image is 2.78x the pixel area of the 480 px recommended in `SKILL.md` (~307 tok). 2) `render` only supports **one view per call**, forcing 3 separate render calls on DIP-10 and 8 on Field logger (~7k–10k image tokens carried forward across 20–40 turns = 150k–350k cache reads). 3) `kelvin.parts.create` / `kelvin.lib.create({register:true})` auto-attaches a 1440x560 PNG with no `picture: false` option, whereas `kelvin.lib.create({library:"Local"})` attaches none and forces extra `render` calls. | `K-MCP-09`, `K-MCP-13` |
| **CLI (`kelvin`, `kelvin ax`, `kicad-cli` tree, `parts`, `plugin`, `job.run`)** | [shell.rs:113-298](../../../crates/ax/src/ax/shell.rs#L113-L298), [ax/mod.rs:412-479](../../../crates/ax/src/ax/mod.rs#L412-L479), [bounded.rs:181-189](../../../crates/ax/src/cli/bounded.rs#L181-L189), [parts.rs:109,180,197](../../../crates/ax/src/parts.rs#L109), [plugin.rs:73,180](../../../crates/ax/src/plugin.rs#L73), [autoroute.rs:134](../../../crates/ax/src/autoroute.rs#L134) | `kelvin ax query` limit 50 (top-level arrays only); `plugin test` `RESULT_LIMIT` **24,000 B** ([report.rs:13,296](../../../crates/plugins/src/report.rs#L13)); `plugin api` dumps 68.5–472 KB | 1) `job.run` requires the design to be saved in an *earlier* `do` call ([bounded.rs:181-189](../../../crates/ax/src/cli/bounded.rs#L181-L189)) — cannot combine `save:true` + `job.run` in one call. 2) `kelvin ax query` only paginates top-level arrays ([ax/mod.rs:462-479](../../../crates/ax/src/ax/mod.rs#L462-L479)); nested lists (`board.model3d`, 32-layer `board_stackup`, `symbol.fields`) are unbounded. 3) `kelvin parts` uses `to_string_pretty` (+30% whitespace tokens). 4) `kelvin pcb autoroute` streams progress lines to `stderr` even when non-TTY. 5) `kelvin plugin test` uses 24 KB limit instead of 6 KB `REPLY_RESULT_BYTES`. 6) `kelvin plugin api` / `--operations` / `--python` lack `--filter` / `--compact`, encouraging full dumps into shell stdout. | `K-CLI-03`, `K-CLI-05`, `S-OP-01`, `K-KCLI-REPORT` |
| **IPC & Python (`kelvin api serve`, `kipy`, `pcbnew`, `worker.py`)** | [\_shape_engine.py:20-68](../../../crates/api/python/pcbnew/_shape_engine.py#L20-L68), [\_board.py:929-990](../../../crates/api/python/pcbnew/_board.py#L929-L990), [worker.py:55-69](../../../crates/plugins/src/worker.py#L55-L69), [ipc_docs/python.rs:80-98](../../../crates/ax/src/ax/ipc_docs/python.rs#L80-L98) | 3,595 `pcbnew` defs; 55 raising + 75 inherited raising members; `worker.py` log line cap 2,000 chars | 1) `SHAPE_*` calls without a board spawn a hidden `kelvin api serve` on a temp empty board and pay one IPC round-trip per call (`M-PY-13`). 2) `BOARD._flush` sends multiple commits (`set_item_settings` loop, `update_items`, `create_items`, `delete_items`, `set_title_block`) then unconditionally calls `self._refresh()` re-fetching the whole board (`M-PY-05`, `M-PY-10`). 3) Uncaught `NotImplementedError` on 55+75 unported/inherited `pcbnew` calls (`M-PY-08`, `M-PY-12`) or `GetTextBox` on rotated text (`M-PY-01`) aborts scripts mid-run, forcing full edit-debug turns. 4) `worker.py` emits full Python tracebacks + 2 KB log lines without compacting repeated warnings. 5) `ipc_docs/python.rs:81` appends `"Print it with kelvin plugin api --python <name>."` to *every* row of a 10-row search page (~500 wasted bytes/page). | `M-PY-01`, `M-PY-05`, `M-PY-08`, `M-PY-10`, `M-PY-12`, `M-PY-13`, `S-PY-05`, `S-PY-08` |

---

## 3. Prioritized High-Leverage Shared Fixes

Fixes are ordered by **expected reduction in total session tokens and USD** across all families, prioritizing shared infrastructure over per-operation micro-edits.

### P1. Defuse Context-Bomb Surfaces (Companion `.d.ts` / Workflows / `--full-tools` / Legacy / Attach)

**Why first:** A single accidental read of `kelvin-operations.d.ts` (~118k tok), `kelvin.d.ts` (~17k tok), or `--full-tools` (>150k tok) blows more tokens than an entire task.

**Implementation:**
1. **Keep giant generated files out of the default skill directory (`crates/ax/src/ax/install.rs:100-119`, `crates/ax/src/ax/shell.rs:499-524`):**
   - Stop writing `kelvin-operations.d.ts` (~472 KB) into `~/.claude/skills/kelvin/` alongside `SKILL.md` (keep `kelvin plugin api --operations` and `kelvin plugin scaffold` generating it only for TypeScript plugin projects).
   - Split `kelvin-workflows.md` (26 KB) into small topic files under `workflows/` (e.g. `design.md`, `setup.md`, `library.md`, `review.md`, `routing.md`, `deliver.md`, `shell.md`, ~2–4 KB each) and replace the `kelvin.d.ts` link in `SKILL.md` with explicit `search {query: "..."}` / `kelvin.help("...")` instructions plus a compact 2 KB `api-index.md` listing only `kelvin.*` signatures and units. Preserve `kelvin ax setup --print` backwards compatibility by concatenating topics or printing the index, and update `install.rs` backup/migration tests.
2. **Default-paginate or gate `--full-tools` (`crates/cli/src/mcp/catalog.rs:239-251`, `crates/cli/src/main.rs:59-62`, `K-MCP-01`):**
   - When `Surface::Full` receives `tools/list` with no `_meta["dev.trykelvin/tools"]` and no `cursor`, return the first page (`limit = 50` or core 10 tools + `nextCursor`) using standard MCP cursor pagination instead of dumping 682 tools (keep an explicit `KELVIN_MCP_UNPAGED=1` escape hatch only if an existing harness requires it). Add deprecation path for `KELVIN_MCP_TOOLS=legacy` (`K-MCP-14`).
3. **Lock down the attached app dispatcher (`crates/app/src/shell/attach.rs:421-505`, `S-ATT-01`):**
   - Route all attached `execute` / `query` / `edit` results through the same `REPLY_RESULT_BYTES` (6 KB) compaction and `do_keys` snapshot retention as standalone `do`, and restrict `answers(tool)` to the surface negotiated at `hello` (plus explicit `legacy` opt-in for backwards compatibility).

**Proof (offline + integration):**
- Measure total bytes under installed `~/.claude/skills/kelvin/` (target: `SKILL.md` <= 3.7 KB, no single workflow file > 4.5 KB, zero >10 KB `.d.ts` files in the skill root).
- MCP protocol test: `tools/list` on `--full-tools` with empty `params` returns <= 30 KB with `nextCursor`, and iterating `cursor` yields all 682 tools deterministically.
- `cargo xtask agent-text` passes with updated hash and `docs/ax/text-changes.md` entry.

---

### P2. Compress High-Frequency Multi-Turn Loops in `do` and Core Helpers

**Why second:** Turn count drives 94.6% of Kelvin's tokens. Four specific loops account for most of Kelvin's excess responses across the pilot tasks.

**Implementation:**
1. **Fix `board.tidy_silkscreen` so silkscreen finishes in 1 call (`crates/engine/src/core/pcb_tidy_silk.rs:41-208`):**
   - Add exposed copper/solder-mask openings (vias, mounting holes, pad mask openings — matching `DrcCode::SilkMaskClearance`) as collision triggers in `Obstacles::collision`, not just pads/labels/outline.
   - Expand `candidates()` from 8 fixed single-ring unrotated offsets to a bounded spiral search (2 rings + 90-degree rotation + optional `include_values: bool` / free board text opt-in), still verified by `Judge` against `SILK_CODES`.
   - Return compact `{moved: N, remaining: [{reference, why, at_mm}]}` (only listing moves if <= 10 or requested), so an agent knows immediately whether 0 silkscreen warnings remain without 7 turns and 3 Undos.
2. **Add DRC-guarded script transactions: `kelvin.attemptClean(fn, options?)` (`crates/plugins/src/prelude.js`, `crates/plugins/src/host.rs`):**
   - Wrap `mark` / `rewind` / `release` with a targeted before/after check (default: no new DRC errors, no new opens, no locked-copper changes; optional `allow_warnings: false` or `rules: [...]`).
   - If the body regresses, auto-rewind in the *same* `do` call and return `{ok: false, rolled_back: true, new_errors: [...]}` instead of applying a broken cleanup, forcing the agent to see the failure on the next turn, call `do {undo: "undo"}`, and retry (eliminates Sonde Xilinx's 16 post-route cleanup turns and Field logger's 3 Undos).
3. **Eliminate unnecessary setup & `rule_id` round-trips (`crates/ax/src/do_tool.rs:452-486`, `crates/cli/src/surface.rs:322-340`, `crates/engine/src/core/setup.rs:353-405`):**
   - Extend `exact_setup` auto-approval cleanly to `kelvin.setup(...)` calls inside `do {code, save: true}` when the *only* `rule_diff` changes match the explicit `kelvin.setup` patch (recording the declared setup delta in `HostState` just like `surface.rs:327-338` already does for `do {setup}` — never auto-approving `replace: true` or undeclared rule edits, preserving full safety).
   - For `kelvin.build` mounting holes (`shell.rs:571`): do not trip `rules_changed` on benign default footprint-only metadata created during `create: true` initial project creation, or declare the expected hole rule delta in the same `build` transaction so a brand-new project saves cleanly in one call instead of holding for `expected_rules`.
   - Allow `kelvin.query("setup", {})` (omitted `page`) to return `{pages: [...], summary: {...}}` (or redirect cleanly to the available page names in 1 line) instead of burning a turn on a missing-`page` error (observed on Six-layer setup).
4. **Allow `do {save: true, plan: [{command: "job.run", ...}]}` in one call (`crates/ax/src/do_tool.rs`, `crates/ax/src/cli/bounded.rs:181-189`):**
   - When a `do` request has both edits/save and trailing read-from-disk `job.run` steps (or `deliver` + `job.run`), execute the checked save first and run `job.run` only if `persisted: true`, eliminating the forced extra turn between saving and exporting STEP/ODB++/IPC-2581/PDF/netlist.

**Proof:**
- Engine unit tests on `board.tidy_silkscreen` with a board that has `silk_over_copper` over vias and `silk_edge_clearance` near the edge: verify 0 remaining silkscreen warnings in 1 call (break the via check and watch the test fail).
- Plugin/AX contract tests for `kelvin.attemptClean`: verify rollback on introduced clearance error leaves `revision` unchanged and returns `rolled_back: true` with exact error spots; verify clean edit commits in 1 step.
- AX tests for `do {code: "kelvin.setup(...)", save: true}`: verify exact patch auto-approves, while any extra undeclared rule change (e.g. `constraints.set`) is still held as `rules_changed` (no safety weakening).
- Offline workflow replay (`docs/audit/2026-12-14/workflows.py` + `context_cost.py`): verify Setup completes in <= 2 calls and Design label-tidy completes in 1 call.

---

### P3. Cut Image Token Cost by 60–75% Across Every Visual Surface

**Why third:** Every `render` adds ~853–1,333 image tokens that persist in cache for every subsequent turn. DIP-10 spent 3 renders; Field logger spent 8 renders.

**Implementation:**
1. **Lower default render resolution (`crates/ax/src/ax/picture.rs:34-36,219-225`):**
   - Change `DEFAULT_SIZE` from `800` to `480` (~307 tok vs ~853 tok — **64% fewer image tokens**), matching what `SKILL.md:521` already advises.
   - Change `changes: true` default from `MAX_SIZE` (`1000`, ~1,333 tok/doc) to `640` (~546 tok/doc). Keep explicit `size` (64..1000) and `save_size` (up to 2400) unchanged for full backwards compatibility.
2. **Add multi-view composite `render` (`crates/ax/src/ax/picture.rs:98-135`, `crates/ax/src/ax/surface.rs:125-148`):**
   - Add an optional `views` array (max 4 panels, tiled into a single composite PNG bounded by `size` or 960 px long side), e.g., `render {views: [{side:"front"}, {side:"back"}]}` or `render {views: [{view:"symbol", of:"Local:DIP10"}, {view:"footprint", of:"Local:DIP10"}]}`.
   - Turns 2–3 separate render round-trips into **1 tool call and 1 compact contact sheet**.
3. **Make auto-attached script pictures opt-in and smaller (`crates/plugins/src/parts.rs:25,85-87,118-120`, `crates/plugins/src/export/render3d.rs:40,70-72`):**
   - Shrink `parts.rs` `PANE` from `(720, 560)` (1440x560 = ~1,075 tok) to `(440, 340)` (880x340 = ~400 tok).
   - Add `picture?: boolean` to `kelvin.parts.create` / `kelvin.lib.create` (default `true` only in `preview: true` or when explicitly requested, `false` on `save`/non-preview unless asked) so non-visual workflows do not pay 1,075 recurring image tokens silently.

**Proof:**
- Unit tests in `crates/ax/src/ax/picture/view_tests.rs`: verify default board render is <= 480 px long side, explicit `size: 800` still returns 800 px, and a 2-panel `views` call produces one tiled PNG with both views and clear labels.
- Inspect `--snap` / rendered 480 px board and 880x340 part-sheet PNGs by eye to confirm pad numbers, silkscreen labels, and DRC markers remain legible.

---

### P4. Eliminate Error-Induced Retries & Fix Discovery Recall

**Why fourth:** Every tool error in `access-pilot-1216.md` (11 in Kelvin vs 4 in KiCad) wastes an entire model turn plus error text carried forward.

**Implementation:**
1. **Fix the exact error traps hit in real runs:**
   - **Text lookup (`crates/plugins/src/prelude.js:217`, `crates/engine/src/ax/find.rs`):** Accept `kind: "text"` in `kelvin.find` (matching board text shapes + visible footprint fields, or schematic text + labels) instead of rejecting `"text"` as an unknown kind.
   - **`kelvin.tryCopper` limits (`crates/plugins/src/host/try_copper.rs:20-21`, `shell.rs:764`):** Raise `MAX_CANDIDATES` from `8` to `32` (bounded by the existing wall clock / `still_wanted()` interrupt and `limits.changes`), and state the exact limits in `kelvin.help("kelvin.tryCopper")` and the workflow doc.
   - **Unit consistency & fail-fast guards (`K-JS-01`, `S-JS-01`, `S-JS-02`, `K-OP-UNIT`):** Make `mm()`/`mil()` throw on i32 overflow (`> 2147.48 mm`), make `toMm()`/`toMil()` reject non-integers or tiny values with a clear hint, add explicit `_mm` fields (or document/deprecate nm-returning `kelvin.pads()` in favor of `kelvin.find({kind:"pad"})`), and fix the 4 engine ops missing length units, 4 missing `.values()` enums (`K-OP-ENUM`), and 17 shapeless `ArgKind::Json` descriptions (`K-OP-JSON`).
2. **Raise `search` top-3 recall from 63% -> >90% and bound all search responses:**
   - Add the missing `search_needs` / synonym rows (`K-OP-NEED`, `K-JS-05`) and fix `EDITOR_GROUPS` / `in_scope` ([ax/mod.rs:616-625](../../../crates/ax/src/ax/mod.rs#L616-L625)) so library, simulation, and setup queries don't miss on first try.
   - Put a hard `limit` (default 10) and `REPLY_RESULT_BYTES` (6,000 B) cap on `kelvin.<ns>` prefix lookups ([ax/mod.rs:734-742](../../../crates/ax/src/ax/mod.rs#L734-L742)) and on `ipc.pcbnew_gaps` ([ipc_docs.rs:105-108](../../../crates/ax/src/ax/ipc_docs.rs#L105-L108) — return summary count + paginated rows instead of one giant string).
   - Return structured parameter shapes from `kelvin.help(name)` for all `kelvin.*` script calls (`K-JS-04`), allow `kelvin.help("pcbnew.Class.method")` to resolve from the same `pcbnew_index.tsv` (`host.rs:910-912`), and populate `args` on `shell_docs` (`K-CLI-03`) so agents don't spend an extra Bash call running `--help`.
   - Fix `M-OP-01..06` (`pad.polygon` mask margin & back-pad default layer, `text.extents` 1 nm guard, `item.bounding_box` partial failure) so geometry queries don't return silently wrong numbers that cause downstream repair loops.

**Proof:**
- Re-run `docs/audit/2026-12-16/operation_search.py` (target: >90% top-3 on 673 ops, up from 426/673) and `script_search.py` (target: >95% top-3 on 72 script calls, up from 58/72).
- Add unit tests verifying `search {query: "kelvin."}` and `search {query: "ipc.pcbnew_gaps"}` stay <= 6,000 bytes with `next_from`.
- Add unit tests for `kelvin.find({kind: "text"})`, `mm(3000)` throwing, `toMm(1.27)` throwing, and `tryCopper` with 16 candidates.

---

### P5. Shared Reply Compaction & Deduplication (MCP, `do`, CLI)

**Why fifth:** Cuts per-turn $\Delta_t$ across every single call once the major turn-count leaks (P1–P4) are closed.

**Implementation:**
1. **Deduplicate unchanged `verify` metadata across turns (`crates/ax/src/do_tool/receipt.rs:16-50`):**
   - Only include `scope`, `coverage`, and `library_checks` in `verify.drc` / `verify.erc` on the first check of a project or when any of those fields change; omit them on subsequent unchanged turns.
   - Omit `next` hints (`do_tool.rs:259-290`) when `worse` contains only non-blocking warnings and `save` was not blocked (keeps agents from chasing suggested `render`/`check` calls for minor warnings mid-workflow).
   - When `open` is called on the *already-open* project with no disk changes, no `focus`, and no `check` ([surface.rs:249-253](../../../crates/cli/src/surface.rs#L249-L253)), return a compact receipt (`{already_open: true, revision, unsaved}`) instead of re-emitting the entire 1–4 KB project summary (add `full: true` if caller wants a full re-print).
2. **Tighten CLI & plugin output budgets:**
   - Replace `serde_json::to_string_pretty` with compact `serde_json::to_string` in `crates/ax/src/parts.rs:109,180,197` (and audit other CLI `--json` emitters).
   - Suppress per-tick `eprintln!` progress lines in `crates/ax/src/autoroute.rs:134` when stderr is not a TTY (unless `--verbose`), preventing Bash tool stderr bloat.
   - Extend `trimmed()` in `crates/ax/src/ax/mod.rs:462-479` to bound nested arrays recursively (not just top-level object values) and enforce a `SCRIPT_BYTES` (6 KB) ceiling on `kelvin ax query` and `board.model3d` (`S-OP-01`).
   - Add `--filter <substring>` and `--compact` to `kelvin plugin api` (including `--operations` and `--python`), and apply `REPLY_RESULT_BYTES` (6 KB, with retained overflow summary) to `kelvin plugin test` instead of the 24 KB `RESULT_LIMIT` (`crates/ax/src/plugin.rs:73`, `crates/plugins/src/report.rs:13,296`).
   - Deduplicate `do_tool/long.rs` vs `report.rs` autoroute summary fields so a stopped autoroute never repeats `routed`/`of`/`stopped`/`continue_id` across both `result` and `autoroute`.

**Proof:**
- Unit tests in `receipt.rs`, `surface.rs`, `ax/mod.rs`, and `report.rs` verifying byte reductions on consecutive edits, redundant `open`, nested `ax query` pagination, and `plugin test` cap <= 6 KB.
- Run `docs/audit/2026-12-14/workflows.py` + `context_cost.py` to confirm cumulative wire bytes drop with zero broken fields.

---

### P6. IPC & Python Efficiency (`pcbnew`, `kipy`, `worker.py`)

**Why sixth:** Lowers token/latency/crash overhead for Python plugins and IPC agents without altering KiCad-ported semantics.

**Implementation:**
1. **Stop spawning hidden `kelvin api serve` for stateless geometry (`M-PY-13`, `crates/api/python/pcbnew/_shape_engine.py:20-68`):**
   - Implement common pure 2D `SHAPE_*` operations (`BBox`, `Move`, `Rotate`, `Collide`, `Length`, `Distance`) directly in Python or via a single batched query, keeping the IPC fallback only for complex polygon boolean/fillet operations.
2. **Batch `BOARD._flush` into one commit and cache IPC item reads per board revision (`M-PY-05`, `M-PY-10`, `crates/api/python/pcbnew/_board.py:929-990`):**
   - Coalesce settings, updates, creates, deletes, and title block into a single commit path, and only refresh invalidated item families instead of re-fetching the entire board after every `_flush()`.
3. **Fail fast and concisely in Python plugins (`M-PY-08`, `M-PY-12`, `crates/plugins/src/worker.py:55-69`):**
   - Keep `kelvin plugin test`'s static raising-call scanner (`plugin.rs:80-86`) in sync with inherited raising members (`M-PY-12`) so agents catch unsupported `pcbnew` calls *before* runtime failures.
   - Deduplicate repeated `pcbnew:` stderr warnings (`_host.py:18-21`) and trim `worker.py` log lines + exception tracebacks to the plugin's own frames (stripping internal `worker.py` / `pcbnew/_session.py` boilerplate frames) with a total log byte budget matching JS (`Logs` cap).
4. **Compact `pcbnew` search output (`crates/ax/src/ax/ipc_docs/python.rs:80-98`):**
   - Remove the per-row `"Print it with kelvin plugin api --python <name>."` suffix (saving ~500 B per 10-row page) and emit it once at the page level in `python_page` (`crates/ax/src/ax/mod.rs:766-788`).

**Proof:**
- Local Python unit suite (`crates/api/python/tests/`) + Windows real-`kipy` integration check verifying `BOARD._flush` request count drops and `SHAPE_LINE_CHAIN` geometry runs with zero child processes spawned when no board is open.
- Verify `crates/api/tests/ipc_docs.rs` and `crates/ax/src/ax/help_tests.rs` pass with the deduplicated `pcbnew` search footer.

---

## 4. Compatibility & Safety Invariants to Preserve

Every fix above must preserve these hard boundaries:

1. **Zero weakening of the save gate.** `expected_rules` / `exact_setup` auto-approval may *only* approve diffs computed directly from an explicit `kelvin.setup` patch (never `replace: true`, never `constraints.set`, never arbitrary rule edits). `verify: "none"` still never bypasses `save: true` checks.
2. **Exact KiCad compatibility on ported surfaces.** Do not alter KiCad-ported IPC reply bytes or the two documented KiCad faults (`copper_layer_count must be below %d` and `pcbnew.FootprintIsWritable` returning `None`; `docs/audit/2026-12-16/supplement/notes.md:67-69`).
3. **Explicit parameter opt-in keeps old behavior.** `render {size: 800}`, `open {full: true}`, `kelvin.lib.create({..., picture: true})`, and `--full-tools` cursor iteration keep every existing capability reachable.
4. **No benchmark-specific wording.** All text changes must pass `cargo xtask agent-text` (deny list + hash pin + `docs/ax/text-changes.md`).

---

## 5. Misleading Assumptions in Current Benchmarking

Inspecting `xtask/src/bench_agent/{stats,claim,run,report,arms/mod}.rs`, `xtask/src/bench_ax/agent.rs`, `docs/audit/2026-12-14/context_cost.py`, and `docs/progress/access-pilot-1216.md` exposes nine measurement traps that can send optimization work in the wrong direction:

1. **Raw `tokens.total` gives 1 cache-read token (0.1x price) the same weight as 1 output token (5.0x price) — a 50x distortion.**
   - In `access-pilot-1216.md`, Kelvin used 2.03x raw tokens yet *cost less* ($1.8017 vs $1.8132) because it saved 35,549 output tokens. Optimizing raw token totals without tracking USD and output tokens risks pushing work back into model-generated scripts, which *increases* both USD cost and wall time.
2. **`cost-weighted tokens` hardcodes `$2.0e-6` per input token (`stats.rs:9,48`, `bench_ax/report.rs:88`) and estimates unfinished runs with fixed `1 / 1.25 / 0.1 / 5.0 * 2e-6` (`agent.rs:278`).**
   - This does not match actual Sonnet/Haiku/Opus pricing or 1-hour cache-write multipliers. It is merely `cost_usd * 500,000`, breaks cross-model comparisons, and creates discontinuities whenever `cost_estimated: true` runs are mixed with provider-billed `costUSD`.
   - **Fix:** Report provider-billed `cost_usd` directly as the primary cost metric, plus separate normalized columns for `model_responses`, `non_cache_tokens` (`input + cache_write + output`), `output_tokens`, `cache_read_tokens`, and `peak_context_tokens`. Compute fallback estimates from a per-model pricing table, never a single constant.
3. **`tool_result_bytes` mixes UTF-8 text bytes with raw base64 PNG bytes (`xtask/src/bench_ax/agent.rs:315-327`).**
   - A 150 KB PNG adds 200,000 bytes to `tool_result_bytes` (as if it were ~50,000 text tokens), whereas Claude bills images by pixel area ($W \times H / 750 \approx 853$ tokens for 800x800). Conversely, a flat schematic PNG can compress to 20 KB of base64 while still costing 1,333 vision tokens.
   - **Fix:** Track `tool_result_text_bytes` and `tool_result_image_pixels` (or estimated image tokens $\sum \lceil W_i H_i / 750 \rceil$) separately in `run.json`.
4. **The `agent-text` startup gate budgets 4.5 KB of MCP text while ignoring ~566 KB of installed companion files.**
   - `xtask/checks/agent-text-hash.txt` enforces strict ceilings on `tools/list` (3,800 B) and `instructions` (total 4,700 B), yet `kelvin ax setup --install` drops `kelvin-workflows.md` (26 KB), `kelvin.d.ts` (68.5 KB), and `kelvin-operations.d.ts` (~472 KB) into the skill folder with no byte ceiling and no transcript metric tracking whether the agent `Read` them.
   - **Fix:** Record `skill_file_read_bytes` (bytes read from `.claude/skills/kelvin/*`) in `run.json` and enforce per-file byte ceilings on every file installed into the skill directory.
5. **Gating on `tool_calls.total` instead of `model_responses` (`stats.rs:13,49`, `claim.rs:173`).**
   - Parallel tool calls in a single assistant response share **one** cache read; sequential single-tool turns multiply the entire context. `run.json` already records `turns_usage`, yet `stats.rs` and `claim.rs` ignore `turns_usage.len()` (`model_responses`).
   - **Fix:** Promote `model_responses` (`turns_usage.len()`) and `peak_context_tokens` to first-class benchmark metrics alongside `tool_calls.total`.
6. **`context_cost.py`'s `traffic()` (`context_cost.py:13-35`) counts per-call re-reads and omits the fixed host prefix and assistant output.**
   - `traffic()` assumes every call is a separate turn and starts from 0 bytes (`P_0 = 0`), understating the true cost of extra turns by the ~15–25k fixed Claude Code system+tool+skill prefix and overstating parallel calls.
   - **Fix:** Extend `traffic()` to group calls by response and accept a configurable `base_prefix_tokens` (e.g. 20,000) so offline replays predict real cache-read sensitivity accurately.
7. **Pooled ratio-of-medians in `claim.rs` (`stats.rs:204-237`) is distorted by heterogeneous family costs.**
   - Pooling 0.10 USD `library` runs with 1.24 USD `design` runs into one median makes the headline ratio sensitive to whichever family sits near the global median rather than paired per-task efficiency.
   - **Fix:** Compute per-family paired ratios (or geometric mean of per-task ratios `cand_i / base_i` with paired bootstrap) alongside the pooled median.
8. **Current pilot (`n = 4`, 1 per family) misses 5 of 9 benchmark families and all non-default entrypoints.**
   - `review`, `change`, `sim`, `fabcheck`, `app` (attached), `kelvin-cli`, and IPC/Python (`pcbnew`/`kipy`) have zero paired token measurements in the 16 Dec pilot. Offline scripted replays (`workflows.py`) test hand-written optimal scripts and cannot predict how many discovery/retry turns a real LLM chooses to take.
9. **`access.py`'s unknown-tool recovery check (`docs/audit/2026-12-16/README.md:50`) only checks substring presence in the first 512 bytes.**
   - It does not measure whether the reply stays concise (total bytes) or whether the right tool is suggested *first* rather than buried in a list. Pair it with a strict `max_reply_bytes <= 512` assertion (as `catalog.rs:282` already tests for a 1-in-5 sample).

---

## 6. Recommended Execution Sequence

1. **Zero-cost offline groundwork first (no paid runs):**
   - Land **P1** (split workflows, remove `kelvin-operations.d.ts` / `kelvin.d.ts` from default skill root, paginate `--full-tools`, compact attach dispatcher) + **P3** (480 px default render, multi-view composite, opt-in compact part sheet).
   - Land **P2** (upgrade `board.tidy_silkscreen`, add `kelvin.attemptClean`, extend `exact_setup` auto-approval to `kelvin.setup` in `code`, allow `save:true` + `job.run`, fix `query("setup", {})`).
   - Land **P4** (`kind:"text"`, `tryCopper` cap/docs, unit/enum/JSON guards, search recall >90%, bounded prefix/gap search, `shell_docs` args, `kelvin.help` shapes).
   - Land **P5** (deduplicated `verify` metadata, compact `open`, compact CLI JSON, recursive `ax query` bounds, 6 KB `plugin test`) + **P6** (`pcbnew` shape/flush/cache/traceback/search compaction).
   - Land the **benchmarking fixes** (`model_responses`, `peak_context_tokens`, separate text vs image pixel accounting, `skill_file_read_bytes`, per-family paired ratios).
2. **Offline verification gate (before spending any API budget):**
   - `operation_search.py` (>90% top-3) and `script_search.py` (>95% top-3).
   - `workflows.py` + updated `context_cost.py` (response-grouped with 20k base prefix).
   - `cargo xtask agent-text`, `crates/ax` + `crates/plugins` + `crates/cli` + `crates/api` tests, and visual `--snap` check at 480 px.
3. **One bounded paired validation run after all P1–P5 fixes land together:**
   - Re-run the 4 families from `access-pilot-1216.md` plus `review` and `app` (attached) on unseen seeds, targeting: **>= 40% reduction in `model_responses` on `design` and `route`**, **>= 50% reduction in `cache_read` tokens**, **<= 3 tool errors total across the 4-family suite**, and **zero regression in pass rate or wall time**.
