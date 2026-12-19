# r/accelerate (Day 1 / Tomorrow: Saturday 2026-12-19, 15:00 UTC)

- **Target slot:** Saturday 2026-12-19, 15:00 UTC (10:00 AM EST / 7:00 AM PST)
- **Flair:** Leave **unflaired** if the submit screen allows it (multiple top posts of the month at 1,901 / 1,682 / 1,663 pts have no flair), otherwise choose a general open flair like `AI` or `News`. **NEVER select `🔒 Established r/accelerate contributors only`** (restricted flair) and do not use `Meme / Humor` or `Robotics / Drones`.
- **Account fit:** `u/Puzzled-Stick9170` already has two non-Kelvin posts here (27 and 15 pts), so zero cold-start spam flags.

---

## 1. Title Options (Ranked)

1. **`all hardware can be vibed now. 15 AI agents ported 30 years of circuit board CAD (KiCad) to Rust in a month, and it's up to 21x faster.`**
   - *Why #1:* Uses the owner's exact viral thesis in punchy lowercase (`r/accelerate` rewards casual conviction over PR polish), packs the scale (15 agents, 30 years of CAD, Rust, 1 month) and concrete proof (up to 21x faster) into one fast-scrolling sentence. Says "up to 21x faster" so nobody can snipe the title as misleading.
2. **`Software fell, math fell, now physical hardware is next: 15 parallel AI agents ported all of KiCad (~946k lines of Rust) in 31 days.`**
   - *Why #2:* Directly plugs into the exact threads on `r/accelerate` this week (Riemann Hypothesis at 4,176 pts, Beal's Conjecture at 1,552 pts, Claude Conjectures at 1,643 pts). Slightly longer and doesn't name the speed win in the title.
3. **`All hardware can be vibed now with Kelvin: a full Rust port of KiCad 10 built by 15 parallel AI agents in 31 days (9.3x faster median, built-in autorouter, free GPL-3.0).`**
   - *Why #3:* Clear and complete, though putting the product name in the title reads slightly closer to a launch announcement than a broader capability-shift observation.

---

## 2. Media to Attach (Order & Options)

**Best option (ready right now, zero recording needed):**
- **Upload as Native Video:** `assets/brand/film/kelvin-intro.mp4` (8s, 60 fps, molten copper pouring into milled PCB channels on white ceramic). This exact clip pulled 50+ upvote top comments praising the craft on `r/ClaudeAI` and `r/ClaudeCode` and immediately separates Kelvin from low-effort AI demos.
- *Upgrade if you have 15 minutes before 15:00 UTC:* Stitch a 15-second live screen capture of Kelvin BEFORE the last 4 seconds of `kelvin-intro.mp4` (open Jetson/PIC board -> pan/zoom -> click Run DRC -> flip to 3D tab and orbit -> press `Cmd+J` showing live proposal preview -> cut to the molten copper wordmark pour). That keeps the jaw-dropping aesthetic while silencing anyone who asks "show the real app."

**Alternative (if you prefer an image gallery instead of video):**
1. `docs/launch/ready/rpcb/06-3d.png` (Studio 3D view of the green assembled board, huge visual hook)
2. `docs/launch/ready/rpcb/01-board.png` (clean light-porcelain board view with layers, inspector, and Checks)
3. `docs/launch/ready/rpcb/02-cross-probe.png` (split view: schematic + board cross-probing U3 side by side)
4. `docs/launch/ready/x-tokens/chart.png` (8-task file-mode token/cost/time benchmark chart showing both wins and the 2 losses)

---

## 3. Post Body (Ready to Paste)

```markdown
everyone kept saying AI can write web apps and math proofs, sure, but physical hardware engineering is safe for years.

over the last 31 days i ran up to 15 parallel AI agents to port all of KiCad 10 (a 30-year-old C++ circuit board design suite) to Rust. ~946,000 lines of Rust, 13,886 commits, free GPL-3.0. it's called **Kelvin**.

open any normal KiCad 10 project straight off disk, save normal KiCad files right back (zero lock-in), and hook your coding agent into the board via MCP. all hardware can be vibed now, right down to ready-to-order JLCPCB, PCBWay, and OSH Park fab zips (`kelvin pcb fab`). (for mains voltage or dense multilayer boards you still want human review before fab, while small and medium boards go from prompt to verified Gerbers right now.)

**how it stayed real (not weekend slop):** mostly Claude Sonnet 5.5 across 15 git worktrees, Claude Fable/Opus orchestrating, Gemini Neon auditing, Muse Ember cleaning up. no agent graded its own work: our local KiCad 10.0.8 oracle checked the engine directly (767 KiCad 10 corpus files load and re-save byte-identical; Gerber, drill, DRC, and ERC outputs diffed against `kicad-cli`).

**the whole suite:**
* **One GPU window (`wgpu`):** board, schematic, 3D, Gerber, footprint, and symbol as tabs (`0.515 ms` median CPU frame on M4 Mac mini), plus 11 importers (Altium, Eagle, EasyEDA, LTspice, etc.).
* **Built-in native Rust autorouter:** keeps KiCad's push-and-shove and adds background autorouting with clearance/length/diff-pair checks, selective keep, and one-click undo (no exporting DSN to Java Freerouting; dense BGA escapes stay manual).
* **4-tool MCP (`open`, `search`, `do`, `render`) instead of dumping 686 CAD tools into context:** includes zoomed PNG crops (`look: "R1"`) and live **Cmd+J** (`kelvin mcp --attach`) previews on copper with Accept/Reject + undo.

**speed vs KiCad 10.0.8** (i9-13900K, Windows, 138/138 CLI & phase wins, 9.3x faster median, 81% less peak RAM, closest race 2.3x; excludes GUI panel DRC):

| Job (KiCad demo boards) | KiCad 10.0.8 | Kelvin | Gain |
| :--- | ---: | ---: | :--- |
| Jetson AGX Thor DRC | 29.0 s | **1.39 s** | **21x faster** |
| VME-Wren DRC + refill | 2m 16s | **8.34 s** | **16x faster** |
| Jetson Thor Gerbers | 11.6 s | **0.91 s** | **13x faster** |
| Jetson IPC-2581 | 600 s timeout | **2.98 s** | **finished** |
| Idle open-board RAM | 587 MB | **242 MB** | **59% less** |

on 8 blind paired **file-mode** PCB tasks with Claude Sonnet 5.5 (8/8 passed on both, all 18 copper/outline/drill exports matched KiCad), Kelvin used **56.3% fewer tokens** (1.02M vs 2.33M), cost **68.5% less** ($0.67 vs $2.12), and ran **4.0x faster** (3m 19s vs 13m 23s). KiCad slightly beat Kelvin on 2 small setup/fab-check tasks, and live `--attach` editing wasn't in that run (getting a big pass in 0.2.1).

early beta, solo maintainer, free GPL-3.0 (independent port crediting KiCad's 30+ years). macOS Apple Silicon DMG is notarized; Windows/Linux unsigned.

* Downloads: [trykelvin.app](https://trykelvin.app)
* Source + 138-job scoreboard: [github.com/hridaya423/kelvin](https://github.com/hridaya423/kelvin)
```

---

## 4. First Comment (Post Immediately After Submitting)

```markdown
a few quick details people usually ask right away:

- **actual app screenshots (since the video is the intro animation):** you can see the full light/dark UI, split-view schematic/board cross-probing, 3D studio render, and Checks panel right on [trykelvin.app](https://trykelvin.app) and in the [README](https://github.com/hridaya423/kelvin).
- **full 138-job speed table & exact commands to reproduce on your own boards:** `docs/speed/scoreboard.md` in the repo.
- **full 8-task blind agent token report (with the 2 tasks KiCad won):** `docs/ax/agent-tokens.md`.
- **does it work with Codex / Cursor / Claude Code?** yes, first-run setup detects your installed agents, or run `kelvin ax setup --install claude-code` (also `codex`, `cursor`, `droid`).
- **how do you actually manufacture a vibed board?** `kelvin pcb fab` outputs ready-to-upload zip bundles for JLCPCB, PCBWay, and OSH Park. keep a backup copy and cross-check DRC in KiCad before sending real money to a fab since it's early beta.
```

---

## 5. Reply Bank (6 Most Likely Comments on `r/accelerate`)

### 1. "Cool logo animation, where's the actual software? Feels like vaporware hype."
> totally fair callout, the intro clip is just the 8s splash animation from the app. real screenshots of the board editor, split schematic cross-probing, 3D view, and live DRC are on trykelvin.app and the github README, and the macOS/Windows/Linux binaries are live on GitHub Releases right now if you want to open a board yourself.

### 2. "946k lines in 31 days? That's guaranteed unmaintainable AI slop."
> i expected it to collapse around 50k lines too. the only reason it didn't is we never let an agent judge its own output. our local KiCad 10.0.8 oracle harness graded the engine directly: 767 KiCad 10 files have to load and re-save byte-identical, and Gerber/drill/DRC/ERC outputs get diffed against `kicad-cli`. we also audited 6,220 unit tests halfway through, found 30-60% were useless, deleted them, and forced every remaining test to fail if you mutate real code. still early beta with UI edge cases, so test on a copy, but the core is mechanically checked against KiCad.

### 3. "Why not just contribute to KiCad instead of making another xkcd 927?"
> love KiCad and Kelvin literally stands on 30+ years of their C++ work under the exact same GPL-3.0 license. but getting a single-window wgpu UI, Rust memory layout, and a single typed command core shared by both humans and MCP agents isn't a PR you drop on a mature C++ codebase serving hundreds of thousands of engineers. zero lock-in is the whole point: open your `.kicad_pcb`, save normal KiCad files back, switch back anytime.

### 4. "Wait, can AI actually route a real complex board or will it burn my house down?"
> don't blindly send a mains power supply straight from a prompt to a fab lol. for simple/medium 2-layer digital and sensor boards, agents + the built-in Rust autorouter already get you to 0 DRC errors and matching KiCad Gerbers way faster. for dense multilayer BGA boards or high-voltage/RF analog, you still want human review and manual push-and-shove (which Kelvin also ported from KiCad). live review mode previews every agent edit on copper before you accept it.

### 5. "The 21x faster and 56% fewer tokens numbers sound cherry-picked."
> full raw numbers and exact commands are in `docs/speed/scoreboard.md` and `docs/ax/agent-tokens.md`. on speed, 21x is Jetson Thor DRC (29.0 s -> 1.39 s), median across 106 whole CLI jobs is 9.3x, and the worst ratio out of all 138 timings is still 2.3x faster (ColdFire zone fill). worth noting those 138 jobs don't cover interactive GUI panel DRC. on tokens, the 56.3% drop is in file mode across 8 blind tasks, 75% of the savings came from the two board design tasks, and KiCad beat Kelvin on the two tiny setup/fab-check tasks.

### 6. "How much did running 15 parallel agents for a month cost you in API / subs?"
> way less than people assume because almost all of the heavy porting lanes ran on Claude Sonnet 5.5 rather than burning Opus/Fable on every file. the orchestrator only used Fable/Opus for planning, reviews, and merges, Gemini Neon did audits/copy, and Muse Ember did cleanup passes. still a ton of tokens over 31 days, basically maxing out parallel lanes nonstop, but the speed-up of having an instant local `kicad-cli` oracle saved way more retries than switching models ever did.
