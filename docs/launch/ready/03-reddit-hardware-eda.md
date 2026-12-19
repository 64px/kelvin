# Reddit Launch Copy: Hardware, PCB, and Electronics Subreddits

Every subreddit below was verified live on December 17, 2026. Live site: `https://trykelvin.app`. Repo: `https://github.com/hridaya423/kelvin`. Hardware people spot hype instantly, so every post leads straight with what you can open, inspect, and time on your own board today.

---

## 1. r/PCB (57.6K subs) -- #1 HARDWARE SUBREDDIT PRIORITY

- **Post type:** **Image gallery ONLY** (`allow_videos=false` on r/PCB!). Attach 4 to 5 sharp screenshots: dense 8-layer board (`docs/images/board.png` / `site/public/shots/board.webp`), schematic (`schematic.webp`), 3D view (`3d.webp`), command palette (`palette.webp`), and checks/DRC (`checks.webp`).
- **Live rule check:** Only 1 rule: *"The focus of your post should not be an Ad: Please do not post links blatantly selling electronic manufacturing services. Press releases are okay."*
- **Key rule for r/PCB:** Zero mention of AI/agents in the title. Lead with single-window convenience, built-in native autorouter (honest scope), and speed/memory. Keep AI to 2 to 3 friendly sentences emphasizing Kelvin works 100% standalone without any AI. Disclose AI-assisted porting plainly in one sentence. Post Day 2 once Day 1 shows no data-loss bugs.

### Title
```
I rewrote PCB design in Rust (fully compatible with KiCad 10 files): one GPU window instead of six, built-in autorouter, and 21x faster DRC on Jetson Thor
```

### Body
```
It is called **Kelvin**, and it is free and open source (GPL-3.0, same license as KiCad) for Windows, macOS (Apple Silicon), and Linux.

I built it by starting from KiCad 10's engine and file format and rebuilding the whole workflow in Rust to fix three everyday annoyances: juggling six separate windows across one screen (schematic, board, 3D, Gerber viewer, footprints, symbols), waiting half a minute on DRC or two minutes on zone refills for bigger layouts, and having to export DSN files to external Java tools just to autoroute a couple of nets.

Everything in Kelvin opens standard KiCad 10 projects straight off disk and saves normal KiCad files right back, keeping KiCad's rounding and file ordering (767 KiCad 10 corpus files round-trip byte-identical). Your KiCad settings folder stays untouched, so if you don't like it you open the board back in KiCad and you've already left.

What you get out of the box:
- **One GPU window (wgpu):** All six editors sit as tabs in one window, with split view (schematic beside board), alignment guides, live trace length/width/impedance while routing, non-blocking background zone fills, and a single command palette for every command and part.
- **Built-in native Rust autorouter (plus KiCad's push-and-shove router):** Runs in the background with live preview, per-net Keep/Discard, leaves existing tracks untouched by default, enforces clearance/width/via/length/skew/diff-pair rules, and reverts in one undo. Honest scope: it is aimed at small-to-medium 2-layer boards and selected nets (it does not plan dense multilayer BGA escapes yet, so stick to the ported interactive push-and-shove router for those).
- **Speed & memory:** On KiCad's demo boards (i9-13900K, Windows, `perf` build vs `kicad-cli` 10.0.8, median of 3 runs after warm-up), Kelvin finished faster on all 138 CLI and phase timings: **9.3x faster median** and **81% less peak RAM**. Jetson AGX Thor DRC dropped from **29.0 s to 1.39 s**, Gerber export from **11.6 s to 0.91 s**, VME-Wren DRC + zone refill from **2m 16s to 8.3 s**, and idle open-board RAM from **587 MB to 242 MB**.
- **Full suite & 11 importers:** DRC/ERC, zone fill, ngspice simulation (system `libngspice` on Linux), 3D viewer, visual board/schematic diffs, `kelvin pcb fab` bundles (JLCPCB, PCBWay, OSH Park), and importers for Altium, Eagle, EasyEDA, EasyEDA Pro, Allegro, PADS, LTspice, CADSTAR, Fabmaster, gEDA, and P-CAD.

It also supports optional AI assistance via Cmd+J or local MCP if you want to test an agent previewing undoable edits on copper. If you don't want AI anywhere near your hardware, you can completely ignore it and use Kelvin 100% standalone and offline without any AI whatsoever.

A few things to know upfront before opening a real board: it's an early beta maintained by one person, independent of and not endorsed by the KiCad project (KiCad's December fund drive is live right now at kicad.org/donate, and all credit for 30+ years of EDA engineering goes to their contributors; `NOTICE` and `KICAD-AUTHORS.txt` are in the repo). Most of the ~946k lines were written with parallel AI coding agents and checked mechanically against KiCad 10.0.8's files and `kicad-cli` outputs. Installers aren't code-signed yet (macOS needs one `xattr` line), so keep a backup or git branch of any board that matters.

Don't take my word for it: grab a copy of a KiCad 10 board, try to break Kelvin on it, and tell me which file, route, or check differs from KiCad.

Downloads: https://trykelvin.app
Source, full 138-job scoreboard & deviations list: https://github.com/hridaya423/kelvin
```

---

## 2. r/Altium (8.3K subs) -- SLEEPER HARDWARE GEM

- **Post type:** Image gallery (dense multi-layer board + 3D + schematic in Kelvin) or link + text
- **Live rule check:** No restrictive rules; live scan showed the #1 post of the month (`109↑`) was an open-source PCB tool for Altium/KiCad (`FYTA`) and #2 (`24↑ / 68 comments`) was engineers venting about Altium UX.
- **Timing:** Day 3.

### Title
```
Kelvin: a free open-source Rust PCB editor with a built-in Altium importer, one GPU window, and KiCad 10 file compatibility
```

### Body
```
If anyone here wants a fast local desktop editor for side projects, quick board reviews, or migrating designs without extra seat costs or cloud lock-in, I just put out the beta of **Kelvin** (GPL-3.0, Windows/macOS/Linux).

It is an independent Rust port of KiCad 10.0.8, so it saves standard KiCad 10 files on disk, and it ships with a built-in **Altium** importer (along with Allegro, PADS, Eagle, EasyEDA, EasyEDA Pro, CADSTAR, Fabmaster, gEDA, LTspice, and P-CAD).

If you're used to Altium's single-window workflow and always hated KiCad's multi-window pileup:
- Schematic, board, 3D, Gerber inspector, footprints, and symbols are tabs inside one wgpu window, with split view, alignment guides, and live trace length/width/impedance while routing.
- On KiCad's larger demo boards (i9-13900K, Windows), Kelvin finished faster than KiCad 10.0.8 on all 138 CLI and phase timings (9.3x faster median): Jetson AGX Thor DRC dropped from 29.0 s to 1.39 s, Gerber export from 11.6 s to 0.91 s, and VME-Wren DRC + zone refill from 2m 16s to 8.3 s.
- Includes a built-in native Rust autorouter (background preview, per-net Keep/Discard, one-click undo for 2-layer boards and selected nets, alongside KiCad's interactive push-and-shove router), item-by-item visual board/schematic diffs (`kelvin pcb diff`), `kelvin pcb fab` preflight bundles for JLCPCB/PCBWay/OSH Park, via stitching, panelizer, and interactive assembly BOM.

There is also optional AI assistance (Cmd+J / MCP) if you ever want an agent to preview undoable edits, or you can completely ignore it and run Kelvin 100% standalone and offline with zero AI.

It is an early beta maintained by one person (heavily written with AI coding agents checked byte-for-byte against KiCad 10.0.8), builds aren't code-signed yet, and it's obviously not trying to replace Altium's enterprise vault/MCAD stack. I'd really appreciate anyone throwing a real Altium project (on a copy!) at the importer and opening an issue on whatever translates weirdly.

Downloads: https://trykelvin.app
Source & benchmarks: https://github.com/hridaya423/kelvin
```

---

## 3. r/hwstartups (43.7K subs)

- **Post type:** Native video (Clip A) + body text
- **Live rule check:** No restrictive rules; real hardware demos and workflow threads top the sub (`229↑`, `170↑`).
- **Timing:** Day 4.

### Title
```
I built a free open-source Rust PCB editor that opens KiCad 10 files, imports Altium/EasyEDA, and runs DRC & Gerber CI checks ~9x faster
```

### Body
```
If you're on a small hardware team trying to keep EDA costs at zero without waiting forever on multi-layer checks, I just shipped the beta of **Kelvin** (GPL-3.0, free on Windows, macOS, and Linux).

It is an independent Rust port of KiCad 10.0.8 that opens and saves standard KiCad 10 projects as-is. Anyone on your team can edit a board in Kelvin, save, and hand the exact same `.kicad_pcb` straight back to a contractor or EE still running KiCad.

A few things small teams can actually use right away:
- **Fast CI & fab prep:** The `kelvin` CLI takes the same subcommands as `kicad-cli` (`pcb`, `sch`, `fp`, `sym`, `jobset`). On KiCad's demo boards (i9-13900K, Windows), median whole CLI jobs ran **9.3x faster** with **81% less peak RAM**. Jetson Thor DRC dropped from 29.0 s to 1.39 s, Gerber export from 11.6 s to 0.91 s, and IPC-2581 finished in 2.98 s where KiCad hit the 600 s timeout. `kelvin pcb fab` also spits out JLCPCB, PCBWay, and OSH Park bundles with a preflight sheet.
- **One GPU window, built-in autorouter & 11 importers:** Board, schematic, 3D, Gerber, footprint, and symbol sit as tabs in one wgpu window, with a built-in background Rust autorouter (live preview, per-net Keep/Discard, undo for 2-layer boards and selected nets alongside push-and-shove), visual diffs (`kelvin pcb diff`), and importers for Altium, Eagle, EasyEDA, EasyEDA Pro, Allegro, PADS, and LTspice.
- **Optional agent workflows (with human sign-off):** Hit Cmd+J (or run `kelvin mcp --attach`) so Claude Code, Codex, or Cursor can review designs or preview edits right on your live board with DRC impact and one-click undo (56.3% fewer tokens than KiCad across 8 blind tasks). Don't want AI anywhere near your boards? Ignore it completely and use Kelvin 100% standalone and offline.

Quick heads-up: it's an early beta maintained by one person, unsigned binaries right now, independent of KiCad, and most of the ~946k lines were written with parallel AI coding agents verified byte-for-byte against KiCad 10.0.8 (767 KiCad 10 corpus files round-trip identical). Keep your designs in git and test on a branch.

Downloads: https://trykelvin.app
Source & full scoreboard: https://github.com/hridaya423/kelvin

What's the most annoying bottleneck in your board review or release pipeline right now?
```

---

## 4. r/ECE (253K subs)

- **Post type:** Native video (Clip A) or gallery + body text
- **Flair:** `PROJECT`
- **Live rule check:** Rule 3: **NO Discord links!** Rule 4: No low-effort posts.
- **Timing:** Day 6.

### Title
```
I ported all of KiCad 10 to Rust (~946k lines) so schematic, board, 3D, and Gerber views live in one GPU window and DRC runs up to 21x faster
```

### Body
```
Sharing an open-source EDA project I built over the past month called **Kelvin** (GPL-3.0, free on Windows, macOS Apple Silicon, and Linux).

If you've laid out multi-layer boards in KiCad for labs, clubs, or work, you probably know two constant annoyances: six separate windows piling up on one screen, and waiting half a minute every time you run DRC or refill zones on a dense layout.

Kelvin opens and saves normal KiCad 10 projects straight off disk, keeping KiCad's rounding and file ordering so you can jump back to KiCad whenever you want (767 KiCad 10 corpus files round-trip byte-identical). All six editors sit as tabs inside one wgpu window, with split view, alignment guides, live trace length/width/impedance while routing, built-in ngspice simulation, and importers for 11 other formats (Altium, Eagle, EasyEDA, LTspice, etc.).

On KiCad's demo boards (i9-13900K, Windows), Kelvin beat KiCad 10.0.8 on all 138 CLI and phase timings I ran: 9.3x faster median, 81% less peak RAM, Jetson AGX Thor DRC down from 29.0 s to 1.39 s, ERC from 5.83 s to 0.32 s, and idle open-board RAM from 587 MB to 242 MB. It also adds a built-in background Rust autorouter (live preview, per-net Keep/Discard, undo for 2-layer boards and selected nets; push-and-shove stays for dense multilayer layouts). There's optional Cmd+J / MCP support if you experiment with Claude Code, Codex, or Cursor on boards, and if you want zero AI near your circuits you can completely ignore it and run Kelvin 100% standalone and offline.

Upfront notes: solo maintainer, early beta, independent of and not endorsed by KiCad, unsigned builds right now (macOS needs one `xattr` line), and most of the ~946k lines were written with parallel AI coding agents verified mechanically against KiCad 10.0.8 and `kicad-cli`. Always keep a git copy of any real board.

Downloads: https://trykelvin.app
Source & benchmarks: https://github.com/hridaya423/kelvin

If you lay out boards in KiCad or Altium, what is the one friction in your daily workflow you wish a faster editor fixed?
```

---

## 5. r/FPGA (100K subs)

- **Post type:** Image gallery (show `jetson-agx-thor-baseboard` and `kit-dev-coldfire-xilinx_5213` open in Kelvin + the speed chart!).
- **Live rule check:** Only 2 rules (memes Fridays only; no HFT/crypto).
- **Timing:** Day 7.

### Title
```
I ported KiCad 10 to Rust for dense multi-layer boards: Jetson Thor DRC dropped from 29.0 s to 1.39 s, VME-Wren DRC+zone refill from 2m 16s to 8.3 s, same KiCad files
```

### Body
```
High-pin-count FPGA carrier boards and dense multi-layer layouts are usually where open-source EDA starts to crawl during DRC, zone refills, and Gerber/IPC-2581 exports.

I built **Kelvin**, a free open-source (GPL-3.0) Rust port of KiCad 10.0.8 that opens and saves standard KiCad 10 files directly so you can switch back to KiCad anytime with zero conversion.

Numbers from our December 17 benchmark on KiCad's bigger multi-layer demo boards (i9-13900K, Windows, `perf` build vs `kicad-cli` 10.0.8, median of 3 runs after warm-up):
- **VME-Wren (DRC + zone refill):** 136.32 s → 8.34 s (peak RAM 2,662 MiB → 684 MiB)
- **Jetson AGX Thor baseboard (DRC):** 29.00 s → 1.39 s (peak RAM 2,493 MiB → 399 MiB)
- **Jetson AGX Thor (Gerber export):** 11.58 s → 0.91 s
- **Jetson AGX Thor (IPC-2581 export):** KiCad hit the 600 s timeout; Kelvin finished in 2.98 s
- **ColdFire + Xilinx 5213 kit (DRC):** 1.76 s → 0.11 s (zone fill 0.73 s → 0.31 s, our closest ratio across all 138 timed jobs)

In the app, all six editors (Board, Schematic, 3D, Gerber, Footprint, Symbol) live as tabs in one wgpu window with split view, live trace length/width/impedance while routing, non-blocking background zone fills, a built-in background Rust autorouter for simple 2-layer nets (stick to the ported push-and-shove router for dense BGA/high-speed escapes), and importers for 11 other formats (Altium, Allegro, PADS, Eagle, EasyEDA, etc.). There's also optional Cmd+J / MCP support if you experiment with AI agents on copper, or you can ignore it completely and run Kelvin 100% standalone and offline without any AI.

Quick notes before you open an FPGA carrier board in it: early beta, solo maintainer, independent of and not endorsed by KiCad, unsigned builds right now, and most of the ~946k lines were written with parallel AI coding agents verified mechanically against KiCad 10.0.8 (767 KiCad 10 corpus files round-trip byte-identical, plus `kicad-cli` diffs). Test on a git branch or copy.

Downloads (Win/Mac/Linux): https://trykelvin.app
Source & full 138-job scoreboard: https://github.com/hridaya423/kelvin

If anyone has a brutal 6 to 12 layer FPGA board they can try on a copy, I'd love to see what times you get and what breaks.
```

---

## 6. r/diypedals (108K subs) -- ONLY WITH AN ORIGINAL OR OPEN-LICENSED PEDAL BOARD!

- **CRITICAL LIVE RULE CHECK:** Rule 3 explicitly welcomes builder tools (*"tools made FOR builders, feel free to share those as much as you like"*). Rule 4 strictly forbids copyrighted pedal PCBs: **show ONLY an original or explicitly open-licensed DIY pedal KiCad board.**
- **Flair:** `Showcase`
- **Timing:** Day 10.

### Title
```
Built a free open-source Rust PCB editor (Kelvin) that opens KiCad 10, Eagle, and EasyEDA pedal boards in one fast window
```

### Body
```
Hey builders, I saw Rule 3 welcomes free tools made for DIY builders, so wanted to share **Kelvin**, a free open-source (GPL-3.0) PCB design app I built in Rust.

It opens and saves normal **KiCad 10** projects straight off disk without converting anything (so you can jump right back into KiCad anytime), and it also imports **Eagle**, **EasyEDA**, **EasyEDA Pro**, **LTspice**, and **Altium** files.

Instead of juggling six windows on a laptop, schematic, PCB layout, 3D board preview, Gerber viewer, footprints, and symbols are all tabs in one GPU window, with a split view so you can look at your schematic and pedal layout side by side. It includes a built-in background Rust autorouter (live preview, per-net Keep/Discard, one-click undo, great for 2-layer pedal boards alongside manual push-and-shove), bundles ngspice for simulation (uses system `libngspice` on Linux), runs DRC and Gerber exports way faster than stock KiCad on the demo boards I timed (9.3x faster median), and `kelvin pcb fab` exports ready-to-upload zips for JLCPCB, PCBWay, or OSH Park with a quick preflight check. It also has optional AI agent support if you want it, or you can ignore it completely and run Kelvin 100% standalone and offline with zero AI.

Quick heads-up: it's an early beta maintained by one person, independent of KiCad, unsigned installers right now, and heavily built with AI coding agents checked byte-for-byte against KiCad 10.0.8's files and outputs. Definitely test on a backup copy of any board you care about!

Downloads (Win/Mac/Linux): https://trykelvin.app
Source (GPL-3.0): https://github.com/hridaya423/kelvin

*(Attach screenshots of an original or open-licensed pedal PCB open in Kelvin's board + 3D + schematic views!)*
```

---

## 7. r/synthdiy (70K subs) -- ONLY WITH AN OPEN-LICENSED SYNTH MODULE BOARD!

- **Live rule check:** Submit text welcomes DIY-related tools builders can use, as long as you participate like a human being.
- **Post type:** Gallery showing an open-source Eurorack/synth KiCad project opened in Kelvin's split view + 3D view + ngspice sim.
- **Timing:** Day 10 or Week 2 (not the same day as `r/diypedals`).

### Title
```
I built a free open-source Rust PCB editor (Kelvin) that opens KiCad 10, Eagle, and EasyEDA synth module boards in one GPU window with built-in ngspice
```

### Body
```
Hey synth DIYers, sharing a free open-source (GPL-3.0) PCB editor I've been building in Rust called **Kelvin**.

It is an independent port of KiCad 10.0.8, so you can open any existing KiCad 10 synth module project as-is, edit it, and save normal KiCad files back so anyone else can still open them in KiCad. It also imports Eagle, EasyEDA, LTspice, and Altium files.

Schematic, PCB, 3D preview, Gerber viewer, footprints, and symbols sit as tabs in one GPU window, with a split view for cross-checking schematic and layout side by side, alignment guides for lining up jacks and pots, a built-in background Rust autorouter (live preview, per-net Keep/Discard, undo for 2-layer modules alongside push-and-shove), built-in ngspice simulation, and `kelvin pcb fab` to export JLCPCB/PCBWay/OSH Park bundles. On KiCad's demo boards it ran 9.3x faster at median CLI timings with 59% less idle open-board RAM. Optional AI assistance is there if you ever want it, or you can ignore it completely and use Kelvin 100% standalone and offline with zero AI.

Quick heads-up: early beta, solo maintainer, not affiliated with KiCad, unsigned builds right now, and most of the ~946k lines were written with AI coding agents verified byte-for-byte against KiCad 10.0.8. Test on a copy/git branch of your module!

Downloads (Win/Mac/Linux): https://trykelvin.app
Source: https://github.com/hridaya423/kelvin
```

---

## 8. r/ErgoMechKeyboards (104K subs) -- ONLY WITH AN OPEN-SOURCE KEYBOARD PCB!

- **Live rule check:** Keep it Ergo, No Spam, No Buy/Sell/Trade.
- **Post type:** Gallery showing an open-source MIT/CERN-OHL split keyboard KiCad PCB (for example Corne / Sweep / Lily58) opened in Kelvin's Board + 3D + Footprint views!
- **Timing:** Day 11.

### Title
```
Opened a split keyboard KiCad project in Kelvin, a free open-source Rust port of KiCad 10 that puts all 6 editors into one GPU window
```

### Body
```
Since half this sub lives in KiCad tweaking switch footprints, diode matrices, and reversible halves, thought folks here might want to try **Kelvin**, a free open-source (GPL-3.0) Rust port of KiCad 10.0.8 I built over the past month.

Here is [OPEN-SOURCE KEYBOARD NAME] opened straight from its normal KiCad files with zero conversion. Hit save and it writes normal KiCad 10 files right back so Ergogen pipelines, Git repos, and stock KiCad stay completely compatible.

Board, Schematic, 3D preview, Gerber viewer, Footprint editor, and Symbol editor all sit as tabs inside one GPU window (no more six-window pileup on a laptop), with alignment guides, a built-in background Rust autorouter (live preview, per-net Keep/Discard, undo for 2-layer switch matrices alongside push-and-shove), a command palette to jump straight to any switch footprint, a built-in panelizer and interactive assembly BOM, and `kelvin pcb fab` for JLCPCB/PCBWay/OSH Park packages. It also supports optional AI assistance if you want it, or you can completely ignore it and run Kelvin 100% standalone and offline without any AI.

Quick heads-up: early beta, solo maintainer, independent of KiCad, unsigned builds right now, and heavily built with AI coding agents verified byte-for-byte against KiCad 10.0.8 (767 corpus files round-trip identical). Definitely test on a copy or git branch!

Downloads (Win/Mac/Linux): https://trykelvin.app
Source: https://github.com/hridaya423/kelvin
```

---

## 9. r/embedded (298K subs) -- CAUTION / HOLD UNTIL COMMUNITY TRACTION

- **CRITICAL LIVE RULE CHECK:** Rule 2 requires a real microcontroller board (off-topic if no MCU!). Rule 4 bans commercial self-promo. Wait until Kelvin already has real organic buzz, and show a real MCU KiCad board (e.g., ColdFire / STM32 / ESP32).

### Title
```
Would you use a single-window Rust port of KiCad 10 for MCU boards if it kept 100% KiCad file compatibility? (GPL-3.0 beta, looking for real-board edge cases)
```

### Body
```
I've been building a free, non-commercial GPL-3.0 Rust port of KiCad 10.0.8 called **Kelvin** and wanted candid feedback from embedded engineers who lay out microcontroller boards.

The screenshot shows the ColdFire + Xilinx MCU demo board opened straight from its standard KiCad project files. The goal was putting all six editors (schematic, PCB, 3D, Gerber, footprint, symbol) as tabs in one wgpu window, adding a built-in background Rust autorouter for 2-layer boards and selected nets (alongside push-and-shove), speeding up checks and CLI CI exports (`kelvin` takes `kicad-cli` flags; across 138 timed jobs on KiCad's demo boards it was faster on all 138, 9.3x median speedup, Jetson Thor DRC 29.0 s → 1.39 s, ColdFire kit DRC 1.76 s → 0.11 s), and keeping zero format lock-in (767 KiCad 10 corpus files round-trip byte-identical, plus 11 format importers like Altium, Eagle, and EasyEDA). There's optional Cmd+J / MCP AI support if you ever want it, or you can ignore it completely and use Kelvin 100% standalone and offline with zero AI.

Full disclosure upfront: early beta, solo maintainer, independent of and not endorsed by KiCad, unsigned binaries right now, and most of the ~946k lines were written with parallel AI coding agents checked mechanically against KiCad 10.0.8 and `kicad-cli`. Always keep a git backup before testing on a real MCU layout.

Downloads: https://trykelvin.app
Source & benchmarks: https://github.com/hridaya423/kelvin

What is the first edge case you would check on one of your own STM32/ESP32/MCU boards before trusting a tool like this?
```

---

## Reminder: Hardware Subreddits You Must NOT Post To

- **r/KiCad:** Account `u/Puzzled-Stick9170` is confirmed banned there (`user_is_banned: true`), and Rule 2 bans promoting non-KiCad tools. Never post from any account (ban evasion risks sitewide suspension).
- **r/PrintedCircuitBoard:** Bans AI posts, show-and-tell, and all self-promotion (review requests only).
- **r/electronics:** Rule 3 bans product announcements, *"Applicable even if free"*.
- **r/ElectricalEngineering, r/AskElectronics, r/AskEngineers, r/engineering:** Strict bans on self-promotion / advertising / AI-generated work.
- **r/rfelectronics, r/electronic_circuits, r/vintagecomputing:** Explicit bans on AI posts/code.
- **r/diyelectronics:** Bans product boosting and video submissions.
