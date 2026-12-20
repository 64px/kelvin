# r/singularity (Day 2: Sunday 2026-12-20, 15:00 UTC)

- **Target slot:** Sunday 2026-12-20, 15:00 UTC (10:00 AM EST / 7:00 AM PST). Peak weekend frontpage browsing on a 4.07M-subscriber sub.
- **Flair:** `AI` (matches the 15,005-pt *"GPT-6.3 Made this in 12 hours"* and 6,386-pt winners; `Video` is a close second since the 8,494-pt open-source water simulation used `Video`).
- **Critical rule check (Rule 2: Self-Promotion / Advertising Spam):** `r/singularity` removes anything that reads like an advertisement or has potential financial motives. Frame this 100% as a verifiable open-source AI-capability milestone ("what 15 parallel agents just did to a 30-year-old hardware CAD codebase"), state plainly that there is no company, no paid tier, and no waitlist (GPL-3.0), and put the links in the first comment as verifiable proof.

---

## 1. Title Options (Ranked)

1. **`all hardware can be vibed now: 15 AI agents ported 30 years of circuit board CAD (KiCad) to Rust in 31 days. 9x faster, 56% fewer tokens, free & open source`**
   - *Why #1:* Matches the proven 99%-upvoted `r/accelerate` hook ("all hardware can be vibed now") paired with the concrete singularity milestone, exact receipts, and immediate "free & open source" Rule 2 clearance.
2. **`AI agents just ported 30 years of C++ circuit board design software (KiCad 10) to Rust in a month and beat the original on 138 of 138 benchmarks. Full GPL-3.0 code is on GitHub.`**
   - *Why #2:* Super factual and zero-hype, lowest possible Rule 2 removal risk, gives commenters an immediate falsifiable benchmark claim to inspect.
3. **`First software, then math proofs, now circuit boards: 15 AI agents rebuilt a full PCB design suite in Rust in 31 days (up to 21x faster, native autorouter, MCP for AI-designed hardware).`**
   - *Why #3:* High narrative energy, slightly closer to a feature pitch at the end.

---

## 2. Media to Attach (MUST Be Real App Footage, Not a Logo Trailer!)

**Required: Record Clip 1 (25 to 30 seconds, native video upload, 16:9 or 16:10, 60 fps, silent-friendly):**
On `r/singularity`, every mega-viral demo (29.9K, 15.0K, 8.5K, 3.8K) shows the actual working artifact from frame 0. Do NOT upload `kelvin-intro.mp4` alone here: a logo animation reads like a product commercial and risks instant Rule 2 removal.

**Shot-by-shot for Clip 1:**
1. **0:00 to 0:05:** Frame 0 is Kelvin open on a real board (`jetson-agx-thor-baseboard` or `pic_programmer`). Smooth 60 fps GPU pan and zoom across the copper traces so it immediately looks fast and real.
2. **0:05 to 0:11:** Click **Run DRC** in the Checks panel on the right (bonus: small picture-in-picture terminal ticker showing `kelvin pcb drc` finishing Jetson Thor in `1.39 s` vs KiCad's `29.0 s`). Click a violation and jump straight to the marker.
3. **0:11 to 0:17:** Toggle split view (Schematic + Board side by side), select `U3` so both panes highlight together, hit `Cmd+K` -> `tune`, and drag a quick length-tuning meander showing live mm numbers on the copper.
4. **0:17 to 0:22:** Click the **3D** tab and smoothly orbit the assembled green board in Studio view inside the same window.
5. **0:22 to 0:28:** Press `Cmd+J` (Agent Bar), show a proposed edit previewing directly on the board with Accept / Reject controls, click Accept, then hit `Cmd+Z` to show instant undo.

*(Fallback ONLY if recording fails Saturday night: 5-image gallery in this order: `docs/launch/ready/rpcb/06-3d.png`, `docs/launch/ready/rpcb/01-board.png`, `docs/launch/ready/rpcb/02-cross-probe.png`, `docs/launch/ready/rpcb/05-length-tuning.png`, `docs/launch/ready/x-tokens/chart.png`. Native video Clip 1 has 3x to 5x higher upside on `r/singularity`.)*

---

## 3. Post Body (Live r/accelerate voice + Rule 2 safe, zero links in body)

```markdown
kicad is great, but it was built 30 years ago for humans clicking through dialogs. models are getting really good at hardware now (labs are literally RLing them on hardware tasks), and every time i watched an agent use kicad it was fighting the tool. hundreds of tools in context, re-reading giant board files, writing pcbnew scripts to get around the gui.

so over 31 days i pointed up to 15 parallel AI agents at porting the whole thing to rust (~946k lines, 13k+ commits). it's called **kelvin**, 100% free and open source under gpl-3.0 (no company, no paid tier, no waitlist).

one rule kept it from turning into slop: no agent ever graded its own work. real kicad 10.0.8 checked everything locally. 767 kicad files re-save byte for byte identical, and gerbers, drills, drc and erc get diffed against kicad's own output.

for agents it's 4 mcp tools (`open`, `search`, `do`, `render`) instead of 686. the agent batches edits and checks in one call, and every edit previews on live copper first so you can accept or reject it. i gave claude sonnet 5.5 the same 8 blind pcb tasks in both (both passed 8/8):

| metric | kicad | kelvin |
| :--- | ---: | ---: |
| tokens | 2.33M | **1.02M** (56% fewer) |
| cost | $2.12 | **$0.67** (3x cheaper) |
| time | 13m 23s | **3m 19s** (4x faster) |

and it's fast. same machine, kicad's own demo boards, kelvin won all 138 jobs we timed, 9.3x faster median:

| job | kicad 10.0.8 | kelvin |
| :--- | ---: | ---: |
| jetson agx thor drc | 29.0 s | **1.39 s** (21x) |
| vme-wren drc + zone refill | 136 s | **8.34 s** (16x) |
| jetson gerbers | 11.6 s | **0.91 s** (13x) |
| jetson ipc-2581 export | timed out at 600 s | **2.98 s** |
| idle ram with a board open | 587 MB | **242 MB** |

agents aside, i rebuilt the whole ui so it actually feels great to use instead of digging through kicad's maze of windows and dialogs. schematic, board, 3d, and gerbers live in one gpu window, there's a built-in rust autorouter, cmd+k finds any part, net, or command, and you can import from altium, eagle, easyeda, and 8 other eda tools. works 100% offline with zero ai if you prefer.

honestly the wildest part to me is agents building the tool that agents then use to design real physical hardware. what 30-year-old desktop engineering tool do you think falls next once you wire up a deterministic oracle?

early beta, 15 yo solo dev :) it opens and saves normal kicad files so you can always go back. full github repo, benchmark scripts, and free downloads are in the comments!
```

---

## 4. First Comment (Post Immediately After Submitting, All Verification Links Here)

```markdown
full verifiable source, binaries, and raw benchmark receipts (100% free GPL-3.0, zero commercial angle, independent of the KiCad project):

- **GitHub repo:** [github.com/hridaya423/kelvin](https://github.com/hridaya423/kelvin)
- **Full 138-job speed scoreboard + exact commands to reproduce:** `docs/speed/scoreboard.md`
- **8-task blind file-mode agent token benchmark (including the 2 tasks KiCad won):** `docs/ax/agent-tokens.md`
- **Known limits & exact KiCad deviations:** `docs/deviations.md` and `docs/release/0.2.0-notes.md`
- **Prebuilt binaries (macOS Apple Silicon notarized DMG, Windows x64 / Linux x86_64 unsigned):** [trykelvin.app](https://trykelvin.app)

for transparency: the video shows KiCad's open-source demo board (`pic_programmer` by Jean-Pierre Charras / KiCad demos) running in Kelvin 0.2.0. happy to answer anything technical about the oracle setup or where the agents still struggled.
```

---

## 5. Reply Bank (6 Most Likely Comments on `r/singularity`)

### 1. "Cool, another disguised ad / guy trying to sell a package."
> zero money involved anywhere. it's GPL-3.0-or-later (same copyleft license as KiCad), full Rust source is public on GitHub, no accounts, no cloud, no pro tier, no waitlist. i deliberately left links out of the post body so it doesn't read like a funnel.

### 2. "Yeah right, 946k lines in 31 days. Show me a real EE trusting a board from this."
> totally fair, nobody should blindly fab an expensive 8-layer board from an early beta without verifying it. that's literally why our first gate was byte-identical KiCad 10 file I/O (767 corpus files): you can edit or autoroute in Kelvin, save normal `.kicad_pcb` files, and run KiCad's own DRC before sending Gerbers to a fab. and `docs/release/0.2.0-notes.md` lists every known limit openly.

### 3. "Let's be real, this only worked because KiCad is open-source C++ that you could translate and diff against."
> 100% agree, and that's actually the biggest insight from the whole month. open-source legacy tools with a deterministic CLI (`kicad-cli`, FreeCAD, Blender, FFmpeg, ngspice) are completely exposed to oracle-gated porting right now because agents can't bluff a byte-for-byte diff. proprietary closed-source CAD without a reference oracle is a much harder problem, though public specs + physics solvers are getting closer fast.

### 4. "Why didn't you just contribute improvements to KiCad instead of forking the ecosystem?"
> we didn't fork the file format, which is where ecosystem lock-in actually lives. KiCad's C++ codebase serves hundreds of thousands of engineers and shouldn't take a disruptive rewrite for a single-window wgpu UI, Rust data layout, and an engine-wide MCP command core. keeping 100% native `.kicad_pcb` / `.kicad_sch` compatibility and GPL-3.0 means KiCad stays the reference standard and users have zero switching cost.

### 5. "Wait, did GPT-6.3 Astra build this?"
> nope, want to be totally truthful on model credits: the build ran over the last month using mostly Claude Sonnet 5.5 across up to 15 parallel lanes, Claude Fable/Opus orchestrating and merging, Gemini Neon on audits and copy, and Muse Ember on cleanup. we did just start running GPT-6.3 Astra on our Codex MCP benchmarks and 0.2.1 code reviews today though, and it works with Kelvin over MCP.

### 6. "How long until AI designs a full GPU or motherboard from a prompt?"
> for simple 2-layer digital and breakout boards, agents are already hitting 0 DRC errors and matching KiCad Gerbers right now. high-speed multilayer stuff (DDR impedance, BGA fanouts, RF/EMI shielding, thermal analysis) is still a huge jump because passing geometric DRC doesn't guarantee signal integrity. my guess is agents get good at medium 4-to-6-layer MCU/sensor boards way faster than people expect once fast EM/SI solvers sit in the same MCP loop.
