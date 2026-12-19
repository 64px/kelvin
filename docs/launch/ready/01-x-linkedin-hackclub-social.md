# X, LinkedIn, Hack Club #ship, and Social Launch Copy

All numbers verified on December 17, 2026. Live site: `https://trykelvin.app`. Repo: `https://github.com/hridaya423/kelvin`.

---

## 1. X (Highest Viral Ceiling)

**Posting mechanics that matter on X:**
- Attach **Clip A** (native 30s side-by-side video: KiCad on left, Kelvin on right, moving on frame 0 with real timers, then saving a moved part and opening it straight back in KiCad) directly to **Post 1**.
- **Put ZERO links in Post 1.** External links in Post 1 throttle algorithmic reach. `trykelvin.app` and `github.com/hridaya423/kelvin` go in the final post (and you can also drop a short pinned reply with `trykelvin.app` right under Post 1 once the thread is live).
- Tag nobody in Post 1. No hashtag clutter. Every reply in the thread stands completely on its own when someone screenshots or quote-tweets it.

### Option A: Single Banger Post (<= 280 chars, ZERO "Show more" fold, ZERO link penalty) -- RECOMMENDED

Attach **Clip A** (native 30s side-by-side DRC + save + `Cmd+J` video, moving on frame 0). Post the links as one short reply right underneath so X doesn't throttle reach.

**Main Post** *(263 chars)*
```
i ported all of kicad 10 to rust in a month

same kicad files, zero lock-in
6 windows → 1 GPU window
DRC: 29.0s → 1.39s
DRC + zone refill: 2m → 8s
RAM: >50% lower

hit cmd+j and claude previews undoable edits right on copper (56% fewer tokens)

free & open source
```

**Single Reply (post right underneath, 1 second later)**
```
it's called kelvin (GPL-3.0, early beta, independent of kicad)

download (win / mac / linux): https://trykelvin.app
source & all 138 benchmarks: https://github.com/hridaya423/kelvin
```

---

### Option B: Single Banger Post (X Premium Long Post, everything in one post)

Attach **Clip A** native video. Note: putting links inside Post 1 can reduce reach slightly vs putting them in the reply, so optionally move the last two URL lines into a single reply underneath.

```
i ported all of kicad 10 to rust in a month. it's called kelvin.

open any normal kicad 10 board straight off disk, save normal kicad files right back. instead of 6 separate windows, schematic, pcb, 3d, gerbers, footprints, and symbols all live in one GPU window.

on kicad's own demo boards:
- jetson thor DRC: 29.0s → 1.39s
- vme-wren DRC + zone refill: 2m 16s → 8.3s
- open-board RAM: 587 MB → 242 MB
- faster on all 138 jobs timed (9.3x median)

hit cmd+j (or `kelvin mcp --attach`) and claude code / codex / cursor edits the open board with you live. changes preview right on copper with the DRC diff, you click accept or reject, and one undo takes it back (56% fewer tokens than kicad on the same tasks).

free, open source (GPL-3.0), early beta, independent of kicad.

trykelvin.app
github.com/hridaya423/kelvin
```

---

### Archive: Multi-Post Thread (only if you ever want a breakdown thread later)

**Post 1** *(attach Clip A native video; 266 chars)*
```
I ported all of KiCad 10 to Rust.

The free circuit board suite 600+ people spent 30 years building in C++.

DRC: 29.0 s → 1.39 s
DRC + refill: 53.2 s → 4.8 s
RAM: 587 MB → 242 MB
Windows: 6 → 1

Same KiCad files. Claude edits live copper.

31 days ago this repo was empty.
```

**Post 2: How** *(239 chars)*
```
How one person ends up with ~946,000 lines of Rust in a month: I didn't type most of it.

Fifteen Claude agents worked in parallel branches, one git worktree each. 13,886 commits.

The catch: no agent was ever allowed to grade its own work.

KiCad did.
```

**Post 3: The judge** *(267 chars)*
```
Every commit had to pass KiCad 10.0.8 itself.

Load a KiCad file, save it in Kelvin, diff the bytes. 767 KiCad 10 files come back byte-identical. Every Gerber, drill, DRC, and ERC is diffed against kicad-cli.

One lane caught a 261B → 161B save bug unprompted.
```

**Post 4: Zero lock-in** *(attach a crisp 1-line `git diff` screenshot after moving a resistor in Kelvin; 222 chars)*
```
Which means your boards stay yours.

Kelvin has no file format of its own. Move one resistor, hit save, look at that git diff. Your KiCad settings folder stays untouched.

Hate it? Open the file back in KiCad. You already left.
```

**Post 5: Keeping the codebase clean** *(standalone quote-tweet magnet; 266 chars)*
```
Halfway through, I audited our 6,220 unit tests. 30% of engine tests and 60% of UI tests checked nothing real.

Deleted them. New rule: break one line of real code, watch your test fail, or the test dies.

Also added a build gate that rejects AI narrating comments on sight.
```

**Post 6: One GPU window** *(attach a crisp screenshot of Kelvin's tabbed window / split view; 265 chars)*
```
In KiCad, six windows pile up on your screen: schematic, board, 3D, Gerber, footprint, symbol.

Kelvin puts all six as tabs inside one GPU window (wgpu, 0.515 ms median CPU frame on an M4 Mac mini). Plus split view, command palette, and 11 importers (Altium, Eagle, EasyEDA).
```

**Post 7: Claude on live copper** *(attach Clip B: `Cmd+J` / `--attach` edit preview + undo; 269 chars)*
```
An AI quietly editing your PCB should scare you.

Hit Cmd+J (`kelvin mcp --attach`) and it previews edits on copper with the DRC diff. Accept, reject, or undo.

Cutting 686 MCP tools down to 4 dropped Claude's tokens by 56.3% on 8 blind tasks (one board: 926k → 131k).
```

**Post 8: The scoreboard** *(attach `.github/assets/speed-light.svg` or `speed-dark.svg` rendered as PNG; 260 X-chars)*
```
Timed 138 jobs against KiCad 10.0.8 on KiCad's demo boards. Kelvin won all 138.

Median CLI job: 9.3x faster, 81% less peak RAM.
VME-Wren DRC + zone refill: 2m 16s → 8.3 s.
Jetson IPC-2581: KiCad timed out at 600 s. Kelvin took 2.98 s.

github.com/hridaya423/kelvin/blob/main/docs/speed/scoreboard.md
```

**Post 9: Try it** *(263 X-chars)*
```
It's called Kelvin. Free, GPL-3.0, early beta, solo maintainer, independent of KiCad.

Builds aren't signed yet, so keep backups.

Then open the board that makes you get up for coffee. Tell me if you sat back down.

trykelvin.app
github.com/hridaya423/kelvin
```

---

### Option B: Alt Post 1 (If your X audience is mostly AI / Claude Twitter)

Pair this Post 1 with Posts 2 through 9 above *(254 chars)*:

```
Fifteen Claude agents ported all of KiCad 10 (the open-source PCB suite) to Rust in 31 days.

~946k lines. 13,886 commits. Free, GPL-3.0.

Faster than KiCad on all 138 jobs timed (9.3x median, 21x DRC), same files, 56.3% fewer tokens for Claude.

How it actually worked ↓
```

---

### X Single-Post Version (Great for Quote-Tweeting or a Standalone Drop)

*(Attach Clip A; 266 X-chars)*
```
I ported KiCad 10 to Rust so you stop waiting on DRC and juggling six windows.

Same .kicad_pcb files. One GPU window. Jetson DRC: 29.0 s → 1.39 s. Hit Cmd+J and Claude previews undoable edits on copper.

Free GPL-3.0 beta, independent of KiCad: trykelvin.app
```

---

### X Day 2 Follow-up Posts (Keep the wave rolling for 48 to 72 hours)

**Day 2 Follow-up #1 (Real bug fixed from Day 1, best trust builder on X)** *(235 X-chars)*:
```
Someone opened a real 6-layer board in Kelvin yesterday and broke it in four minutes.

[1 plain sentence on what broke.]

Fixed it, added a regression check, and pushed a build. Keep throwing ugly boards at it.

github.com/hridaya423/kelvin
```

**Day 2 Follow-up #2 (The 4-tool MCP surprise, attach Clip B)** *(261 X-chars)*:
```
Dumping 686 MCP tools into an agent is a trap.

We tested Claude Sonnet 5.5 on 8 blind PCB tasks vs KiCad.

With 4 tools (`open`, `search`, `do`, `render`), Claude passed all 8 using 56.3% fewer tokens (1.02M vs 2.33M). One board: 926k → 131k.

github.com/hridaya423/kelvin/blob/main/docs/ax/agent-tokens.md
```

**Day 2 Follow-up #3 (Bookmark magnet for hardware people, attach screenshot of `kelvin pcb fab`)** *(268 chars)*:
```
Happy with KiCad and don't want a new editor? Use `kelvin` in CI.

Same flags as `kicad-cli` (pcb, sch, fp, sym, jobset).
VME-Wren DRC + refill: 136.3 s → 8.34 s.
Jetson Gerbers: 11.6 s → 0.91 s.

Plus `kelvin pcb fab` bundles files for JLCPCB, PCBWay, and OSH Park.
```

---

## 2. Hack Club Slack (`#ship` + optional `#hardware`)

Pure, electric, zero-defensiveness Hack Club energy. Attach **Clip A** + 2 or 3 crisp screenshots of a dense board and `Cmd+J` in action.

### `#ship` Post

```
i ported all of kicad 10 to rust

you can open any kicad board as-is & have all 6 views under a single window instead of 6 different windows

it’s really fast & memory efficient, DRC + zone refill on a big board went from 2m → 8s, and memory is over 50% lower

oh and if you hit cmd+j (or run `kelvin mcp --attach`), claude code / codex / cursor can edit the open board with you live. it previews changes right on your copper with the DRC diff, you click accept or reject, and one undo takes it back. also 56% fewer tokens than kicad on the same tasks.

https://trykelvin.app
https://github.com/hridaya423/kelvin
```

### Optional Short Note for `#hardware` (casual, distinct from `#ship`)

```
hey hardware folks, just shipped a beta of a rust port of kicad 10 i've been building called kelvin. opens and saves normal kicad 10 files as-is, puts all 6 editors into one GPU window, runs DRC and gerbers way faster, imports altium/eagle/easyeda, and has `kelvin pcb fab` for jlcpcb/osh park.

would genuinely love if anyone here threw a real board at it (on a copy/branch!) and told me what breaks or feels weird compared to kicad: https://trykelvin.app / https://github.com/hridaya423/kelvin
```

---

## 3. LinkedIn

Upload **Clip A (launch video) as a native video**. Zero links in the main post; drop the links in the **first comment** right away so LinkedIn doesn't suppress reach.

### Main Post *(~2,827 chars, already drafted and formatted in your open LinkedIn tab)*

```
I rewrote PCB design in Rust in 31 days.

Open any KiCad 10 board as-is, save normal KiCad files back, and design in one GPU window with a built-in autorouter, up to 21x faster DRC, and live undoable AI edits right on copper.

It is called Kelvin, and it is free and open source (GPL-3.0) for Windows, macOS, and Linux.

If you have ever laid out a PCB, you know the drag: six windows fighting for your screen, waiting half a minute on DRC or two minutes on zone refills, exporting to external Java tools just to autoroute a few nets, and watching AI coding agents burn piles of tokens fighting raw text files.

So I started from KiCad 10's engine and file format and rebuilt the entire workflow in Rust:

→ 6 windows became 1 GPU window (wgpu)
Board, Schematic, 3D, Gerber inspector, Footprints, and Symbols sit as tabs in one window, with split view, a single command palette, built-in ngspice, and 11 importers (Altium, Eagle, EasyEDA, Allegro, PADS, LTspice).

→ Faster on all 138 jobs timed against KiCad 10.0.8
On KiCad's demo boards (i9-13900K, median of 3 runs), median CLI jobs ran 9.3x faster with 81% less peak RAM:
• Jetson AGX Thor DRC: 29.0 s → 1.39 s (21x)
• VME-Wren DRC + zone refill: 2m 16s → 8.3 s (16x)
• Jetson Gerber export: 11.6 s → 0.91 s (13x)
• Idle open-board RAM: 587 MB → 242 MB (59% less)
• Jetson IPC-2581: KiCad timed out at 600 s → Kelvin took 2.98 s

→ Built-in native Rust autorouter
KiCad 10 ships with manual push-and-shove routing only, so autorouting meant exporting DSN to external Java tools. Kelvin keeps push-and-shove for dense boards and adds a background Rust autorouter with live preview, per-net Keep/Discard, and one-click undo (for 2-layer boards and selected nets).

→ Vibe hardware without silently wrecking your board
Hit Cmd+J (or kelvin mcp --attach) to edit the open board live with Claude Code, Codex, or Cursor. Every change previews right on copper with its DRC diff, you click Accept or Reject, and one undo reverts it. Cutting 686 MCP tools down to 4 (open, search, do, render) cut Claude Sonnet 5.5's tokens by 56.3% on 8 blind PCB tasks (3.2x cheaper, 4x faster, 8/8 passed on both).

Want zero AI near your hardware? Ignore Cmd+J completely. Kelvin works 100% standalone and offline.

And yes, ~946,000 lines of Rust in a month only holds together because KiCad 10.0.8 graded every commit: 767 KiCad 10 files round-trip byte-identical, and every export, DRC, and ERC is diffed against kicad-cli.

Early beta, solo maintainer, unsigned builds right now, independent of and not endorsed by KiCad. All credit for 30+ years of EDA engineering goes to KiCad's contributors.

Download, source, and full benchmarks in the first comment.

If you design boards, what is the first real project you would try breaking this on?
```

### First Comment (post within 30 seconds)

```
Download (Windows, macOS Apple Silicon, Linux): https://trykelvin.app
Source code (GPL-3.0-or-later): https://github.com/hridaya423/kelvin
All 138 benchmark timings & methodology: https://github.com/hridaya423/kelvin/blob/main/docs/speed/scoreboard.md
8-task agent token study & caveats: https://github.com/hridaya423/kelvin/blob/main/docs/ax/agent-tokens.md

Also, KiCad's end-of-year fund drive is running right now. None of this exists without 30+ years of work by KiCad's contributors: https://www.kicad.org/donate/
```

---

## 4. Mastodon, Bluesky, Threads, and Discord Showcases

### Mastodon (472 chars; AI use explicitly disclosed per Mastodon/chaos.social norms, add alt text to media!)

```
I ported KiCad 10.0.8 to Rust (GPL-3.0, independent of KiCad): https://trykelvin.app

Opens and saves KiCad 10 projects as-is, puts all 6 editors in one wgpu window, and ran 9.3x faster on median CLI jobs (Jetson DRC: 29.0 s → 1.39 s).

Disclosure: most of the ~946k lines were written with AI agents and checked byte-for-byte against KiCad's files and kicad-cli outputs. Early beta, solo maintainer.

https://github.com/hridaya423/kelvin
#KiCad #PCB #rustlang #FOSS
```

### Bluesky (267 chars; attach Clip A)

```
I ported all of KiCad 10 to Rust. Same .kicad_pcb files, one GPU window instead of six, Jetson Thor DRC down from 29.0 s to 1.39 s, plus Cmd+J so Claude previews undoable edits right on your copper.

Free, GPL-3.0 beta, independent of KiCad.

trykelvin.app
```

### Threads (attach Clip A)

```
I ported all of KiCad 10 to Rust in 31 days.

DRC: 29.0 s → 1.39 s
Open-board RAM: 587 MB → 242 MB
Windows: 6 → 1

Same KiCad files, zero lock-in, and Claude previews undoable edits right on live copper. Free & open source (GPL-3.0 beta): trykelvin.app
```

### Discord Showcases (Claude Discord, Rust Community Discord, Cursor Discord)

Read each server's showcase channel rules before posting. Attach Clip A or Clip B:

**Claude / Cursor Discord Showcase:**
```
Shipped **Kelvin**, a free open-source (GPL-3.0) Rust port of KiCad 10 for PCB design with built-in MCP support for Claude Code, Codex, and Cursor.

- Opens and saves normal KiCad 10 projects straight off disk, zero conversion
- All 6 editors (Board, Schematic, 3D, Gerber, Footprint, Symbol) in one GPU window, plus 11 importers (Altium, Eagle, EasyEDA)
- Faster than KiCad on all 138 CLI jobs timed (9.3x median speedup; Jetson Thor DRC 29.0 s → 1.39 s; idle RAM 587 MB → 242 MB)
- Hit Cmd+J (or `kelvin mcp --attach`) so your agent previews edits right on live copper with the DRC diff and one-click undo (4 MCP tools instead of 686 cut Claude Sonnet 5.5's tokens by 56.3% on 8 blind PCB tasks)

Early beta, solo maintainer, independent of KiCad (keep backups of real boards).
https://trykelvin.app
https://github.com/hridaya423/kelvin
```

**Rust Community Discord Showcase:**
```
Sharing **Kelvin**, an early-beta GPL-3.0 port of KiCad 10.0.8 to Rust (~946k LOC, wgpu canvas, single-window UI, full KiCad 10 file format compatibility).

- Beat `kicad-cli` on 138/138 comparable timings (9.3x median speedup, 81% less peak RAM; Jetson Thor DRC 29.0 s → 1.39 s, VME-Wren DRC+refill 2m 16s → 8.3 s)
- 0.515 ms median CPU frame time for pan/zoom on an M4 Mac mini (2880x1800)
- Built heavily with parallel AI coding agents and verified mechanically against KiCad 10.0.8 (767 KiCad 10 corpus files round-trip byte-identical, plus `kicad-cli` output diffs)

Independent project, not affiliated with KiCad.
https://trykelvin.app
https://github.com/hridaya423/kelvin
```
