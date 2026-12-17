# Kelvin Launch Copy (Final)

Written for release `0.2.0` (`https://trykelvin.app`, `https://github.com/hridaya423/kelvin`). Site headline: `"PCB design, reimagined."` Posts open on a thing a reader can see or check rather than leaning on the headline.

Every measured number is written as a bracketed slot with its last recorded value beside it so all numbers can be replaced in one pass after the clean-machine re-measurements. Owner-supplied facts are written as `[OWNER: ...]` slots. Never publish a post until every slot inside it is filled and verified against the `0.2.0` release build.

---

## 1. NUMBERS and SLOTS

| Slot | Meaning | Last measured value | Source |
|---|---|---|---|
| `[DRC_KELVIN: 1.83 s]` | Command-line DRC wall time in Kelvin on Jetson AGX Thor baseboard | `1.83 s` | `docs/speed/scoreboard.md` (2026-11-30, `perf` build, i9-13900K, Windows, 1 run after warm-up) |
| `[DRC_KICAD: 48.8 s]` | Command-line DRC wall time in `kicad-cli` 10.0.8 on Jetson AGX Thor baseboard | `48.8 s` | `docs/speed/scoreboard.md` (same run) |
| `[DRC_REFILL_KELVIN: 8.07 s]` | Command-line DRC with zone refill in Kelvin on Jetson AGX Thor baseboard | `8.07 s` | `docs/speed/scoreboard.md` (same run) |
| `[DRC_REFILL_KICAD: 90.8 s]` | Command-line DRC with zone refill in `kicad-cli` 10.0.8 on Jetson AGX Thor baseboard | `90.8 s` | `docs/speed/scoreboard.md` (same run; `90.78 s` raw) |
| `[GERBER_KELVIN: 1.20 s]` | Command-line Gerber export in Kelvin on Jetson AGX Thor baseboard | `1.20 s` | `site/src/content/copy.json` / `README.md` |
| `[GERBER_KICAD: 14.3 s]` | Command-line Gerber export in `kicad-cli` 10.0.8 on Jetson AGX Thor baseboard | `14.3 s` | `site/src/content/copy.json` / `README.md` |
| `[MEM_SCH_KELVIN: 101 MB]` | Peak memory opening Jetson AGX Thor schematic in Kelvin CLI | `101 MB` | `docs/speed/scoreboard.md` (same run) |
| `[MEM_SCH_KICAD: 1,019 MB]` | Peak memory opening Jetson AGX Thor schematic in `kicad-cli` 10.0.8 | `1,019 MB` | `docs/speed/scoreboard.md` (same run) |
| `[JOBS_COUNT: 138]` | Total measured command-line jobs on KiCad demo boards | `138` | `docs/speed/scoreboard.md` / `README.md` |
| `[MEDIAN_SPEEDUP: 7x]` | Median command-line job speedup across measured jobs | `7x` (`0.135` of KiCad's time) | `README.md` / `site/src/content/copy.json` |
| `[SLOWEST_RATIO: 0.59]` | Slowest measured ratio (`Kelvin / KiCad`, phase board-load on `pic_programmer`) | `0.59` (`0.04 s` vs `0.07 s`) | `docs/speed/scoreboard.md` / `README.md` |
| `[FRAME_CPU_MEDIAN: 2.8 ms]` | Median CPU frame time for pan/zoom replay on wgpu canvas (GPU time unmeasured) | `2.8 ms` (Mac mini M4, 2880x1800) | `README.md` / `site/src/content/copy.json` |
| `[LOC_RUST: ~855,000]` | Approximate lines of Rust in the port | `~855,000` | `site/src/content/copy.json` / `reach.md` |
| `[ROUNDTRIP: n identical of m]` | Corpus files KiCad 10 wrote that re-save byte-identical on the release commit | `767 identical, 349 legacy, 3 malformed` | `docs/progress/v02-orchestrator.md` (2026-12-08 11:06, cited in `docs/launch/outreach.md`) |
| `[GUI_TIMER_KELVIN: TBD]` | On-screen GUI elapsed time in split-screen video (Kelvin side) | Not measured yet | Must be measured on screen for Asset A2 (`outreach.md` A2) |
| `[GUI_TIMER_KICAD: TBD]` | On-screen GUI elapsed time in split-screen video (KiCad side) | Not measured yet | Must be measured on screen for Asset A2 (`outreach.md` A2) |
| `[BENCH_ENV: Intel Core i9-13900K, Windows, N runs on clean machine]` | Clean-machine benchmark hardware, OS, and run count | `i9-13900K, Windows, 1 run after warm-up` (re-measuring) | `docs/speed/scoreboard.md` / `outreach.md` blocker 4 |
| `[OWNER: which agents and models]` | Exact AI coding agents and models used to build Kelvin | Owner fills | Required wherever AI workflow is disclosed |
| `[OWNER: one failure the gate caught]` | One real bug the byte-identical or `kicad-cli` oracle gate caught | Owner fills | Needed for r/ClaudeAI, r/ClaudeCode, HN, Hackaday |
| `[OWNER: how the repo credits KiCad]` | Exact attribution/credit mechanism the owner decides to ship in the repo | Owner fills | Owner has not yet decided how KiCad attribution is packaged in the repo |
| `[OWNER: your name]` | Maintainer name for tips, emails, and forum sign-offs | Owner fills | Creator, press, and newsletter notes |
| `[OWNER: contact email]` | Maintainer reply address | Owner fills | Press fact sheet |
| `[OWNER: one personal reason you started this]` | Concrete story of the board or moment that made the owner start Kelvin | Owner fills | LinkedIn, HN kit, r/PCB, EEVblog |
| `[OWNER: bug report and fix]` | One real bug a Day 1 user reported, how it broke, and the fix shipped | Owner fills | X Day 2 follow-up #1 |
| `[OWNER: agent edit shown in clip]` | Exact repeatable board edit shown in Video A3 (`kelvin mcp --attach`) | Owner fills | X Day 2 follow-up #2, Video A3 script, r/mcp kit |
| `[OWNER: Claude workflow lesson]` | One concrete workflow lesson from directing parallel agents on a large codebase | Owner fills | r/ClaudeAI, r/ClaudeCode write-up |
| `[OWNER: micro board name]` | Specific microcontroller KiCad 10 board opened and screenshot for r/embedded | Owner fills | r/embedded (rule: must include a micro) |
| `[OWNER: pedal or synth board]` | Specific original or open-licensed pedal/synth board opened in Kelvin | Owner fills | r/diypedals, r/synthdiy (no copyrighted layouts) |
| `[OWNER: Linux distro tested]` | Linux distro and glibc version tested on the release tarball | Owner fills | r/linux, 9to5Linux, OMG! Ubuntu |
| `[OWNER: GitHub star count]` | Current GitHub star count (must be 100+ before posting to r/macapps) | Owner fills | r/macapps Trust rule |
| `[OWNER: tested plugins]` | KiCad plugins actually tested in Kelvin's Plugin and Content Manager | Owner fills | HN and KiCad forum kits |
| `[OWNER: upstream bugs filed, if any]` | Any bugs found in KiCad during porting and reported upstream (or "none yet") | Owner fills | KiCad forum and HN kits |
| `[OWNER: paid tier decision]` | Plain statement on whether any paid tier is planned or if it stays free + GitHub Sponsors | Owner fills | HN and KiCad forum kits |
| `[OWNER: offline check]` | Confirm release binary runs 100% offline with zero network calls before stating so | Owner fills | EEVblog draft |
| `[OWNER: Codex or Cursor test note]` | Confirm whether Codex or Cursor was used in building or tested with `kelvin mcp` | Owner fills | r/codex, Cursor forum (post only if true) |
| `[OWNER: media link]` | Direct link to Asset A2 (split-screen video), A3 (agent clip), A4 (GIF), or A5 (screenshot) | Owner fills | Hackaday, press, newsletters, creator notes |

---

## 2. Paste-ready posts

### 2.1 X Launch Thread (5 posts, built around split-screen video A2)

- **Venue:** X
- **Format:** Native split-screen video (Asset A2, 20 to 40 s) attached to Post 1; 4 reply posts (5 posts total). No link in Post 1. `#KiCad` and `#PCB` only in Post 5 if desired, or omitted. Tag nobody.
- **Length limit:** Post 1 under 200 characters; each post under 280 characters.
- **Rule that governs it:** Platform rules only. Sell what a designer can do and feel more than the brand name. No claim a viewer cannot see in the video. Independent, beta, free disclosed in the last post.

**Three openings for Post 1:**
1. *Opening A:* `Your KiCad 10 board opens without converting a file. DRC finishes in [GUI_TIMER_KELVIN: TBD] instead of [GUI_TIMER_KICAD: TBD]. You save, and KiCad opens it back as if you never left.`
2. *Opening B:* `Wait [GUI_TIMER_KICAD: TBD] for a design rule check and you forget which trace you were routing. Watch the right side finish the same board in [GUI_TIMER_KELVIN: TBD] and save a normal KiCad file.`
3. *Opening C:* `Same KiCad 10 board on both sides. Same design rule check. Right side finishes in [GUI_TIMER_KELVIN: TBD], saves to disk, and KiCad opens the file straight back.`

**Pick:** Opening B.
**Why it beat the others:** It names the exact physical interruption every board designer recognizes before pointing the eye to the split-screen timer on the right.

**Post 1** (with native video A2; ~182 chars with 4-char times)
Wait [GUI_TIMER_KICAD: TBD] for a design rule check and you forget which trace you were routing. Watch the right side finish the same board in [GUI_TIMER_KELVIN: TBD] and save a normal KiCad file.

**Post 2** (~258 chars)
Board, Schematic, Gerber, 3D, Footprint and Symbol live in one window on a GPU canvas. Hit one shortcut to jump to any command or any part on the board. On command-line jobs across KiCad's demo boards, DRC on the Jetson AGX Thor drops from [DRC_KICAD: 48.8 s] to [DRC_KELVIN: 1.83 s].

**Post 3** (~251 chars)
Nothing in your project migrates. It opens KiCad 10 files as they sit on disk and writes KiCad's format back, with KiCad's rounding and order. Move back to KiCad whenever you want. Existing kicad-cli scripts work too; the CLI takes the same arguments.

**Post 4** (~249 chars)
If you use Claude Code, Codex or Cursor, run `kelvin mcp --attach` to put the agent on the board open in front of you. Four default tools (`open`, `do`, `render`, `search`). Every edit arrives as a proposal you accept or reject, and undo reverts it.

**Post 5** (~265 chars)
It is called Kelvin: an independent Rust port of KiCad 10.0.8 (not affiliated with or endorsed by the KiCad project). Free, GPL-3.0-or-later, early beta, one maintainer. Keep a copy of any board that matters.

https://trykelvin.app
https://github.com/hridaya423/kelvin

---

### 2.2 X Single-Post Version

- **Venue:** X
- **Format:** Single post with native video A2.
- **Length limit:** Under 280 characters.
- **Rule that governs it:** Platform rules. Sell what the designer can do and feel. Honest beta, free, independent.

**Three openings:**
1. *Opening A:* `Open a KiCad 10 board, run DRC without losing your place, save, and hand the file straight back to KiCad.`
2. *Opening B:* `On the Jetson AGX Thor baseboard, command-line DRC drops from [DRC_KICAD: 48.8 s] in kicad-cli 10.0.8 to [DRC_KELVIN: 1.83 s], with the exact same KiCad 10 file format.`
3. *Opening C:* `One window for Board, Schematic, Gerber, 3D, Footprint and Symbol, on your existing KiCad 10 files, with zero conversion.`

**Pick:** Opening A.
**Why it beat the others:** It puts the user's hands on the work immediately and promises zero lock-in in one plain breath.

**Post** (~269 chars)
Open a KiCad 10 board, run DRC without losing your place, save, and hand the file straight back to KiCad.

One GPU window, [DRC_KICAD: 48.8 s] to [DRC_KELVIN: 1.83 s] on Jetson Thor CLI DRC, built-in MCP. Free GPL-3.0 beta in Rust (independent of KiCad): https://trykelvin.app

---

### 2.3 X Day 2 Follow-up #1 (User found a bug and it was fixed)

- **Venue:** X
- **Format:** Single post with a cropped screenshot of the diff or fixed board.
- **Length limit:** Under 280 characters.
- **Rule that governs it:** Real material only (no invented bug). Keep it plain and fast.

**Three openings:**
1. *Opening A:* `Someone opened their real board yesterday and broke it in five minutes.`
2. *Opening B:* `First bug from a real board in the wild: [OWNER: bug report and fix].`
3. *Opening C:* `Day 2 rule for an early beta: fix the file-compatibility bugs before anything else.`

**Pick:** Opening A.
**Why it beat the others:** People stop scrolling for an honest failure from a real user far faster than for a changelog header.

**Post** (~230 chars depending on slot)
Someone opened their real board yesterday and broke it in five minutes.

[OWNER: bug report and fix]

New build is up. This is why early beta exists: throw your weirdest KiCad 10 board at it and file whatever disagrees with KiCad. https://github.com/hridaya423/kelvin

---

### 2.4 X Day 2 Follow-up #2 (Live agent clip, Asset A3)

- **Venue:** X
- **Format:** Single post with native video A3 (20 to 40 s, `kelvin mcp --attach` proposal + accept + undo).
- **Length limit:** Under 280 characters.
- **Rule that governs it:** Show only an edit repeated reliably; no bad routing; no tool count boast; make the human-in-the-loop undo visible.

**Three openings:**
1. *Opening A:* `An AI agent should never silently edit copper behind your back.`
2. *Opening B:* `Watch Claude Code propose an edit on an open KiCad 10 board, watch me accept it, then watch Ctrl+Z take it straight back.`
3. *Opening C:* `Here is what `kelvin mcp --attach` looks like on a real open board: propose, run DRC, accept, undo.`

**Pick:** Opening B.
**Why it beat the others:** Every verb maps to an action on screen in the video, which stops skepticism before it starts.

**Post** (~256 chars)
Watch Claude Code propose an edit on an open KiCad 10 board, watch me accept it, then watch Ctrl+Z take it straight back.

`kelvin mcp --attach` exposes four tools (`open`, `do`, `render`, `search`) and runs DRC after each edit.

Free GPL-3.0 beta: https://trykelvin.app

---

### 2.5 LinkedIn Post

- **Venue:** LinkedIn
- **Format:** Story first, native video A2 attached. Link goes in the first comment, not the post body.
- **Length limit:** 120 to 180 words.
- **Rule that governs it:** Platform rules. Sell what a designer and small team can do and feel rather than the brand name. No "excited to share", no hype, no corporate clichés.

**Three openings:**
1. *Opening A:* `Every hardware engineer knows the moment you hit Design Rule Check on a dense board and reach for your phone because the tool is going to sit there for a minute.`
2. *Opening B:* `[OWNER: one personal reason you started this]`
3. *Opening C:* `Nobody switches a working hardware team to a new PCB format on faith. Your libraries, fab scripts, and active boards stay where they are.`

**Pick:** Opening A.
**Why it beat the others:** It puts the reader back in their own chair in one sentence before the personal story and the file-compatibility fact arrive.

**Post** (~145 words excluding owner slot)
Every hardware engineer knows the moment you hit Design Rule Check on a dense board and reach for your phone because the tool is going to sit there for a minute.

[OWNER: one personal reason you started this]

In the video below, the same KiCad 10 board opens without converting a file. One GPU window holds Board, Schematic, Gerber, 3D, Footprint and Symbol, and saving writes standard KiCad 10 files back to disk. Any teammate can open that board in KiCad tomorrow as if nothing happened.

On KiCad's Jetson AGX Thor baseboard, command-line DRC drops from [DRC_KICAD: 48.8 s] to [DRC_KELVIN: 1.83 s], and Gerber export drops from [GERBER_KICAD: 14.3 s] to [GERBER_KELVIN: 1.20 s]. Existing `kicad-cli` scripts keep working, and `kelvin mcp --attach` lets an agent propose undoable edits on the open board.

The software is Kelvin: free (GPL-3.0-or-later), independent Rust port of KiCad 10.0.8, early beta, one maintainer, not endorsed by KiCad. Keep a copy of any board that matters. Links in the first comment.

**First comment (post right after publishing):**
Site: https://trykelvin.app
Source and 0.2.0 builds (Windows x64, Apple silicon macOS, Linux x86_64): https://github.com/hridaya423/kelvin
Note: Windows and macOS builds are not yet signed or notarized; install steps are in the README.

---

### 2.6 r/ClaudeAI ("Built with Claude" flair)

- **Venue:** r/ClaudeAI
- **Format:** Flair `Built with Claude`. Native video (Asset A3) or screenshot gallery with body text.
- **Length limit:** 200 to 350 words.
- **Rule that governs it:** Rule 7: clear project was built with Claude/Claude Code or specifically for Claude BY YOU; clear description of what was built, how Claude helped in detail, and what it does; free to try and say so; minimal promotional language; no referral links; OP karma > 100 (account has 154 comment / 651 link karma). Name other models used. Lead with the build method and one failure the gate caught. Never say "Claude built it in a weekend".

**Three openings:**
1. *Opening A:* `The only reason I could port KiCad 10.0.8 to Rust with coding agents is that KiCad itself could grade every commit.`
2. *Opening B:* `I used [OWNER: which agents and models] to port KiCad 10.0.8 file by file into [LOC_RUST: ~855,000] lines of Rust, and the entire project runs behind an automated oracle.`
3. *Opening C:* `Most large agent-built ports fall apart because nobody can verify [LOC_RUST: ~855,000] lines by hand. Here is how I gated a KiCad 10 port in Rust so the compiler was never the only check.`

**Pick:** Opening A.
**Why it beat the others:** It hands r/ClaudeAI readers a concrete engineering insight in 23 words and earns the technical walkthrough that follows.

**Title:** `Porting KiCad 10 to Rust with Claude and a byte-identical oracle`

**Post** (~275 words excluding owner slots)
The only reason I could port KiCad 10.0.8 to Rust with coding agents is that KiCad itself could grade every commit.

I built Kelvin, a free (GPL-3.0-or-later, open-source) PCB design tool in Rust that opens and saves KiCad 10 projects in one GPU window. It is an independent port, not affiliated with or endorsed by the KiCad project, and it is free to try on Windows x64, Apple silicon macOS and Linux x86_64.

**How I used Claude (and other models)**
I ran [OWNER: which agents and models] in parallel across separate git worktrees, translating KiCad 10.0.8 file by file into [LOC_RUST: ~855,000] lines of Rust. Every slice had to clear two gates against real KiCad 10.0.8 before merge:

1. **Round-trip gate:** parse KiCad's demo and test files and serialize them back byte-identical (`[ROUNDTRIP: n identical of m]`).
2. **Oracle gate:** run our engine and `kicad-cli` 10.0.8 on the same corpus and diff the outputs.

One concrete failure the gate caught: [OWNER: one failure the gate caught]. Without an external reference program, an agent will happily pass its own unit tests while silently breaking a real board file. [OWNER: Claude workflow lesson]

**Using Claude on a live board**
The `kelvin` binary also ships an MCP server (`kelvin ax setup --install claude-code`). By default it exposes four tools (`open`, `do`, `render`, `search`) instead of dumping hundreds of raw commands into context. Run `kelvin mcp --attach` and Claude works on the board open in your window: every edit is a proposal you accept or reject, DRC/ERC run right after, and undo reverts it. On command-line jobs on the Jetson AGX Thor baseboard, DRC runs in [DRC_KELVIN: 1.83 s] vs [DRC_KICAD: 48.8 s] in `kicad-cli`.

Early beta, one maintainer, unsigned Windows and unnotarized macOS builds, so keep a copy of any board that matters. [OWNER: how the repo credits KiCad]

Repo: https://github.com/hridaya423/kelvin
Site: https://trykelvin.app

---

### 2.7 r/ClaudeCode (Weekly Showcase Comment + Later Standalone Outline)

- **Venue:** r/ClaudeCode (pinned weekly showcase thread)
- **Format:** Comment inside the weekly showcase thread (Rule 5 & Rule 6).
- **Length limit:** ~60 words (one line on what, one on how Claude Code was used, one link).
- **Rule that governs it:** Rule 5: simple project sharing belongs in the weekly showcase thread; standalone `Built with Claude Code` posts must be detailed (what, how Claude Code was used, what you learned). No referral links.

**Three openings:**
1. *Opening A:* `Kelvin is a free GPL-3.0 Rust port of KiCad 10.0.8 that opens and saves KiCad 10 projects in one GPU window.`
2. *Opening B:* `Built Kelvin, a free open-source Rust PCB editor that reads and writes KiCad 10 files and pairs with Claude Code over MCP.`
3. *Opening C:* `Ported KiCad 10.0.8 into Rust using parallel agent worktrees gated by `kicad-cli` output diffs.`

**Pick:** Opening B.
**Why it beat the others:** In a 60-word comment thread, saying both what it is and that it connects to Claude Code in the first sentence earns the click.

**Weekly Showcase Comment** (~62 words)
Built Kelvin, a free open-source (GPL-3.0-or-later) Rust PCB editor that opens and saves KiCad 10 files and connects to Claude Code via `kelvin ax setup --install claude-code` (`open`, `do`, `render`, `search`, with proposal/undo in `--attach` mode). I used [OWNER: which agents and models] across parallel worktrees checked against `kicad-cli` 10.0.8 byte-for-byte. Early beta, independent of KiCad: https://github.com/hridaya423/kelvin

**Outline for the later standalone `Built with Claude Code` write-up (400+ words, Week 2):**
- **Title shape:** `Using kicad-cli as a verification oracle while porting KiCad 10 to Rust with Claude Code`
- **Section 1: The oracle loop (lead).** Why unit tests written by the same agent fail on a [LOC_RUST: ~855,000]-line port, and how running `kicad-cli` 10.0.8 as an external oracle changed what agents could ship.
- **Section 2: Worktree and gate setup.** Parallel worktrees, one build directory per lane, the round-trip gate (`[ROUNDTRIP: n identical of m]`), and the exact command that diffs engine outputs against `kicad-cli`. State `[OWNER: which agents and models]` plainly.
- **Section 3: Three things that broke.** Include `[OWNER: one failure the gate caught]`, plus two real failure modes where corpus checks passed but interactive UI or edge-case boards still needed human debugging.
- **Section 4: Designing the MCP surface for Claude Code.** Why default `kelvin mcp` exposes four tools (`open`, `do`, `render`, `search`), how `--attach` turns agent edits into accept/reject proposals backed by undo, and why fast DRC (`[DRC_KELVIN: 1.83 s]` vs `[DRC_KICAD: 48.8 s]` CLI on Jetson Thor) matters in a tool loop.
- **Section 5: What I would do differently.** `[OWNER: Claude workflow lesson]`, honest limits of oracle verification, early beta status, GPL-3.0-or-later licence, `[OWNER: how the repo credits KiCad]`, links.

---

### 2.8 Hackaday Tip

- **Venue:** Hackaday (`tips@hackaday.com` or `https://hackaday.com/submit-a-tip/`)
- **Format:** Short factual personal note (reaches both site and Hackaday Podcast). One repo/benchmark link, one image link.
- **Length limit:** 80 to 120 words.
- **Rule that governs it:** "Don't send us press releases." Own projects welcome. No adjectives, no multiplier without the method link. State licence, beta, independent.

**Three openings:**
1. *Opening A:* `I ported KiCad 10.0.8 file by file into [LOC_RUST: ~855,000] lines of Rust and checked the engine directly against kicad-cli 10.0.8.`
2. *Opening B:* `Tip on an open-source PCB tool I have been building: Kelvin opens and saves KiCad 10 projects in Rust under GPL-3.0-or-later.`
3. *Opening C:* `Passing along a project your hardware readers may want to poke holes in: a file-by-file Rust port of KiCad 10.0.8 verified against KiCad's own demo corpus.`

**Pick:** Opening A.
**Why it beat the others:** It drops straight into the engineering hook Hackaday's editors care about without a single word of PR throat-clearing.

**Tip** (~102 words)
I ported KiCad 10.0.8 file by file into [LOC_RUST: ~855,000] lines of Rust and checked the engine directly against `kicad-cli` 10.0.8.

Kelvin is an independent early beta (GPL-3.0-or-later, one maintainer, not endorsed by KiCad). It opens KiCad 10 projects unchanged, puts all six views in one wgpu window, and saves back in KiCad's format (`[ROUNDTRIP: n identical of m]`). Built with [OWNER: which agents and models] behind oracle checks (one catch: [OWNER: one failure the gate caught]).

Command-line DRC on KiCad's Jetson AGX Thor board ran in [DRC_KELVIN: 1.83 s] vs [DRC_KICAD: 48.8 s] (method and [JOBS_COUNT: 138] rows in `docs/speed/scoreboard.md`).

Repo: https://github.com/hridaya423/kelvin
Image: [OWNER: media link]

[OWNER: your name]

---

### 2.9 Press Fact Sheet and Outlet-Specific First Lines (`reach.md` C1)

- **Venue:** Tech and electronics press from `reach.md` C1.
- **Format:** One short email per outlet: the outlet's custom first line, followed by the shared fact sheet below.
- **Length limit:** Fact sheet under 220 words; one sentence per first line.
- **Rule that governs it:** No PR hype. State exact benchmark scope (command-line jobs, machine, method link), licence, independence, beta, unsigned/unnotarized status, and AI build method openly. **Exception:** LWN rejects machine-written pitches; write LWN by hand from scratch.

**Three openings for the fact sheet lead:**
1. *Opening A:* `Kelvin 0.2.0 is a free, GPL-3.0-or-later PCB design tool written in Rust as a file-by-file port of KiCad 10.0.8.`
2. *Opening B:* `Kelvin is an open-source Rust rewrite of KiCad 10.0.8 that reads and writes KiCad 10 files directly and runs [JOBS_COUNT: 138] measured command-line jobs faster than kicad-cli 10.0.8.`
3. *Opening C:* `One maintainer ported KiCad 10.0.8 into [LOC_RUST: ~855,000] lines of Rust, verified against kicad-cli 10.0.8, and released an early beta for Windows, macOS and Linux.`

**Pick:** Opening A.
**Why it beat the others:** A fact sheet lead should state what the thing is, its version, its licence, and its lineage in one plain sentence a reporter can quote without rewriting.

**Shared Press Fact Sheet**
- **What it is:** Kelvin 0.2.0 is a free, GPL-3.0-or-later PCB design tool written in Rust as a file-by-file port of KiCad 10.0.8 ([LOC_RUST: ~855,000] lines). Site headline: "PCB design, reimagined."
- **Relationship to KiCad:** Independent project, one maintainer, not affiliated with or endorsed by the KiCad project or LF Projects. [OWNER: how the repo credits KiCad]
- **File compatibility:** Opens KiCad 10 projects and saves in KiCad's format so projects move back and forth. Round-trip check on KiCad's corpus: `[ROUNDTRIP: n identical of m]`. Imports from 11 other tools (Altium, Allegro, CADSTAR, Eagle, EasyEDA, EasyEDA Pro, Fabmaster, gEDA, LTspice, PADS, P-CAD).
- **UI and features:** Single window (Board, Schematic, Gerber, 3D, Footprint, Symbol) on a wgpu GPU canvas, command palette, push-and-shove router, zone fill, DRC/ERC, SPICE simulation, 3D viewer, jobsets, Plugin and Content Manager.
- **CLI and agents:** `kelvin` accepts `kicad-cli` arguments. `kelvin mcp` serves four default tools (`open`, `do`, `render`, `search`); `kelvin mcp --attach` works on the open board as accept/reject proposals backed by undo.
- **Measured command-line speed (`[BENCH_ENV: Intel Core i9-13900K, Windows, N runs on clean machine]`):** Faster than `kicad-cli` 10.0.8 on all `[JOBS_COUNT: 138]` measured demo jobs (median `[MEDIAN_SPEEDUP: 7x]`, slowest ratio `[SLOWEST_RATIO: 0.59]`). Jetson AGX Thor baseboard: DRC `[DRC_KICAD: 48.8 s]` to `[DRC_KELVIN: 1.83 s]`, Gerber export `[GERBER_KICAD: 14.3 s]` to `[GERBER_KELVIN: 1.20 s]`, schematic peak memory `[MEM_SCH_KICAD: 1,019 MB]` to `[MEM_SCH_KELVIN: 101 MB]`. Full method: `docs/speed/scoreboard.md`.
- **How it was built:** Directed by one person with heavy use of `[OWNER: which agents and models]`, gated by byte-identical round-trip and `kicad-cli` oracle diffs.
- **Status and platforms:** Early beta; keep a copy of any design that matters. Windows x64 (unsigned), macOS Apple silicon (unnotarized), Linux x86_64 (glibc 2.35+, system `libngspice`).
- **Links:** https://trykelvin.app | https://github.com/hridaya423/kelvin | Media: [OWNER: media link] | Contact: [OWNER: your name], [OWNER: contact email]

**Outlet-Specific First Lines (all 19 outlets in `reach.md` C1):**
1. **Hackaday** (`tips@hackaday.com` / tip form): Use Section 2.8 above rather than the fact sheet; if sending a follow-up note: `Sharing a technical note on how [LOC_RUST: ~855,000] lines of ported Rust EDA code are checked byte-for-byte against KiCad 10.0.8.`
2. **CNX Software** (contact form; do not send from free webmail if making a business enquiry): `Sending a quick note on a free GPL-3.0 PCB editor in Rust that opens and saves KiCad 10 projects on Windows, macOS and Linux.`
3. **Phoronix** (`news@phoronix.com`): `Sharing a Linux x86_64 Rust port of KiCad 10.0.8 with reproducible command-line benchmarks across [JOBS_COUNT: 138] jobs against kicad-cli 10.0.8.`
4. **Hackster.io** (contact form): `Sharing an open-source KiCad-compatible PCB editor with a built-in MCP server that lets Claude Code, Codex or Cursor propose undoable edits on a live board.`
5. **heise / Golem** (`kontakt@heise.de`, Make imprint, `redaktion@golem.de`): See German tips in Section 5; if opening in English: `Following your coverage of Ladybird's Rust port, here is a GPL-3.0 Rust port of KiCad 10.0.8 verified against KiCad's own test files.`
6. **The Register** (email the relevant staffer): `After your piece on Ladybird's AI-assisted Rust move, here is a real test case: [LOC_RUST: ~855,000] lines of KiCad 10.0.8 ported to Rust with coding agents and graded by kicad-cli.`
7. **9to5Linux** (contact form): `Sharing the 0.2.0 beta release of Kelvin, a free GPL-3.0 Linux x86_64 PCB design app in Rust compatible with KiCad 10 projects.`
8. **It's FOSS** (contact form): `Sharing a new GPL-3.0-or-later desktop PCB design tool written in Rust that reads and writes KiCad 10 projects natively.`
9. **OMG! Ubuntu** (tip page): `Tip for a native Linux app to look at: Kelvin is a single-window GPU PCB editor in Rust for KiCad 10 boards (tested on [OWNER: Linux distro tested], screenshots attached).`
10. **Tom's Hardware** (`tips@tomshardware.com`): `Following the recent AI-PCB stories, here is a 30-second capture of an AI coding agent proposing undoable edits directly inside a live local PCB editor.`
11. **All About Circuits** (`editorial@allaboutcircuits.com`): `Sharing a beta desktop PCB tool in Rust that opens KiCad 10 projects without converting files and puts schematic, board, Gerber and 3D views in one window.`
12. **Electronics Weekly** (`editorial@electronicsweekly.com` / `products@electronicsweekly.com`): `Product note on Kelvin 0.2.0, an independent GPL-3.0 Rust port of KiCad 10.0.8 with native KiCad 10 file compatibility and importers for 11 EDA formats.`
13. **Electronic Design** (`editors@electronicdesign.com`): `Offering a short engineering write-up on verifying a [LOC_RUST: ~855,000]-line Rust port of an EDA engine against KiCad 10.0.8's own outputs.`
14. **EDN / EE Times** (route unverified; verify editor email before sending): `Tool update for PCB engineers: an open-source Rust port of KiCad 10.0.8 running command-line DRC on the Jetson AGX Thor demo board in [DRC_KELVIN: 1.83 s] vs [DRC_KICAD: 48.8 s].`
15. **Ars Technica** (contact form; send only after HN traction): `Following today's discussion on Hacker News, here are the reproducible benchmarks and verification details for Kelvin, an independent Rust port of KiCad 10.0.8.`
16. **IEEE Spectrum** (pitch the area editor): `Pitching a data-backed look at agent-operable EDA: a local KiCad-compatible PCB editor where AI changes arrive as DRC-checked proposals inside undo.`
17. **InfoQ** (`editors@infoq.com`): `Pitching a technical case study on porting [LOC_RUST: ~855,000] lines of C++ (KiCad 10.0.8) to Rust using parallel coding agents behind a byte-identical oracle.`
18. **The New Stack** (pitch page; **human-written lessons article only, no wholly AI-written work**): Owner writes the pitch by hand around lessons from oracle-gated agent porting, not a product announcement.
19. **LWN** (`pr@lwn.net` / `authors@lwn.net`): **DO NOT PASTE ANY TEXT HERE.** LWN rejects machine-written pitches (and embeds an anti-AI trap in its author guide). Owner must write a short personal email by hand covering the GPL-3.0 port, how KiCad is credited (`[OWNER: how the repo credits KiCad]`), and the oracle verification method, with only true statements.

---

### 2.10 Note to a YouTube Creator (phone-readable)

- **Venue:** Email to creators with a printed route (`reach.md` C4: Robert Feranec `business@fedevel.com`, atomic14 `chris+youtube@cmgresearch.com`, Bastian Hildner `contact@xhbtec.de`; never hunt for unprinted addresses).
- **Format:** Short plain-text email readable on a phone screen without scrolling.
- **Length limit:** Under 100 words.
- **Rule that governs it:** Must say up front that it is **not a paid offer** (printed routes are often sponsorship inboxes). Include the 30-second clip link and demo board, no flattery, honest beta.

**Three openings:**
1. *Opening A:* `Not a paid offer or sponsorship pitch. Sharing a 30-second clip of a free KiCad-compatible PCB editor I built in Rust that your viewers might want to try breaking.`
2. *Opening B:* `Quick note (not a paid offer): I built a free GPL-3.0 Rust port of KiCad 10.0.8 and thought your audience might want to test it against their own boards.`
3. *Opening C:* `Not a sponsorship email. Sending a 30-second screen recording of a KiCad 10 board running DRC in [GUI_TIMER_KELVIN: TBD] vs [GUI_TIMER_KICAD: TBD], plus an undoable MCP agent edit.`

**Pick:** Opening A.
**Why it beat the others:** It clears the sponsorship filter in the first six words and frames the tool as a bench test rather than a favor.

**Subject:** `Free Rust port of KiCad 10 (not a paid offer)`

**Email** (~84 words)
Hi [Name],

Not a paid offer or sponsorship pitch. Sharing a 30-second clip of a free KiCad-compatible PCB editor I built in Rust that your viewers might want to try breaking.

It opens KiCad 10 projects as-is, saves back in KiCad's format, and lets an agent propose undoable edits over `kelvin mcp --attach`. Early beta, GPL-3.0-or-later, independent of KiCad.

Clip: [OWNER: media link]
Repo and demo board: https://github.com/hridaya423/kelvin

No reply needed unless you want to try a board on it.

[OWNER: your name]

---

### 2.11 Note to a Newsletter Editor (phone-readable)

- **Venue:** Console.dev (`hello@console.dev`), Changelog News (submit form), Latent Space (`tips@latent.space`).
- **Format:** Short plain-text email readable on a phone screen.
- **Length limit:** Under 95 words.
- **Rule that governs it:** Explicitly say it is **not a paid offer**. State what is newsworthy in one checkable fact, link repo and benchmark method.

**Three openings:**
1. *Opening A:* `Not a paid offer. Submitting Kelvin 0.2.0, an independent GPL-3.0 Rust port of KiCad 10.0.8 with a kicad-cli-compatible CLI and a 4-tool MCP server.`
2. *Opening B:* `Not a sponsored pitch. One person ported KiCad 10.0.8 into [LOC_RUST: ~855,000] lines of Rust using coding agents gated by byte-identical round-trip checks against KiCad itself.`
3. *Opening C:* `Not a paid submission. Sharing an open-source Rust PCB tool that opens KiCad 10 projects unchanged and cuts Jetson AGX Thor command-line DRC from [DRC_KICAD: 48.8 s] to [DRC_KELVIN: 1.83 s].`

**Pick:** Opening B.
**Why it beat the others:** Newsletter editors pick stories, and an oracle-gated [LOC_RUST: ~855,000]-line port is immediately a story.

**Subject:** `Kelvin 0.2.0: GPL-3.0 Rust port of KiCad 10 (not a paid offer)`

**Email** (~82 words)
Hi [Name],

Not a paid offer. One person ported KiCad 10.0.8 into [LOC_RUST: ~855,000] lines of Rust using [OWNER: which agents and models], gated by byte-identical round-trip checks (`[ROUNDTRIP: n identical of m]`) and `kicad-cli` output diffs.

It opens and saves KiCad 10 files unchanged, cuts Jetson AGX Thor CLI DRC from [DRC_KICAD: 48.8 s] to [DRC_KELVIN: 1.83 s], and ships a 4-tool MCP server (`kelvin mcp --attach` with undo). Early beta, GPL-3.0-or-later, independent of KiCad.

Repo & benchmarks: https://github.com/hridaya423/kelvin
30 s clip: [OWNER: media link]

[OWNER: your name]

---

### 2.12 Mastodon, Bluesky, and Threads

#### Mastodon
- **Venue:** Mastodon (not from a commercial-banned instance like fosstodon if framed commercially; `mastodon.social` and `chaos.social` require AI disclosure).
- **Format:** Screenshot (Asset A5) or video with alt text and 3 to 5 hashtags.
- **Length limit:** Under 400 characters.
- **Rule that governs it:** Must disclose generative AI use. Include alt text.

**Three openings:**
1. *Opening A:* `Kelvin 0.2.0 is an independent GPL-3.0 Rust port of KiCad 10.0.8 that opens and saves KiCad 10 projects in one wgpu window.`
2. *Opening B:* `Sharing an early beta of Kelvin: open a KiCad 10 board without converting files, edit in one window, save straight back for KiCad.`
3. *Opening C:* `I ported KiCad 10.0.8 into Rust (GPL-3.0-or-later, independent beta) so KiCad 10 projects open unchanged in a single GPU window.`

**Pick:** Opening A.
**Why it beat the others:** Mastodon's hardware and FOSS crowd wants licence, lineage, and independence up front with zero pitch framing.

**Post** (~378 chars)
Kelvin 0.2.0 is an independent GPL-3.0 Rust port of KiCad 10.0.8 that opens and saves KiCad 10 projects in one wgpu window. Built with heavy use of AI coding agents, checked against kicad-cli 10.0.8 ([ROUNDTRIP: n identical of m]). Early beta, one maintainer, not endorsed by KiCad.

https://github.com/hridaya423/kelvin

#KiCad #PCB #electronics #rustlang #FOSS

**Alt text for attached board screenshot (Asset A5):**
`Screenshot of Kelvin showing a dense multi-layer KiCad 10 PCB in a single window with the layer panel on the right and view tabs for Board, Schematic, Gerber, 3D, Footprint and Symbol.`

#### Bluesky
- **Venue:** Bluesky
- **Format:** Native video A2.
- **Length limit:** Under 250 characters.
- **Rule that governs it:** Platform rules.

**Three openings:**
1. *Opening A:* `Same KiCad 10 board, same DRC check: [GUI_TIMER_KICAD: TBD] left, [GUI_TIMER_KELVIN: TBD] right, then saved straight back for KiCad.`
2. *Opening B:* `Built an independent Rust port of KiCad 10.0.8 that opens and saves KiCad 10 files in one GPU window.`
3. *Opening C:* `No conversion, one window, GPL-3.0-or-later: watch a KiCad 10 board run DRC side by side and save back to KiCad.`

**Pick:** Opening A.
**Why it beat the others:** On a tight 250-character video post, narrating the left-vs-right timer gets straight to what the viewer sees.

**Post** (~229 chars)
Same KiCad 10 board, same DRC check: [GUI_TIMER_KICAD: TBD] left, [GUI_TIMER_KELVIN: TBD] right, then saved straight back for KiCad.

Kelvin 0.2.0: free GPL-3.0 Rust beta, independent of KiCad.
https://trykelvin.app

#### Threads
- **Venue:** Threads
- **Format:** Native video A2, two lines.
- **Length limit:** Two short lines.
- **Rule that governs it:** Platform rules.

**Three openings:**
1. *Opening A:* `Same KiCad 10 circuit board, two timers: left is KiCad, right is a Rust rewrite that saves back to the exact same file.`
2. *Opening B:* `Open your KiCad 10 PCB without converting a file, finish DRC in [GUI_TIMER_KELVIN: TBD] instead of [GUI_TIMER_KICAD: TBD], and open it back in KiCad anytime.`
3. *Opening C:* `Watch a KiCad 10 board finish DRC on the right before the left side even gets going.`

**Pick:** Opening B.
**Why it beat the others:** It tells a non-specialist viewer what happened and why there is no lock-in in a single line.

**Post**
Open your KiCad 10 PCB without converting a file, finish DRC in [GUI_TIMER_KELVIN: TBD] instead of [GUI_TIMER_KICAD: TBD], and open it back in KiCad anytime.
Free GPL-3.0 early beta in Rust (independent of KiCad): https://trykelvin.app

---

### 2.13 r/coolgithubprojects and r/SideProject

#### r/coolgithubprojects
- **Venue:** r/coolgithubprojects
- **Format:** Link post directly to `https://github.com/hridaya423/kelvin` (link-only sub; no video or image uploads; README first screen carries GIF A4), plus a short disclosure comment.
- **Length limit:** Concise title + short comment.
- **Rule that governs it:** Rule 3: clearly disclose affiliation. Rule 5: self-promotion is OK, selling is not. Rule 6: AI is allowed. Lead with size of result and one measured contrast.

**Three title openings:**
1. *Opening A:* `Kelvin: file-by-file Rust port of KiCad 10.0.8 ([LOC_RUST: ~855,000] lines, Jetson Thor CLI DRC [DRC_KICAD: 48.8 s] -> [DRC_KELVIN: 1.83 s])`
2. *Opening B:* `I ported KiCad 10.0.8 into [LOC_RUST: ~855,000] lines of Rust that open and save KiCad 10 PCB projects as-is`
3. *Opening C:* `Kelvin: [LOC_RUST: ~855,000]-line Rust port of KiCad 10.0.8 with native KiCad file format and wgpu canvas`

**Pick:** Opening A.
**Why it beat the others:** On r/coolgithubprojects, scale plus one concrete before-and-after benchmark earns the GitHub click immediately.

**Link URL:** `https://github.com/hridaya423/kelvin`
**Title:** `Kelvin: file-by-file Rust port of KiCad 10.0.8 ([LOC_RUST: ~855,000] lines, Jetson Thor CLI DRC [DRC_KICAD: 48.8 s] -> [DRC_KELVIN: 1.83 s])`

**Author disclosure comment:**
Disclosure: I am the maintainer of Kelvin. It is a free, GPL-3.0-or-later early beta, independent of and not endorsed by the KiCad project. Built heavily with [OWNER: which agents and models] behind byte-identical round-trip checks (`[ROUNDTRIP: n identical of m]`) and `kicad-cli` 10.0.8 output diffs. Keep a copy of any board that matters. Happy to answer questions on the benchmarks or architecture.

#### r/SideProject
- **Venue:** r/SideProject
- **Format:** Native video upload (Asset A2; image uploads are turned off on this sub). Submit page asks for `[Project name] - [Short description]`.
- **Length limit:** Title in exact format + short caption/comment (~80 words).
- **Rule that governs it:** Submit-page title format `[Project name] - [Short description]`. Lead with size of result and one measured contrast.

**Three title openings:**
1. *Opening A:* `Kelvin - A free Rust port of KiCad 10 that cuts Jetson baseboard CLI DRC from [DRC_KICAD: 48.8 s] to [DRC_KELVIN: 1.83 s]`
2. *Opening B:* `Kelvin - [LOC_RUST: ~855,000]-line Rust PCB editor that opens and saves KiCad 10 projects in one GPU window`
3. *Opening C:* `Kelvin - Open-source Rust PCB design tool compatible with KiCad 10 files`

**Pick:** Opening B.
**Why it beat the others:** r/SideProject rewards the sheer audacity of a solo build plus instant clarity on what the software does.

**Title:** `Kelvin - [LOC_RUST: ~855,000]-line Rust PCB editor that opens and saves KiCad 10 projects in one GPU window`

**Body / first comment:**
I ported KiCad 10.0.8 file by file into [LOC_RUST: ~855,000] lines of Rust (with heavy use of [OWNER: which agents and models], checked against `kicad-cli` 10.0.8). On command-line jobs on the Jetson AGX Thor demo board, DRC drops from [DRC_KICAD: 48.8 s] to [DRC_KELVIN: 1.83 s] and schematic peak memory drops from [MEM_SCH_KICAD: 1,019 MB] to [MEM_SCH_KELVIN: 101 MB].

Your files stay KiCad 10 files so you can switch back anytime. Free, GPL-3.0-or-later, early beta, one maintainer, independent of KiCad. Keep a backup of important boards.

https://trykelvin.app | https://github.com/hridaya423/kelvin

---

### 2.14 Three-line versions for smaller CAUTION venues (`outreach.md` brief 13)

Every venue below gets its own three-line post led by what that community cares about, plus three openings and a pick. Check every venue's posting rules and ratio limits before submitting.

#### r/linux
- **Format:** Text or link post (video off). **Rule:** Own content at most 10% of activity; no spamblogs; interact in comments.
- **Openings:** (A) `Shipped a native Linux x86_64 tarball of Kelvin 0.2.0 (glibc 2.35+, system libngspice for SPICE), a GPL-3.0 Rust port of KiCad 10.0.8.` (B) `New GPL-3.0 Linux desktop PCB editor in Rust that reads and writes KiCad 10 projects directly.` (C) `Tested Kelvin 0.2.0 on [OWNER: Linux distro tested]: a single-window wgpu PCB editor in Rust for KiCad 10 files.`
- **Pick:** A. **Why:** r/linux checks packaging, runtime deps, and licence before anything else.

Shipped a native Linux x86_64 tarball of Kelvin 0.2.0 (glibc 2.35+, system `libngspice` for SPICE), a GPL-3.0 Rust port of KiCad 10.0.8.
It opens and saves KiCad 10 projects without conversion, runs Board/Schematic/Gerber/3D in one wgpu window, and beat `kicad-cli` 10.0.8 on all [JOBS_COUNT: 138] measured command-line demo jobs (`docs/speed/scoreboard.md`).
Early beta, one maintainer, built heavily with [OWNER: which agents and models], independent of KiCad: https://github.com/hridaya423/kelvin

#### r/foss
- **Format:** Link or video post. **Rule:** Must be FOSS; 30 days between reposts; disclose AI use.
- **Openings:** (A) `Kelvin 0.2.0 is a free, GPL-3.0-or-later Rust port of KiCad 10.0.8 (independent, not endorsed by KiCad; [OWNER: how the repo credits KiCad]).` (B) `Open-sourced Kelvin 0.2.0 under GPL-3.0-or-later: a Rust PCB design tool that keeps KiCad 10's file format.` (C) `Full source under GPL-3.0-or-later: a file-by-file Rust port of KiCad 10.0.8 checked against kicad-cli.`
- **Pick:** A. **Why:** r/foss checks licence and upstream credit in the first breath.

Kelvin 0.2.0 is a free, GPL-3.0-or-later Rust port of KiCad 10.0.8 (independent, not endorsed by KiCad; [OWNER: how the repo credits KiCad]).
Disclosure: built with heavy use of [OWNER: which agents and models], verified by byte-identical round-trip checks (`[ROUNDTRIP: n identical of m]`) and `kicad-cli` output diffs; opens and saves KiCad 10 files so you can go back anytime.
Early beta, one maintainer, Windows/macOS/Linux: https://github.com/hridaya423/kelvin

#### r/embedded
- **Format:** Image gallery showing a real microcontroller board (no superimposed text on images). **Rule:** Must include a microcontroller; no commercial or crowdfunding links; Reddit 10% self-promo rule.
- **Openings:** (A) `Opened [OWNER: micro board name] in Kelvin 0.2.0, an independent GPL-3.0 Rust port of KiCad 10.0.8, ran DRC and ERC, and saved it straight back for KiCad.` (B) `Testing a free local Rust PCB editor on [OWNER: micro board name]: KiCad 10 files open unchanged, zero cloud upload.` (C) `Here is [OWNER: micro board name] running inside a single-window Rust port of KiCad 10.0.8.`
- **Pick:** A. **Why:** Anchoring on a concrete microcontroller board satisfies r/embedded's strict topicality rule on word two.

Opened [OWNER: micro board name] in Kelvin 0.2.0, an independent GPL-3.0 Rust port of KiCad 10.0.8, ran DRC and ERC, and saved it straight back for KiCad.
It runs locally on Windows/macOS/Linux with a single wgpu window, `kicad-cli`-compatible CLI, and importers for Altium, Eagle, EasyEDA and 8 more tools (built with heavy use of [OWNER: which agents and models], checked against `kicad-cli`).
Early beta, one maintainer, keep a copy of boards that matter: https://github.com/hridaya423/kelvin

#### r/hwstartups
- **Format:** Text post. **Rule:** No sub rules listed; Reddit sitewide rules apply.
- **Openings:** (A) `If a small hardware team is burning time on slow DRC runs and Altium seats, Kelvin 0.2.0 is a free GPL-3.0 Rust port of KiCad 10.0.8.` (B) `Free, local PCB layout with Altium/Allegro/Eagle importers and [DRC_KICAD: 48.8 s] -> [DRC_KELVIN: 1.83 s] CLI DRC on KiCad's Jetson Thor board.` (C) `We built a free Rust PCB editor that opens KiCad 10 files unchanged so teams can test faster DRC without migrating a single board.`
- **Pick:** B. **Why:** Small hardware founders scan immediately for cost, importers, and cycle time.

Free, local PCB layout with Altium/Allegro/Eagle/EasyEDA importers and [DRC_KICAD: 48.8 s] to [DRC_KELVIN: 1.83 s] command-line DRC on KiCad's Jetson AGX Thor demo board (`docs/speed/scoreboard.md`).
Kelvin 0.2.0 opens and saves standard KiCad 10 files with zero lock-in, runs `kicad-cli` CI scripts as-is, and puts schematic, board, Gerber and 3D views in one GPU window.
GPL-3.0-or-later, early beta, one maintainer, independent of KiCad (keep a copy of active designs): https://trykelvin.app

#### r/diypedals
- **Format:** Gallery/video showing an original or open-licensed pedal board (Rule 4: never show copyrighted third-party pedal layouts). **Rule:** Rule 3 explicitly welcomes tools made FOR builders.
- **Openings:** (A) `Built a free desktop PCB editor for anyone laying out pedal boards in KiCad 10: here is [OWNER: pedal or synth board] opened with zero conversion.` (B) `If you design guitar pedal PCBs in KiCad 10, Kelvin 0.2.0 opens your project as-is and puts Schematic, Board, 3D and Gerber views in one window.` (C) `Free tool for pedal builders: a Rust port of KiCad 10.0.8 that opens KiCad and Eagle projects and saves normal KiCad files.`
- **Pick:** B. **Why:** It speaks directly to builders who already know KiCad and hate hunting across six windows while laying out a compact enclosure board.

If you design guitar pedal PCBs in KiCad 10, Kelvin 0.2.0 opens your project as-is and puts Schematic, Board, 3D and Gerber views in one window (shown here with [OWNER: pedal or synth board]).
It also imports Eagle, EasyEDA and Altium files, includes SPICE simulation and the push-and-shove router, and saves back in KiCad 10's format so you can switch back anytime.
Free, GPL-3.0-or-later, early beta, one maintainer, independent of KiCad (keep a backup of your project): https://trykelvin.app

#### r/synthdiy
- **Format:** Gallery/video of a DIY synth module board. **Rule:** DIY-related, human community participant (no marketing account).
- **Openings:** (A) `Here is [OWNER: pedal or synth board] in Kelvin 0.2.0, a free GPL-3.0 Rust port of KiCad 10.0.8 with Schematic, Board, 3D and SPICE in one window.` (B) `Built a free single-window PCB editor for KiCad 10 projects and tested it on [OWNER: pedal or synth board].` (C) `For anyone laying out Eurorack or synth modules in KiCad 10: Kelvin opens your project unchanged and saves straight back to KiCad.`
- **Pick:** C. **Why:** It names the exact boards synth builders make before introducing the tool.

For anyone laying out Eurorack or synth modules in KiCad 10: Kelvin opens your project unchanged and saves straight back to KiCad (shown on [OWNER: pedal or synth board]).
Board, Schematic, Gerber, 3D, Footprint, Symbol and SPICE live in one GPU window, plus Eagle and EasyEDA importers if you have older module files.
Free, GPL-3.0-or-later, early beta, one maintainer, independent of KiCad (keep a backup of your board): https://trykelvin.app

#### r/vibecoding
- **Format:** Build story with video/gallery (**light human pass recommended**: Rule 1 asks to keep AI-written post text minimal). **Rule:** Rule 3 requires educational build details (tools, workflow, insights); no bare link drops.
- **Openings:** (A) `Here is how I used [OWNER: which agents and models] to port KiCad 10.0.8 into [LOC_RUST: ~855,000] lines of Rust without letting agent hallucinations wreck board files.` (B) `Ported KiCad 10.0.8 to Rust with coding agents; the only workflow that worked was gating every branch on kicad-cli itself.` (C) `Project: Kelvin, a free GPL-3.0 Rust PCB editor. How I built it: parallel worktrees + a byte-identical file oracle.`
- **Pick:** C. **Why:** It mirrors r/vibecoding Rule 3's encouraged format ("Here's the project; here's how I made it") word for word.

Project: Kelvin 0.2.0, a free GPL-3.0 Rust PCB editor that opens and saves KiCad 10 projects in one GPU window (`https://github.com/hridaya423/kelvin`).
How I built it: [OWNER: which agents and models] running across parallel worktrees, gated by byte-identical file round-trips (`[ROUNDTRIP: n identical of m]`) and output diffs against `kicad-cli` 10.0.8 (one catch: [OWNER: one failure the gate caught]).
Lesson: [OWNER: Claude workflow lesson] Early beta, one maintainer, independent of KiCad.

#### r/AI_Agents (Weekly Project Display Thread)
- **Format:** Comment in the weekly project display thread (Rule 3: links in comments/weekly thread, not standalone posts).
- **Openings:** (A) `Kelvin 0.2.0: open-source GPL-3.0 Rust PCB editor with a built-in MCP server (`kelvin mcp --attach`) so agents propose undoable edits on a live KiCad 10 board.` (B) `Built an MCP-connected PCB editor in Rust where an agent works on your open KiCad 10 board through 4 tools (`open`, `do`, `render`, `search`).` (C) `An AI agent loop for hardware: Kelvin runs Jetson Thor CLI DRC in [DRC_KELVIN: 1.83 s] vs [DRC_KICAD: 48.8 s] and gates every live agent edit behind accept/reject + undo.`
- **Pick:** B. **Why:** r/AI_Agents cares about agent architecture first, and four scoped tools on a live desktop app stands out immediately.

Built an MCP-connected PCB editor in Rust (Kelvin 0.2.0) where an agent works on your open KiCad 10 board through four default tools (`open`, `do`, `render`, `search`).
In `kelvin mcp --attach` mode every edit is a proposal you accept or reject, DRC/ERC run after changes, and undo reverts it; built using [OWNER: which agents and models] verified against `kicad-cli` 10.0.8.
Free, GPL-3.0-or-later, early beta, independent of KiCad: https://github.com/hridaya423/kelvin

#### r/ChatGPTCoding (Weekly Project Feedback Thread)
- **Format:** Comment in the Weekly Project Feedback thread (Rule 5: free projects go there; Rule 6: no raw AI slop).
- **Openings:** (A) `Looking for feedback on Kelvin 0.2.0, a free GPL-3.0 Rust port of KiCad 10.0.8 built with [OWNER: which agents and models] behind a kicad-cli oracle.` (B) `Built a free Rust PCB editor with [OWNER: which agents and models] that opens KiCad 10 files unchanged and connects to Codex/Claude Code/Cursor via MCP.` (C) `Feedback welcome on Kelvin 0.2.0: [LOC_RUST: ~855,000] lines of Rust porting KiCad 10.0.8, verified byte-for-byte against KiCad's corpus.`
- **Pick:** A. **Why:** Asking plainly for feedback fits the Weekly Project Feedback thread and names the tools and oracle up front.

Looking for feedback on Kelvin 0.2.0, a free GPL-3.0 Rust port of KiCad 10.0.8 built with [OWNER: which agents and models] behind a `kicad-cli` oracle (`[ROUNDTRIP: n identical of m]`).
It opens and saves KiCad 10 projects as-is in one GPU window and exposes `kelvin mcp --attach` (four default tools, proposal/undo) for Codex, Claude Code, Cursor or any MCP client.
Early beta, one maintainer, independent of KiCad (keep a copy of important boards): https://github.com/hridaya423/kelvin

#### r/codex (post only if Codex was used or tested; verify `[OWNER: Codex or Cursor test note]`)
- **Format:** Showcase flair with video A3 (Rule 2: directly related to Codex; Rule 3: setup details and concrete output).
- **Openings:** (A) `Wired Codex up to a live PCB editor (`kelvin ax setup --install codex`) so it can inspect a KiCad 10 board, propose edits, and run DRC in [DRC_KELVIN: 1.83 s].` (B) `Kelvin 0.2.0 lets Codex edit an open KiCad 10 board through four MCP tools with accept/reject proposals and undo.` (C) `Setup and demo: running Codex against a real KiCad 10 PCB via `kelvin mcp --attach`.`
- **Pick:** A. **Why:** Giving the exact one-line install command for Codex makes the post immediately actionable on r/codex.

Wired Codex up to a live PCB editor (`kelvin ax setup --install codex`) so it can inspect a KiCad 10 board, propose edits, and run command-line DRC on the Jetson Thor demo in [DRC_KELVIN: 1.83 s] vs [DRC_KICAD: 48.8 s] ([OWNER: Codex or Cursor test note]).
Default `kelvin mcp` serves four tools (`open`, `do`, `render`, `search`); `--attach` sends every change to the open window as an accept/reject proposal backed by undo, saving normal KiCad 10 files.
Free, GPL-3.0-or-later, early beta, independent of KiCad: https://github.com/hridaya423/kelvin

#### r/windowsapps
- **Format:** Link post to official GitHub releases or site, tagged `Developer` (Rule 3: once/week max; Rule 2: official source only).
- **Openings:** (A) `[Developer] Kelvin 0.2.0: free open-source Windows x64 PCB design app in Rust for KiCad 10 projects.` (B) `[Developer] Free native Windows x64 PCB editor that opens KiCad 10 projects in one GPU window.` (C) `[Developer] Built a standalone Windows x64 Rust port of KiCad 10.0.8 (GPL-3.0, early beta).`
- **Pick:** B. **Why:** Windows app readers want native, free, and what it opens in plain English.

[Developer] Free native Windows x64 PCB editor (Kelvin 0.2.0) that opens KiCad 10 projects in one GPU window and saves back in KiCad's format.
Unpacks to a standalone folder with KiCad 10's stock symbol/footprint libraries (note: not code signed yet, so SmartScreen requires More info -> Run anyway; source on GitHub).
GPL-3.0-or-later, early beta, one maintainer, independent of KiCad: https://github.com/hridaya423/kelvin/releases

#### r/software
- **Format:** Text or link post on Release (Rule 3: own software allowed if open source and fully usable without payment; Rule 5: releases for new programs).
- **Openings:** (A) `Kelvin 0.2.0: free, open-source (GPL-3.0) PCB design software in Rust that opens and saves KiCad 10 projects.` (B) `Released Kelvin 0.2.0, an open-source single-window PCB editor for Windows, macOS and Linux compatible with KiCad 10.` (C) `Free GPL-3.0 PCB editor in Rust with zero paywall and native KiCad 10 file support.`
- **Pick:** A. **Why:** r/software enforces open-source and non-paywall rules strictly; leading with free + GPL-3.0 clears Rule 3 and Rule 5 immediately.

Kelvin 0.2.0: free, open-source (GPL-3.0-or-later) PCB design software in Rust that opens and saves KiCad 10 projects on Windows x64, Apple silicon macOS and Linux x86_64.
Board, Schematic, Gerber, 3D, Footprint and Symbol share one wgpu window, with importers for 11 other tools (Altium, Eagle, EasyEDA, etc.) and faster command-line jobs (`[DRC_KICAD: 48.8 s]` to `[DRC_KELVIN: 1.83 s]` on Jetson Thor DRC).
Early beta, one maintainer, independent of KiCad (unsigned/unnotarized builds, keep a backup of important boards): https://github.com/hridaya423/kelvin

#### r/macapps (ONLY post after `[OWNER: GitHub star count]` >= 100, account 60+ days, 200+ karma, and Rule 7 post approval)
- **Format:** Text post, `Free` flair, title prefixed `[OS]` (Rule 1 & Rule 6 PCP + Trust format; once per 30 days).
- **Openings:** (A) `[OS] Kelvin 0.2.0 - Native Apple silicon PCB editor in Rust for KiCad 10 projects` (B) `[OS] Kelvin - Free open-source Apple silicon PCB design app compatible with KiCad 10` (C) `[OS] Kelvin 0.2.0 - Single-window GPU PCB editor for macOS (KiCad 10 compatible)`
- **Pick:** A. **Why:** Exact `[OS]` prefix, version, Apple silicon native, and format compatibility in 12 words.

**Title:** `[OS] Kelvin 0.2.0 - Native Apple silicon PCB editor in Rust for KiCad 10 projects`
**Problem:** Designing dense PCBs on macOS often means juggling separate windows and waiting on slow DRC runs without leaving KiCad's file format.
**Comparison:** KiCad 10 (mature ecosystem and signed macOS builds; Kelvin puts all six views in one wgpu window and runs measured CLI jobs faster, e.g. Jetson Thor DRC `[DRC_KICAD: 48.8 s]` -> `[DRC_KELVIN: 1.83 s]`) and LibrePCB (simpler standalone workflow; Kelvin opens/saves KiCad 10 projects unchanged and imports 11 other EDA formats).
**Pricing:** Free, GPL-3.0-or-later, no paid tier: https://github.com/hridaya423/kelvin/releases | **Trust:** GitHub (`[OWNER: GitHub star count]` stars, full source; early beta, independent of KiCad, **not notarized yet**, requires `xattr -dr com.apple.quarantine /Applications/Kelvin.app`).

#### r/ECE
- **Format:** Question-led text post (no Discord links per Rule 3; no low-effort posts per Rule 4).
- **Openings:** (A) `For engineers using KiCad 10 on larger boards: what would a Rust rewrite need to prove before you trusted it on a real layout?` (B) `Built an early-beta Rust port of KiCad 10.0.8 that keeps KiCad's file format; what edge cases would you test first?` (C) `If a free PCB editor opened your KiCad 10 board unchanged and cut DRC wait time, what would still keep you from trying it?`
- **Pick:** A. **Why:** r/ECE responds to serious engineering questions, not product announcements.

For engineers using KiCad 10 on larger boards: what would a Rust rewrite need to prove before you trusted it on a real layout?
I built Kelvin 0.2.0 (free, GPL-3.0-or-later, early beta, independent of KiCad): a file-by-file Rust port of KiCad 10.0.8 checked by byte-identical round-trip (`[ROUNDTRIP: n identical of m]`) and `kicad-cli` diffs, cutting Jetson Thor CLI DRC from [DRC_KICAD: 48.8 s] to [DRC_KELVIN: 1.83 s].
Source and builds are up if anyone wants to try breaking it on a copy of a real board: https://github.com/hridaya423/kelvin

#### r/FPGA
- **Format:** Question-led text post (Rule 1 & 2: no memes outside Friday, no HFT/crypto).
- **Openings:** (A) `For anyone laying out high-pin-count FPGA carrier boards in KiCad 10: what breaks first when DRC and zone fills get slow?` (B) `Testing an independent Rust port of KiCad 10.0.8 on large multi-layer boards; what would you want measured on an FPGA layout?` (C) `On KiCad's Jetson AGX Thor demo board, CLI DRC dropped from [DRC_KICAD: 48.8 s] to [DRC_KELVIN: 1.83 s] in a Rust port of KiCad 10.0.8; what checks matter most on your FPGA boards?`
- **Pick:** C. **Why:** High-density carrier boards are where long DRC waits hit FPGA engineers hardest.

On KiCad's Jetson AGX Thor demo board, command-line DRC dropped from [DRC_KICAD: 48.8 s] to [DRC_KELVIN: 1.83 s] and DRC with zone refill dropped from [DRC_REFILL_KICAD: 90.8 s] to [DRC_REFILL_KELVIN: 8.07 s] in Kelvin 0.2.0, an independent GPL-3.0 Rust port of KiCad 10.0.8.
It opens and saves standard KiCad 10 files unchanged in one wgpu window (`[ROUNDTRIP: n identical of m]`, early beta, one maintainer, keep a copy of active designs).
What board checks or file edge cases would you need verified before trying it on a copy of an FPGA board? https://github.com/hridaya423/kelvin

#### users.rust-lang.org, Discords (Claude, Rust community, Cursor), and Cursor forum
- **users.rust-lang.org (Announcements category):** **Rewrite by hand** (announcements are muted by default for low quality; Rust community rejects generated text). Three-line shape: state Kelvin 0.2.0 (GPL-3.0 Rust port of KiCad 10.0.8, [LOC_RUST: ~855,000] lines, wgpu canvas), state the verification gate (`[ROUNDTRIP: n identical of m]` + `kicad-cli` diffs) and AI build disclosure, link repo.
- **Claude / Rust community / Cursor Discords (showcase channel; read channel rules after joining):**
  - **Openings:** (A) `Sharing Kelvin 0.2.0: a free GPL-3.0 Rust port of KiCad 10.0.8 that opens and saves KiCad 10 PCB projects in one wgpu window.` (B) `Built a single-window Rust PCB editor for KiCad 10 files with built-in MCP (`kelvin mcp --attach`, proposal + undo).` (C) `Just tagged Kelvin 0.2.0: [LOC_RUST: ~855,000] lines of Rust porting KiCad 10.0.8, verified against kicad-cli.`
  - **Pick:** A. **Why:** Plain, scannable, works across all three showcase channels without hype.

Sharing Kelvin 0.2.0: a free GPL-3.0 Rust port of KiCad 10.0.8 that opens and saves KiCad 10 PCB projects in one wgpu window (early beta, one maintainer, independent of KiCad).
Verified against `kicad-cli` 10.0.8 (`[ROUNDTRIP: n identical of m]`), cutting Jetson Thor CLI DRC from [DRC_KICAD: 48.8 s] to [DRC_KELVIN: 1.83 s], with `kelvin mcp --attach` (four default tools, proposal/undo) and built with [OWNER: which agents and models].
Repo & builds: https://github.com/hridaya423/kelvin

- **Cursor forum (`Built for Cursor`, post only if Cursor was used or tested; verify `[OWNER: Codex or Cursor test note]`):**
  - **Openings:** (A) `Kelvin 0.2.0 connects Cursor to a live KiCad 10 PCB editor via `kelvin ax setup --install cursor` ([OWNER: Codex or Cursor test note]).` (B) `Built an open-source Rust PCB editor that works with Cursor over MCP with undoable proposals.` (C) `Sharing a free GPL-3.0 KiCad-compatible PCB tool tested with Cursor's MCP client.`
  - **Pick:** A. **Why:** Leading with the exact Cursor install command immediately proves it is built for Cursor.

Kelvin 0.2.0 connects Cursor to a live KiCad 10 PCB editor via `kelvin ax setup --install cursor` ([OWNER: Codex or Cursor test note]).
Default `kelvin mcp` exposes four tools (`open`, `do`, `render`, `search`); in `--attach` mode every edit lands on the open board as an accept/reject proposal backed by undo, and saving writes standard KiCad 10 files.
Free, GPL-3.0-or-later, early beta, independent of KiCad (video attached): https://github.com/hridaya423/kelvin

---

## 3. Owner's kits (Write in your own words; zero pasteable prose)

### 3.1 Hacker News (Show HN)

**WRITE THIS IN YOUR OWN WORDS.** Hacker News explicitly bans generated and AI-edited text ("Please don't put generated text in HN posts. Write your text yourself"). Do not paste a single sentence from any draft. Link directly to `https://github.com/hridaya423/kelvin` (or `https://trykelvin.app` once live), post the maker comment within 5 minutes, and stay at the keyboard for at least 3 hours. Check Show HN account eligibility a week ahead (`news.ycombinator.com/showlim`). Never ask anyone to upvote or comment.

**Title ingredients (pick 3 to 4; stay under 80 chars; NO "AI", NO "AI-native", NO tool count, NO "PCB design, reimagined."):**
- Prefix: `Show HN:`
- Product name: `Kelvin`
- Anchor: `KiCad 10` (or `KiCad 10.0.8`)
- Core promise: `same files` / `opens and saves KiCad 10 projects` / `Rust port`
- Optional (only if re-measured on clean machine, and safer to omit): one scoped CLI number (`[DRC_KICAD: 48.8 s]` -> `[DRC_KELVIN: 1.83 s]` CLI DRC, or `[MEDIAN_SPEEDUP: 7x]` CLI median)

**Title shapes (structure only, write your own wording):**
- Shape 1: `Show HN: [Name] - [language + what it ports], [file compatibility fact]`
- Shape 2: `Show HN: [Name], [what it does] for [KiCad 10 files] in [Rust]`
- Shape 3: `Show HN: [Name] - [plain description] ([one scoped re-measured CLI fact])`

**Points to cover in the maker comment (150 to 250 words, in this order):**
1. **Why it exists & what is ported:** one sentence on `[OWNER: one personal reason you started this]`, file-by-file Rust port of KiCad 10.0.8 (`[LOC_RUST: ~855,000]` lines), opens and saves KiCad 10 projects unchanged, one window on wgpu canvas, `kicad-cli`-compatible CLI, optional MCP server (`kelvin mcp --attach`, 4 default tools, proposal/undo).
2. **How it is checked (lead engineering fact) and what that misses:** byte-identical round-trip gate (`[ROUNDTRIP: n identical of m]`) + `kicad-cli` 10.0.8 output oracle on KiCad's demo/test corpus + `docs/deviations.md`. Explicitly admit what the gates do NOT cover (interactive GUI edge cases, unusual production boards, UI state).
3. **AI authorship (visible in the first screen):** state plainly that it was directed by one person with heavy use of `[OWNER: which agents and models]`; give `[OWNER: one failure the gate caught]`.
4. **Benchmarks (if cited):** label strictly as command-line jobs (`[BENCH_ENV: Intel Core i9-13900K, Windows, N runs on clean machine]`), cite both a strong row (`[DRC_KICAD: 48.8 s]` -> `[DRC_KELVIN: 1.83 s]`) and the slowest ratio (`[SLOWEST_RATIO: 0.59]`), link `docs/speed/scoreboard.md`, note GUI speed is separate.
5. **What is rough & install friction:** early beta, one maintainer, keep a copy of any board that matters, unsigned Windows binary, unnotarized macOS build (`xattr` step), Linux needs system `libngspice`.
6. **Credit & licence:** GPL-3.0-or-later, independent, not affiliated with or endorsed by KiCad or LF Projects; `[OWNER: how the repo credits KiCad]`. Note KiCad's end-of-year fund drive if you decide to link `https://donate.kicad.org/`.
7. **One genuine question:** ask readers to throw a copy of a real KiCad 10 board at it and report any save diff or check mismatch.

**Questions that will come, and the facts that answer them:**
- *"This is AI slop / who reviewed `[LOC_RUST: ~855,000]` lines?"* -> Admit honestly what you read and what you did not; point to the runnable `kicad-cli` oracle, `[ROUNDTRIP: n identical of m]`, `docs/deviations.md`, and `[OWNER: one failure the gate caught]`. Never claim tests prove perfection.
- *"GPL compliance / stealing KiCad's work?"* -> Derivative port under GPL-3.0-or-later, full source published, each ported file names its KiCad source, `[OWNER: how the repo credits KiCad]`. Never say "clean room" or "inspired by".
- *"Why not contribute to KiCad?"* -> Goals required a unified command core, wgpu renderer, and Rust memory layout that a mature C++ suite serving millions shouldn't take from one person. KiCad stays the reference and file format. Mention `[OWNER: upstream bugs filed, if any]`.
- *"Benchmarks are unfair / debug KiCad / output differs?"* -> Point to `docs/speed/scoreboard.md` (method, command, spread, slowest ratio `[SLOWEST_RATIO: 0.59]`), explain output equality checks against `kicad-cli` 10.0.8, invite them to run it on their machine.
- *"Unsigned binaries = malware?"* -> Admit not signed/notarized yet; point to SHA-256 checksums and build-from-source instructions.
- *"One maintainer / rug-pull?"* -> GPL-3.0-or-later (anyone can fork), files stay KiCad 10 (zero switching cost), state `[OWNER: paid tier decision]`.
- *"What about autorouting / plugins / KiCad 11?"* -> Interactive push-and-shove router is ported from KiCad; do not promise or demo an autorouter. State `[OWNER: tested plugins]`. Targets KiCad 10.0.8 today; no promises on KiCad 11.

**What never to say:** "PCB design, reimagined." (do not quote the site headline on HN), "KiCad, reimagined", "full replacement", "drop-in", "production ready", "650 tools", "separate programs/executables", "every file round-trips" without counts, anything mocking KiCad, anything about an autorouter or token savings. Never argue about whether AI code "counts".

**Three best real examples to read first:**
1. `Show HN: Atopile – Design circuit boards with code` (`news.ycombinator.com/item?id=39263854`, 595 pts / 292 comments): study how 22 candid maker replies in 3 hours handled routing skepticism.
2. `Ladybird adopts Rust, with help from AI` (`news.ycombinator.com/item?id=47120899`, 1,274 pts / 698 comments): study how human direction and byte-identical output defused the AI-slop charge.
3. `Show HN: Quake ported to safe Rust, playable in browser` (`news.ycombinator.com/item?id=50016312`, 241 pts / 182 comments): study how a pixel-diff harness won respect while unclear credit drew fire.

---

### 3.2 KiCad Forum (`forum.kicad.info`)

**WRITE THIS IN YOUR OWN WORDS.** The KiCad forum Terms of Service forbid machine-generated posts and unwanted commercial content. Post ONE topic in **Projects** or **Community** only after day 4 and only after you finalize `[OWNER: how the repo credits KiCad]`. Update that same topic on future releases; never open duplicate topics.

**Points to cover in order (short, humble, technical):**
1. **Independence, licence, and credit first:** independent project, not affiliated with or endorsed by the KiCad project or LF Projects; GPL-3.0-or-later (same as KiCad); `[OWNER: how the repo credits KiCad]`; KiCad's developers own the design, algorithms, and formats. Acknowledge KiCad's end-of-year fund drive (`https://donate.kicad.org/`) if you choose to link it.
2. **What it is:** file-by-file Rust port of KiCad 10.0.8 (`0.2.0`, early beta, one maintainer) with a single-window wgpu UI and `kicad-cli`-compatible CLI.
3. **File compatibility & verification:** opens KiCad 10 projects and saves in KiCad's format (`[ROUNDTRIP: n identical of m]`), leaves the user's KiCad settings folder untouched, lists every known difference in `docs/deviations.md`.
4. **Honest AI disclosure:** state plainly that `[OWNER: which agents and models]` were used heavily under your direction, gated by `kicad-cli` 10.0.8 diffs.
5. **What you want tested & upstream posture:** ask for reports of any save diff, DRC/ERC mismatch, or rendering difference against KiCad 10.0.8. Mention `[OWNER: upstream bugs filed, if any]` (only if true; otherwise offer to report any KiCad bugs discovered during porting).
6. **Beta warning & platform notes:** keep a backup of real designs; Windows unsigned, macOS unnotarized, Linux needs system `libngspice`; `[OWNER: paid tier decision]`.

**Questions that will come, and the facts that answer them:**
- *"GPL compliance / derivative credit?"* -> Same GPL-3.0-or-later licence, full source on GitHub, every ported file names its KiCad 10.0.8 source, `[OWNER: how the repo credits KiCad]`. Note stock libraries ship under CC-BY-SA 4.0 with exception.
- *"Yet another AI / Claude KiCad tool?"* -> Acknowledge forum fatigue plainly; emphasize Kelvin works completely standalone without any AI client, and MCP (`kelvin mcp --attach`) is optional with accept/reject + undo.
- *"Why fork effort instead of helping KiCad?"* -> Concede the concern; explain why a Rust/wgpu/single-window rewrite could not be a PR to KiCad, and why staying 100% on KiCad's file format keeps KiCad as the center of gravity.
- *"Will this turn closed-source / paid like past forum rug-pulls?"* -> State `[OWNER: paid tier decision]`; GPL-3.0-or-later guarantees the code stays free.
- *"How was AI code reviewed?"* -> Answer truthfully (do not overstate manual line-by-line review of `[LOC_RUST: ~855,000]` lines); point to corpus round-trips, `kicad-cli` oracle diffs, and `docs/deviations.md`.

**What never to say:** No speed taunts or benchmark flexing. Never suggest KiCad is slow, bloated, or old. Never say "agent-native", "PCB design, reimagined.", "full replacement", "drop-in", "separate programs", or anything that pushes users away from KiCad. Never mention an autorouter.

**Three best real examples to read first:**
1. `SpinZero` thread (`forum.kicad.info/t/70262`): read the KiCad developer's exact expectation on GPL source release and credit.
2. `KiCad MCP server` thread (`forum.kicad.info/t/68678`, 31 posts / 3,443 views): read how forum members evaluate external tools constructively.
3. `KiCad AI projects list` (`forum.kicad.info/t/71760`) and fatigue thread (`forum.kicad.info/t/71403`): read the exact mood around AI submissions before writing a word.

---

### 3.3 r/rust

**WRITE THIS IN YOUR OWN WORDS.** r/rust Rule 6 removes submissions appearing to contain AI-generated text, and Rule 7 bans "code dumps" of applications that merely happen to be written in Rust. **Do not post a launch announcement.** Either write a genuine engineering article/text post about ONE hard Rust problem from the port (published on Monday 13:00 UTC, Week 2), OR post a short progress blurb in the pinned weekly *"What's Everyone Working on This Week?"* thread (Day 2, 21:00 UTC). Limit self-promotion to once per week max.

**Pick ONE hard Rust problem for the standalone article (not a feature tour):**
- Option 1: Matching C++ floating-point/integer rounding and serialization order byte-for-byte (`[ROUNDTRIP: n identical of m]`) in Rust.
- Option 2: Porting a large C++ CAD object graph without `Rc<RefCell<_>>` or global state (plain structs, integer nm `geom::V2` coords, arena/index layout).
- Option 3: Build times, workspace layout, and incremental debug loops on a `[LOC_RUST: ~855,000]`-line Rust 2024 codebase.
- Option 4: Designing the `kicad-cli` oracle harness and what `[OWNER: one failure the gate caught]` taught you about C++-to-Rust porting.

**Points to cover in order (engineering article):**
1. **Concrete problem statement:** what breaks in EDA when rounding, geometry order, or S-expression output drifts by even 1 nm.
2. **Design and code walkthrough:** show real Rust code (text, never screenshots per Rule 6) and trade-offs you hit (what Rust helped with, what fought back).
3. **Verification method:** round-trip gate (`[ROUNDTRIP: n identical of m]`) + `kicad-cli` oracle + `docs/deviations.md`.
4. **Honest AI disclosure:** state early and plainly that `[OWNER: which agents and models]` wrote much of the translation under your direction; explain how you prevented unidiomatic slop and where manual intervention was needed.
5. **Measured results (only what supports the engineering point):** e.g. memory/CPU layout effects on command-line jobs (`[BENCH_ENV: Intel Core i9-13900K, Windows, N runs on clean machine]`, Jetson Thor schematic `[MEM_SCH_KICAD: 1,019 MB]` -> `[MEM_SCH_KELVIN: 101 MB]`, DRC `[DRC_KICAD: 48.8 s]` -> `[DRC_KELVIN: 1.83 s]`, slowest ratio `[SLOWEST_RATIO: 0.59]`), or wgpu median CPU frame time (`[FRAME_CPU_MEDIAN: 2.8 ms]`, GPU unmeasured).
6. **Context link:** brief note at the end linking Kelvin (`https://github.com/hridaya423/kelvin`), GPL-3.0-or-later, early beta, independent of KiCad, `[OWNER: how the repo credits KiCad]`.

**Questions that will come, and the facts that answer them:**
- *"Is this AI-generated Rust slop / unsafe everywhere?"* -> Point to the actual repo crates, workspace rules (no `Rc<RefCell<_>>`, typed errors at boundaries), and honest count of where `unsafe` exists if any. Never bluff.
- *"Why didn't you use X crate / why port C++ idioms?"* -> Explain the exact-port rule (matching KiCad 10.0.8 rounding/order so files round-trip cleanly).
- *"Benchmarks without cargo profile / unfair C++ comparison?"* -> Share exact build profile, `docs/speed/scoreboard.md` command, slowest ratio `[SLOWEST_RATIO: 0.59]`, and invite reproduction.

**What never to say:** Never frame it as "check out my new app". Never hide AI use. Never paste code screenshots. Never claim "blazing fast" or "memory safety solved everything". Never mention an autorouter or "650 tools".

**Three best real examples to read first:**
1. `ty 1.0, a type checker in Rust` (`reddit.com/comments/1yacsn6`, 477 pts): concrete technical milestone with zero fluff.
2. `A Rust rewrite with benchmarks` (`reddit.com/comments/1su79cl`, 424 pts): transparent methodology and honest trade-offs.
3. `KiCad IPC bindings` (`reddit.com/comments/1rakpnx`, 52 pts), plus read the mood check `"Vibe-coding Rust slop at work is killing my motivation"` (`reddit.com/comments/1ya27yk`, 1,212 pts) so you match the room's allergy to hype.

---

### 3.4 r/mcp

**WRITE THIS IN YOUR OWN WORDS.** r/mcp Rule 2 bans AI-generated slop ("Such content will result in a ban"), Rule 3 requires clear authorship disclosure, and Rule 4 requires the `Showcase` flair. Attach the short native agent video (Asset A3, 20 to 40 s) and keep the body around 150 words.

**Points to cover in order:**
1. **Authorship disclosure & the design problem:** state plainly that you built Kelvin (free, GPL-3.0-or-later, early beta, independent of KiCad) and that the MCP problem was exposing a full desktop PCB editor without drowning the model's context window.
2. **The four-tool surface (lead engineering choice):** explain why default `kelvin mcp` exposes exactly four tools: `open` (design digest), `do` (apply script/command batch, then automatically run DRC and ERC and report what got better or worse), `render` (image of board or sheet), `search` (discover commands).
3. **Attached mode & safety (`kelvin mcp --attach`):** explain what the video shows (`[OWNER: agent edit shown in clip]`): agent connects to the running app window, every change arrives as an accept/reject proposal, and undo reverts it. Works with Claude Code, Codex, Cursor, or any MCP client (`kelvin ax setup --install claude-code`).
4. **Why engine speed matters to MCP:** command-line DRC on the Jetson AGX Thor demo board runs in `[DRC_KELVIN: 1.83 s]` vs `[DRC_KICAD: 48.8 s]` in `kicad-cli`, so `do` returns check feedback inside the tool loop.
5. **Honest status & links:** early beta, one maintainer, built with `[OWNER: which agents and models]`, keep a copy of real boards, `https://github.com/hridaya423/kelvin`.

**Questions that will come, and the facts that answer them:**
- *"Why 4 tools instead of one tool per command?"* -> Context budget and discoverability: `search` finds commands on demand, `do` batches them and automatically returns DRC/ERC deltas so the agent doesn't forget to check its work.
- *"Can an agent corrupt my open board?"* -> In `--attach` mode, changes are proposals you accept or reject, backed by undo; files stay standard KiCad 10 format; still early beta so keep backups.
- *"Does it need KiCad running?"* -> No; Kelvin is a standalone Rust binary (early beta port of KiCad 10.0.8) that reads/writes KiCad 10 projects directly.

**What never to say:** Never boast about a large tool count (never say "650 tools"). Never claim token savings percentages. Never mention an autorouter. Never post a waitlist or marketing landing page without working downloads (Rule 1).

**Three best real examples to read first:**
1. `Skills over MCP, "I built something similar"` (`reddit.com/comments/1y4utyx`, 179 pts): architectural trade-offs beat feature lists.
2. `MCP server for agents to hand each other work` (`reddit.com/comments/1yc6xww`, 175 pts): crisp problem/design framing.
3. `Web search and fetch MCP` (`reddit.com/comments/1y9a28n`, 133 pts): small, clear tool surface explained plainly.

---

## 4. Drafts to rewrite (Rewrite in your own words before posting)

### 4.1 r/PCB

> **REWRITE IN YOUR OWN WORDS BEFORE POSTING.**

- **Venue:** r/PCB (Day 1, 18:00 UTC, ONLY if HN found no install or data-loss fault; otherwise Day 3, 15:00 UTC).
- **Format:** Image gallery (Asset A5: dense real board screenshot first, plus schematic, 3D, DRC result). Video upload is disabled on r/PCB.
- **Length limit:** 120 to 200 words.
- **Rule that governs it:** Only rule: no links blatantly selling EMS; press releases OK. Community is sharp on routing quality and wary of "vibecoded" tools. Lead with the board on screen and KiCad 10 file compatibility. Disclose author, beta, and AI use in one sentence in the body. Never mention agents in the title. Never show an autorouted board.

**Three openings:**
1. *Opening A:* `I have been porting KiCad 10.0.8 to Rust so I can open my existing KiCad 10 boards in one window, run faster checks, and save straight back to KiCad.`
2. *Opening B:* `Screenshots are KiCad's demo boards opened directly in Kelvin 0.2.0, an independent Rust port of KiCad 10.0.8 that reads and writes KiCad 10 files without converting anything.`
3. *Opening C:* `Nothing converts and you can open the saved file right back in KiCad 10.`

**Pick:** Opening B.
**Why it beat the others:** It immediately explains what the reader is looking at in the gallery so nobody mistakes the screenshots for renders or an unrelated layout.

**Title:** `Kelvin 0.2.0: open-source Rust port of KiCad 10.0.8 that opens and saves KiCad 10 projects as-is`

**Draft body** (~168 words excluding owner slots)
Screenshots are KiCad's demo boards opened directly in Kelvin 0.2.0, an independent Rust port of KiCad 10.0.8 that reads and writes KiCad 10 files without converting anything.

[OWNER: one personal reason you started this]

Board, Schematic, Gerber, 3D, Footprint and Symbol are views inside one wgpu window, with a command palette for commands and parts. It includes the ported push-and-shove router, zone fill, DRC/ERC, SPICE simulation, 3D viewer, jobsets, Plugin and Content Manager, and importers for 11 other tools (Altium, Allegro, Eagle, EasyEDA, etc.).

On command-line jobs on KiCad's Jetson AGX Thor baseboard (`[BENCH_ENV: Intel Core i9-13900K, Windows, N runs on clean machine]`), DRC runs in [DRC_KELVIN: 1.83 s] vs [DRC_KICAD: 48.8 s] in `kicad-cli` 10.0.8, and Gerber export runs in [GERBER_KELVIN: 1.20 s] vs [GERBER_KICAD: 14.3 s] (`docs/speed/scoreboard.md`). Corpus round-trip check: `[ROUNDTRIP: n identical of m]`.

Disclosure: I am the sole maintainer, and I built this with heavy use of [OWNER: which agents and models] behind `kicad-cli` output diffs. Free, GPL-3.0-or-later, early beta, not affiliated with or endorsed by KiCad. Keep a copy of any board that matters.

https://github.com/hridaya423/kelvin

---

### 4.2 EEVblog Forum (`PCB/EDA/CAD` board only)

> **REWRITE IN YOUR OWN WORDS BEFORE POSTING.**

- **Venue:** EEVblog Forum, `PCB/EDA/CAD` board (`https://www.eevblog.com/forum/eda/`). **Never** cross-post to the KiCad board or AI board. Reply to this same thread for future releases.
- **Format:** One text thread with 3 screenshots (board, schematic, DRC result).
- **Length limit:** 200 to 300 words.
- **Rule that governs it:** No duplicate cross-posting across boards. Expect healthy hardware-engineer skepticism. Lead with importers, local offline use (verify `[OWNER: offline check]` before claiming), and KiCad 10 file compatibility. Include download links, platform notes, and known gaps.

**Three openings:**
1. *Opening A:* `Sharing an early beta of Kelvin (0.2.0), a free local PCB editor written in Rust that opens and saves KiCad 10 projects and imports 11 other EDA formats.`
2. *Opening B:* `I have been working on a standalone, GPL-3.0 Rust port of KiCad 10.0.8 called Kelvin, and I would appreciate real-world testing from people with messy boards.`
3. *Opening C:* `For anyone who wants a single-window local PCB tool that stays 100% on KiCad 10's file format, I just put up Kelvin 0.2.0 beta.`

**Pick:** Opening A.
**Why it beat the others:** EEVblog readers check three things first: free, runs locally without cloud lock-in, and what existing files it can open.

**Title:** `Kelvin 0.2.0 (beta) - free GPL-3.0 Rust port of KiCad 10.0.8, native KiCad 10 files + 11 importers`

**Draft body** (~235 words excluding owner slots)
Sharing an early beta of Kelvin (0.2.0), a free local PCB editor in Rust that opens and saves KiCad 10 projects and imports 11 other formats (Altium, Allegro, CADSTAR, Eagle, EasyEDA, EasyEDA Pro, Fabmaster, gEDA, LTspice, PADS, P-CAD). [OWNER: offline check]

[OWNER: one personal reason you started this]

- **Files:** File-by-file port of KiCad 10.0.8 keeping KiCad's format, rounding, and ordering so you can switch back anytime. Checked against KiCad's corpus (`[ROUNDTRIP: n identical of m]`) and `kicad-cli` 10.0.8 outputs; differences are in `docs/deviations.md`.
- **Tools:** One wgpu window (Board, Schematic, Gerber, 3D, Footprint, Symbol), command palette, push-and-shove router, zone fill, DRC/ERC, SPICE, jobsets, and Plugin and Content Manager. Optional `kelvin mcp --attach` for undoable agent proposals, though the app runs standalone.
- **CLI speed:** `kelvin` takes `kicad-cli` arguments. On KiCad's Jetson AGX Thor board (`[BENCH_ENV: Intel Core i9-13900K, Windows, N runs on clean machine]`), CLI DRC runs in [DRC_KELVIN: 1.83 s] vs [DRC_KICAD: 48.8 s] and Gerber export in [GERBER_KELVIN: 1.20 s] vs [GERBER_KICAD: 14.3 s] (`docs/speed/scoreboard.md`).

**Known gaps and caveats:**
- Early beta, one maintainer, built heavily with [OWNER: which agents and models] behind the `kicad-cli` oracle. Keep a backup of important boards.
- Independent GPL-3.0-or-later project, not endorsed by KiCad. [OWNER: how the repo credits KiCad]
- **Builds:** Windows x64 (unsigned: SmartScreen -> More info -> Run anyway), macOS Apple silicon (unnotarized: `xattr -dr com.apple.quarantine /Applications/Kelvin.app`), Linux x86_64 (glibc 2.35+, system `libngspice`).

Source & downloads: https://github.com/hridaya423/kelvin | https://trykelvin.app

[3 screenshots attached: board, schematic, DRC result]

If it mishandles a real board or diffs on re-save against KiCad 10.0.8, please reply here or file an issue.

[OWNER: your name]

---

## 5. Other languages (`reach.md` Section B)

Every non-English tip below is for a venue that `reach.md` Section B marks **GO** and that does not ban machine-written or machine-translated text. Every tip carries the required label.

### 5.1 China

#### 阮一峰 科技爱好者周刊 (`github.com/ruanyf/weekly`, GitHub issue, 2 lines + screenshot)
> **machine-translated, have a native reader check before sending**

Kelvin 0.2.0：用 Rust 逐文件移植 KiCad 10.0.8 的开源 PCB 设计工具（GPL-3.0-or-later，独立项目，早期测试版），可直接打开和保存 KiCad 10 工程，单窗口集成电路板、原理图、Gerber、3D 视图与 MCP 服务（`kelvin mcp --attach`，支持撤销）。
在 KiCad 自带的 Jetson AGX Thor 演示板上，命令行 DRC 从 [DRC_KICAD: 48.8 s] 降至 [DRC_KELVIN: 1.83 s]（测试方法见 `docs/speed/scoreboard.md`）：https://github.com/hridaya423/kelvin （附图：[OWNER: media link]）

#### HelloGitHub (`github.com/521xueweihan/HelloGitHub/issues`, repo link + 1 paragraph)
> **machine-translated, have a native reader check before sending**

项目地址：https://github.com/hridaya423/kelvin
Kelvin（0.2.0 早期测试版）是一款使用 Rust 逐文件移植 KiCad 10.0.8 的免费开源 PCB 设计工具（GPL-3.0-or-later，独立项目，与 KiCad 官方无隶属关系，由单人借助 [OWNER: which agents and models] 开发并以 `kicad-cli` 10.0.8 输出对比和文件往返校验 `[ROUNDTRIP: n identical of m]` 把关）。它直接读写 KiCad 10 工程文件且无需转换，将电路板、原理图、Gerber、3D、封装和符号视图整合到单个 wgpu 窗口中，支持 11 种其他 EDA 格式导入，命令行兼容 `kicad-cli` 参数（Jetson AGX Thor 演示板命令行 DRC 从 [DRC_KICAD: 48.8 s] 缩短至 [DRC_KELVIN: 1.83 s]），并内置 `kelvin mcp --attach` 供 AI 代理在当前打开的电路板上提交可撤销的修改建议。支持 Windows x64、Apple silicon macOS 和 Linux x86_64，重要工程请保留备份。

#### GitHubDaily (`github.com/GitHubDaily/GitHubDaily/issues/new`, one-line description)
> **machine-translated, have a native reader check before sending**

自荐开源项目 Kelvin（https://github.com/hridaya423/kelvin ）：基于 Rust 逐文件移植 KiCad 10.0.8 的免费单窗口 PCB 设计工具（GPL-3.0 早期测试版，独立项目），原样读写 KiCad 10 工程、兼容 `kicad-cli` 命令行（Jetson 演示板 DRC [DRC_KICAD: 48.8 s] -> [DRC_KELVIN: 1.83 s]），并内置支持确认与撤销的 MCP 服务。

#### Bilibili (1 to 3 min screen demo title + short description)
> **machine-translated, have a native reader check before sending**

标题：同一块 KiCad 10 电路板左右同屏跑 DRC，用 Rust 移植的开源 PCB 工具（附撤销式 AI 代理演示）
简介：视频演示开源项目 Kelvin 0.2.0（GPL-3.0-or-later，独立项目，早期测试版，单人维护）。直接打开和保存 KiCad 10 工程，无需转换，可在 KiCad 中直接继续打开。单窗口 wgpu 画布，支持 11 种常见 EDA 格式导入，并内置 `kelvin mcp --attach`（修改需手动确认，可一键撤销）。项目借助 [OWNER: which agents and models] 开发，通过 `kicad-cli` 10.0.8 对比校验。重要设计请做好备份。源码与下载：https://github.com/hridaya423/kelvin

### 5.2 Japan

#### GIGAZINE (`gigazine.net/news/contact3/`, short facts + images)
> **machine-translated, have a native reader check before sending**
> （注：この投稿は機械翻訳を使用しています。）

KiCad 10.0.8 をファイル単位で Rust に移植した無料のオープンソース PCB 設計ツール「Kelvin 0.2.0」（GPL-3.0-or-later、独立プロジェクト、早期ベータ版、単一メンテナ）を公開しました。KiCad 10 プロジェクトを変換なしでそのまま開閉でき、KiCad 形式で保存するためいつでも KiCad に戻せます。基板・回路図・ガーバー・3D・フットプリント・シンボルを単一の wgpu ウィンドウに統合し、`kicad-cli` 互換 CLI や、開いている基板上で承認・取り消し可能な編集提案を行う MCP サーバー（`kelvin mcp --attach`）を備えています。開発には [OWNER: which agents and models] を大きく活用し、`kicad-cli` 10.0.8 との出力比較および往復帰還テスト（`[ROUNDTRIP: n identical of m]`）で検証しています。Jetson AGX Thor デモ基板のコマンドライン DRC は [DRC_KICAD: 48.8 s] から [DRC_KELVIN: 1.83 s] に短縮されました（測定手法は `docs/speed/scoreboard.md`）。Windows x64（未署名）、Apple silicon macOS（未公証）、Linux x86_64 対応。リポジトリ：https://github.com/hridaya423/kelvin 画像・動画：[OWNER: media link]

#### FabScene (`fabscene.com/about/`, reader submission: what it changes for makers)
> **machine-translated, have a native reader check before sending**
> （注：この投稿は機械翻訳を使用しています。）

KiCad 10 のプロジェクトファイルを変換せずにそのまま開いて保存できる、Rust 製の無料 PCB 設計ツール「Kelvin 0.2.0」（GPL-3.0-or-later、KiCad 非公式の独立プロジェクト、早期ベータ版）を公開しました。メイカーにとって大きいのは、回路図・基板・3D・ガーバーなどを 1 つのウィンドウで切り替えられる点と、既存ファイル形式を保ったまま処理時間を短縮できる点です（Jetson AGX Thor デモ基板のコマンドライン DRC は [DRC_KICAD: 48.8 s] → [DRC_KELVIN: 1.83 s]）。Altium、Eagle、EasyEDA など 11 種のツールからのインポートにも対応します。AI コーディングエージェント（[OWNER: which agents and models]）を活用して移植し、`kicad-cli` 10.0.8 との出力一致で検証しています。大切な基板データはバックアップの上でお試しください。https://github.com/hridaya423/kelvin （画像：[OWNER: media link]）

#### 窓の杜 (`forest.watch.impress.co.jp/docs/info/contact.html`, free-software announcement)
> **machine-translated, have a native reader check before sending**
> （注：このご連絡は機械翻訳を使用しています。）

Windows x64 / Apple silicon macOS / Linux x86_64 向けの無料・オープンソース PCB 設計ソフト「Kelvin 0.2.0」（GPL-3.0-or-later、早期ベータ版）をリリースしました。KiCad 10.0.8 のエンジンを Rust へ逐ファイル移植した独立プロジェクト（KiCad 公式の提携・推奨ではありません）で、KiCad 10 プロジェクトを変換なしで読み込み・保存できます。6 種類のエディタービューを 1 ウィンドウ（wgpu 描画）に統合し、`kicad-cli` 互換のコマンドライン処理（Jetson AGX Thor デモ基板の DRC：[DRC_KICAD: 48.8 s] → [DRC_KELVIN: 1.83 s]）と、承認・アンドゥ対応の MCP サーバー（`kelvin mcp --attach`）を内蔵しています。Windows 版は未署名のため SmartScreen の確認が必要です。詳細・ダウンロード：https://github.com/hridaya423/kelvin

### 5.3 Korea and India

#### GeekNews Show GN (`news.hada.io`, title `name - core function`; post ONLY if the owner can answer replies)
> **machine-translated, have a native reader check before sending**
> (참고: 본문은 기계 번역을 거쳤습니다. 댓글 질문에는 직접 답변하겠습니다.)

제목: `Show GN: Kelvin - KiCad 10 파일을 그대로 열고 저장하는 Rust 기반 오픈소스 PCB 설계 도구`

KiCad 10.0.8을 파일 단위로 Rust에 이식한 무료 오픈소스 PCB 설계 도구 Kelvin 0.2.0(GPL-3.0-or-later, 1인 메인테이너, 초기 베타, KiCad 공식과 무관한 독립 프로젝트)을 공개합니다.
- KiCad 10 프로젝트를 변환 없이 그대로 열고 KiCad 형식으로 저장해 언제든 KiCad로 돌아갈 수 있습니다.
- 회로도·PCB·거버·3D·풋프린트·심볼을 단일 wgpu 창에 통합했고, Altium·Eagle·EasyEDA 등 11개 툴 임포트를 지원합니다.
- `kicad-cli` 호환 CLI를 제공하며, Jetson AGX Thor 데모 보드 기준 커맨드라인 DRC가 [DRC_KICAD: 48.8 s]에서 [DRC_KELVIN: 1.83 s]로 줄었습니다(전체 측정 방법: `docs/speed/scoreboard.md`).
- `kelvin mcp --attach`로 Claude Code·Codex·Cursor 같은 MCP 클라이언트가 열린 보드에서 승인/실행취소 기반 편집을 제안할 수 있습니다(기본 4개 도구: `open`, `do`, `render`, `search`).
- [OWNER: which agents and models]를 적극 활용해 이식했고, `kicad-cli` 10.0.8 출력 비교 및 바이트 동일 라운드트립(`[ROUNDTRIP: n identical of m]`)으로 검증했습니다. 중요한 보드는 반드시 백업을 유지해 주세요.

저장소: https://github.com/hridaya423/kelvin | 사이트: https://trykelvin.app

#### Hindi YouTube pitch (`sm Tronics`, `edtechsm@gmail.com`; short phone-readable note)
> **machine-translated, have a native reader check before sending**

Subject: `Free Rust PCB editor for KiCad 10 files (not a paid offer)`

नमस्ते [Name],

यह कोई पेड ऑफर या स्पॉन्सरशिप नहीं है। मैं Kelvin 0.2.0 शेयर कर रहा हूँ, जो एक फ्री, ओपन-सोर्स (GPL-3.0-or-later) Rust PCB डिजाइन टूल है जो KiCad 10 प्रोजेक्ट्स को बिना किसी कन्वर्जन के खोलता और सेव करता है (यह एक स्वतंत्र अर्ली बीटा प्रोजेक्ट है, KiCad से संबद्ध नहीं)।

इसमें Board, Schematic, Gerber और 3D एक ही विंडो में हैं, और `kelvin mcp --attach` से AI एजेंट लाइव बोर्ड पर Undo के साथ बदलाव सुझा सकता है।

30 सेकंड की क्लिप: [OWNER: media link]
डाउनलोड और सोर्स: https://github.com/hridaya423/kelvin

[OWNER: your name]

*(Note on Taiwan YouTube: marked GO to pitch in `reach.md` B3, but DavidHuangLab has no printed contact route in C4; do not hunt for unprinted addresses.)*

### 5.4 Europe

#### heise online / c't / Make (`kontakt@heise.de` and Make editor-in-chief address in imprint)
> **machine-translated, have a native reader check before sending**
> *(Hinweis: Dieser Hinweis wurde maschinell ins Deutsche übersetzt.)*

Betreff: `Kelvin 0.2.0: Freier Rust-Port von KiCad 10.0.8 (GPL-3.0, frühe Beta)`

Guten Tag,

im Anschluss an Ihre Berichterstattung über Rust-Portierungen möchte ich auf Kelvin 0.2.0 hinweisen: eine freie, dateiweise Rust-Portierung von KiCad 10.0.8 ([LOC_RUST: ~855,000] Zeilen, GPL-3.0-or-later, unabhängiges Ein-Personen-Projekt, nicht mit KiCad verbunden). Kelvin öffnet KiCad-10-Projekte ohne Konvertierung und speichert wieder im KiCad-Format (`[ROUNDTRIP: n identical of m]`), vereint Leiterplatte, Schaltplan, Gerber, 3D, Footprint und Symbol in einem wgpu-Fenster und bietet eine `kicad-cli`-kompatible Kommandozeile sowie einen MCP-Server (`kelvin mcp --attach`, Vorschläge mit Rückgängig-Funktion). Die Portierung entstand mit starkem Einsatz von [OWNER: which agents and models], geprüft über Ausgabevergleiche gegen `kicad-cli` 10.0.8. Auf dem Jetson-AGX-Thor-Demoboard sank der Kommandozeilen-DRC von [DRC_KICAD: 48.8 s] auf [DRC_KELVIN: 1.83 s] (Methodik: `docs/speed/scoreboard.md`). Frühe Beta für Windows x64 (unsigniert), Apple-Silicon-macOS (nicht notarisiert) und Linux x86_64.

Repository & Benchmarks: https://github.com/hridaya423/kelvin
Clip/Screenshots: [OWNER: media link]

Freundliche Grüße,
[OWNER: your name]

#### Golem (`redaktion@golem.de`)
> **machine-translated, have a native reader check before sending**
> *(Hinweis: Dieser Hinweis wurde maschinell ins Deutsche übersetzt.)*

Betreff: `Themenvorschlag: KiCad 10.0.8 als GPL-3.0-Rust-Port (Kelvin 0.2.0 Beta)`

Hallo Redaktion,

mit Kelvin 0.2.0 ist eine frühe Beta-Version einer dateiweisen Rust-Portierung von KiCad 10.0.8 erschienen (GPL-3.0-or-later, unabhängig vom KiCad-Projekt, ein Betreuer). Bestehende KiCad-10-Projekte öffnen ohne Konvertierung und lassen sich jederzeit wieder in KiCad bearbeiten (`[ROUNDTRIP: n identical of m]`). Alle sechs Ansichten laufen in einem wgpu-Fenster; Kommandozeilen-Jobs gegen `kicad-cli` 10.0.8 liefen auf KiCads Demoboards durchgehend schneller (Jetson AGX Thor DRC: [DRC_KICAD: 48.8 s] auf [DRC_KELVIN: 1.83 s], Details in `docs/speed/scoreboard.md`). Erstellt mit starkem Einsatz von [OWNER: which agents and models] unter Prüfung gegen `kicad-cli` 10.0.8; zusätzlich integriert ist ein MCP-Server mit Bestätigungs- und Rückgängig-Workflow (`kelvin mcp --attach`). Builds für Windows x64, Apple-Silicon-macOS und Linux x86_64.

GitHub: https://github.com/hridaya423/kelvin | Medien: [OWNER: media link]

Viele Grüße,
[OWNER: your name]

#### Korben (`korben.info/contact/`, French or English, short + one visual)
> **machine-translated, have a native reader check before sending**
> *(Note : ce message a été traduit automatiquement.)*

Bonjour,

Je vous partage Kelvin 0.2.0, un outil libre de conception de PCB écrit en Rust (GPL-3.0-or-later, bêta précoce, projet indépendant non affilié à KiCad) qui porte KiCad 10.0.8 fichier par fichier. Il ouvre les projets KiCad 10 sans conversion et enregistre au format KiCad, réunit schéma, PCB, Gerber, 3D, empreintes et symboles dans une seule fenêtre wgpu, et inclut un serveur MCP (`kelvin mcp --attach`) où chaque modification proposée est validée ou annulée par l'utilisateur. Développé avec l'aide importante de [OWNER: which agents and models] et vérifié face à `kicad-cli` 10.0.8 (`[ROUNDTRIP: n identical of m]`) ; sur la carte de démo Jetson AGX Thor, le DRC en ligne de commande passe de [DRC_KICAD: 48.8 s] à [DRC_KELVIN: 1.83 s].

Dépôt : https://github.com/hridaya423/kelvin
Visuel : [OWNER: media link]

[OWNER: your name]

#### Elektor (`elektormagazine.com/pages/Contact-us`, English editorial tip per `reach.md` B4)
*(English route, no machine translation needed.)*

Subject: `Editorial tip: Kelvin 0.2.0, an independent GPL-3.0 Rust port of KiCad 10.0.8`

Hello Elektor editors,

Sharing a news tip for PCB readers: Kelvin 0.2.0 (early beta, GPL-3.0-or-later, independent project not affiliated with KiCad) is a file-by-file Rust port of KiCad 10.0.8 that opens and saves KiCad 10 projects unchanged and imports 11 other EDA formats (Altium, Allegro, Eagle, EasyEDA, etc.). Board, Schematic, Gerber, 3D, Footprint and Symbol share one wgpu window, and command-line DRC on KiCad's Jetson AGX Thor demo board drops from [DRC_KICAD: 48.8 s] to [DRC_KELVIN: 1.83 s] (`docs/speed/scoreboard.md`). Built with heavy use of [OWNER: which agents and models] and verified against `kicad-cli` 10.0.8 (`[ROUNDTRIP: n identical of m]`). Windows x64, Apple silicon macOS and Linux x86_64.

Repo: https://github.com/hridaya423/kelvin | Media: [OWNER: media link]

[OWNER: your name]

### 5.5 Spanish, Portuguese, and Turkish

#### Genbeta and Xataka (`genbeta.com/contacto`, `contacto@` on Xataka; tip with one image)
> **machine-translated, have a native reader check before sending**
> *(Nota: este mensaje está traducido automáticamente.)*

Hola,

Les comparto una pista sobre Kelvin 0.2.0: una herramienta libre de diseño de placas PCB escrita en Rust (GPL-3.0-or-later, beta temprana, proyecto independiente no afiliado a KiCad) que porta KiCad 10.0.8 archivo por archivo. Abre proyectos de KiCad 10 sin convertir nada y guarda en el mismo formato para poder volver a KiCad en cualquier momento. Reúne placa, esquemático, Gerber, 3D, huellas y símbolos en una sola ventana wgpu, e incluye un servidor MCP (`kelvin mcp --attach`) con cambios propuestos que el usuario acepta o deshace. Construido con uso intensivo de [OWNER: which agents and models] y verificado contra `kicad-cli` 10.0.8 (`[ROUNDTRIP: n identical of m]`): en la placa de demostración Jetson AGX Thor, el DRC por línea de comandos baja de [DRC_KICAD: 48.8 s] a [DRC_KELVIN: 1.83 s] (`docs/speed/scoreboard.md`). Disponible para Windows x64, macOS Apple silicon y Linux x86_64.

Repositorio: https://github.com/hridaya423/kelvin | Imagen: [OWNER: media link]

[OWNER: your name]

#### Hipertextual (`hipertextual.com/contacto/`, short tip)
> **machine-translated, have a native reader check before sending**
> *(Nota: texto traducido automáticamente.)*

Hola, les comparto el lanzamiento en beta temprana de Kelvin 0.2.0, un port libre en Rust de KiCad 10.0.8 (GPL-3.0-or-later, proyecto independiente) que abre y guarda proyectos de KiCad 10 sin conversión en una sola ventana GPU, reduce el DRC por consola en la placa demo Jetson AGX Thor de [DRC_KICAD: 48.8 s] a [DRC_KELVIN: 1.83 s] y añade un servidor MCP con confirmación y deshacer (`kelvin mcp --attach`). Desarrollado con [OWNER: which agents and models] y validado frente a `kicad-cli` 10.0.8: https://github.com/hridaya423/kelvin (Imagen: [OWNER: media link]).

#### Embarcados (`embarcados.com.br/contato/`, Portuguese tip/article note)
> **machine-translated, have a native reader check before sending**
> *(Nota: mensagem traduzida automaticamente.)*

Olá equipe do Embarcados,

Compartilho uma sugestão de pauta para leitores de hardware: Kelvin 0.2.0, uma ferramenta livre de projeto de PCB em Rust (GPL-3.0-or-later, beta inicial, projeto independente sem vínculo com o KiCad) que porta o KiCad 10.0.8 arquivo por arquivo. Ele abre e salva projetos do KiCad 10 sem conversão, reúne placa, esquemático, Gerber, 3D, footprints e símbolos em uma janela wgpu, importa 11 outros formatos (Altium, Eagle, EasyEDA etc.) e traz um servidor MCP (`kelvin mcp --attach`) onde cada alteração proposta pelo agente pode ser aceita ou desfeita. Construído com uso intenso de [OWNER: which agents and models] e verificado contra o `kicad-cli` 10.0.8 (`[ROUNDTRIP: n identical of m]`): no baseboard Jetson AGX Thor, o DRC via linha de comando cai de [DRC_KICAD: 48.8 s] para [DRC_KELVIN: 1.83 s] (`docs/speed/scoreboard.md`).

Repositório: https://github.com/hridaya423/kelvin | Mídia: [OWNER: media link]

[OWNER: your name]

#### TabNews (`tabnews.com.br`, title must start with `Pitch`)
> **machine-translated, have a native reader check before sending**
> *(Nota: texto traduzido automaticamente; revise antes de publicar.)*

Título: `Pitch: Kelvin 0.2.0, editor de PCB livre em Rust compatível com projetos KiCad 10`

Publiquei o Kelvin 0.2.0 (beta inicial, GPL-3.0-or-later, projeto independente sem vínculo com o KiCad): um port arquivo por arquivo do KiCad 10.0.8 em Rust ([LOC_RUST: ~855,000] linhas). Ele abre projetos KiCad 10 sem converter nada e salva de volta no formato do KiCad, reúne placa, esquemático, Gerber, 3D, footprints e símbolos em uma janela wgpu e aceita os mesmos comandos do `kicad-cli` (no Jetson AGX Thor demo, o DRC em linha de comando caiu de [DRC_KICAD: 48.8 s] para [DRC_KELVIN: 1.83 s], tabela em `docs/speed/scoreboard.md`). Também inclui `kelvin mcp --attach` para agentes proporem edições com confirmação e desfazer. Feito com uso intenso de [OWNER: which agents and models] e validado contra o `kicad-cli` 10.0.8 (`[ROUNDTRIP: n identical of m]`). Mantenha backup de placas importantes.

Repositório: https://github.com/hridaya423/kelvin | Site: https://trykelvin.app

#### Diolinux (`diolinux.com.br/contato`, "Sugestões de pauta")
> **machine-translated, have a native reader check before sending**
> *(Nota: sugestão traduzida automaticamente.)*

Sugestão de pauta: Kelvin 0.2.0 é um editor de placas PCB gratuito e open source (GPL-3.0-or-later, beta inicial, independente do KiCad) escrito em Rust com pacote nativo para Linux x86_64 (glibc 2.35+, `libngspice` do sistema), além de Windows e macOS Apple silicon. Ele abre e salva projetos KiCad 10 sem conversão em uma única janela GPU (wgpu) e venceu o `kicad-cli` 10.0.8 nos [JOBS_COUNT: 138] testes de linha de comando medidos (DRC do Jetson AGX Thor de [DRC_KICAD: 48.8 s] para [DRC_KELVIN: 1.83 s]). Desenvolvido com [OWNER: which agents and models] e verificado contra o próprio `kicad-cli`: https://github.com/hridaya423/kelvin

#### DonanımHaber (`bulten@donanimhaber.com`, press note)
> **machine-translated, have a native reader check before sending**
> *(Not: Bu metin makine çevirisi ile hazırlanmıştır.)*

Konu: `Kelvin 0.2.0: KiCad 10 uyumlu, Rust ile yazılmış açık kaynaklı PCB tasarım aracı (Beta)`

Merhaba,

KiCad 10.0.8'in Rust diline dosya bazında uyarlanan ücretsiz ve açık kaynaklı (GPL-3.0-or-later) erken beta sürümü Kelvin 0.2.0 yayınlandı (KiCad projesinden bağımsız, tek geliştirici). Kelvin, mevcut KiCad 10 projelerini dönüştürmeden açıp yine KiCad biçiminde kaydediyor; kart, şema, Gerber, 3D, kılıf ve sembol görünümlerini tek bir wgpu penceresinde topluyor. Komut satırı testlerinde KiCad'in Jetson AGX Thor demo kartındaki DRC süresi [DRC_KICAD: 48.8 s] yerine [DRC_KELVIN: 1.83 s] olarak ölçüldü (yöntem: `docs/speed/scoreboard.md`). [OWNER: which agents and models] desteğiyle geliştirildi ve `kicad-cli` 10.0.8 çıktılarıyla karşılaştırılarak doğrulandı. Windows x64, Apple silicon macOS ve Linux x86_64 sürümleri mevcut.

Kaynak ve indirme: https://github.com/hridaya423/kelvin | Görsel: [OWNER: media link]

[OWNER: your name]

### 5.6 Non-English venues skipped (and why)

| Venue | Region | Verdict in `reach.md` | Reason skipped |
|---|---|---|---|
| V2EX 分享创造 | China | CAUTION | Bans AI-generated content; requires a human Chinese writer. |
| linux.do | China | CAUTION / SKIP | Bans AI-written or AI-polished promotion; requires a human Chinese writer. |
| 电子发烧友 elecfans | China | CAUTION | Forum rules not read. |
| EEWorld, 面包板 | China | CAUTION | Rules not found. |
| 嘉立创 立创开源硬件平台 | China | SKIP | Hosts hardware projects for JLC's own EDA; no software tool route. |
| 掘金 Juejin, 知乎 Zhihu, OSCHINA / Gitee | China | CAUTION | Low verified reach or unread submission rules. |
| 少数派 sspai | China | SKIP | Returns fully AI-written submissions. |
| 微信公众号 | China | CAUTION | No cold submission route; human-author policy. |
| Hatena Bookmark | Japan | GO (indirect) | Community bookmarking only; never self-submit or bookmark-farm. |
| Zenn, Qiita, Publickey, elchika, X (JA) | Japan | CAUTION | Promo-primary posts discouraged, unread rules, or requires Japanese reply capacity. |
| ProtoPedia | Japan | SKIP | Works/prototype gallery, poor fit. |
| Clien | Korea | SKIP | Promotion restricted to corporate members. |
| OKKY, Naver cafés | Korea | SKIP | Membership barriers; no electronics fit verified. |
| PTT Electronics, iThome | Taiwan | CAUTION | Account barriers or tip route unverified. |
| Taiwan YouTube (DavidHuangLab) | Taiwan | GO to pitch | No printed contact route in `reach.md` C4. |
| Hong Kong forums | Hong Kong | SKIP | None verified. |
| PCB Cupid, IndiaFOSS | India | CAUTION | Rules unread / conference CFP (later, not launch day). |
| mikrocontroller.net | Germany | CAUTION | Requires human German speaker; terms unread; bans unchecked AI answers. |
| LinuxFr dépêche | France | CAUTION / SKIP | Community voted 77% against AI-generated content; needs a human French writer. |
| Journal du hacker | France | CAUTION | Invitation only. |
| elektroda.pl | Poland | CAUTION | Rules unread; reported ban on AI text. |
| Wykop | Poland | SKIP | Rules unread; low fit. |
| Mia Mamma Usa Linux | Italy | CAUTION | Low reach; article proposal only. |
| Tweakers, Circuitsonline | Netherlands | CAUTION | Tip route or forum rules unverified. |
| Menéame | Spain | CAUTION | Low reach; strict anti-spam. |
| KiCad Brasil | Brazil | CAUTION | Forum rules unread. |
| Habr | Russia | SKIP | Explicitly bans AI-generated or AI-edited text and restricts ads. |
| OpenNET, linux.org.ru | Russia | CAUTION | Requires human Russian writer; OpenNET rules unread. |
| Arabic, Vietnamese, Indonesian venues | Global | SKIP | No verified venue or rule found. |

---

## 6. Video scripts

Both clips must start with the product already moving at `0.0 s` (zero logo card, zero intro animation, zero fade-in). Keep cursor movement and zooms noticeably slower than your normal working speed so viewers on a phone can read every label. Capture at 60 fps, 1920x1080 (or 16:9 2x scaled for crisp UI text). No background music needed; silent or clean natural click audio works best on muted autoplay feeds.

### 6.1 Video A2: Split-Screen Speed + Round-Trip (32 s)

**Goal:** Prove in one unbroken visual sequence that a real KiCad 10 board runs the same check much faster in Kelvin, lives in one window, and opens right back in KiCad.
**Prep:** Record both sides on the exact same machine with the exact same KiCad 10 demo board (e.g., Jetson AGX Thor baseboard). Measure and display the real on-screen GUI timings (`[GUI_TIMER_KELVIN: TBD]` and `[GUI_TIMER_KICAD: TBD]`); never paste CLI numbers onto a GUI clip unless the clip literally runs the CLI commands.

| Time | Left half (KiCad 10.0.8) | Right half (Kelvin 0.2.0) | On-screen text |
|---|---|---|---|
| `0.0–2.0 s` | Board already open; cursor clicks `Run DRC` right at `0.0 s`. Timer `0.00 s` starts ticking in top-left. | Exact same `.kicad_pcb` already open; cursor clicks `Run DRC` at `0.0 s`. Timer `0.00 s` starts ticking in top-right. | Top-left label: `KiCad 10.0.8` + live timer. Top-right label: `Kelvin 0.2.0` + live timer. Bottom pill: `Same KiCad 10 board. Same DRC.` |
| `2.0–[GUI_TIMER_KELVIN: TBD]` | Progress bar still moving; timer climbing. | DRC finishes; timer locks green at `[GUI_TIMER_KELVIN: TBD]`; violations panel populates cleanly. | Right timer freezes with a subtle box: `[GUI_TIMER_KELVIN: TBD] (done)`. |
| `[GUI_TIMER_KELVIN: TBD]–14.0 s` | KiCad DRC still running; timer keeps climbing (leave unedited, or cut cleanly with a visible `2x` badge only if KiCad exceeds 25 s, keeping real elapsed clock visible). | Slowly switch tabs inside the single Kelvin window: `Board` -> `Schematic` -> `3D` (hold 2 s on each so viewers can read). Open command palette, type a part ref (e.g. `U1`), jump to it. | Bottom-right caption: `One window: Board, Schematic, 3D, command palette.` |
| `14.0–20.0 s` | KiCad finishes; timer locks at `[GUI_TIMER_KICAD: TBD]` (or if still running past 20 s, fast-forward left side ONLY with a clear `4x` badge until it locks at `[GUI_TIMER_KICAD: TBD]`). | Hold steady on the completed DRC count beside KiCad's count so viewers see the check ran on the same board. | Center comparison bar: `KiCad: [GUI_TIMER_KICAD: TBD]  |  Kelvin: [GUI_TIMER_KELVIN: TBD]` |
| `20.0–26.0 s` | Fade left half out; expand to single screen. | Make one clear visible edit in Kelvin (e.g., move a silkscreen label or nudge a trace), hit `Ctrl+S` / `Cmd+S`. Show file save toast. | Bottom caption: `Saved in KiCad's format. Nothing converted.` |
| `26.0–32.0 s` | Re-open that exact saved `.kicad_pcb` file in KiCad 10.0.8. Zoom slowly onto the exact change made in Kelvin, clearly visible inside KiCad. | (Full screen KiCad view) | Bottom caption: `Opened straight back in KiCad 10.0.8. Free, GPL-3.0 beta.` End on `trykelvin.app` in small corner type (no full-screen logo card). |

### 6.2 Video A3: Live Agent Edit + Proposal + Undo (30 s)

**Goal:** Show an agent editing an open board safely through `kelvin mcp --attach` with human approval, automatic DRC feedback, and clean undo. Use ONLY an edit you have tested and repeated reliably (`[OWNER: agent edit shown in clip]`). Never show ugly or broken routing.

| Time | Visual (split ~35% terminal left, ~65% Kelvin window right) | On-screen text |
|---|---|---|
| `0.0–4.0 s` | Already moving at `0.0 s`: terminal on left already has `kelvin mcp --attach` running and shows the short prompt (`[OWNER: agent edit shown in clip]`). Right side shows the live KiCad 10 board open in Kelvin. | Top-left pill: `kelvin mcp --attach` |
| `4.0–10.0 s` | Terminal shows Claude Code calling `open` (design digest) then `do` (batched edit). Keep scroll slow enough to read the tool names (`open`, `do`). | Bottom caption: `Four default MCP tools: open, do, render, search.` |
| `10.0–17.0 s` | On the right, Kelvin highlights the proposed edit directly on the open board with the Accept / Reject prompt visible. Terminal prints the automatic DRC/ERC delta returned by `do` (e.g., `0 new violations`). Hold 3 full seconds so viewers can inspect the proposed copper/placement. | Bottom caption: `Every change arrives as a proposal. DRC and ERC run automatically.` |
| `17.0–22.0 s` | Cursor moves slowly to `Accept` and clicks it. Proposal commits cleanly onto the board. Pause 2 seconds on the updated board. | Bottom caption: `Accepted into the open board.` |
| `22.0–27.0 s` | Press `Ctrl+Z` / `Cmd+Z` (display keycap overlay). Board snaps cleanly back to its exact prior state. Pause 2 seconds so the revert is unmistakable. | Keycap overlay: `Cmd+Z` (or `Ctrl+Z`). Bottom caption: `Undo reverts every agent step.` |
| `27.0–30.0 s` | Show `Ctrl+S` / file status remaining `.kicad_pcb`. Small corner text: `Kelvin 0.2.0 (beta) | GPL-3.0 | trykelvin.app`. | Bottom caption: `Standard KiCad 10 files. Works with Claude Code, Codex, Cursor.` |

---

## 7. What I would cut

If I were editing this launch down to the work that actually moves downloads and stars, I would cut these three posts first:

1. **Threads (Section 2.12).** Zero first-party evidence of an EDA or Rust audience (`outreach.md` leaves it unverified and ranked #33), no link-friendly workflow, and the two-line format strips away the verification details that keep an AI-built engineering tool credible. It is pure motion with near-zero signal.
2. **DonanımHaber and Hipertextual (Section 5.5).** Both are marked low-priority general tech newsrooms in `reach.md` with no verified PCB coverage. Sending machine-translated tips to general consumer tech desks burns translation-check effort that is much better spent having a native reader review the Japanese (`GIGAZINE`, `窓の杜`) and German (`heise`, `Golem`) tips, where Rust and KiCad stories have proven bookmark and reader traction.
3. **r/SideProject (Section 2.13).** Even though it is marked GO, it has a 932k generalist audience that rarely installs desktop PCB software, turns off image uploads, and consumes one of the owner's strict one-standalone-Reddit-post-per-day slots. On Week 1 Saturday, spending that Reddit slot on `r/diypedals` (builders who actually open KiCad files) or resting and shipping Day 2 bug fixes will produce far more real users and far better bug reports.
