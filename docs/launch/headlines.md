# Kelvin Hero Headlines

## Pick

**h1:** `Open your slowest board.` (24 chars)
**sub:** `Kelvin is a Rust PCB design tool that opens and saves KiCad 10 projects.` (72 chars)

It hands a skeptical engineer a stopwatch and points them at a specific sluggish board already sitting on their disk. Saying "open" signals native file compatibility with zero migration ceremony, and the sub backs it up with the three facts a stranger needs: a PCB design tool, written in Rust, that reads and writes KiCad 10 projects. With the Download button right underneath and the measured scoreboard one scroll down, trying Kelvin feels like running a bench test on your own hardware.

## Shortlist

1. **`Open your slowest board.`** (24 chars)
   Sub: `Kelvin is a Rust PCB design tool that opens and saves KiCad 10 projects.` (72 chars)
   Bets on a direct dare that recalls a real painful file on the reader's disk; could fail with hobbyists who only lay out small two-layer boards or readers looking for the agent pitch above the fold.

2. **`Run DRC. Keep routing.`** (22 chars)
   Sub: `A Rust PCB design tool that opens and saves KiCad 10 projects, running checks [N]x faster.` (90 chars)
   Bets on naming the exact moment an engineer loses flow at the mouse so they feel speed without hype; could fail by reading narrowly about DRC to software-first visitors who rarely run checks themselves.

3. **`Same files. New engine.`** (23 chars)
   Sub: `A Rust PCB design tool with a GPU canvas that opens and saves KiCad 10 projects.` (80 chars)
   Bets on removing format lock-in fear while signaling a ground-up rewrite in four words; could fail by feeling abstract before the eye reaches the sub and board screenshot.

4. **`Stop waiting on DRC.`** (20 chars)
   Sub: `Kelvin is a single-window Rust PCB design tool that opens and saves KiCad 10 projects.` (86 chars)
   Bets on instant tribal recognition of desktop EDA's slowest wait in plain bench words; could fail by sounding like a standalone DRC linter until the screenshot and sub clarify it is a full editor.

5. **`PCBs your agent can edit.`** (25 chars)
   Sub: `A Rust PCB design tool that opens and saves KiCad 10 projects, with an MCP server built in.` (91 chars)
   Bets on owning live agent-assisted board editing for Claude Code, Codex, and Cursor users without buzzwords; could fail if traditional electrical engineers who distrust AI close the tab before seeing Kelvin works standalone.

## All candidates

45 h1 candidates across 7 angles, each 26 characters or fewer, with zero numbers and no "KiCad". Weak candidates are kept and marked so the tradeoffs stay visible.

### 1. What it is, said so plainly it is bold

- `PCB design in Rust.` (19)
- `PCB design, rewritten.` (22)
- `Fast PCB design, in Rust.` (25)
- `A Rust PCB editor.` (18) [weak: too flat to stop a scroll on its own, and pure EEs may not care about the language]
- `Open-source PCB, in Rust.` (25) [weak: drops "design" or "editor", so "PCB" reads awkwardly]
- `Native PCB design, free.` (24) [weak: leading with "free" in the h1 reads like shareware rather than a serious tool]

### 2. The designer's pain named in their own words

- `Stop waiting on DRC.` (20)
- `Still waiting on DRC?` (21)
- `Why is DRC still running?` (25)
- `Your board shouldn't lag.` (25)
- `Done with window sprawl.` (24)
- `No more window juggling.` (24) [weak: without "board" or "PCB", it sounds like a window manager]

### 3. The feeling of speed or of nothing waiting

- `Open your slowest board.` (24)
- `Run DRC. Keep routing.` (22)
- `Route without waiting.` (22)
- `Stay in the layout.` (19)
- `No wait between traces.` (23)
- `Checks before you blink.` (24) [weak: unprovable on large boards where DRC still takes over a second]
- `Boards at GPU speed.` (20) [weak: imprecise since DRC and loads run on CPU, and reads like marketing shorthand]

### 4. You and an agent on the same board

- `PCBs your agent can edit.` (25)
- `Let agents touch copper.` (24)
- `Your board, with an agent.` (26)
- `Edit boards with an agent.` (26)
- `An agent on your board.` (23) [weak: "board" can read as a Kanban or Jira board before you see the screenshot]
- `PCB layout, agent-native.` (25) [weak: "agent-native" is dev-tool jargon that traditional hardware engineers distrust]
- `Your agent has the bench.` (25) [weak: sounds like the agent replaced the engineer instead of proposing undoable edits]

### 5. Nothing to lose: your files stay yours, switch back anytime

- `Same files. New engine.` (23)
- `Switch back anytime.` (20)
- `Leave whenever you want.` (24)
- `Open your boards as-is.` (23)
- `Keep your files. Go fast.` (25)
- `Nothing converts.` (17)
- `No lock-in PCB design.` (22) [weak: "no lock-in" sounds like SaaS pricing copy rather than bench language]

### 6. The owner's two seeds, pushed to their strongest form

Seed 1 ("PCB design, reimagined.") and Seed 2 ("PCB design software designed for you", 36 chars as written, over the 26-char display limit):

- `PCB design, finally fast.` (25)
- `PCB design, rebuilt.` (20)
- `PCB design, reimagined.` (23) [weak: "reimagined" is worn-out launch copy any EDA tool could paste unchanged]
- `Made for people who route.` (26)
- `For you and your agent.` (23)
- `The board tool you wanted.` (26) [weak: generic aspiration that says nothing specific about Kelvin]
- `PCB design, built for you.` (26) [weak: trimmed form of Seed 2, still interchangeable with every software landing page]

### 7. Wild cards that break the pattern

- `Time it on your worst PCB.` (26)
- `Measure it on your board.` (25)
- `DRC shouldn't make coffee.` (26)
- `Copper, cooled in Rust.` (23) [weak: poetic nod to the site visuals, but forces an engineer to decode it]
- `Claude, check the board.` (24) [weak: ties the homepage to one AI vendor and leaves out pure hardware designers]

## Tagline

- **README tagline** (one line under the wordmark, 66 chars):
  `Open your slowest board: PCB design in Rust for KiCad 10 projects.`
- **GitHub repository description** (99 chars):
  `Open your slowest board. PCB design in Rust that opens and saves KiCad 10 projects, with MCP tools.`

## Tested against

1. **`Open your slowest board.`**
   **Yes, with a catch.** Another fast native PCB tool could put these exact words on its site unchanged. It only holds up in practice if "open" means opening the reader's existing board without a messy conversion and beating their current tool on the stopwatch, which rules out KiCad itself and makes commercial closed-format tools stumble on the first word.

2. **`Run DRC. Keep routing.`**
   **Yes, in theory.** Any new PCB tool with a fast DRC engine could put this line on its homepage unchanged. Incumbents like KiCad, Altium, and Fusion/Eagle would get called out immediately on dense multi-layer boards, so it filters out legacy suites even though it does not uniquely belong to Kelvin among future challengers.

3. **`Same files. New engine.`**
   **No, among shipping PCB tools.** KiCad cannot claim a new engine, and Altium, Eagle, EasyEDA, Flux, DipTrace, and LibrePCB all convert or lock boards into their own formats. Only a format-compatible rewrite that reads and writes KiCad 10 projects directly can put this line up unchanged without lying.

4. **`Stop waiting on DRC.`**
   **Yes.** Any fast PCB editor, standalone DRC checker, or cloud verification tool could use this line unchanged. It separates Kelvin from slow incumbents, not from other fast newcomers or standalone linters.

5. **`PCBs your agent can edit.`**
   **Yes.** Browser and code-first AI EDA tools like Flux, tscircuit, or atopile could put this exact line on their site unchanged, even though they cannot edit native KiCad 10 projects inside a local desktop window with undo.
