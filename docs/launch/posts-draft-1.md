# Kelvin Launch Posts (Draft 1)

## NUMBERS

Every measured number and count used in the posts appears verbatim below so all of them can be swapped after this week's re-measurements. Fixed labels (`KiCad 10`, `KiCad 10.0.8`, `GPL-3.0-or-later`, `3D`, `x64`, `x86_64`, `Intel Core i9-13900K`) are not benchmark figures.

| Value | Meaning | Used in |
| --- | --- | --- |
| `855,000` | Approximate lines of Rust in the file-by-file port of KiCad 10.0.8 | X thread (2), LinkedIn (1), Show HN (main, build-story), Reddit (a, b), Hackaday, Taglines (10), Objections (2) |
| `138` | Measured jobs on KiCad demo boards (all faster than kicad-cli 10.0.8) | X thread (2), X single (Speed), LinkedIn (1), Show HN (main, build-story), Reddit (a, b), Hackaday, Taglines (9), Objections (5) |
| `7x` | Median job speedup across the 138 measured jobs | X thread (2, Alt 3), X single (Speed), LinkedIn (1), Show HN Title (2), Show HN (main, build-story), Reddit (a, b), Hackaday, Taglines (9) |
| `71x` | Best-case job speedup (pick-and-place file export) | X thread (2), Show HN (main), Reddit (a, b), Hackaday |
| `48.8 s` | Jetson AGX Thor baseboard DRC time in kicad-cli 10.0.8 | X thread (1, 3), X single (Speed), LinkedIn (1, 2), Show HN (main, build-story), Reddit (a, b, c), Hackaday, YouTuber/newsletter, Taglines (4) |
| `1.83 s` | Jetson AGX Thor baseboard DRC time in Kelvin | X thread (1, 3, Alt 2), X single (Speed), LinkedIn (1, 2), Show HN (main, build-story), Reddit (a, b, c), Hackaday, YouTuber/newsletter, Taglines (4) |
| `27x` | Jetson AGX Thor baseboard DRC speedup | X thread (3), Show HN (build-story), Reddit (a, b), YouTuber/newsletter, Taglines (1) |
| `7.14 s` | Jetson AGX Thor baseboard load time in kicad-cli 10.0.8 | X thread (3, Alt 1), LinkedIn (2), Reddit (a, b, c) |
| `0.38 s` | Jetson AGX Thor baseboard load time in Kelvin | X thread (3, Alt 1), LinkedIn (2), Reddit (a, b, c) |
| `19x` | Jetson AGX Thor baseboard load speedup | X thread (3), X single (Project opens as it is), Reddit (a, b) |
| `14.3 s` | Jetson AGX Thor baseboard Gerber export time in kicad-cli 10.0.8 | X thread (3), LinkedIn (1), Reddit (a, b) |
| `1.20 s` | Jetson AGX Thor baseboard Gerber export time in Kelvin | X thread (3), LinkedIn (1), Reddit (a, b) |
| `12x` | Jetson AGX Thor baseboard Gerber export speedup | X thread (3), Reddit (a, b) |
| `90.8 s` | Jetson AGX Thor baseboard DRC with zone refill in kicad-cli 10.0.8 | X thread (3), Reddit (a, b) |
| `8.07 s` | Jetson AGX Thor baseboard DRC with zone refill in Kelvin | X thread (3), Reddit (a, b) |
| `11x` | Jetson AGX Thor baseboard DRC with zone refill speedup | X thread (3), Reddit (a, b) |
| `101 MB` | Peak memory opening Jetson AGX Thor schematic in Kelvin | X thread (3, Alt 1), LinkedIn (1), Show HN (main), Reddit (a, b), Hackaday, YouTuber/newsletter, Taglines (8) |
| `1,019 MB` | Peak memory opening Jetson AGX Thor schematic in KiCad 10.0.8 | X thread (3, Alt 1), LinkedIn (1), Show HN (main), Reddit (a, b), Hackaday, YouTuber/newsletter, Taglines (8) |
| `90%` | Peak schematic memory reduction ("up to 90% less") | X thread (3, Alt 1), Reddit (a, b) |
| `650` | MCP tools served by `kelvin mcp` | X thread (5, Alt 2), X single (Agent), LinkedIn (2), Show HN Title (2), Show HN (main, build-story), Reddit (a, b, c), Hackaday, YouTuber/newsletter, Taglines (2) |

---

## 1. X Launch Thread

[Video: Split screen already moving at 0.0 s, no logo card. Left side runs KiCad 10.0.8 DRC on the Jetson AGX Thor baseboard as a live timer climbs past 48.8 s. Right side finishes the same board in 1.83 s, flips between Board, Schematic and 3D in one window, then shows an MCP agent apply a batched edit and a single undo revert it.]

**Post 1**
A design rule check on the Jetson AGX Thor baseboard takes 48.8 s in KiCad 10.0.8.

Here it finishes in 1.83 s. Same KiCad 10 project file, nothing converted, and KiCad opens what you save as if you never left.

Free open-source PCB design in Rust.

**Post 2**
The tool is Kelvin, a file-by-file port of KiCad 10.0.8 in about 855,000 lines of Rust.

On KiCad's own demo boards, it beat kicad-cli 10.0.8 on all 138 measured jobs. Median job: 7x faster. Pick-and-place export: 71x.

Full table in docs/speed/scoreboard.md.

**Post 3**
Jetson AGX Thor baseboard (Intel Core i9-13900K, Windows):

DRC: 48.8 s to 1.83 s (27x)
Board load: 7.14 s to 0.38 s (19x)
Gerber export: 14.3 s to 1.20 s (12x)
DRC + zone refill: 90.8 s to 8.07 s (11x)

Schematic memory: 101 MB vs 1,019 MB (up to 90% less).

**Post 4**
KiCad starts a separate program for each editor.

Here Board, Schematic, Gerber, 3D, Footprint and Symbol share one window. A command palette searches every command and every part on the board.

Everything stays in front of you.

**Post 5**
Run kelvin mcp and Claude Code, Codex, Cursor or any MCP client gets 650 tools.

The agent opens designs, applies batched edits, runs checks and renders the board, working live on the board in your window.

Every edit is a command, so undo reverts it cleanly.

**Post 6**
KiCad's core tools are here: push-and-shove router, zone fill, DRC, ERC, ngspice, 3D viewer, jobsets, Plugin and Content Manager, built-in git.

The kelvin CLI takes kicad-cli arguments, so scripts still run. Importers cover Altium, Allegro, Eagle, EasyEDA and more.

**Post 7**
KiCad is the reason this exists. Kelvin is an independent port, not endorsed by the KiCad project.

Every KiCad 10 demo and test file must re-save byte-identical, and outputs are checked against kicad-cli 10.0.8. Every difference is listed in docs/deviations.md.

**Post 8**
Beta, one maintainer, free (GPL-3.0-or-later) for Windows x64, Apple silicon macOS and Linux x86_64. An autorouter is built in and under active work.

{{SITE_URL}}
https://github.com/hridaya423/kelvin

What is the slowest board sitting on your disk right now?

### Alternative First Posts (standalone with video)

**Alt 1 (Memory and load speed)**
Opening the Jetson AGX Thor schematic peaks at 1,019 MB in KiCad 10.0.8. Here it peaks at 101 MB (up to 90% less), and the board loads in 0.38 s instead of 7.14 s.

Same KiCad 10 files. Nothing converts. Free open-source PCB design in Rust.

**Alt 2 (AI agent with undo)**
Your AI coding agent can now edit the PCB open in front of you.

650 MCP tools for Claude Code, Codex or Cursor: open a KiCad 10 project, apply batched edits, run DRC in 1.83 s, render the board. Every edit is a command, so undo reverts it.

Free, GPL-3.0-or-later.

**Alt 3 (Zero-conversion drop-in)**
Open your KiCad 10 project without converting a single file.

Board, Schematic, Gerber, 3D, Footprint and Symbol live in one window. The median job runs 7x faster than KiCad 10.0.8, and KiCad still opens whatever you save.

Free, GPL-3.0-or-later, in Rust.

---

## 2. X Single Post

**Version A (Speed)**
Waiting 48.8 s for DRC is long enough to lose the trace you were routing. On the Jetson AGX Thor baseboard, it finishes in 1.83 s. Across all 138 KiCad demo jobs, the median runs 7x faster.

Free Rust port of KiCad 10: https://github.com/hridaya423/kelvin

**Version B (Your project opens as it is)**
Point it at any KiCad 10 project. Nothing converts, and saving writes KiCad's format so you can go back anytime.

One window for all views, 19x faster board load on the Jetson AGX Thor, free in Rust: https://github.com/hridaya423/kelvin

**Version C (An agent edits your board)**
Point Claude Code, Codex or Cursor at kelvin mcp for 650 tools on the PCB open in your window.

Batched edits, live checks, board renders, and undo reverts every step. Opens KiCad 10 projects as they are.

Free, GPL-3.0-or-later: https://github.com/hridaya423/kelvin

---

## 3. LinkedIn Post

### Version 1 (Cycle time and zero migration)
Every hardware team has a board they dread checking. On KiCad's own Jetson AGX Thor baseboard, DRC takes 48.8 s in KiCad 10.0.8, Gerber export takes 14.3 s, and opening the schematic peaks at 1,019 MB.

You can now open that exact KiCad 10 project without converting a file, run the same DRC in 1.83 s, export Gerbers in 1.20 s, and peak at 101 MB. Saving writes KiCad's format back to disk, so anyone on your team can still open the board in KiCad anytime.

I ported KiCad 10.0.8 file by file into about 855,000 lines of Rust and called it Kelvin (independent, not endorsed by the KiCad project). It beat kicad-cli 10.0.8 on all 138 measured demo jobs, 7x faster at the median. All views share one window, and the CLI accepts kicad-cli arguments so CI scripts keep running.

[OWNER: one sentence on the board that made you start this.]

Free, GPL-3.0-or-later, beta for Windows x64, Apple silicon macOS and Linux x86_64: {{SITE_URL}}

### Version 2 (Live agent editing and team workflow)
Connect Claude Code, Codex or Cursor to a KiCad 10 project, and the agent can now edit the PCB open in your window while every change stays inside undo.

Through kelvin mcp, any MCP client gets 650 tools to open designs, apply batched edits, run checks and render the board. On the Jetson AGX Thor baseboard, DRC drops from 48.8 s to 1.83 s and board load drops from 7.14 s to 0.38 s, fast enough for an agent to check its own edits in a loop.

The software is Kelvin, an independent Rust port of KiCad 10.0.8 (not endorsed by the KiCad project). Nothing in your repo migrates: KiCad 10 files open as they are, save back in KiCad's format, and existing kicad-cli scripts keep running. All views share one window, with importers for Altium, Allegro, Eagle and EasyEDA.

[OWNER: one sentence on what you want hardware teams to test first.]

Free, GPL-3.0-or-later, beta: {{SITE_URL}}

---

## 4. Show HN

### Title Options
1. `Show HN: Kelvin, a Rust port of KiCad 10 that opens KiCad projects as-is`
2. `Show HN: A Rust port of KiCad 10 (7x median speedup, 650 MCP tools)`
3. `Show HN: Kelvin, an open-source Rust port of KiCad 10.0.8`

### Maker's First Comment
I ported KiCad 10.0.8 file by file into about 855,000 lines of Rust. Kelvin is free (GPL-3.0-or-later) and independent, not endorsed by the KiCad project.

It opens KiCad 10 projects as they are and saves back in KiCad's format, so nothing converts and you can move back to KiCad anytime. Every KiCad 10 demo and test file must re-save byte-identical, and outputs are checked against kicad-cli 10.0.8.

What is different:

- Speed and memory. On KiCad's demo boards (Intel Core i9-13900K, Windows, one timed run per job after a warm-up), Kelvin beat kicad-cli 10.0.8 on all 138 measured jobs: 7x median, 71x on pick-and-place export. On the Jetson AGX Thor baseboard, DRC drops from 48.8 s to 1.83 s and schematic memory peaks at 101 MB against 1,019 MB. Full scoreboard and command: docs/speed/scoreboard.md.
- One window for Board, Schematic, Gerber, 3D, Footprint and Symbol, plus a command palette across commands and parts.
- `kelvin mcp` serves 650 tools to Claude Code, Codex, Cursor or any MCP client, editing the open board with undo. The `kelvin` CLI also takes kicad-cli arguments.

What is rough: beta, one maintainer, and the built-in autorouter is under active work. Every difference from KiCad is listed in docs/deviations.md.

[OWNER: one sentence on the workflow you most want people to stress-test.]

I would value bug reports on real KiCad 10 boards wherever Kelvin renders, checks or saves differently from KiCad.

### Build-Story Variant of the First Comment
I built Kelvin, an independent Rust port of KiCad 10.0.8 (about 855,000 lines of Rust, GPL-3.0-or-later, not endorsed by the KiCad project). It opens KiCad 10 projects unchanged, saves in KiCad's format, puts all editors in one window, and serves 650 tools over `kelvin mcp` so an agent can edit the open board with undo.

Because HN will ask: I built this with heavy use of AI coding agents. One person does not port 855,000 lines of C++ to Rust by hand on this timeline.

What kept the port honest is that KiCad 10.0.8 is a runnable oracle. Every KiCad 10 demo and test file must re-save byte-identical, and outputs are compared directly against `kicad-cli` 10.0.8. On those demo boards (Intel Core i9-13900K, Windows, one timed run per job after a warm-up), Kelvin beat `kicad-cli` on all 138 measured jobs: 7x median and 27x on the Jetson AGX Thor DRC (48.8 s to 1.83 s). Every difference is listed in docs/deviations.md.

What that method cannot guarantee: it only covers what KiCad's demo and test corpus exercises and what `kicad-cli` outputs. Interactive editor edge cases, unusual production boards, subtle UI state bugs and the built-in autorouter (under active work) can still break where the corpus never goes.

[OWNER: one sentence on a real bug the corpus missed that you only saw on a live board.]

Beta, one maintainer. Diffs against KiCad on real boards are the feedback I need most.

---

## 5. Reddit Base Posts

### (a) For PCB designers who use KiCad

**Title**
Your KiCad 10 project opens as it is, runs DRC in 1.83 s instead of 48.8 s, and saves back in KiCad's format

**Body**
Nobody moves a live board into a new EDA format on faith. You have libraries, scripts, fabrication setups and boards that already work in KiCad 10.

So I built Kelvin around one rule: your KiCad 10 project opens as it is, nothing converts, and saving writes KiCad's own format back to disk. You can open a board in Kelvin, make edits, save it, and open it back in KiCad at any time.

Kelvin is an independent, file-by-file Rust port of KiCad 10.0.8 (about 855,000 lines, GPL-3.0-or-later, free). KiCad is the reason this exists; Kelvin is not endorsed by the KiCad project. Every KiCad 10 demo and test file has to re-save byte-identical, and outputs are compared directly against `kicad-cli` 10.0.8. Every place where Kelvin differs from KiCad is listed in `docs/deviations.md`.

Measured against `kicad-cli` 10.0.8 on KiCad's own demo boards (Intel Core i9-13900K, Windows, one timed run per job after a warm-up), Kelvin was faster on all 138 measured jobs, with a 7x median speedup and 71x on pick-and-place export. On the Jetson AGX Thor baseboard:

- DRC: 48.8 s to 1.83 s (27x)
- Board load: 7.14 s to 0.38 s (19x)
- Gerber export: 14.3 s to 1.20 s (12x)
- DRC with zone refill: 90.8 s to 8.07 s (11x)
- Schematic peak memory: 101 MB vs 1,019 MB (up to 90% less)

The full table and the command that produced it are in `docs/speed/scoreboard.md`.

What else changes in daily use:

- Board, Schematic, Gerber, 3D, Footprint and Symbol are views of one window instead of separate executables.
- A command palette searches every command and every part on the board.
- The `kelvin` CLI accepts `kicad-cli` subcommands and arguments, so existing scripts keep working.
- Everything you expect from KiCad is included: push-and-shove router, zone fill, DRC and ERC, SPICE simulator (ngspice), 3D viewer, symbol and footprint editors, Gerber viewer, jobsets, Plugin and Content Manager, built-in git, plus importers for Altium, Allegro, CADSTAR, Eagle, EasyEDA, EasyEDA Pro, Fabmaster, gEDA, LTspice, PADS and P-CAD.
- `kelvin mcp` serves 650 tools to Claude Code, Codex, Cursor or any MCP client, editing the open board with undo. An autorouter is built in and under active work.

[OWNER: one sentence on the board or annoyance that pushed you to build this.]

This is beta software with one maintainer, so keep your board in git or make a copy before testing it on real work. Builds are up for Windows x64, Apple silicon macOS and Linux x86_64.

Site: {{SITE_URL}}
Repo: https://github.com/hridaya423/kelvin

If you throw a real KiCad 10 board at it, please file anything that renders wrong, checks differently from KiCad, or produces a diff on re-save.

### (b) For Rust programmers

**Title**
Porting KiCad 10.0.8 file by file into 855,000 lines of Rust, verified byte-for-byte against kicad-cli

**Body**
When you port an EDA engine, "looks close enough" breaks copper clearances and ruins board diffs. If a coordinate rounds differently or a zone fills in another order, a real fab file changes.

I ported KiCad 10.0.8 file by file into about 855,000 lines of Rust. The project is Kelvin (GPL-3.0-or-later, free, independent and not endorsed by the KiCad project). It opens KiCad 10 projects as they are, saves back in KiCad's format, puts all editors in one window on a wgpu canvas, and exposes a `kicad-cli`-compatible CLI plus a 650-tool MCP server (`kelvin mcp`).

The whole codebase sits behind two verification gates against KiCad 10.0.8 itself:

1. **Byte-identical round-trip.** Every KiCad 10 demo and test file has to parse into Kelvin's data structures and serialize back out byte-identical. If a field moves or a number formats differently, the gate fails.
2. **Oracle comparison against `kicad-cli` 10.0.8.** Outputs from Kelvin's engine are compared directly against what `kicad-cli` writes on the same corpus. Every place where Kelvin intentionally differs from KiCad is documented in `docs/deviations.md`.

[OWNER: two to three sentences on what porting 855,000 lines into Rust actually taught you: compile times, data layout, or a C++ corner case that bit you.]

Running natively in Rust with a wgpu canvas and one window instead of separate executables showed up across every benchmark. Measured against `kicad-cli` 10.0.8 on KiCad's own demo boards (Intel Core i9-13900K, Windows, one timed run per job after a warm-up), Kelvin won all 138 measured jobs, 7x median and 71x best case (pick-and-place export). On the Jetson AGX Thor baseboard:

- DRC: 48.8 s to 1.83 s (27x)
- Board load: 7.14 s to 0.38 s (19x)
- Gerber export: 14.3 s to 1.20 s (12x)
- DRC with zone refill: 90.8 s to 8.07 s (11x)
- Schematic peak memory: 101 MB against KiCad's 1,019 MB (up to 90% less)

The full 138-row table and the command that ran it are in `docs/speed/scoreboard.md`.

It is still beta with one maintainer (the built-in autorouter is under active work). Binaries are up for Windows x64, Apple silicon macOS and Linux x86_64.

Repo: https://github.com/hridaya423/kelvin
Site: {{SITE_URL}}

Happy to answer questions on the round-trip harness, the wgpu canvas, or the oracle setup.

### (c) For people who build with AI agents

**Title**
650 MCP tools on a live PCB: your agent edits the open KiCad 10 board, runs DRC in 1.83 s, and undo reverts every step

**Body**
Software agents have had compilers, linters and test suites in a tight loop for years. Hardware stayed shut out because PCB tools were GUI-only, split across separate programs, and slow to check.

Kelvin is an open-source Rust port of KiCad 10.0.8 (free, GPL-3.0-or-later, independent and not endorsed by the KiCad project) built so both a person and an agent work on the same board.

Run `kelvin mcp` and connect Claude Code, Codex, Cursor or any MCP client. The agent gets 650 tools to:

- Open a KiCad 10 project as it is, with nothing to convert
- Apply batched edits directly to the board open in your window
- Run DRC, ERC and other checks
- Render the board so the agent can inspect what changed

Every edit the agent makes goes through Kelvin's command system, so undo reverts it cleanly if the agent does something you do not want. When you save, it writes KiCad 10's own format back to disk, so the project still opens in KiCad anytime.

Speed matters for agent loops. On KiCad's Jetson AGX Thor baseboard (Intel Core i9-13900K, Windows, one timed run per job after a warm-up), DRC drops from 48.8 s in `kicad-cli` 10.0.8 to 1.83 s in Kelvin, and loading the board drops from 7.14 s to 0.38 s. Instead of stalling for 48.8 s between edits, the agent checks its own work and moves on.

[OWNER: one or two sentences describing a real batched edit you ran with Claude Code, Codex or Cursor on an open board.]

A few honest notes before you try it: it is beta with one maintainer, and the built-in autorouter is under active work (do not expect one prompt to route a whole board for you). Builds are up for Windows x64, Apple silicon macOS and Linux x86_64.

Repo: https://github.com/hridaya423/kelvin
Site: {{SITE_URL}}

If you wire an agent up to a PCB, what is the first repetitive board task you want it to take off your hands?

---

## 6. Hackaday Tip and Creator / Newsletter Pitch

### Hackaday Tip
Tip: Kelvin is a free, GPL-3.0-or-later Rust port of KiCad 10.0.8 (about 855,000 lines, independent and not endorsed by KiCad). It opens KiCad 10 projects unchanged and saves back in KiCad's format; every KiCad 10 demo and test file has to re-save byte-identical.

On KiCad's demo boards it beat kicad-cli 10.0.8 on all 138 measured jobs (median 7x, best 71x on pick-and-place). On the Jetson AGX Thor baseboard, DRC drops from 48.8 s to 1.83 s and schematic peak memory drops from 1,019 MB to 101 MB. One window, wgpu canvas, and 650 MCP tools for AI agents. Beta, Windows/macOS/Linux: https://github.com/hridaya423/kelvin

### Short Pitch to a YouTuber or Newsletter Editor
Subject: Open-source Rust port of KiCad 10 (27x faster DRC, 650 MCP tools)

Hi [Name],

Sharing a launch your audience might like: Kelvin, a free GPL-3.0-or-later Rust port of KiCad 10.0.8 (independent, not endorsed by KiCad).

It opens any KiCad 10 project without conversion and saves back in KiCad's format. On the Jetson AGX Thor baseboard, DRC drops from 48.8 s to 1.83 s and schematic memory drops from 1,019 MB to 101 MB. All editors live in one window, and 650 MCP tools let Claude Code, Codex or Cursor edit the live board with undo.

Benchmarks and builds: https://github.com/hridaya423/kelvin ({{SITE_URL}})

[OWNER: your name]

---

## 7. One-Liners

### Ten Taglines (under 12 words)
1. Your KiCad 10 project, 27x faster DRC, nothing to convert.
2. KiCad 10 in Rust, one window, 650 MCP tools.
3. Open your KiCad 10 board, wait less, keep your format.
4. Jetson AGX Thor DRC: 48.8 s down to 1.83 s.
5. Board, Schematic, Gerber and 3D in one window.
6. An AI agent edits your open PCB, and undo works.
7. Every KiCad 10 demo file, re-saved byte-identical in Rust.
8. 101 MB where KiCad 10.0.8 needed 1,019 MB.
9. Drop-in kicad-cli speed: 7x median across 138 measured jobs.
10. KiCad 10.0.8 ported file by file into 855,000 lines of Rust.

### Five Reply-Bait Closing Lines
1. What is the slowest KiCad board sitting on your disk right now, and how long does DRC take on it?
2. If you point an AI agent at an open PCB with undo, which tedious layout task do you hand it first?
3. Which KiCad 10 board in your repo do you think will break byte-identical round-trip first?
4. How many separate KiCad windows do you have open on a normal afternoon?
5. If you run kicad-cli in CI, which step burns the most wall-clock time on your builds?

---

## 8. Objection Answers

**Why not contribute to KiCad?**
KiCad's codebase is built around separate executables and its long-standing C++ and UI architecture. Moving to one window, a GPU canvas, a unified command core for MCP agents, and Rust's memory layout meant rewriting the foundation instead of patching around it. KiCad is the reason this exists, and keeping full KiCad 10 file compatibility means you never have to choose between them.

**Is this AI-written code?**
Much of it was written with heavy use of AI coding agents. One person does not port about 855,000 lines of C++ to Rust by hand on this timeline. The safeguard is the oracle: every KiCad 10 demo and test file must re-save byte-identical, and outputs are compared directly against kicad-cli 10.0.8. It is still beta, and tests only cover what the corpus exercises.

**Is it stable?**
Not yet. It is beta software with one maintainer. File round-trips and CLI outputs are tested directly against KiCad 10.0.8, and every known difference is listed in docs/deviations.md. Interactive editor edge cases and the built-in autorouter (still under active work) can still surprise you. Keep your project in git or make a copy before opening a board that matters.

**Is this legal under the GPL?**
Yes. KiCad is licensed under GPL-3.0-or-later, and Kelvin is licensed under GPL-3.0-or-later as well, with full source published. A derivative port of GPL code that stays GPL-3.0-or-later and respects the licence terms is what the GPL permits. Kelvin is an independent project and is not endorsed by the KiCad project.

**How do I know the benchmark is fair?**
You do not have to take my word for it. All 138 rows and the exact command that produced them are in docs/speed/scoreboard.md, measured against kicad-cli 10.0.8 on KiCad's own demo boards (Intel Core i9-13900K, Windows, one timed run per job after a warm-up). Run it on your own machine and boards, and open an issue if your numbers disagree.

**Does it need KiCad installed?**
No. Kelvin is a standalone Rust binary; it does not call KiCad at runtime. Release builds include KiCad 10's stock symbol and footprint libraries (3D models are not included, and building from source points at a KiCad 10 install). If KiCad is already on your machine, Kelvin leaves it alone and both programs open the same project files.

---

## Why Each First Line

- **X Thread Post 1:** Opens with one verifiable, painful time (48.8 s on a real board) so the reader feels the wait before the drop to 1.83 s; I cut the product name and any launch announcement from the opener.
- **X Thread Alt 1:** Leads with the 1,019 MB to 101 MB drop on a known schematic because up to 90% less memory is instant proof of a real rewrite; I cut the background story and feature list.
- **X Thread Alt 2:** States the exact capability ("edit the PCB open in front of you") in plain words so the reader pictures the live window right away; I cut any framing about the future of AI hardware.
- **X Thread Alt 3:** Removes the single biggest fear of any EDA user in nine words ("without converting a single file"); I cut the brand name and technical architecture from line one.
- **X Single Post A (Speed):** Ties 48.8 s to the physical moment of losing your place while routing so the benchmark feels lived rather than synthetic; I cut the full scoreboard to stay focused on one job.
- **X Single Post B (Project opens as it is):** Uses an imperative ("Point it at any KiCad 10 project") that puts the reader in control immediately; I cut any explanation of why file-format lock-in is bad.
- **X Single Post C (Agent):** Names the exact tools developers already have open (Claude Code, Codex, Cursor) and puts 650 tools on their live PCB in the first sentence; I cut any explanation of what MCP is.
- **LinkedIn Version 1:** Opens on a shared hardware-team truth ("Every hardware team has a board they dread checking") then backs it with real numbers in sentence two; I cut any self-introduction or "I'm launching" throat-clearing.
- **LinkedIn Version 2:** Puts the concrete action and the safety net ("stays inside undo") in the same first sentence so managers do not dismiss agents as reckless; I cut the product name until paragraph three.
- **Show HN Title 1:** Answers the first question every HN KiCad user will ask ("does it convert my files?") right in the title; I cut speed superlatives that trigger HN skepticism.
- **Show HN Title 2:** Leads with the two concrete, checkable numbers (7x median, 650 MCP tools) without naming the brand; I cut adjectives and launch phrasing.
- **Show HN Title 3:** Uses the barest, zero-hype factual description HN often rewards on ambitious ports; I cut every benchmark and feature claim from the title.
- **Show HN Maker's First Comment:** States the exact scope (KiCad 10.0.8, file by file, 855,000 lines of Rust) in sentence one so engineers know what they are looking at; I cut backstory and motivation from the opener.
- **Show HN Build-Story Variant:** Names the software, scope and independence cleanly in sentence one before addressing AI authorship directly in paragraph two; I cut defensive preambles.
- **Reddit (a) PCB Designers:** Opens with the designer's own skepticism ("Nobody moves a live board into a new EDA format on faith") to earn trust before asking for a click; I cut hype and agent talk from the opening.
- **Reddit (b) Rust Programmers:** Anchors the port in a real domain constraint ("copper clearances and board diffs") so Rust readers see why byte-identical testing matters; I cut product marketing from the first paragraph.
- **Reddit (c) AI Agent Builders:** Contrasts the tight feedback loop software agents already enjoy with hardware's slow, GUI-locked past; I cut any pitch for Kelvin before establishing why the bottleneck existed.
- **Hackaday Tip:** Packs licence, language, source version, line count and zero-conversion compatibility into the opening two sentences so an editor sees the story immediately; I cut pleasantries and greetings.
- **YouTuber / Newsletter Pitch:** Uses a plain subject line with the two headline numbers (27x DRC, 650 MCP tools) and opens directly on what their audience can see on camera; I cut flattery about their channel.
