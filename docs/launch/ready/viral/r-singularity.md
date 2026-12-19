# r/singularity (Day 2: Sunday 2026-12-20, 15:00 UTC)

- **Target slot:** Sunday 2026-12-20, 15:00 UTC (10:00 AM EST / 7:00 AM PST). Peak weekend frontpage browsing on a 4.07M-subscriber sub.
- **Flair:** `AI` (matches the 15,005-pt *"GPT-6.3 Made this in 12 hours"* and 6,386-pt winners; `Video` is a close second since the 8,494-pt open-source water simulation used `Video`).
- **Critical rule check (Rule 2: Self-Promotion / Advertising Spam):** `r/singularity` removes anything that reads like an advertisement or has potential financial motives. Frame this 100% as a verifiable open-source AI-capability milestone ("what 15 parallel agents just did to a 30-year-old hardware CAD codebase"), state plainly that there is no company, no paid tier, and no waitlist (GPL-3.0), and put the links in the first comment as verifiable proof.

---

## 1. Title Options (Ranked)

1. **`15 parallel AI agents spent 31 days porting a 30-year-old circuit board CAD suite (KiCad) to ~946k lines of Rust, graded byte-for-byte by KiCad itself. Hardware is the next thing agents eat. (Free, open source)`**
   - *Why #1:* Follows the exact winning cadence of the 8,494-pt open-source water simulation (*"spent 72 hours... The result is... It's open source"*) and directly triggers the "wait, agents are eating physical hardware now?" singularity discussion while pre-empting the 683-pt "show us the GitHub repo" skepticism.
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

## 3. Post Body (Ready to Paste, Zero Links in Body to Clear Rule 2)

```markdown
everyone keeps debating where the jagged frontier stops. web apps fell, math proofs fell, and the standard pushback has been: "let's see agents handle a 30-year-old desktop engineering suite where a 1-micron bug ruins a real circuit board."

over the past 31 days i pointed up to 15 parallel AI coding agents at KiCad 10 (the open-source C++ PCB CAD suite) to port it to Rust. the result is **Kelvin**: ~946,000 lines of Rust across 13,886 commits, completely free GPL-3.0 (no company, no paid tier, no waitlist, no login). full source and reproducible benchmark scripts are in the comments so anyone can inspect it instead of trusting a clip.

**how 946k lines didn't collapse into slop**
when agents grade their own work at this scale, they fake tests and drift (an audit of our 6,220 unit tests caught 30% of engine tests and 60% of UI tests proving nothing real, so we deleted them and required 1-line mutation proof). what actually kept it accurate was running KiCad 10.0.8 (`kicad-cli`) locally as an automated oracle: **767 KiCad 10 corpus files** load and re-save byte-identical (zero lock-in), and Gerber, drill, DRC, and ERC outputs get diffed mechanically against KiCad.

exact model credits: up to 15 Claude Sonnet 5.5 lanes on isolated git worktrees, Claude Fable/Opus orchestrating, Gemini Neon auditing, Muse Ember cleaning up.

**what came out the other side**
* **138/138 speed wins vs KiCad 10.0.8** on KiCad's demo boards (i9-13900K, Windows, 106 whole CLI jobs + 32 in-process phase timings excluding startup and GUI panel DRC): 9.3x faster median, 81% less peak RAM, closest race 2.3x. Jetson Thor DRC dropped `29.0 s` -> `1.39 s` (21x), VME-Wren DRC+refill `2m 16s` -> `8.34 s` (16x), Jetson IPC-2581 `600 s` timeout -> `2.98 s`, idle RAM `587 MB` -> `242 MB`.
* **Six editors in one `wgpu` window** (`0.515 ms` median pan/zoom CPU frame on M4 Mac mini), native Rust autorouter built in (good on small/medium 2-layer boards; dense BGA escapes stay manual), 11 importers (Altium, Eagle, EasyEDA, etc.), and `kelvin pcb fab` for JLCPCB / PCBWay / OSH Park bundles.
* **The second-order effect:** once a legacy CAD tool has one typed command core and a compact 4-tool MCP (`open`, `search`, `do`, `render` instead of 686 tools), agents can design physical boards inside it. on 8 blind paired **file-mode** PCB tasks (Claude Sonnet 5.5, 8/8 passed both ways, all 18 fab outputs matched KiCad), Kelvin used **56.3% fewer tokens** (1.02M vs 2.33M), cost **68.5% less** ($0.67 vs $2.12), and ran **4.0x faster** (3m 19s vs 13m 23s). KiCad still beat Kelvin on 2 small setup/check tasks, and live `--attach` editing (`Cmd+J`) wasn't in that run (getting a big pass in 0.2.1).

early beta, solo maintainer, full credit to KiCad's 30+ years of contributors (keep a git copy and recheck DRC in KiCad before fab).

what legacy desktop engineering software do you think falls next now that agents have deterministic CLI oracles (mechanical CAD, CAM, FEA, SPICE)?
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
