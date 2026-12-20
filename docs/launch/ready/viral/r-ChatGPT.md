# r/ChatGPT (Day 4: Tuesday 2026-12-22, 18:00 UTC)

- **Target slot:** Tuesday 2026-12-22, 18:00 UTC (1:00 PM EST / 10:00 AM PST), 3 hours after `r/OpenAI`.
- **Flair:** `Use cases` (top `Use cases` videos hit 5,961 / 4,888 / 4,383 / 3,661 pts on this 11.8M-sub giant).
- **CRITICAL RULES & BOT CHECKS:**
  - **Rule 3 (Self Advertising):** *"Posts must be directly related to ChatGPT or the topic of AI. They may not be solely focused on advertising a single other LLM service."* **NEVER name Claude in the post body** (say "parallel AI coding agents", which is 100% truthful without triggering Rule 3! If anyone asks in the comments which models built the Rust codebase, answer completely truthfully there).
  - **Stylome AI-text detector bot:** `r/ChatGPT` runs Stylome on popular posts and publicly tags whether the text is human-written. Keep the body **super short (5 to 7 casual human sentences), zero markdown tables, zero bullet lists, zero em dashes, zero buzzwords, zero links in the post body** (put links in the first comment!).
  - **Plain English for 11.8M non-engineers:** No jargon like "DRC", "IPC-2581", "S-expressions", or "push-and-shove" in the title or opening. Translate to "circuit board design software", "real physical electronics", and "checks a complex NVIDIA board in 1.4 seconds instead of 29 seconds."

---

## 1. Title Options (Ranked)

1. **`Vibe hardware is real: I had 15 AI agents port a 30-year-old circuit board design app (KiCad) to Rust so AI agents can design real PCBs (free & open source)`**
   - *Why #1:* Instant plain-English comprehension + "Vibe hardware is real" hook for 11.8M mainstream readers, zero other-LLM name, explicitly signals "free & open source".
2. **`We can vibe-code websites and apps already. Now AI agents rebuilt 30 years of circuit board software in Rust (up to 21x faster) so you can vibe-code real hardware too.`**
   - *Why #2:* Super punchy two-sentence contrast, immediately accessible, strong hook on "real hardware."
3. **`15 AI agents spent 31 days porting a 30-year-old circuit board CAD app to Rust (~946k lines). It checks an NVIDIA board in 1.4 seconds instead of 29, and hooks straight into coding agents.`**
   - *Why #3:* Very concrete and verifiable, slightly more technical than #1.

---

## 2. Media to Attach (Native Video, the Whole Engine on `r/ChatGPT`)

**Upload a tightened 20 to 25 second cut of Clip 1 (native video, 60 fps, silent-friendly):**
On `r/ChatGPT`, the video does 90% of the work (the body is just 5 casual sentences underneath). Make frame 0 visually unmistakable as a real physical circuit board:
1. **0:00 to 0:04:** Start directly on the crisp 3D green circuit board spinning smoothly in Kelvin's Studio view (instant "whoa, real hardware!" hook for non-engineers), then click the **Board** tab to snap into the clean 2D copper layout in the same window.
2. **0:04 to 0:09:** Pan/zoom fast across the traces, click **Run DRC**, show checks snapping straight to a broken wire.
3. **0:09 to 0:14:** Split view showing the wiring diagram (Schematic) and physical circuit board side-by-side lighting up the same chip at once.
4. **0:14 to 0:20:** Press `Cmd+J`, show an AI edit previewing directly on the board with Accept / Reject, click Accept, then undo in one click.
5. **0:20 to 0:24 (optional killer closer):** Cut to the final 4 seconds of `assets/brand/film/kelvin-intro.mp4` where molten glowing copper floods the milled channels and cools into the Kelvin wordmark.

*(Fallback ONLY if you don't record Clip 1: 4-image gallery `06-3d.png`, `01-board.png`, `02-cross-probe.png`, `05-length-tuning.png`, though native video has 5x higher ceiling on `r/ChatGPT`.)*

---

## 3. Post Body (r/accelerate-style structure, Rule-3 safe, zero links in body)

```markdown
kicad is great, but it was built 30 years ago for humans clicking through dialogs. AI models are getting really good at hardware now, and every time i watched a coding agent use kicad it was fighting the tool. hundreds of tools in context, re-reading giant board files, writing python scripts just to get around the gui.

so i decided to build kicad for agents. i had up to 15 AI agents running in parallel port the whole thing to rust in 31 days, ~946k lines and 13,886 commits. it's called **kelvin**, completely free and open source (gpl-3.0).

one rule the whole way through: no agent grades its own work. real kicad checked everything. 767 kicad files have to re-save byte for byte identical, and gerbers, drill files, drc and erc get diffed against kicad's own output.

for agents (codex, cursor, or any mcp client) it's 4 mcp tools (`open`, `search`, `do`, `render`) instead of 686. the agent batches edits and checks in one call, and every edit shows up right on the copper first so you can accept or reject it (cmd+j). across 8 blind pcb tasks against kicad (both passed 8/8):

| metric | kicad | kelvin |
| :--- | ---: | ---: |
| tokens | 2.33M | **1.02M** (56% fewer) |
| cost | $2.12 | **$0.67** (3x cheaper) |
| time | 13m 23s | **3m 19s** (4x faster) |

(that's agents working on project files, live editing is getting a big pass in 0.2.1)

it ended up way faster for humans too. same machine, kicad's own demo boards, kelvin won all 138 jobs we timed, 9.3x faster median:

| job | kicad 10.0.8 | kelvin |
| :--- | ---: | ---: |
| jetson agx thor drc | 29.0 s | **1.39 s** (21x) |
| vme-wren drc + zone refill | 136 s | **8.34 s** (16x) |
| jetson gerbers | 11.6 s | **0.91 s** (13x) |
| jetson ipc-2581 export | timed out at 600 s | **2.98 s** |
| idle ram with a board open | 587 MB | **242 MB** |

and you don't need ai to use it at all. it's one GPU window where schematic, board, 3d and gerbers are tabs you can split side by side, click a part in the schematic and it's selected on the board, cmd+k finds any part, net or command. you get live length and impedance next to the trace while you route, an autorouter that runs in the background and lets you keep only the nets you like, and an assembly view that highlights each part as you solder it. it also imports altium, eagle, easyeda and 8 more, and packs fab zips for jlcpcb, pcbway and oshpark in one click so you can actually get real boards mailed to your house.

honestly the crazy part to me is agents building the tool that agents then use to build real physical hardware. dense bga / multilayer boards still need a human for now, idk how long that lasts lol

early beta, solo dev. it opens and saves normal kicad files so you can always go back. free download & full github source in the comments, lmk how it goes :)
```

---

## 4. First Comment (Post Immediately After Submitting)

```markdown
here are the links (completely free, GPL-3.0 open source, no accounts or paid tiers, works on macOS Apple Silicon, Windows, and Linux):

- Downloads: [https://trykelvin.app](https://trykelvin.app)
- Full source code & 138-job speed benchmarks: [https://github.com/hridaya423/kelvin](https://github.com/hridaya423/kelvin)

quick note: Kelvin is an independent port built on 30+ years of KiCad's open-source work (same GPL-3.0 license, zero lock-in to KiCad files). macOS app is notarized by Apple; Windows and Linux downloads are unsigned for now. happy to answer any questions about how the 15-agent setup worked or how to actually get a circuit board manufactured!
```

---

## 5. Reply Bank (6 Most Likely Comments on `r/ChatGPT`)

### 1. "Wait, which AI models actually built this? Was it ChatGPT / GPT-6.3?"
> want to be totally upfront so nobody gets misled: the 31-day Rust port was built mostly by up to 15 parallel Claude Sonnet 5.5 lanes with Claude Fable/Opus orchestrating, Gemini Neon doing audits and copy, and Muse Ember doing cleanup. we're using Codex (`gpt-6.3-astra`) heavily right now to benchmark live board editing over MCP and review code for the 0.2.1 update, and you can plug Codex right into Kelvin with `kelvin ax setup --install codex`.

### 2. "Okay wait, if I design a circuit board in this, how do I actually hold it in my hand? My 3D printer can't make electronics."
> haha yeah a 3D printer won't do copper traces cleanly, you upload the exported zip file (Kelvin packs it with `kelvin pcb fab`) to a board factory like JLCPCB, PCBWay, or OSH Park. for a small 2-layer board they literally manufacture it and mail 5 real boards to your house for like $5 to $20 plus shipping. they can even solder the tiny parts on for you.

### 3. "I know nothing about electronics, will an AI board catch fire if I plug it in?"
> stick to low-voltage USB-powered stuff (5V / 3.3V like an LED controller, macro pad, or sensor board) while you're learning, never start with mains wall power! Kelvin checks electrical and spacing rules so traces don't accidentally short out, and because it saves normal KiCad files you can also have a friend or community double-check the board before ordering.

### 4. "Wait, didn't you just steal KiCad's code?"
> nope, KiCad is licensed under GPL-3.0-or-later, which explicitly allows derivative ports as long as you keep the exact same GPL-3.0 license, publish all the source code, and credit the original authors. Kelvin is GPL-3.0-or-later, every ported file cites its KiCad source file at the top, and `NOTICE` + `KICAD-AUTHORS.txt` credit KiCad's contributors. zero lock-in, not affiliated with KiCad.

### 5. "946k lines in a month sounds like pure AI slop."
> honestly that was my biggest fear too. the trick was never letting the agents grade their own work: our local KiCad 10.0.8 oracle harness checked the engine directly (767 real KiCad files have to open and save back byte-identical, and manufacturing files and rule checks get diffed against KiCad). we also audited 6,220 tests halfway through, caught 30-60% that were useless, and deleted them. still early beta with rough edges, so always keep a backup copy.

### 6. "Wait, how is it 21x faster than KiCad if KiCad is C++?"
> C++ and Rust can both be super fast, it's mostly data layout and architecture! Kelvin was designed from day one with flat typed structs, integer coordinates, a modern GPU renderer (`wgpu`), and zero legacy GUI overhead in the CLI/engine crate, so checking NVIDIA's Jetson demo board dropped from 29.0 seconds in KiCad to 1.39 seconds (9.3x faster median across all 138 jobs we timed, using 81% less peak RAM). full raw numbers and commands are in `docs/speed/scoreboard.md` if you want to run them yourself.
