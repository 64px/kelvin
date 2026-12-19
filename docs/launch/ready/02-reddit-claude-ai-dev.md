# Reddit Launch Copy: Claude, AI, MCP, Side Projects, FOSS, and Dev Subreddits

Every post below was checked against live subreddit rules on December 17, 2026. Live site: `https://trykelvin.app`. Repo: `https://github.com/hridaya423/kelvin`. Space standalone Reddit posts to **1 to 2 per day max** so you never trip Reddit's spam filters.

---

## 1. r/ClaudeAI (1.38M subs) -- DAY 2 FLAGSHIP POST (MAX VIRALITY)

- **Post type:** Keep the killer video from `r/ClaudeCode` + body text
- **Flair:** `Built with Claude`
- **Timing:** **Post right now (~13:00 to 15:00 UTC / 8:00 to 10:00 AM EST)** — peak Friday morning US traffic window!
- **Structure:** Max-virality Vibe Hardware title → Live Claude Editing + API Cost/Time table → 6-row Speed & Memory table → Built-in native autorouter → tight Rule 7 build note.

### Title
```
Vibe hardware is real now: I ported all of KiCad 10 to Rust. 21x faster DRC, built-in autorouter, and Claude edits live copper (56% fewer tokens).
```

### Body
```
Designing real circuit boards with Claude in KiCad usually hits a wall fast: KiCad splits your workspace across six windows with slow checks and only manual push-and-shove routing, while Claude burns through huge token budgets trying to edit raw board files blind.

So I built **Kelvin**, a completely free, open-source (GPL-3.0) Rust port of KiCad 10 for Windows, macOS, and Linux. It opens normal KiCad 10 projects straight off disk and saves normal KiCad files right back (zero lock-in, jump back to KiCad anytime), puts all six editors (board, schematic, 3D, Gerber, footprint, symbol) into tabs inside one GPU window (`wgpu`, 0.515 ms median CPU frame on an M4 Mac mini), imports 11 other formats (Altium, Eagle, EasyEDA, LTspice, etc.), and exports ready-to-order JLCPCB, PCBWay, or OSH Park zips via `kelvin pcb fab` so you can actually get real boards manufactured and shipped to your door.

### Live hardware editing with Claude (3.2x cheaper, 4x faster)

Hit **Cmd+J** inside Kelvin (or run `kelvin mcp --attach` from Claude Code / Claude Desktop) to work on the board open in front of you. Every proposed edit previews directly on your copper along with the DRC diff so you click accept or reject, and one undo takes it back.

Instead of dumping 686 CAD tools into context, the default MCP server exposes just **4 tools** (`open`, `search`, `do`, `render`), including zoomed PNG crops (`look: "R1"`) so Claude can actually see what it placed instead of guessing and retry-looping over raw text. Across a blind 8-task paired test with Claude Sonnet 5.5 where both tools passed 8/8 PCB tasks:

| 8 blind PCB tasks (Sonnet 5.5) | KiCad 10 | Kelvin | Difference |
| --- | ---: | ---: | ---: |
| Total tokens | 2.33M | **1.02M** | **56.3% fewer** |
| Billed API cost | $2.12 | **$0.67** | **3.2x cheaper** |
| Total wall time | 13m 23s | **3m 19s** | **4.0x faster** |
| Hardest board design (task 02) | 22 turns, 6 errors (926k) | **9 turns, 0 errors (131k)** | **7x fewer tokens** |

*(On the two smallest tasks, setup and fab check, KiCad used slightly fewer tokens. The big win is on multi-step board design, routing, and review.)*

### Speed & memory vs KiCad 10

On KiCad's own demo boards (i9-13900K, Windows, median of 3 runs), Kelvin beat KiCad 10.0.8 on **all 138 jobs timed** (9.3x faster at the median, 81% less peak RAM, closest race still 2.3x faster):

| Job (KiCad demo boards) | KiCad 10 | Kelvin | Difference |
| --- | ---: | ---: | ---: |
| Jetson AGX Thor DRC | 29.0 s | **1.39 s** | **21x faster** |
| Jetson AGX Thor ERC | 5.83 s | **0.32 s** | **18x faster** |
| VME-Wren DRC + zone refill | 2m 16s | **8.34 s** | **16x faster** |
| Jetson AGX Thor Gerber export | 11.6 s | **0.91 s** | **13x faster** |
| Jetson IPC-2581 export | 600 s timeout | **2.98 s** | **finished** |
| Open-board idle RAM (Jetson) | 587 MB | **242 MB** | **59% less RAM** |

### Built-in native autorouter

KiCad only ships manual interactive push-and-shove routing (for autorouting you normally export DSN files out to external Java Freerouting and import them back). Kelvin keeps KiCad's push-and-shove router *and* builds a **native Rust autorouter** straight into the editor: run it in the background on selected nets or small/medium 2-layer boards, preview the proposed traces, choose which nets to keep while leaving existing copper untouched, and undo in one click. It checks clearances, track/via sizes, length rules, and differential pair spacing (dense multilayer BGA escapes are still best routed with push-and-shove).

### How Claude helped build it

Over the past month I ran up to 15 parallel Claude Sonnet 5.5 agents across isolated git worktrees (~946k lines of Rust, 13,886 commits) with an orchestrator merging compiling branches (and Gemini stepping in on stubborn geometry bugs). No agent graded its own work: KiCad 10.0.8 checked every commit (767 KiCad 10 corpus files round-trip byte-identical, and every Gerber, drill, DRC, and ERC is diffed against `kicad-cli`).

Completely free to download and try (GPL-3.0, early beta, solo maintainer, independent of and not endorsed by KiCad; their December fund drive is live right now at [kicad.org/donate](https://www.kicad.org/donate/)). Builds aren't code-signed yet (macOS needs one `xattr` line), so test on a git copy of any real board and tell me what breaks.

- **Downloads (Win / Mac / Linux):** https://trykelvin.app
- **Source, full 138-job scoreboard & per-task JSON receipts:** https://github.com/hridaya423/kelvin
```

---

## 2. r/ClaudeCode (541K subs) -- DAY 2 FLAGSHIP POST (VIBE HARDWARE WITH CLAUDE CODE)

- **Post type:** Native video (`kelvin ax setup --install claude-code` + `kelvin mcp --attach` / `Cmd+J` live copper preview + DRC + undo) + body text
- **Flair:** `Built with Claude`
- **Live rule check:** Rule 5 requires detailed standalone `Built with Claude` posts explaining what you built, how Claude Code is/was used, and what you learned. Distinct angle from `r/ClaudeAI`: focused squarely on the Claude Code terminal + MCP vibe-hardware loop and what we learned making Claude Code actually good at PCBs!
- **Timing:** Day 2, ~15:00 to 18:00 UTC.

### Title
```
I built a Rust port of KiCad 10 so you can vibe-code real PCBs live in Claude Code (copper preview, DRC diff, undo, 56% fewer tokens)
```

### Body
```
If you've ever tried getting Claude Code to help on a real KiCad PCB, it usually turns into a mess fast. KiCad splits everything into six separate windows, DRC can stall for 30 seconds on bigger boards, and Claude Code burns huge piles of tokens reading megabytes of raw S-expression text without being able to see the board.

So I built **Kelvin**, a free open-source (GPL-3.0) Rust port of KiCad 10 designed around working live with Claude Code.

**Setup takes one command:**
`kelvin ax setup --install claude-code`

Open any normal KiCad 10 board in Kelvin, then hit **Cmd+J** inside the app (or run `kelvin mcp --attach` from Claude Code). Claude Code connects directly to the open board. Every edit previews right on your live copper along with the DRC diff so you click Accept or Reject, and one undo reverts it. When you save, it writes normal KiCad 10 files right back so you can always jump straight back into KiCad.

**What we learned making Claude Code actually good at hardware:**
1. **4 MCP tools crushed 686.** Our first server exposed all 686 CAD commands individually and Claude Code wasted massive context reading schemas and retrying bad arguments. Collapsing the default surface to **4 tools** (`open`, `search`, `do`, `render`) changed everything. In a blind 8-task test on December 17, Claude Sonnet 5.5 passed all 8 PCB tasks on both tools while using **56.3% fewer tokens** with Kelvin (1.02M vs 2.33M; designing one board dropped from 926k tokens to 131k, though KiCad used slightly fewer tokens on the two smallest setup/check tasks).
2. **Targeted PNG crops beat blind geometry.** `do { ..., look: "R1" }` hands Claude a zoomed PNG of the exact part it just touched so it catches silkscreen overlaps and bad clearances right away.
3. **Speed matters way more in an agent loop.** When Claude iterates 15 times on a layout, waiting 30 seconds per DRC kills the loop. Porting KiCad 10 to Rust cut median CLI jobs by 9.3x (Jetson Thor DRC 29.0s → 1.39s, VME-Wren DRC + zone refill 2m → 8s, open-board RAM over 50% lower) and put all 6 editors in one GPU window.
4. **How we built it with Claude Code:** I also used Claude Code / Sonnet 5.5 across parallel git worktrees over the last month to port KiCad 10.0.8 file-by-file into Rust (~946k lines), with `kicad-cli` itself grading every commit so files round-trip cleanly and exports match KiCad.

It's free and open source (GPL-3.0) for Windows, macOS (Apple Silicon), and Linux. Early beta, solo maintainer, independent of KiCad, and builds aren't signed yet (macOS needs one `xattr` line), so test on a git copy of any real board and tell me what breaks.

Downloads: https://trykelvin.app
Source, benchmarks & token test: https://github.com/hridaya423/kelvin
```

### Weekly Showcase Comment (Optional quick entry in r/ClaudeCode's pinned Weekly Showcase thread)
```
Built **Kelvin**, a free open-source (GPL-3.0) Rust port of KiCad 10 so you can vibe-code real PCBs live in Claude Code (`kelvin ax setup --install claude-code` + Cmd+J / `kelvin mcp --attach`). Opens and saves normal KiCad 10 files, puts all 6 views in one GPU window, runs DRC up to 21x faster (29s → 1.39s), previews Claude's edits right on live copper with undo, and uses 56.3% fewer tokens than KiCad across 8 blind PCB tasks. https://trykelvin.app | https://github.com/hridaya423/kelvin
```

---

## 3. r/mcp (135K subs)

- **Post type:** Native video (Clip B: `Cmd+J` / `kelvin mcp --attach` live edit preview + undo) or gallery + body text
- **Flair:** `showcase` (required by Rule 4)
- **Live rule check:** Live and downloadable now (no waitlist), self-authorship clearly disclosed, `showcase` flair.
- **Timing:** Day 3, ~14:00 to 17:00 UTC.

### Title
```
I built an MCP server for live PCB design (4 tools instead of 686) and ran a blind paired eval against KiCad: 56.3% fewer tokens
```

### Body
```
I built **Kelvin** (a free open-source GPL-3.0 Rust port of KiCad 10 for PCB design) and shipped a built-in MCP server (`kelvin mcp`) so Claude Code, Codex, Cursor, or any MCP client can work directly on real KiCad 10 circuit boards.

Two architecture decisions ended up mattering way more than anything else:

**1. Collapsing 686 CAD tools down to 4.**
A full PCB CAD engine has hundreds of operations. When we exposed them one by one (`kelvin mcp --full-tools` lists 686 tools), agents burned huge chunks of context just reading tool definitions and retrying bad arguments.

So the default `kelvin mcp` server exposes only **4 tools**:
- `open`: reads a structured project digest and layout summary instead of dumping megabytes of raw S-expression text
- `search`: fast local ranked search over commands, queries, and footprints
- `do`: batches edits and checks in one round-trip, with save gates that block writes that drop data or break rules
- `render`: returns a cropped PNG of a specific part (`look: "R1"`) or the whole board so the agent can visually inspect what it placed

On December 17 we ran a blind 8-task paired benchmark with Claude Sonnet 5.5 against KiCad. Both passed all 8 tasks, and Kelvin used **56.3% fewer tokens total** (1,020,715 vs 2,334,646 tokens; 25.4% median drop per task). The biggest gains were on real board design (131k vs 926k tokens) and routing (45.6k vs 214.8k). To keep the picture complete: KiCad used slightly fewer tokens on the two smaller setup/fab-check tasks, and the four tasks under 100k tokens were basically a tie (+0.9% for Kelvin). All 18 copper, outline, and drill outputs matched fresh KiCad geometry.

**2. Live `--attach` mode with preview, approval, and undo.**
Nobody sane wants an agent silently rewriting copper on a board they are about to send to a fab house. Running `kelvin mcp --attach` connects over local TCP (port 47913, per-session 64-hex token) to the running Kelvin desktop window (or just hit Cmd+J inside the app). Every proposed edit renders live on the board with its DRC impact, waits for you to click Accept or Reject, and one undo takes it back.

One-line setup if you want to try it:
`kelvin ax setup --install claude-code` (also supports `codex`, `cursor`, `droid`).

Early beta, solo maintainer, GPL-3.0-or-later, independent of the KiCad project.

Downloads: https://trykelvin.app
Repo: https://github.com/hridaya423/kelvin
MCP wire & cancel spec: https://github.com/hridaya423/kelvin/blob/main/docs/ax/mcp.md
Full 8-task token benchmark & caveats: https://github.com/hridaya423/kelvin/blob/main/docs/ax/agent-tokens.md
```

---

## 4. r/vibecoding (421K subs)

- **Post type:** Native video (Clip A) + body text
- **Flair:** `Showcase/Project`
- **Live rule check:** Rule 1: human-written, no low-effort info dumps. Rule 3: MUST explain how you built it (tools, workflow, concrete insights). Kelvin is a PCB CAD app, not a vibe-coding dev tool.
- **Timing:** Day 4, ~15:00 UTC.

### Title
```
I ran 15 parallel AI agents for 31 days to port a 30-year-old PCB CAD suite (KiCad) to Rust (~946k lines). Here's the exact workflow that kept it from falling apart.
```

### Body
```
Most huge AI-coded repos start unraveling around 30k lines: agents invent behavior, silently break yesterday's fixes, and write unit tests that pass even when everything is broken. That almost happened here too.

Over the last month I built **Kelvin**, a free open-source (GPL-3.0) Rust port of KiCad 10 (the PCB design suite). It's ~946,000 lines of Rust across 13,886 commits, opens and saves normal KiCad 10 files, combines all six editors into one GPU window, and beat KiCad on all 138 CLI timings I ran (9.3x faster median; Jetson Thor DRC dropped from 29.0 s to 1.39 s; VME-Wren DRC + zone refill went from 2m 16s to 8.3 s).

Since this sub cares about *how* big builds actually get pulled off, here is the stack and the four habits that saved the repo:

**What I ran**
- Up to 15 Claude Sonnet 5.5 agents running in parallel as feature lanes
- One orchestrator agent reviewing branch heads, merging clean work, and reviving stalled lanes
- Gemini brought in whenever a lane got stuck looping on a gnarly geometry or parser edge case
- Rust + wgpu for the single-window UI, and KiCad 10.0.8's `kicad-cli` as our automated judge

**The four things that actually kept ~946k lines solid**
1. **Isolated git worktrees + a trap for shared build dirs.** Early on, two agents building in the same Rust target directory clobbered each other's binaries, and 15 compilers drained my 64 GB Windows page file until Windows killed `rustc` mid-compile. Every lane got its own worktree and `CARGO_TARGET_DIR`, and `.cargo/config.toml` points the default target under a plain file named `SET-CARGO_TARGET_DIR-lanes-rule-6` so a misconfigured command dies immediately. Switching the inner loop to incremental debug builds dropped turnaround from 15 minutes to ~40 seconds.
2. **Never let an agent grade its own work.** Instead of asking "does this look right?", every commit had to survive KiCad 10.0.8 itself: 767 KiCad 10 files have to load and re-save byte-identical, and every Gerber/drill/DRC/ERC gets diffed against `kicad-cli`.
3. **Delete fake unit tests ruthlessly.** At 6,220 tests, an audit showed 30% of engine tests and 60% of UI tests checked nothing real. We deleted them and made every test prove it fails if you break one line of the real code. I also added `cargo xtask comments` to fail the build on AI narrating comments.
4. **Keep `AGENTS.md` blunt.** Two lines beat every long prompt I tried: *"Do not invent behaviour. If KiCad's code is unclear, read more of it"* and *"A row that only compiles is not done."*

Once the engine worked, we added a 4-tool MCP server (`kelvin mcp --attach` and a `Cmd+J` Agent Bar) so your own coding agent can preview undoable edits right on live copper (56.3% fewer tokens than KiCad across 8 blind tasks).

Free (GPL-3.0), early beta, solo maintainer, independent of KiCad. Keep a git copy of any real board before testing.

Downloads: https://trykelvin.app
Repo + `AGENTS.md` + benchmarks: https://github.com/hridaya423/kelvin
```

---

## 5. r/SideProject (933K subs)

- **Post type:** **Native video upload (Clip A)** (`allow_images=false`, `allow_videos=true`!) + body text
- **Title format rule:** Submit page explicitly asks for `[Project name] - [Short description]`.
- **Timing:** Day 5, ~13:00 to 15:00 UTC.

### Title
```
Kelvin - I ported all of KiCad 10 (PCB design) to Rust: same project files, one GPU window, 21x faster DRC
```

### Body
```
Hey everyone, I just shipped the beta of **Kelvin**, a free open-source (GPL-3.0) PCB design app written in Rust that opens and saves normal KiCad 10 projects.

I built it because laying out dense multi-layer boards always hit the same two walls: waiting half a minute every time you run a design rule check, and juggling six separate windows for the schematic, board, 3D viewer, Gerber inspector, footprints, and symbols.

With Kelvin, you open your existing KiCad 10 project straight off disk and save normal KiCad files right back, so there's zero lock-in and you can jump back to KiCad whenever you want. All six views sit as tabs in one GPU window (wgpu), with split view, a command palette for every command and part, and importers for 11 other formats (Altium, Eagle, EasyEDA, LTspice, and more).

Across 138 CLI and phase jobs I timed on KiCad's demo boards (i9-13900K, Windows), Kelvin finished faster in all 138: 9.3x faster at the median with 81% less peak RAM. On the Jetson AGX Thor baseboard, DRC dropped from 29.0 s to 1.39 s and open-board idle RAM from 587 MB to 242 MB. On VME-Wren, DRC with zone refill dropped from 2m 16s to 8.3 s.

If you use Claude Code, Codex, or Cursor, hitting Cmd+J (or running `kelvin mcp --attach`) lets your agent preview edits directly on live copper with the DRC diff and one-click undo (used 56.3% fewer tokens than KiCad across 8 blind PCB tasks). Works completely standalone without any AI too.

Full transparency: I maintain this solo, most of the ~946k lines were written with parallel AI coding agents and verified byte-for-byte against KiCad 10.0.8 (767 KiCad 10 corpus files round-trip identical), and the installers aren't code-signed yet. Keep a git copy of any real board before opening it. Independent project, not affiliated with KiCad.

Downloads (Windows, macOS Apple Silicon, Linux): https://trykelvin.app
GitHub: https://github.com/hridaya423/kelvin

Would love any feedback from hardware builders or desktop Rust folks!
```

---

## 6. r/LLMDevs (186K subs)

- **Post type:** Image gallery (benchmark chart + token table + live `Cmd+J` preview) + body text
- **Flair:** `Tools`
- **Live rule check:** No commercial self-promotion (100% free GPL-3.0), stay accurate, provide sources & references, be genuine.
- **Timing:** Day 5, ~17:00 UTC.

### Title
```
Collapsing a CAD MCP server from 686 tools to 4 cut Claude Sonnet 5.5 token usage by 56.3% in a blind paired eval against KiCad
```

### Body
```
When we first wired an MCP server into **Kelvin** (my free GPL-3.0 Rust port of KiCad 10 for PCB design), we did the obvious thing: exposed the engine's commands directly. That turned into **686 MCP tools**, and agents immediately burned huge context reading tool schemas and looping on argument mistakes.

We redesigned the default MCP server down to **4 tools**:
- `open`: structured project digest and selective inspection instead of dumping huge S-expression files
- `search`: fast local ranked lookup over commands, queries, and footprints
- `do`: executes batched scripts, edits, and checks in one round-trip, with save gates that block writes that drop data or break rules
- `render`: returns targeted PNG crops of specific parts (`look: "R1"`) or the full board for visual feedback

(`kelvin mcp --full-tools` still exposes all 686 tools if you want to compare.)

**Blind 8-task paired evaluation (December 17, 2026)**
Seven independent authors in fresh Claude Sonnet 5.5 sessions wrote 35 new PCB tasks across 7 workflows (library part creation, board design, fab check, simulation, routing, setup, design review). We randomly drew 8 tasks before starting, froze the binary and plan hash, alternated which tool ran first, and ran each task once per tool in a fresh session ($6 cap, 30-min limit).

Results (all 16 runs counted, including tool errors):
- **Pass rate:** 8/8 for Kelvin, 8/8 for KiCad. All 18 copper, outline, and drill exports from the 4 board designs matched fresh KiCad geometry.
- **Total tokens (input + cache write + cache read + output):** 1,020,715 with Kelvin vs 2,334,646 with KiCad (**56.3% fewer tokens total**; 25.4% median drop per task).
- **Biggest drops:** Board design (131,162 vs 926,352), routing (45,572 vs 214,841), design review (89,137 vs 246,954).
- **Limits worth noting:** The two board designs accounted for 75% of total savings, cache reads were 1.09M of the 1.31M tokens saved, and Kelvin used slightly *more* tokens on the two smaller tasks (fab check: 23k vs 17k; board setup: 78.5k vs 70k). On the four tasks under 100k tokens, Kelvin used 0.9% more total. On an earlier 28-task run, Kelvin passed 26 vs KiCad's 27 and used 26.9% fewer tokens across the 26 shared passes.

The codebase itself (~946k lines of Rust, 13,886 commits) was also built using 15 parallel coding agents gated by a deterministic reference oracle (KiCad 10.0.8 byte-identical file round-trip on 767 corpus files + `kicad-cli` output diffs), which turned out to be the only reliable way to keep multi-agent code generation accurate at that scale.

Sources & frozen methodology:
- Token report & hashes: https://github.com/hridaya423/kelvin/blob/main/docs/ax/agent-tokens.md
- MCP server & wire protocol: https://github.com/hridaya423/kelvin/blob/main/docs/ax/mcp.md
- Repo (GPL-3.0-or-later, independent of KiCad): https://github.com/hridaya423/kelvin
- Downloads: https://trykelvin.app
```

---

## 7. r/coolgithubprojects (146K subs)

- **Post type:** **Link post ONLY** pointing directly to `https://github.com/hridaya423/kelvin` (`submission_type=link`)
- **Live rule check:** Disclose authorship in your first comment (Rule 3). Open-source self-promotion is welcomed (Rule 5).
- **Timing:** Day 6, ~12:00 UTC.

### Title
```
Kelvin: KiCad 10 ported to Rust (~946k LOC, GPL-3.0), same PCB files, 9.3x faster median CLI jobs, one GPU window, and built-in MCP
```

### First Comment (post immediately to disclose authorship per Rule 3)
```
Author here! I built Kelvin over the last month because I wanted a faster, single-window PCB editor that opens and saves normal KiCad 10 files with zero conversion.

From the December 17 benchmarks:
- Faster on 138/138 comparable jobs vs `kicad-cli` 10.0.8 on KiCad's demo boards (9.3x faster median, 81% less peak RAM; Jetson AGX Thor DRC 29.0 s → 1.39 s; VME-Wren DRC+refill 2m 16s → 8.3 s).
- All 6 editors (Board, Schematic, 3D, Gerber, Footprint, Symbol) live in one wgpu window, plus importers for 11 other formats (Altium, Eagle, EasyEDA, etc.).
- Built-in 4-tool MCP server (`kelvin mcp --attach` + Cmd+J Agent Bar) where Claude Code / Codex / Cursor preview undoable edits on your live board (56.3% fewer tokens than KiCad across 8 blind PCB tasks).
- Upfront note: heavily built with parallel AI coding agents and verified byte-for-byte against KiCad 10.0.8 (767 corpus files round-trip identical). Early beta, solo maintainer, independent of the KiCad project.

Website & downloads: https://trykelvin.app
Full speed scoreboard: https://github.com/hridaya423/kelvin/blob/main/docs/speed/scoreboard.md
```

---

## 8. r/AI_Agents (507K subs)

- **Post type:** **Text-only (`type=self`)**.
- **CRITICAL LIVE RULE CHECK:** Rule 3 says **"Put your links in the comments, not the posts."** DO NOT put any URL in the post body! Also drop a quick note in the pinned Weekly Project Display thread.
- **Timing:** Day 12.

### Title
```
Running 15 parallel coding agents on a ~946k-line Rust port (and why shrinking our MCP server from 686 tools to 4 cut tokens by 56.3%)
```

### Body (ZERO links inside the post body!)
```
Over the past 31 days I ran up to 15 parallel coding agents (Claude Sonnet 5.5 on separate git branches and worktrees, coordinated by an orchestrator) to port KiCad 10, a 30-year-old C++ circuit board design suite, to Rust. It's an open-source project called Kelvin, and it now opens and saves normal KiCad 10 files while running 9.3x faster on median CLI jobs (Jetson Thor DRC dropped from 29.0 s to 1.39 s).

Two engineering lessons from this that apply to almost any multi-agent or tool-calling build:

**1. Multi-agent scale breaks without an external deterministic judge.**
Early on, letting agents review their own code or write their own tests produced passing suites that checked nothing real. An audit of 6,220 unit tests showed ~30% of engine tests and 60% of UI tests proved nothing useful. Making KiCad 10.0.8 the judge fixed everything: 767 KiCad 10 corpus files have to load and re-save byte-identical, and every export/DRC/ERC gets diffed against `kicad-cli`. Once that oracle was running, an agent working on exports even spotted a silent data-loss bug on its own (a broken sub-sheet overwriting a 261-byte file with 161 bytes).

**2. Exposing hundreds of flat MCP tools is way worse than a tiny search-and-execute surface.**
We also built an MCP server into Kelvin so Claude Code, Codex, and Cursor can edit live circuit boards (with copper previews, accept/reject, and one-click undo). Exposing all 686 CAD commands directly bloated context and caused noisy retries.

Collapsing the default server to **4 tools** (`open`, `search`, `do`, `render`) made a huge difference. In a blind 8-task paired eval with Claude Sonnet 5.5 against KiCad, both passed 8/8 tasks and Kelvin used **56.3% fewer total tokens** (1.02M vs 2.33M; one board design dropped from 926k to 131k). On the two smallest setup/check tasks KiCad actually used slightly fewer tokens, so the big payoff shows up on multi-step domain work.

I'll put the repo, full token methodology, and benchmarks in the comments below (keeping links out of the main post per sub rules). Has anyone else benchmarked large flat MCP tool sets against compact 3 to 5 tool surfaces on real workflows?
```

### First Comment (links go here per Rule 3)
```
Links and full measurements (free & open source, GPL-3.0-or-later, early beta, solo maintainer, independent of KiCad):
- Site & downloads: https://trykelvin.app
- Repo: https://github.com/hridaya423/kelvin
- 8-task token benchmark + methodology & caveats: https://github.com/hridaya423/kelvin/blob/main/docs/ax/agent-tokens.md
- 138-job speed scoreboard: https://github.com/hridaya423/kelvin/blob/main/docs/speed/scoreboard.md
```

---

## 9. r/ChatGPTCoding (415K subs) -- Weekly Project Feedback Thread ONLY

- **Live rule check:** Rule 5 puts free projects in the pinned **Weekly Project Feedback thread** unless mod-approved.

### Comment in Weekly Project Feedback Thread
```
**Kelvin** (free open-source GPL-3.0 Rust port of KiCad 10 for PCB design): https://trykelvin.app | https://github.com/hridaya423/kelvin

Built ~946k lines over 31 days using 15 parallel coding agents (Sonnet 5.5 lanes + orchestrator) verified byte-for-byte against KiCad 10.0.8 (767 KiCad 10 corpus files round-trip identical; faster on 138/138 timed CLI jobs, 9.3x median speedup). Also includes a 4-tool MCP server (`kelvin mcp --attach` / Cmd+J) for Claude Code, Codex, and Cursor so agents preview undoable edits on your live board (56.3% fewer tokens than KiCad across 8 blind tasks). Early beta, solo maintainer, independent of KiCad.
```

---

## 10. r/codex (248K subs) and r/OpenaiCodex (36K subs) -- Conditional

- **Live rule check:** `r/codex` Rule 2 requires direct relevance to Codex and Rule 3 demands high-detail setup/evidence. **Post ONLY after recording a real 20-second clip of Codex CLI editing a board via `kelvin ax setup --install codex` and `kelvin mcp --attach`!**

### Title (`r/codex`, flair `Showcase`)
```
Hooked Codex CLI into a live Rust PCB editor via MCP (`kelvin mcp --attach`): previews edits right on copper with DRC diff and one-click undo
```

### Body
```
I built **Kelvin**, a free open-source (GPL-3.0) Rust port of KiCad 10 that opens and saves normal KiCad 10 PCB projects, and wired up native Codex setup (`kelvin ax setup --install codex`) so Codex can inspect and edit a live board right in front of you.

**Setup:**
1. Grab Kelvin (Windows/macOS/Linux): https://trykelvin.app
2. Run `kelvin ax setup --install codex`
3. Open any KiCad 10 `.kicad_pro` in Kelvin and attach via `kelvin mcp --attach` (or press Cmd+J inside Kelvin's Agent Bar, which can drive your installed `codex` CLI directly).

**Why it doesn't wreck your layout:**
- Default MCP exposes just **4 tools** (`open`, `search`, `do`, `render`) instead of dumping 686 CAD commands into context (`--full-tools` exists if you want all 686).
- Attached edits never silently change your board: they render live on your copper with the DRC diff so you click Accept or Reject, and one undo takes them back.
- Saves normal KiCad 10 files (767 corpus files round-trip byte-identical) so you can always open the board straight back in KiCad.

*(Add 2 to 3 genuine sentences here describing the exact Codex prompt you ran in the attached video, what Codex nailed, and one thing it got wrong so it meets r/codex's high-detail bar.)*

Early beta, solo maintainer, GPL-3.0-or-later, independent of KiCad. Keep a git copy of any real board.
Repo: https://github.com/hridaya423/kelvin
```

---

## 11. r/rust (435K subs) -- OWNER WRITES IN OWN WORDS (Blueprint Only!)

- **CRITICAL RULE CHECK:** `r/rust/wiki/rules` says submissions appearing to contain AI-generated content may be removed, and app code dumps are Low-Effort unless centered on Rust engineering problems.
- **Do NOT paste AI text to `r/rust`.** Drop a 3-sentence handwritten note in the weekly *"What's everyone working on"* thread first, OR write a genuine technical post yourself around these four Rust details:
  1. **Model layout without `Rc<RefCell<_>>`:** Plain structs, integer KiCad internal units (`1 nm` on boards, `100 nm` on schematics, `geom::V2`), typed parsing at S-expression boundaries, no trait objects for model items.
  2. **Matching C++ geometry & rounding:** Why tiny float/order drifts break Gerber/zone/round-trip equality, and how `xtask` diffs against `kicad-cli` pinned 767 byte-identical KiCad 10 files.
  3. **Workspace ergonomics at ~946k LOC:** Separating `kelvin-engine` (zero GPU/UI deps) from `kelvin-render` (wgpu, `0.515 ms` median pan/zoom CPU on Mac mini M4) and `kelvin-app` (Rune UI), incremental debug loop (~40 s), and target-dir isolation (`SET-CARGO_TARGET_DIR-lanes-rule-6`).
  4. **Upfront AI disclosure + GPL-3.0 credit:** State plainly in paragraph 1 that parallel AI agents wrote most of the code under your architecture and KiCad oracle gates, with `NOTICE` + `KICAD-AUTHORS.txt` crediting KiCad's authors under GPL-3.0-or-later, linking `trykelvin.app`, `docs/speed/scoreboard.md`, and `docs/deviations.md`.

---

## 12. r/foss (70K), r/linux (1.94M), r/software (391K), r/windowsapps (26K), r/macapps (267K)

### r/foss (70K subs) -- Video or Link + text (Day 9)
- **Live rule check:** Must be FOSS (GPL-3.0-or-later), do not repost for 30 days, disclose AI use upfront.

**Title:**
```
Kelvin: a GPL-3.0 Rust port of KiCad 10 that opens and saves normal KiCad projects in one GPU window
```

**Body:**
```
I've been building **Kelvin**, a free open-source (GPL-3.0-or-later, same license as KiCad) PCB design suite in Rust that reads and writes normal KiCad 10 projects straight off disk.

I wanted all six editors (Board, Schematic, 3D, Gerber, Footprint, Symbol) in tabs inside one GPU window instead of six separate windows, faster checks on big boards (9.3x faster median across 138 timed CLI jobs vs KiCad 10.0.8; Jetson Thor DRC dropped from 29.0 s to 1.39 s), and zero format lock-in so anyone can jump back into KiCad anytime. It also includes 11 format importers (Altium, Eagle, EasyEDA, etc.) and an optional local MCP server for coding agents (works completely standalone without any AI too).

Two upfront notes that matter here:
1. Kelvin is an independent derivative port of KiCad 10.0.8, not affiliated with or endorsed by the KiCad project. All credit for 30+ years of EDA engineering goes to KiCad's authors (`NOTICE` and `KICAD-AUTHORS.txt` ship in the repo, every ported file names its upstream KiCad source, and KiCad's December fund drive is live right now at kicad.org/donate).
2. Most of the ~946k lines of Rust were written with parallel AI coding agents and checked mechanically against KiCad 10.0.8 (767 KiCad 10 corpus files round-trip byte-identical, plus `kicad-cli` output diffs).

Early beta, solo maintainer, prebuilt binaries for Linux (x86_64, glibc 2.35+), macOS (Apple Silicon), and Windows.

Downloads: https://trykelvin.app
Source: https://github.com/hridaya423/kelvin
```

---

### r/software (391K subs) -- Open source allowed (Rule 3: Wednesdays best)
**Title:**
```
Kelvin (GPL-3.0, Windows/macOS/Linux): an open-source Rust PCB editor that opens KiCad 10 projects in one GPU window
```
**Body:**
```
Sharing **Kelvin**, a free open-source (GPL-3.0-or-later) desktop PCB design tool I built in Rust that opens and saves normal KiCad 10 projects as-is.

Instead of bouncing between six separate windows for Board, Schematic, Gerber, 3D, Footprint, and Symbol, all six live as tabs in one GPU window (wgpu), with split view, a command palette, and importers for 11 other formats (Altium, Eagle, EasyEDA, LTspice, etc.). On KiCad's own demo boards (i9-13900K, Windows), Kelvin finished faster than KiCad 10.0.8 on all 138 CLI jobs timed (9.3x faster median, 81% less peak RAM; Jetson Thor DRC 29.0 s → 1.39 s; idle open-board RAM 587 MB → 242 MB).

Because it writes KiCad's exact format back (767 corpus files round-trip byte-identical) and leaves your KiCad settings alone, you can switch back to KiCad anytime. There's also an optional Cmd+J / MCP integration if you use Claude Code, Codex, or Cursor to preview undoable edits on your live board.

Quick heads-up: early beta, solo maintainer, independent of KiCad, built heavily with AI coding agents checked against KiCad 10.0.8, and the Windows/macOS installers aren't code-signed yet. Keep a backup of any important board.

Downloads: https://trykelvin.app
Source: https://github.com/hridaya423/kelvin
```

---

### r/windowsapps (26K subs) -- Tag `Developer` (Rule 3: 1 post/week)
**Title:**
```
[Developer] Kelvin: free open-source Rust PCB editor for Windows that opens KiCad 10 projects in one GPU window
```
**Body:**
```
I built **Kelvin**, a free GPL-3.0 desktop PCB design app for Windows x64 (also macOS/Linux) written in Rust that opens and saves normal KiCad 10 projects with zero conversion.

What's in `Kelvin-windows-x64.exe`:
- One GPU window (wgpu) with tabs for Board, Schematic, 3D, Gerber, Footprint, and Symbol, plus split view and a command palette.
- Bundles KiCad 10's stock symbol/footprint libraries and ngspice (3D models left out to keep the download small).
- On Windows (i9-13900K), Kelvin finished 9.3x faster at median across 106 whole CLI jobs vs KiCad 10.0.8 (Jetson Thor DRC: 29.0 s → 1.39 s; idle open-board RAM: 587 MB → 242 MB).
- Imports Altium, Eagle, EasyEDA, EasyEDA Pro, LTspice, and 6 other formats.
- Optional MCP integration (Ctrl+J / `kelvin mcp --attach`) for Claude Code, Codex, or Cursor with live previews and undo.

Heads-up before installing: early beta, solo maintainer, mostly written with AI coding agents verified byte-for-byte against KiCad 10.0.8, and the `.exe` isn't code-signed yet (SmartScreen → More info → Run anyway). Independent of the KiCad project.

Download: https://trykelvin.app
Source & benchmarks: https://github.com/hridaya423/kelvin
```

---

### r/linux (1.94M subs) -- CAUTION (keep self-promo <10% of your r/linux activity)
**Title:**
```
Kelvin: GPL-3.0 Rust port of KiCad 10 with one wgpu window and native Linux x86_64 builds
```
**Body:**
```
Sharing **Kelvin**, an early-beta GPL-3.0-or-later Rust port of KiCad 10.0.8 with native Linux x86_64 tarballs (tested on Ubuntu 22.04+, glibc 2.35+; uses system `libngspice` for SPICE simulation).

It opens and saves normal KiCad 10 files with zero conversion (767 KiCad 10 corpus files round-trip byte-identical) and keeps its own config directory so your KiCad folder stays untouched. All six editors sit as tabs inside one wgpu window, with `kicad-cli`-compatible CLI subcommands (`pcb`, `sch`, `fp`, `sym`, `jobset`) and importers for 11 other formats.

On Windows (i9-13900K) against `kicad-cli` 10.0.8, Kelvin finished faster on 138/138 comparable jobs (9.3x median speedup, 81% less peak memory; Jetson Thor DRC 29.0 s → 1.39 s). I haven't run the full benchmark suite on Linux yet, so I'd genuinely love to see timings from Linux users.

Upfront notes: independent project (not affiliated with KiCad), solo maintainer, built heavily with AI coding agents checked mechanically against KiCad's outputs. Source and full `NOTICE`/`KICAD-AUTHORS.txt` credits are in the repo.

Downloads: https://trykelvin.app
Repo: https://github.com/hridaya423/kelvin
```

---

### r/macapps (267K subs) -- WAIT UNTIL GITHUB HAS 100+ STARS!
- **CRITICAL RULE CHECK:** `r/macapps` Rule 1 & Rule 6 require: 200+ karma (good), 60+ day account (good), **100+ GitHub stars for Trust** (wait until Day 2/3!), prefix title with `[OS]`, use **`Free`** flair, include Problem / Comparison / Pricing / Trust sections!

**Title:**
```
[OS] Kelvin - Native Apple Silicon Rust PCB editor that opens KiCad 10 projects in one GPU window
```
**Flair:** `Free`
**Body:**
```
**Problem:** Designing dense circuit boards on macOS usually means juggling six separate windows (schematic, board, 3D, Gerber, footprints, symbols) and waiting half a minute every time you run a design rule check.

**What Kelvin does:** Kelvin is a native Apple Silicon (arm64) PCB editor written in Rust with a wgpu canvas (`0.515 ms` median CPU frame time for pan/zoom at 2880x1800 on an M4 Mac mini). It opens existing KiCad 10 projects as-is and saves normal KiCad files back, puts all six views into tabs in one window (plus split view and a command palette), bundles ngspice + KiCad 10's symbol/footprint libraries, imports 11 other formats (Altium, Eagle, EasyEDA, etc.), and optionally connects to Claude Code / Codex / Cursor via Cmd+J with live copper previews and undo.

**Comparison:** Against KiCad 10.0.8 on KiCad's demo boards (Windows i9-13900K CLI benchmark), Kelvin ran 9.3x faster at median with 81% less peak RAM (Jetson Thor DRC: 29.0 s → 1.39 s; idle open-board RAM: 587 MB → 242 MB). Unlike browser PCB tools, everything runs locally on your Mac with standard KiCad files, so you can jump back to KiCad anytime.

**Pricing:** 100% free and open source under GPL-3.0-or-later (no paid tier, no subscription, optional GitHub Sponsors).

**Trust & notes:**
- Full source on GitHub: https://github.com/hridaya423/kelvin (currently [FILL STAR COUNT] stars, GPL-3.0-or-later, zero telemetry).
- Independent project, not affiliated with or endorsed by the KiCad project.
- Built heavily with AI coding agents checked byte-for-byte against KiCad 10.0.8 (767 corpus files round-trip identical).
- Early beta, solo maintainer. Not Apple-notarized yet, so after dragging `Kelvin.app` to Applications run `xattr -dr com.apple.quarantine /Applications/Kelvin.app` once (or build from source). Keep a copy of any board that matters.

Download (`Kelvin-macos-arm64.dmg`): https://trykelvin.app
```
