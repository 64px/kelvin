# EEVblog thread: PCB / EDA / CAD board

Where: https://www.eevblog.com/forum/eda/ (new topic). Post only here, not in the KiCad or AI boards.

Attach, in this order:
1. `rpcb/01-board.png` (board editor, whole window)
2. `rpcb/02-cross-probe.png` (schematic and board split, U3 cross-probed)
3. `rpcb/05-length-tuning.png` (live length tuning)

The body is SMF BBCode, ready to paste into the forum editor.

## Subject

```
Kelvin (beta): free GPL-3 Rust port of KiCad 10. Same files, one window, built-in autorouter
```

## Body

```
Hi all,

I've spent the last month building [b]Kelvin[/b], a free, open source (GPL-3.0-or-later) PCB design suite in Rust. It's an independent port of KiCad 10.0.8: KiCad's file format and behaviour on the outside, a new engine, renderer and UI underneath. Not affiliated with or endorsed by the KiCad project.

The short version: [b]it opens your existing KiCad 10 project straight off disk and saves normal KiCad files back.[/b] No import or export step. 767 files from KiCad's own test corpus re-save byte-identical, so you can move between Kelvin and KiCad on the same board whenever you like.

[b]Why I built it[/b]
[list]
[*]Six separate windows for schematic, board, 3D, Gerber, footprints and symbols.
[*]Waiting on DRC and zone refills on larger boards.
[*]Exporting DSN to an external Java tool just to autoroute a few nets.
[/list]

[b]Speed[/b]
Same machine (i9-13900K, Windows), kicad-cli 10.0.8 vs Kelvin, KiCad's own demo boards, median of 3 runs after warm-up:

[table]
[tr][td][b]Job[/b][/td][td][b]KiCad 10.0.8[/b][/td][td][b]Kelvin[/b][/td][/tr]
[tr][td]Jetson AGX Thor DRC[/td][td]29.0 s[/td][td]1.39 s[/td][/tr]
[tr][td]VME-Wren DRC + zone refill[/td][td]136.3 s[/td][td]8.34 s[/td][/tr]
[tr][td]Jetson board load[/td][td]5.36 s[/td][td]0.37 s[/td][/tr]
[tr][td]Jetson Gerber export[/td][td]11.6 s[/td][td]0.91 s[/td][/tr]
[tr][td]Jetson ERC[/td][td]5.83 s[/td][td]0.32 s[/td][/tr]
[tr][td]Jetson IPC-2581 export[/td][td]timed out at 600 s[/td][td]2.98 s[/td][/tr]
[tr][td]RAM, Jetson board open[/td][td]587 MB[/td][td]242 MB[/td][/tr]
[/table]

Faster on 138 of 138 comparable timings, median whole job 9.3x faster with 81% less peak RAM. The closest race is the ColdFire zone fill, still 2.3x. These are command-line and phase timings, not the interactive DRC panel. The full table and the exact commands are in docs/speed/scoreboard.md, and I'd welcome anyone running them on their own boards.

[b]Built-in autorouter[/b]
[list]
[*]Route the whole board, a selection or chosen nets. It runs in the background while you keep working.
[*]Differential pairs go first, then nets with length rules. It adds KiCad's length-tuning patterns and checks clearance, length and skew before showing a result.
[*]You review a preview, keep the nets you want, and one undo removes the lot. Discard leaves the board untouched.
[*]Scope: aimed at small and medium two-layer boards. It doesn't plan BGA or QFN escapes, and it only uses through vias. The ported interactive push-and-shove router is there for everything else.
[/list]

[b]Working in it[/b] (screenshots attached)
[list]
[*]Board, schematic and 3D are tabs in one window. Split it and selection cross-probes both ways.
[*]Ctrl+K / Cmd+K finds any command by name, with its shortcut.
[*]Checks sit on the right; click a violation and it zooms to it.
[*]Interactive length and skew tuning shows the length against its target on the track while you drag.
[*]Importers for Altium, Allegro, CADSTAR, Eagle, EasyEDA, EasyEDA Pro, Fabmaster, gEDA, LTspice, PADS and P-CAD.
[*]Fab bundles for JLCPCB, PCBWay and OSH Park, ngspice simulation, and visual board and schematic diffs.
[/list]

[b]Things to know before you try it[/b]
[list]
[*]Early beta from one person. Keep a copy or a git branch of any real design, and re-check DRC in KiCad before anything goes to fab.
[*]Most of the code was written with AI coding agents. Nothing was accepted on the agents' word: KiCad 10.0.8 is the reference, and Gerber, drill, DRC and ERC output is diffed against kicad-cli. That catches engine and file-format regressions well. It doesn't yet cover every interactive edge case or boards unlike the corpus.
[*]Builds for Windows x64, macOS Apple silicon and Linux x86_64 (glibc 2.35+, needs system libngspice for simulation). Windows and Linux builds are unsigned. 3D models are left out to keep the download small.
[*]Kelvin works fully offline. There's an optional MCP server for AI agents, but nothing needs it.
[/list]

All credit for 30+ years of EDA work goes to KiCad's developers. NOTICE and KICAD-AUTHORS.txt are in the repo, and every ported file names the KiCad source it came from. KiCad's end-of-year fund drive is on now: https://www.kicad.org/donate/

Download: https://trykelvin.app
Source, benchmarks and the deviations list: https://github.com/hridaya423/kelvin

If you have a messy KiCad 10 board, I'd really appreciate you opening a copy in Kelvin and telling me anywhere it differs from KiCad. That's the most useful bug report there is right now.
```
