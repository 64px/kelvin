# r/OpenAI (Day 4: Tuesday 2026-12-22, 15:00 UTC)

- **Target slot:** Tuesday 2026-12-22, 15:00 UTC (10:00 AM EST / 7:00 AM PST).
- **Flair:** `Project` (same flair as the 4,371-pt *"Today Astra 6.3 did my job I couldn't do"* PCB routing post and 1,051-pt 3D project winner).
- **Post type:** **Text post with embedded video** (matches the 4,371-pt PCB post AND satisfies Rule 3, which forbids self-promotional direct link posts and requires full context in a text post).
- **Pre-flight warm-up (REQUIRED before Tuesday!):** Rule 3 enforces a 1/10th self-promotion rule and states *"We want participation first for you to advertise."* Spend 15 minutes across Sunday and Monday leaving 5 to 8 genuine, non-promotional comments on `r/OpenAI` threads before posting this.

---

## 1. Title Options (Ranked)

1. **`After the Astra 6.3 PCB routing thread here, I tested GPT-6.3 Astra inside a real Rust CAD engine via MCP instead of Python scripts. Watching it split manual vs autorouted traces was wild.`**
   - *Why #1:* Directly taps the #2 post of the month on `r/OpenAI` (4,371 pts, 593 comments), focuses cleanly on GPT-6.3 Astra's actual behavior (Rule 1 + Rule 6 accurate, non-bait title), and hooks readers with a genuine engineering surprise rather than a product ad.
2. **`Hardware agents don't need smarter prompts, they need CAD tools built for them: what happened when we hooked GPT-6.3 Astra into a Rust port of KiCad 10`**
   - *Why #2:* Strong thesis statement that sparks the exact "what's the real bottleneck for AI?" debate `r/OpenAI` loves (look at the 723-pt top comment on the 5.9K thread: *"The bottleneck of AI taking over jobs is humans' ability to integrate it into systems with appropriate context"*).
3. **`I wired GPT-6.3 Astra (Codex) into Kelvin, a free open-source Rust port of KiCad 10 with a built-in autorouter and live copper previews`**
   - *Why #3:* Clean and factual, though slightly more launch-like under Rule 3 than #1 or #2.

---

## 2. Media to Attach

**Embed Clip 2 inside the text post (20 to 25 seconds, recorded for `r/codex` on Monday):**
1. **0:00 to 0:04:** Split screen: Codex (`gpt-6.3-astra`) on the left, Kelvin open on the 25-part buck converter board (or `pic_programmer`) on the right.
2. **0:04 to 0:12:** Astra calling Kelvin's compact MCP tools (`open`, `search`, `do` -> `board.autoroute`, `board.stitch_vias`) instead of hand-coding 100+ lines of raw coordinate scripts.
3. **0:12 to 0:19:** Copper traces appearing on the board and Checks hitting `0 errors / 0 unconnected`.
4. **0:19 to 0:24:** Flip to the **3D** tab inside the same window, orbit once, save normal `.kicad_pcb`.

*(Fallback if embedding a clip isn't ready: embed `docs/launch/ready/rpcb/01-board.png` and `docs/launch/ready/rpcb/06-3d.png` inline in the text post.)*

---

## 3. Post Body (Ready to Paste)

```markdown
everyone here saw the post this week where GPT-6.3 Astra routed a 100+ part PCB on two layers after a human engineer and earlier models couldn't finish it.

the real bottleneck for AI hardware engineering isn't raw model intelligence anymore: it's that 30-year-old desktop CAD tools were built for mice and menus, so Astra ends up hand-coding hundreds of lines of brittle Python (`pcbnew`) coordinate scripts blind.

over the last month i built **Kelvin**, a free open-source (GPL-3.0) Rust port of KiCad 10 that opens and saves normal KiCad 10 files (zero lock-in), puts all six editors in one `wgpu` window, adds a native Rust autorouter, and exposes a 4-tool MCP server (`open`, `search`, `do`, `render`). *(full honesty: Kelvin itself was ported mostly by up to 15 parallel Claude Sonnet 5.5 lanes with Claude Fable/Opus orchestrating, Gemini Neon on audits/copy, and Muse Ember on cleanup, checked locally against KiCad 10.0.8 on 767 byte-identical corpus files. GPT-6.3 Astra didn't build Kelvin, we're using Astra now to test Kelvin's MCP and review 0.2.1 code.)*

**what happened when we tested GPT-6.3 Astra (Codex CLI, high) on a 25-part buck converter board** (58 connections, strict DRC + referee judge, n=1 per run so small 2-4% swings are noise):

* **Plain KiCad (`pcbnew` scripts):** **507 s (8.4 min)**, **$2.79** (3.28M input / 19.5k output tokens). Astra typed literal trace coordinates by hand.
* **Kelvin MCP registered, no prompt hint:** **510 s ($2.69)** and **0 Kelvin calls**. Pretraining pulled Astra straight back into a 106-line `pcbnew` script (where `SaveBoard` also silently wiped `.kicad_pro` clearance rules, costing 38 s to repair).
* **Approval trap:** Codex's `approval_policy = "never"` silently blocked write MCP tools until we added `default_tools_approval_mode = "approve"` under `[mcp_servers.kelvin]`. Before that fix, Astra tried writing its own stdio client to reach Kelvin anyway.
* **Unblocked + steered to Kelvin's autorouter:** **346 s (5.8 min)**, **$2.45**, **32% faster** and **35% fewer output tokens** (`12.8k` vs `19.5k`), 0 DRC errors / 0 unconnected.

what genuinely surprised me was *how* Astra 6.3 split the work once it knew the solver existed: **it placed parts and hand-routed the sensitive gate drives itself, then handed the rest to Kelvin's built-in Rust autorouter, copper pours, and via stitcher.**

**honest limits:** cost on that small 25-part board only fell **12%** (`$2.45` vs `$2.79`) because Astra still made 62 sequential calls, re-reading 3.34M cached input tokens (our separate 8-task blind file-mode test with Sonnet 5.5 saved 56.3% tokens / 68.5% cost; live/Codex multi-turn editing wasn't in that run and is getting a big steering + batching pass in 0.2.1). Engine-wise, Kelvin beat KiCad 10.0.8 on 138/138 CLI/phase timings (Jetson Thor DRC `29.0 s` -> `1.39 s`), imports 11 formats, outputs JLCPCB/PCBWay/OSH Park zips, and previews live `Cmd+J` edits on copper with one-click undo.

100% free GPL-3.0 (early beta, solo maintainer, notarized macOS Apple Silicon DMG, unsigned Win/Linux). setup for Codex is `kelvin ax setup --install codex`, and the repo + full transcript breakdown (`docs/ax/attach-baseline.md`) are in the first comment.

curious if anyone else using Astra 6.3 has seen it keep polishing for minutes *after* all checks pass (in Run A, Astra spent 38% of total wall time adding extra silkscreen and vias after DRC was already clean).
```

---

## 4. First Comment (Post Immediately After Submitting)

```markdown
if anyone wants to inspect the full Codex (`gpt-6.3-astra`) runs, raw numbers, or try Kelvin yourself (completely free GPL-3.0, zero commercial angle):

- **Repo + full buck-converter transcript analysis (`docs/ax/attach-baseline.md`):** [github.com/hridaya423/kelvin](https://github.com/hridaya423/kelvin)
- **Downloads (macOS Apple Silicon notarized DMG; Windows x64 / Linux x86_64 unsigned):** [trykelvin.app](https://trykelvin.app)

if you try it on a real board, keep a git copy and run KiCad's DRC before ordering from a fab since Kelvin is early beta. because it opens and saves standard KiCad 10 files directly, you can jump right back into KiCad anytime.
```

---

## 5. Reply Bank (6 Most Likely Comments on `r/OpenAI`)

### 1. "Wait, why did Astra ignore the MCP tools on Run A? Is MCP broken in Codex?"
> not broken, just two quirks: first, our 892-character MCP instructions led with opening a project and never explicitly told Astra "don't hand-code pcbnew tracks, use `board.autoroute`", so its strong pretraining on KiCad Python scripts won immediately. second, if you run Codex with `approval_policy = "never"`, it refuses write-annotated MCP tools unless you add `default_tools_approval_mode = "approve"` under `[mcp_servers.kelvin]`. fixing both in 0.2.1!

### 2. "So it's only 12% cheaper than plain KiCad on Astra? Doesn't seem worth switching."
> on a small 25-part board like `buck`, plain KiCad is already cheap ($2.79 / 8.4 min), and our Run D still burned 62 individual turns re-reading cached context. the bigger payoff shows up when boards get denser (where hand-typing trace coordinates in Python falls apart) and once 0.2.1 batches those 62 calls down into a handful of turns. plus you don't even have to "switch" since Kelvin reads and writes standard KiCad 10 files directly.

### 3. "Did you use Astra 6.3 to port KiCad to Rust?"
> nope, wanted to be 100% transparent about that in the post: the ~946k-line Rust port was built over 31 days mostly with up to 15 parallel Claude Sonnet 5.5 lanes, Claude Fable/Opus orchestrating and merging, Gemini Neon on audits/copy, and Muse Ember on cleanup. we started using GPT-6.3 Astra this week to benchmark Codex over MCP and do harsh independent code reviews for 0.2.1 (it literally just caught 7 real security/safety blockers in our new auto-updater PR before merge!).

### 4. "Can an AI actually design a safe PCB if I'm not an electrical engineer?"
> for low-voltage 2-layer hobby/prototype boards (USB-C breakouts, LED drivers, macro pads, sensor boards), agents + DRC checks + the built-in autorouter already get you remarkably close to a working fab zip. for mains voltage, high-current power electronics, RF, or high-speed DDR/PCIe boards, passing geometric DRC doesn't guarantee electrical safety or signal integrity, so you still need real engineering review before plugging it in.

### 5. "The 38% post-pass polishing thing is SO real, Astra does this on my code too."
> right?! it passed every single check (referee, parity, 0 DRC errors, 0 unconnected) at 5 minutes 16 seconds, and then burned another 3 minutes adding silkscreen labels, pin-1 dots, extra ground vias, and extra renders that nobody asked for. because cached input gets re-sent on every turn, those unrequested polish turns accounted for roughly half of total input tokens! putting an explicit "stop as soon as checks pass" instruction in the tool guide is huge.

### 6. "This sounds like a great project, why make it free GPL-3.0 instead of a startup?"
> Kelvin is an explicit port of KiCad 10.0.8, which is GPL-3.0-or-later, so keeping it GPL-3.0 is both legally required and the right way to respect 30+ years of KiCad's open-source contributors. plus making it free, local, and zero lock-in means engineers and hobbyists can actually trust it with their boards.
