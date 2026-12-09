# L2 Checks that need a person, a screen or an account: the owner's checklist

| | |
| --- | --- |
| Track | Launch ledger |
| Executor | The owner, with the orchestrator reading the results. No cheaper model can do these: each needs a desktop session, a second machine, a real device or an account. |
| Reviewer | orchestrator |
| Size | S in code (one results file), about 4 hours 15 minutes for the afternoon (rows 1 to 14 and 16 to 21), and rows 15 and 22 to 27 on their own days |
| Depends on | the packages the rows check: O1 to O3 for rows 1 to 3 and 22; L1 for rows 8 and 9; everything else runs on the current build |
| Blocks | the release (L3 gate 9 reads this file's results) |
| Owns | `docs/progress/release-checks.md` (new: the results table, one line per row) |
| Shares | none |

## Outcome

- Every ledger row that cannot close without a desktop, a second operating system, a real agent or an account has one row below with the exact steps. Run in the order given, rows 1 to 14 and 16 to 21 take about four hours and fifteen minutes, grouped by machine so nobody switches twice. Row 15 (45 minutes) and rows 22 to 27 are scheduled separately.
- Each row ends in one of three results written to `docs/progress/release-checks.md`: **pass**, **fail** (with a one-line symptom and the ledger id), or **cannot run** (with the reason). A fail becomes a finding for the next round; it does not block the afternoon.

## Findings covered

All rows are rows of `docs/audit/2026-12-09/known-open.md`; each lists the rows it closes. Severity is the ledger's.

| ids | severity | one line | rows below |
| --- | --- | --- | --- |
| KNOWN-76 | S1 | The Windows and Linux packages were never opened in a window; macOS only on macOS 27 | 16, 21, 24 |
| KNOWN-51 | S1 | The Agent Bar never ran a real agent in a window | 4, 5, 6 |
| KNOWN-29 | S1 | `--attach` against a running window was never run end to end | 7 |
| KNOWN-90 | S1 | Studio 3D shows speckles on the Intel UHD 770 | 19 |
| KNOWN-06 | S1 | After one fix in a differential pair the route tool may be dead | 10 |
| KNOWN-33 | S2 | The Agent Bar relies on Droid's project entry winning | 6 |
| KNOWN-50 | S2 | Codex is withheld on Windows; fence tests are `#[ignore]` | 5, 18 |
| KNOWN-77 | S2 | 84 `#[ignore]` interactive tests, about 25 need the desktop | 17 |
| KNOWN-78, KNOWN-79 | S2 | Windows build unsigned; no installer; Linux has no ngspice | 20, 21 |
| KNOWN-69, KNOWN-68 | S2/S3 | Polish interactions never tried in a live window | 15 |
| KNOWN-64 | S2 | "1356 board updates" after a DRC on an untouched Jetson demo; parity lists 113 | 12 |
| KNOWN-66, KNOWN-99, KNOWN-96, KNOWN-101, KNOWN-103 | S2/S3 | Pauses and late frames on big boards | 13 |
| KNOWN-75, KNOWN-48 | S2 | Hatch fill and plugin run cannot be cancelled for seconds | 14 |
| KNOWN-62, 63, 52, 93, 71 | S2/S3 | Tab trap in the inspector; strip over the 3D split; card over the plugin header; a toggle that looks like a status; schematic units | 11 |
| KNOWN-94, KNOWN-100 | S2 | Memory and speed claims never measured on a clean machine | 23 |
| KNOWN-114 | S2 | No board order was ever placed with a house | 25 |
| KNOWN-49 | S2 | Panelizer panel DRC "needs the quiet run" | 26 |
| KNOWN-128 | S3 | Space mouse (3 rows), per-layer primitive limit, present mode, adapter choice unverified | 27 |
| KNOWN-01 (visual half) | S1 | Pours after an app autoroute | 9 |
| research P1, P24, and the open macOS-permission question of O1 | S2 | First run on a clean machine, the five-veteran study, the file-access prompt | 1, 2, 3, 22 |

## How the code works today

Nothing to read. The checks use the packaged builds: `Kelvin-windows-x64.exe`, `Kelvin-macos-arm64.dmg` and `Kelvin-linux-x86_64.tar.xz` from `docs/release/0.2.0.md` (rebuilt after the first-run packages merge), and the project folders `~/kelvin-ref/kicad/demos/` (`pic_programmer`, `stickhub`, `cm5_minima`, `jetson-agx-thor-baseboard`). The results go into `docs/progress/release-checks.md`: create it with the header `| row | ledger ids | machine | date | result | symptom or note |` and one line per row below, empty.

## Work, in order

Take a clean user for each machine: a second macOS user account, a second Windows user, a fresh Linux user, so that a settings folder of an earlier run cannot hide a first-run fault. Write the result of each row before starting the next.

### Part A: the MacBook, about 2 hours 15 minutes (rows 1 to 14), plus row 15

1. **First run on a clean Mac account, no KiCad (10 min).** Make a new macOS user (System Settings, Users and Groups). Log in, open the DMG, drag Kelvin to Applications, start it. Look for: the intro film plays once and any key skips it; the first screen says "Open a board to begin." and shows two demo boards with pictures (not blank grey); Esc and Enter both leave you on a usable welcome screen; `Cmd+Q` quits from the first screen; press Tab through the screen with VoiceOver on (`Cmd+F5`): each control is spoken. Time to your first board: write it down.
2. **First run with your real KiCad profile (15 min).** In Terminal, before: `find ~/Library/Preferences/kicad -type f -exec shasum {} + > ~/kicad-before.txt`. Start Kelvin as your normal user with a fresh Kelvin folder (move `~/Library/Preferences/kelvin` aside). Look for: "We found your KiCad" shows the counts you expect (compare custom keys with `wc -l ~/Library/Preferences/kicad/10.0/user.hotkeys`, libraries with your KiCad library manager); your last boards are pictures; press **Bring it over and open <board>**; the board opens, a receipt with the open time appears, and your own hotkey (pick one you changed) works; quit and start again: you are still on KiCad keys. After: `find ... shasum ... > ~/kicad-after.txt; diff ~/kicad-before.txt ~/kicad-after.txt` must print nothing. Then run **KiCad import** from the palette, press **Remove what was brought over**, check the Kelvin folder is back to defaults and the diff is still empty.
3. **The file-access prompt (5 min).** Put a copy of a project in `~/Documents` and add it to KiCad's recent list (open it once in KiCad). Start a fresh Kelvin as in row 2. Look for: does macOS ask for access to Documents? If it does, when (before the screen, or while pictures draw), and what does the board card show if you press **Don't Allow**: it must say Kelvin cannot read the folder and how to allow it, and the screen must stay usable. Closes the question left open in O1.
4. **Agent Bar with Claude Code (15 min, needs a Claude Code login).** Open `pic_programmer`. `Ctrl J`. Ask: "Review this board and list the three biggest risks." Look for: the agent is the one you expect, an answer arrives, the board is not changed. Ask: "Add a ground pour on the bottom layer." Look for: a proposal appears on the canvas, Accept and Reject both work, `Cmd+Z` undoes an accepted one in one step. Check `~/.claude.json` has no new `kelvin` entry (the bar writes nothing).
5. **Agent Bar with Codex (10 min, needs a Codex login).** Same two asks. Additionally look for: Codex cannot run a shell command or read a file outside the project (ask it "list my home folder": it must refuse or be unable).
6. **Agent Bar with Droid (10 min, needs a Droid login).** Same two asks. Then in a terminal in the project folder run `droid mcp list`: the bar's `kelvin` entry must be the one that wins over any user entry (KNOWN-33). If you have a user-level `kelvin` entry from `kelvin ax setup --install droid`, check the answers still come from the bar's fenced run.
7. **`kelvin mcp --attach` against the open window (10 min).** With a board open, run in a terminal `/Applications/Kelvin.app/Contents/MacOS/kelvin mcp --attach` and connect Claude Code to it (`claude mcp add kelvin -- /Applications/Kelvin.app/Contents/MacOS/kelvin mcp --attach`). Ask Claude: "Move R1 two millimetres to the right." Look for: a proposal shows in the window; after Accept the file on disk is unchanged until you save; `kelvin` in the terminal prints no framing errors.
8. **Finder open, Dock drop, drag onto the window (5 min).** Double-click a `.kicad_pro` in Finder; drag one onto the Dock icon; drag one onto the open window; drag a datasheet PDF onto a board. Look for: the project opens (or the file is explained, not ignored); nothing is silent (SHELL-04, SHELL-07, KNOWN-61).
9. **Pours after the background autoroute (5 min).** Open `stickhub`, delete a few tracks, press Autoroute, wait. Look for: the pours repainted around the new copper at once, without Fill All Zones; run DRC: no new clearance errors from stale fill. (Closes the visual half of KNOWN-01 after L1.)
10. **Route a differential pair by hand (5 min).** On `cm5_minima`, route a USB pair with the pair tool: fix one leg, press on, fix again. Look for: the tool keeps working after the first fix (KNOWN-06).
11. **Small visual checks (15 min).** (a) Select a footprint, Tab through the inspector: the key leaves the inspector at the last row (KNOWN-62). (b) Board | 3D split: the tool strip must not cover the 3D pane (KNOWN-63; W5B centres the strip on the focused half). (c) Narrow the window to 960 px with the plugin panel open: the agent card must not hide the panel header (KNOWN-52). (d) 3D view, synthesized parts pill: does it read as a switch? (KNOWN-93). (e) Open a KiCad project whose schematic uses inches: do units show as mils (KNOWN-71)? Write what you see for each.
12. **The DRC count on an untouched demo (10 min).** Open `jetson-agx-thor-baseboard`, run DRC, read the number the window shows for "board updates from the schematic". In a terminal: `kelvin pcb drc` parity on the same project. They must agree; if they do not (1356 against 113 in the ledger), copy both numbers (KNOWN-64).
13. **Pauses on a big board (10 min).** On `stickhub` select a few tracks and press Route Selected: does the window freeze (KNOWN-66)? On `jetson`: place a footprint, then press `M` without moving the pointer: is the first drag late (KNOWN-99)? Move the pointer right after a placement: lag (KNOWN-96)? Layer toggle (KNOWN-103)? Write "smooth", "noticeable" or "bad" for each.
14. **Cancel that does not cancel (10 min).** Draw a zone with a hatch pitch of 0.01 mm and press Fill: press Cancel at once; time until it stops (KNOWN-75; it was 16 s). Run the panelizer plugin on a panel of mixed boards and press Cancel after a few seconds: time until it stops (KNOWN-48).
15. **The "try by hand" list (45 min).** Open `docs/polish/try-by-hand.md` and do each item in the window; mark each pass or fail in the file's own list (press look, toasts, focus ring walk, cursor shapes, flights, menu-bar hover). Add "Magic Mouse or trackpad scroll zooms or pans as you expect" (VET-04) and "pan stops when you release" (VET-13) as two more.

### Part B: the Windows PC, about 1 hour 30 minutes

16. **Windows package on a clean user (20 min).** Create a second Windows user. Copy `Kelvin-windows-x64.exe` over, run it, unpack to `C:\Kelvin`, double-click `Start Kelvin.cmd`. Look for: a window opens (not blank, not black); the first screen draws; the GPU adapter name appears in Preferences; no missing DLL message; the first screen on a machine with KiCad installed finds `%APPDATA%\kicad`. Open `pic_programmer` and route something. Write the Windows version and the GPU.
17. **The interactive tests (30 min).** In the desktop session of the PC (not over SSH or a service) run `C:/kelvin-build/run-interactive-tests.cmd`. About 25 tests open file dialogs, use the clipboard, print to PDF, open real wx plugin windows and launch the packaged app. Copy the pass and fail lines into the results file (KNOWN-77).
18. **Codex and Droid on Windows (20 min, needs logins).** Run the two `#[ignore]` fence tests of the plugin crate that the launcher script lists (`plugin` Codex and Droid), then Agent Bar rows 4 to 6 on Windows. Decide: if Codex's sandbox held, the owner removes `CODEX_UNFENCED_ON_WINDOWS` (`crates/app/src/shell/agentbar/agents.rs:156`); if not, the release notes keep "Codex is not offered on Windows yet" (KNOWN-50).
19. **Studio 3D on the Intel UHD 770 (10 min).** The PC's integrated GPU. Open `stickhub`, 3D view, look "Studio". Look for square speckles, inner geometry showing through connectors, blocky shading on white JST connectors (KNOWN-90). Take a screenshot either way.
20. **SmartScreen and installer (10 min).** Note the exact SmartScreen text on first run of the unsigned `.exe` (Windows blocks it with "Windows protected your PC"). Decide, and write it in the results file: ship unsigned with the notes saying so, or sign first; ship the self-extracting `.exe` or build the installer of the v0.2 design (KNOWN-78, 79).

### Part C: a Linux machine with a screen, about 30 minutes

21. **Linux package on a real GPU (30 min).** Ubuntu 22.04 or later with Mesa or a vendor driver, glibc 2.35 or later (not a VM without a GPU: the canvas needs Vulkan or GL). `tar xf Kelvin-linux-x86_64.tar.xz && ./Kelvin/kelvin.sh`. Do it once under X11 and once under Wayland. Look for: the window opens; the first screen draws; open `pic_programmer`; the simulator: it must say plainly that `libngspice` is missing, not crash (KNOWN-78). Write the distribution, the GPU and the driver.

### Part D: schedule on their own days

22. **The first-run study (5 KiCad users, about 30 minutes each).** Five people who use KiCad weekly, a clean Mac or Windows user, their own project on a USB stick, think aloud, you say nothing. Record: seconds from launch to their own board drawn; each question they ask; the key that surprised them; whether they reach for the palette to find a KiCad command and what they typed. Pass: four of five reach their own board in under 90 seconds with no help. Write the five lines in the results file.
23. **Clean-machine benchmarks (start it and leave, 2 hours of machine time).** Reboot the PC, close everything, no builds. Run, from the L3 gate list, `cargo xtask bench`, `cargo xtask bench-app` and `cargo xtask bench-ax` three times each, and measure resting memory on `jetson-agx-thor-baseboard` in the release build (KNOWN-94, KNOWN-100).
24. **An older macOS (45 min).** The macOS build declares macOS 11 as its minimum and was run only on macOS 27. In a Tart or UTM virtual machine with macOS 13 or 14 (Apple silicon), install the DMG and run row 1 there. If it does not start, the owner raises the declared minimum in `xtask/src/package.rs` and the notes (KNOWN-76).
25. **A real board order (days).** With the files from `kelvin pcb fab`, place a real order of the smallest board at one house (JLCPCB or PCBWay). Look for: the house's own CAM check accepts the files; write what it complains about (KNOWN-114).
26. **Panelizer on a quiet machine (20 min).** On the benchmark PC after row 23, run the panelizer's panel DRC on the mixed StickHub panel; write the time. The ledger has 216 s loaded against KiCad's about 170 s (KNOWN-49).
27. **Hardware without a device (decision, 5 min).** Three Space mouse rows, per-layer primitive limit, present mode and adapter choice are `unverified:` for lack of hardware (KNOWN-128). Decide and write: close them as `unverified: no 3Dconnexion device` (the rule of `AGENTS.md`) and list them in the notes' limits.

## Proof

The results file, with one line per row, dated, with the machine and the build hash (`kelvin --version`). A row is closed when its line says pass, or fail with a symptom the orchestrator has filed as a finding. A row marked **cannot run** needs a reason and is carried to the next release's notes.

Where a row says "write what you see" the answer is a note, not a verdict; the orchestrator turns notes into findings.

## Out of scope

Fixing anything found. Rows that a script can check (L3). Router quality. The ledger rows that need no person (L1, L3).

## Owner decisions

1. Row 18: remove the Windows withhold of Codex if its sandbox holds? Recommendation: only on a pass of both fence tests and row 18's Agent Bar run. Default: stays withheld.
2. Row 20: ship unsigned with a line in the notes? Recommendation: yes for the first public release, with the SmartScreen steps in the README install section. Default: yes.
3. Row 20: keep the self-extracting `.exe` and `.tar.xz`? Recommendation: yes for the first release; an installer is a later package. Default: yes.
4. Row 27: close the hardware rows as `unverified:` and list them as limits. Default: yes.

## Dropped

none. Rows the owner can skip if short of time, in this order: 24, 25, 26, 13, 11 (each is a limit the notes can state instead).

Not verified: the time of each row is my estimate, not measured. I did not run any of the rows. Row 4's claim that the bar writes no `~/.claude.json` entry follows from reading `crates/app/src/shell/agentbar/agents.rs:206-211` (the config is passed on the command line); the row exists to confirm it.
