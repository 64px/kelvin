# Hacker News, Forums, Press, Newsletters, Directories, and YouTube Creators

All numbers and links verified December 17, 2026. Live site: `https://trykelvin.app`. Repo: `https://github.com/hridaya423/kelvin`.

---

## 1. Hacker News (Show HN) -- OWNER WRITES IN OWN WORDS!

**CRITICAL HN RULE:** Hacker News guidelines explicitly forbid generated or AI-edited prose: *"Please don't put generated text in HN posts. Write your text yourself."* **Do NOT copy-paste text below.** Type the title and maker comment yourself in your own plain voice in 3 minutes using these verified facts.

### Setup
- **URL to submit:** `https://github.com/hridaya423/kelvin` or `https://trykelvin.app` (GitHub repo links work cleanly on Show HN because readers can inspect `NOTICE`, `scoreboard.md`, and Rust code right away; `trykelvin.app` works great too if the live site is fast and crisp).
- **Timing:** Weekday, ~14:00 to 17:00 UTC. Block 3 awake hours afterward to answer every technical comment yourself. Never ask anyone to upvote or comment. Do not link the HN thread from X or Reddit.
- **Check eligibility first:** Confirm your HN account isn't Show-HN-limited (`https://news.ycombinator.com/showlim`). If it is, email `hn@ycombinator.com`.

### Title Ideas (pick one direction and tweak in your own words; under 80 chars, NO "AI" in title!)
- `Show HN: Kelvin - PCB design rewritten in Rust, compatible with KiCad 10` (72 chars)
- `Show HN: Kelvin - Single-window Rust PCB suite (KiCad 10 files, autorouter)` (75 chars)
- `Show HN: Kelvin - PCB design in Rust, same KiCad 10 files, 9.3x faster CLI` (74 chars)

### Starting Draft for Your Maker Comment (RETYPE IN YOUR OWN WORDS before posting!)
> Remember: HN rules explicitly forbid copy-pasting AI-written prose. Use this as a structure and retype it in your own plain voice in ~2 minutes.

```
Hi HN, I built Kelvin, a free GPL-3.0-or-later PCB design suite rewritten in Rust (~946k lines, Windows/macOS/Linux, https://trykelvin.app) that starts from KiCad 10.0.8's engine and file format and rebuilds the entire desktop experience.

I started it last month because I got tired of juggling six separate windows for schematic, board, 3D, Gerber, footprints, and symbols, waiting ~30 seconds for DRC or over 2 minutes for DRC + zone refill on larger boards, and exporting DSN files to external Java tools just to autoroute a few nets. Kelvin puts all six views as tabs in one wgpu window, keeps standard KiCad 10 files on disk so you can switch back to KiCad anytime, adds a built-in background Rust autorouter (with live preview, per-net Keep/Discard, and undo; aimed at 2-layer boards and selected nets while keeping KiCad's push-and-shove router for dense layouts), and includes 11 importers (Altium, Eagle, EasyEDA, etc.) plus a 4-tool MCP server (`kelvin mcp --attach` / Cmd+J) that previews undoable edits on copper. It works 100% standalone and offline without AI if you prefer.

Upfront on how it was built: 15 parallel AI coding agents wrote most of the Rust under my architecture and rules, and KiCad 10.0.8 itself graded every commit. 767 KiCad 10 corpus files round-trip byte-identical, and every Gerber, drill, DRC, and ERC output is diffed against `kicad-cli`. That catches engine and format regressions well, though it does not replace humans pounding on interactive GUI edge cases yet.

On KiCad's own demo boards (i9-13900K, Windows, perf build vs `kicad-cli` 10.0.8, median of 3 runs after warm-up), Kelvin was faster on 138/138 comparable CLI and phase timings (9.3x median whole-CLI speedup, 81% less peak RAM; Jetson AGX Thor DRC 29.0 s -> 1.39 s; VME-Wren DRC+refill 2m 16s -> 8.3 s; idle open-board RAM 587 MB -> 242 MB; interactive GUI panel DRC is not in those 138 rows). Full numbers and commands are in `docs/speed/scoreboard.md`, and the 8-task MCP token study (56.3% fewer tokens on Sonnet 5.5, with KiCad slightly ahead on the two tiny tasks) is in `docs/ax/agent-tokens.md`.

Rough edges: early beta, solo maintainer, unsigned Windows / unnotarized macOS (`xattr` one-liner in README), Linux needs system `libngspice`, and the autorouter does not plan BGA escapes yet. Independent project, not affiliated with or endorsed by KiCad or LF Projects; full attribution is in `NOTICE` and `docs/credits/KICAD-AUTHORS.txt`, and KiCad's December fund drive is live right now at https://www.kicad.org/donate/.

If you have a messy KiCad 10 board, I would really appreciate you trying it on a copy or git branch and opening an issue anywhere Kelvin differs from KiCad.
```

### Maker Comment Checklist (6 beats covered above)
Hit these 6 beats in plain first-person voice:
1. **What it is + why:** Solo-built GPL-3.0-or-later Rust port of KiCad 10.0.8 (~946k LOC, started Nov 16) that opens and saves standard KiCad 10 projects, combines the six editors into one wgpu window, and includes a 4-tool MCP server (`kelvin mcp --attach` / Cmd+J) plus 11 format importers (`https://trykelvin.app`).
2. **Upfront AI disclosure + the judge:** Say plainly in paragraph 1 or 2 that 15 parallel AI coding agents wrote most of the code under your architecture and rules, and KiCad 10.0.8 itself graded every commit: 767 KiCad 10 corpus files round-trip byte-identical, plus `kicad-cli` diffs on exports, DRC, and ERC. Also note honestly what that doesn't cover yet (interactive GUI edge cases, unusual boards outside the corpus).
3. **One measured benchmark with full honesty:** Faster on 138/138 comparable CLI/phase timings on KiCad's demo boards (Windows i9-13900K, median of 3 runs after warm-up; 9.3x median speedup; Jetson Thor DRC 29.0 s → 1.39 s; VME-Wren DRC+refill 2m 16s → 8.3 s; idle open-board RAM 587 MB → 242 MB; pan/zoom 0.515 ms median CPU on M4 Mac mini). Note plainly that interactive GUI panel DRC is not in those 138 rows. Link `docs/speed/scoreboard.md` and `docs/ax/agent-tokens.md` (56.3% fewer tokens on 8 blind Sonnet 5.5 tasks with 4 tools vs 686, noting KiCad won on the two smallest tasks).
4. **Rough edges:** Early beta, unsigned Windows / unnotarized macOS (`xattr` command), Linux needs system `libngspice`, experimental autorouter is still rough on dense boards, keep a git copy.
5. **Credit KiCad generously:** Independent project, not affiliated with or endorsed by KiCad or LF Projects. Full GPL-3.0-or-later, `NOTICE` and `docs/credits/KICAD-AUTHORS.txt` in repo, every ported `.rs` file names its upstream KiCad source. Link KiCad's December fund drive: `https://www.kicad.org/donate/`.
6. **One closing ask:** Invite people to open a messy real board on a copy and report anywhere output differs from KiCad.

---

## 2. EEVblog Forum (`PCB / EDA / CAD` board ONLY)

- **Where:** `https://www.eevblog.com/forum/eda/` ONLY. Do **NOT** cross-post to the EEVblog KiCad board or AI board.
- **Format:** One clean thread with 3 screenshots (board, schematic, 3D/checks), plain engineering tone, reply in this same thread for future updates.
- **Timing:** Day 2, ~09:00 UTC.

### Subject
```
Kelvin (early beta): free GPL-3.0 Rust port of KiCad 10, same files, one window, 11 importers
```

### Body
```
Hi everyone,

Sharing an early beta of **Kelvin**, a free open-source (GPL-3.0-or-later) PCB design suite I've been building in Rust over the past month. It is an independent file-by-file port of KiCad 10.0.8 (not affiliated with or endorsed by the KiCad project).

Why I built it: I wanted one GPU window for Board, Schematic, Gerber, 3D, Footprint, and Symbol instead of six separate windows, faster DRC and export times on multi-layer boards, and zero file lock-in.

What works today:
- **Native KiCad 10 files:** Opens your existing KiCad 10 project straight off disk and saves normal KiCad files back, keeping KiCad's rounding and ordering (767 KiCad 10 corpus files round-trip byte-identical). Your KiCad settings folder is never modified, and you can move back to KiCad anytime.
- **Importers (11 formats):** Altium, Allegro, CADSTAR, Eagle, EasyEDA, EasyEDA Pro, Fabmaster, gEDA, LTspice, PADS, and P-CAD.
- **Speed (CLI / phase timings):** On an Intel i9-13900K (Windows, `perf` build vs `kicad-cli` 10.0.8, median of 3 runs after warm-up on KiCad's demo boards), Kelvin finished faster on 138 of 138 comparable timings (9.3x faster median whole CLI job, 81% less peak RAM). On the Jetson AGX Thor baseboard: DRC 29.0 s → 1.39 s, Gerber export 11.6 s → 0.91 s, ERC 5.83 s → 0.32 s, idle open-board RAM 587 MB → 242 MB. On VME-Wren, DRC + zone refill dropped from 136.3 s to 8.34 s. Note that interactive GUI panel DRC is not what those 138 rows measure.
- **Suite & workflow:** Interactive push-and-shove router, zone fill, DRC/ERC, ngspice simulator, 3D viewer, `kelvin pcb fab` bundles (JLCPCB, PCBWay, OSH Park), visual board/schematic diffs, and an optional local MCP mode (`kelvin mcp --attach` / Cmd+J) if you experiment with AI tools (Kelvin works completely standalone without any AI).

Things to know upfront before testing:
- Early beta, solo maintainer. Keep a copy or git branch of any real design.
- Most of the ~946,000 lines of Rust were written with parallel AI coding agents and verified mechanically against KiCad 10.0.8's files and `kicad-cli` outputs. All credit for 30+ years of EDA work belongs to KiCad's developers (`NOTICE` and `KICAD-AUTHORS.txt` are in the repo, and KiCad's end-of-year fund drive is running right now at https://www.kicad.org/donate/).
- Prebuilt binaries exist for Windows x64, macOS Apple Silicon, and Linux x86_64 (glibc 2.35+, needs system `libngspice`). Windows/macOS builds are not code-signed yet (macOS needs `xattr -dr com.apple.quarantine /Applications/Kelvin.app` once). 3D models are omitted to keep the download small.
- The experimental autorouter is still rough on dense boards; stick to the ported interactive push-and-shove router for serious work.

Downloads: https://trykelvin.app
Source, full benchmark scoreboard, and deviations list: https://github.com/hridaya423/kelvin

If anyone tries opening a real board (on a copy!) or testing one of the importers, I'd really appreciate bug reports on anything that breaks or differs from KiCad.
```

---

## 3. KiCad Forum (`forum.kicad.info`) -- OWNER WRITES IN OWN WORDS! (After Day 4)

**CRITICAL RULE:** `forum.kicad.info` Terms forbid machine-generated posts and the community is tired of AI pitches. Write a short, humble, respectful topic yourself in **Projects** or **Community** AFTER Day 4 (once early bugs are patched).

### Owner-Writes Blueprint
- **Never:** brag about being faster than KiCad, call KiCad slow/old, push anyone away from KiCad, or lead with AI.
- **Lead with:**
  1. Full GPL-3.0-or-later compliance and prominent credit to KiCad's authors (`NOTICE`, `docs/credits/KICAD-AUTHORS.txt`, every ported `.rs` file naming its upstream KiCad 10.0.8 path, independent & not endorsed by KiCad/LF Projects).
  2. Link KiCad's December fund drive (`https://www.kicad.org/donate/`).
  3. Plainly explain what Kelvin is (an experimental Rust port exploring a single-window wgpu UI and MCP command core while keeping KiCad 10 file format compatibility and leaving users' KiCad settings untouched, `https://trykelvin.app`).
  4. State AI-assisted porting honestly and explain the byte-identical round-trip / `kicad-cli` diff checks.
  5. Ask if anyone wants to flag compatibility edge cases in `docs/deviations.md` (and offer to report upstream KiCad bugs discovered during porting if you plan to).

---

## 4. Hackaday Tip (Also Reaches the Hackaday Podcast!)

- **Route:** `https://hackaday.com/submit-a-tip/` or `tips@hackaday.com`
- **Rule:** *"Don't send us press releases."* Short, factual, personal note. Send Day 1 afternoon or Day 2 morning.

```
Subject: Porting KiCad 10 to Rust in a month, verified byte-for-byte against KiCad

Hi Hackaday team,

Over the last 31 days I ported KiCad 10.0.8 to Rust (~946,000 lines, GPL-3.0-or-later). It's called Kelvin: it opens and saves standard KiCad 10 projects without converting anything, puts all six editors (board, schematic, 3D, Gerber, footprint, symbol) in one wgpu window, imports 11 other formats (Altium, Eagle, EasyEDA, etc.), and adds an optional MCP server for live undoable agent edits on copper.

The part your readers will probably argue about is how one person did it without the codebase collapsing: 15 parallel AI coding agents wrote most of the code, but no agent was allowed to judge its own work. KiCad 10.0.8 graded every commit: 767 KiCad 10 corpus files round-trip byte-identical, and every Gerber, drill, DRC, and ERC output is diffed against kicad-cli.

On KiCad's demo boards (i9-13900K, Windows, median of 3 runs), Kelvin beat KiCad on 138/138 comparable CLI/phase timings (9.3x faster median; Jetson AGX Thor DRC 29.0 s → 1.39 s; VME-Wren DRC + zone refill 2m 16s → 8.3 s; idle open-board RAM 587 MB → 242 MB).

Early beta, solo maintainer, independent of and not endorsed by the KiCad project.

Site & downloads (Win/Mac/Linux): https://trykelvin.app
Source & full scoreboard: https://github.com/hridaya423/kelvin
[Insert direct link to Clip A video or board screenshot]

Thanks,
Hridya
```

---

## 5. Press Tips (Shared Fact Sheet + Outlet-Specific First Lines)

Send one clean, non-PR personal note per outlet on Day 2 morning (once Day 1 traction / stars are visible). Swap in the tailored first line for each outlet!

### Tailored First Lines by Outlet

| Outlet | Route | Tailored First Line |
|---|---|---|
| **CNX Software** | `https://www.cnx-software.com/contact-us/` | `Thought CNX readers might enjoy Kelvin, a new GPL-3.0 Rust port of KiCad 10 with prebuilt Windows, macOS, and Linux builds that opens standard KiCad 10 projects in one GPU window.` |
| **Phoronix** | `news@phoronix.com` | `Sharing a new open-source GPL-3.0 Rust port of KiCad 10 (Kelvin) with a wgpu canvas, Linux x86_64 builds, and a reproducible 138-job benchmark suite against kicad-cli 10.0.8 (9.3x median speedup, 81% less peak RAM).` |
| **Hackster.io** | `https://www.hackster.io/contact` | `Built an open-source Rust PCB design app called Kelvin that opens KiCad 10 projects in one window, exports JLCPCB/PCBWay/OSH Park bundles, and lets Claude Code/Codex preview live undoable edits right on copper.` |
| **Tom's Hardware** | `tips@tomshardware.com` | `Following up on recent AI-plus-PCB stories: I released Kelvin, a free open-source Rust port of KiCad 10 built with 15 parallel AI agents verified byte-for-byte against KiCad, running Jetson Thor DRC 21x faster (29.0 s → 1.39 s).` |
| **The Register** | Staff list (`theregister.com/Profile/contact`) | `Similar to the Ladybird Rust porting story, I just shipped Kelvin: ~946k lines of Rust porting KiCad 10.0.8 under GPL-3.0 using parallel coding agents gated strictly by KiCad itself as a byte-identical judge.` |
| **9to5Linux / It's FOSS / OMG! Ubuntu** | Respective contact/tip forms | `Sharing a new GPL-3.0 open-source desktop app for Linux (Ubuntu 22.04+, glibc 2.35+): Kelvin, a single-window wgpu Rust port of KiCad 10 that opens and saves normal KiCad projects directly.` |
| **heise / Make / Golem (DE)** | `kontakt@heise.de`, `redaktion@golem.de` | `Hi team, sharing an open-source GPL-3.0 Rust port of KiCad 10.0.8 called Kelvin (independent project, full KiCad author attribution) that opens KiCad 10 files directly and ran 9.3x faster on median CLI benchmarks.` |
| **GIGAZINE / FabScene / 窓の杜 (JP)** | Contact/tip forms in `reach.md` B2 | `Send the crisp fact sheet in English + a short Japanese summary clearly marked as machine-translated if you translate it.` |
| **Latent Space** | `tips@latent.space` | `Thought Latent Space might enjoy an agent-operable CAD case study: Kelvin ports KiCad 10 to Rust (~946k LOC via 15 oracle-gated agents) and cuts Claude Sonnet 5.5 token use by 56.3% across 8 blind PCB tasks by collapsing 686 MCP tools down to 4.` |

### Shared Short Fact Sheet (paste right below the tailored first line)
```
Quick facts (verified Dec 17, 2026):
- What: Kelvin, an independent GPL-3.0-or-later Rust port of KiCad 10.0.8 (~946k lines of Rust, wgpu UI, not affiliated with or endorsed by the KiCad project).
- Compatibility: Opens and saves standard KiCad 10 projects as-is (767 KiCad 10 corpus files round-trip byte-identical) plus importers for 11 other formats (Altium, Eagle, EasyEDA, etc.).
- Measured speed (Intel i9-13900K, Windows, perf build vs kicad-cli 10.0.8, median of 3 runs after warm-up): Faster on 138/138 comparable jobs, 9.3x faster median whole CLI job, 81% less peak RAM. Jetson AGX Thor DRC: 29.0 s → 1.39 s; Gerber export: 11.6 s → 0.91 s; VME-Wren DRC + zone refill: 2m 16s → 8.3 s; idle open-board RAM: 587 MB → 242 MB; IPC-2581: KiCad 600 s timeout → Kelvin 2.98 s.
- AI / MCP: Built heavily with parallel AI coding agents checked mechanically against KiCad. Also includes a 4-tool MCP server (`kelvin mcp --attach` + Cmd+J Agent Bar) with live copper preview and undo, using 56.3% fewer tokens than KiCad across 8 blind Sonnet 5.5 PCB tasks.
- Status: Free early beta, solo maintainer, prebuilt binaries for Windows x64, macOS Apple Silicon, and Linux x86_64 (unsigned right now).

Site & downloads: https://trykelvin.app
Source: https://github.com/hridaya423/kelvin
Full 138-job scoreboard & methodology: https://github.com/hridaya423/kelvin/blob/main/docs/speed/scoreboard.md
8-task token study & caveats: https://github.com/hridaya423/kelvin/blob/main/docs/ax/agent-tokens.md
[Optional: link to Clip A video]

Happy to share screenshots, clips, or answer any technical questions.
Best,
Hridya
```

---

## 6. YouTube Creator Personal Notes (Phone-Readable, NOT Paid Offers!)

State in line 1 that it is **not a sponsorship / paid offer**. Keep it to 5 short lines so they can read it on their phone in 10 seconds.

**Priority creators with published contact routes (`reach.md` C4):**
- **Robert Feranec** (`business@fedevel.com`) -- angle: large multi-layer board speed (Jetson Thor 29.0 s → 1.39 s, VME-Wren 2m 16s → 8.3 s)
- **atomic14** (`chris+youtube@cmgresearch.com`) -- angle: live undoable AI agent edits on real KiCad boards (`kelvin mcp --attach` / Cmd+J)
- **Bastian Hildner (DE)** (`contact@xhbtec.de`) -- angle: Claude + real native Rust EDA with 56.3% fewer tokens
- **Phil's Lab** (`phils-lab.net`) -- angle: single-window fast KiCad-compatible editor with zero lock-in
- **sm Tronics (HI)** (`edtechsm@gmail.com`) -- angle: free KiCad-compatible editor + MCP demo

### Template (customize the 2nd sentence to their actual recent video!)
```
Subject: Not a paid pitch: open-source Rust port of KiCad 10 (9.3x faster CLI, live undoable MCP)

Hi [Name],

Not a sponsorship pitch, just a quick heads-up in case it fits a future video. I saw your recent video on [SPECIFIC VIDEO TOPIC].

I just open-sourced Kelvin (GPL-3.0, free beta, independent of KiCad), a Rust port of KiCad 10 that opens and saves normal KiCad 10 files in one GPU window. On KiCad's Jetson Thor demo board, DRC dropped from 29.0 s to 1.39 s (faster on 138/138 timed jobs), and Cmd+J (`kelvin mcp --attach`) lets Claude/Codex preview live undoable edits right on copper (56.3% fewer tokens than KiCad on 8 blind PCB tasks).

No strings attached. If you ever want to try breaking it on one of your boards, everything is here:
https://trykelvin.app
https://github.com/hridaya423/kelvin
[Link to 30-second Clip A]

Cheers,
Hridya
```

---

## 7. Newsletters, Directories, Registries, and International Lists

Submit these on Day 2 or Day 3:

1. **Console.dev** (`hello@console.dev`):
   `Kelvin (GPL-3.0, Windows/macOS/Linux) is an independent Rust port of KiCad 10 that opens and saves standard KiCad 10 PCB projects in one wgpu window. Faster on 138/138 timed CLI jobs (9.3x median speedup, `kicad-cli` compatible subcommands) and ships a 4-tool MCP server (`kelvin mcp --attach`) that cut Claude Sonnet 5.5 token use by 56.3% across 8 blind PCB tasks. Free beta: https://trykelvin.app | https://github.com/hridaya423/kelvin`
2. **Changelog News** (`https://changelog.com/news/submit`):
   Angle: *"15 parallel AI agents ported ~946k lines of KiCad 10 to Rust in 31 days, verified byte-for-byte against KiCad 10.0.8 (767 corpus files round-trip identical, 9.3x median CLI speedup, 56.3% fewer MCP tokens)."*
3. **Official MCP Registry & `awesome-mcp-servers` (`punkpeye/awesome-mcp-servers` PR):**
   `Kelvin (https://trykelvin.app) - Open-source (GPL-3.0) Rust PCB design tool compatible with KiCad 10 files, featuring a 4-tool MCP server (`open`, `search`, `do`, `render`) and live `--attach` mode with DRC preview and undo.`
4. **`awesome-kicad` (`joanbono/awesome-kicad` PR/issue):**
   `Kelvin (https://github.com/hridaya423/kelvin) - Independent GPL-3.0 Rust port of KiCad 10.0.8 with a single-window wgpu UI, KiCad 10 file format compatibility, `kicad-cli`-compatible CLI, and MCP support (early beta).`
5. **AlternativeTo / Glama / mcpservers.org:** Submit cleanly with `https://trykelvin.app`, `https://github.com/hridaya423/kelvin`, GPL-3.0-or-later, Windows/macOS/Linux.
6. **China GitHub Weekly Lists (self-submission invited via GitHub Issues!):**
   - **阮一峰 科技爱好者周刊** (`github.com/ruanyf/weekly/issues`), **HelloGitHub** (`github.com/521xueweihan/HelloGitHub/issues`), **GitHubDaily** (`github.com/GitHubDaily/GitHubDaily/issues/new`):
   ```
   项目名称：Kelvin
   项目地址：https://github.com/hridaya423/kelvin （官网：https://trykelvin.app）
   项目协议：GPL-3.0-or-later（开源免费，独立项目，非 KiCad 官方）
   项目简介：使用 Rust 移植的 KiCad 10 开源 PCB 电路板设计工具（约 94.6 万行代码），原生打开和保存 KiCad 10 项目文件（767 个测试文件字节级无损往返），将原理图、PCB、3D、Gerber、封装、符号六个编辑器整合到单个 wgpu 窗口，并支持导入 Altium/Eagle/立创 EDA 等 11 种格式。在 138 项命令行基准测试中全部快于 KiCad 10.0.8（中位数快 9.3 倍，Jetson Thor DRC 从 29.0 秒降至 1.39 秒）。内置 4 工具 MCP 服务器（`kelvin mcp --attach`），支持 Claude Code/Codex/Cursor 在实时画布上预览可撤销修改，8 项盲测 PCB 任务总 token 消耗降低 56.3%。目前为早期测试版。
   ```
7. **GeekNews Show GN** (`https://news.hada.io`, ONLY submit if you can reply to Korean comments):
   Title: `Show GN: Kelvin - KiCad 10 파일을 그대로 여는 Rust 기반 오픈소스 PCB 설계 도구 (GPL-3.0)`
   (Keep body factual with Dec 17 numbers, early beta note, and `https://trykelvin.app` / GitHub link.)
