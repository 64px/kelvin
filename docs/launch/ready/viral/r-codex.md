# r/codex (Day 3: Monday 2026-12-21, 17:30 UTC)

- **Target slot:** Monday 2026-12-21, 17:30 UTC (12:30 PM EST / 9:30 AM PST), 3 hours after `r/ArtificialInteligence`.
- **Flair:** `Showcase` (exempt from low-karma feed delay per Rule 4 when high-effort and detailed; also consider `Comparison` which the 1,412-pt Astra 6.3 PCB post used, though `Showcase` fits cleanly since we're sharing a real open-source MCP tool + benchmark).
- **Pre-flight warm-up (Sunday/Monday):** Leave 2 or 3 genuinely helpful comments on `r/codex` threads so account karma in `r/codex` is positive before posting.
- **Rule compliance:**
  - Rule 2 (Direct relevance to Codex): 100% centered on real Dec 18 Codex CLI (`gpt-6.3-astra`, high) runs, exact `[mcp_servers.kelvin]` config fix, and `approval_policy = "never"` trap.
  - Rule 3 (High information): includes exact timings, dollar costs, token splits, call counts, config fix, and honest limits from `docs/ax/attach-baseline.md`.

---

## 1. Title Options (Ranked)

1. **`I hooked Codex (gpt-6.3-astra) into a Rust PCB editor via MCP instead of raw KiCad scripts: 2 nasty Codex MCP traps we hit, and what actually sped up routing by 32%`**
   - *Why #1:* Directly rides the 1,412-upvote *"Today Astra 6.3 did my job I couldn't do"* PCB routing post on `r/codex`, promises concrete Codex MCP fixes readers can immediately use (Rule 3 catnip), and stays 100% honest (32% faster on the real buck run, zero fake live-editing hype).
2. **`After seeing the Astra 6.3 PCB routing post here, I benchmarked Codex (`gpt-6.3-astra`) on a 25-part buck converter with plain KiCad vs a 4-tool Rust CAD MCP (Kelvin)`**
   - *Why #2:* Explicitly connects to the sub's biggest recent hardware thread and sets up a super clean A/B engineering teardown.
3. **`Wired Codex CLI into Kelvin (free GPL-3.0 Rust port of KiCad 10) with live copper previews, built-in autorouter, and undo: real gpt-6.3-astra timings + MCP gotchas`**
   - *Why #3:* Sells the whole product cleanly in the title, though #1 hooks way more Codex users who care about MCP gotchas even if they don't do PCB design yet.

---

## 2. Media to Attach

**Best option: Record Clip 2 (20 to 25 seconds, native video, 60 fps, silent-friendly):**
1. **0:00 to 0:04:** Split screen: Codex CLI (`gpt-6.3-astra`) on the left, Kelvin open on the 25-part buck converter board (or `pic_programmer`) on the right.
2. **0:04 to 0:12:** Show Codex calling Kelvin's compact MCP tools (`open`, `search`, `do` -> `board.autoroute`, `board.stitch_vias`) instead of writing a 106-line `pcbnew` coordinate script.
3. **0:12 to 0:19:** Watch the routed copper appear and Checks drop to `0 errors / 0 unconnected`.
4. **0:19 to 0:24:** Flip to the **3D** tab in the same window, orbit once, save normal `.kicad_pcb`.

*(Fallback if you can't record Clip 2 by Monday: 4-image gallery in this order: `docs/launch/ready/rpcb/01-board.png`, `docs/launch/ready/rpcb/06-3d.png`, `docs/launch/ready/rpcb/02-cross-probe.png`, `docs/launch/ready/rpcb/03-checks.png`, and note in the first comment that the full Codex transcript summary table is in `docs/ax/attach-baseline.md`.)*

---

## 3. Post Body (Ready to Paste)

````markdown
after seeing the Astra 6.3 PCB routing thread blow up here, i ran a controlled test of **Codex (`gpt-6.3-astra`, high)** designing and routing a 25-part buck converter board (58 connections, strict DRC + referee judge) comparing plain KiCad against **Kelvin** (a free GPL-3.0 Rust port of KiCad 10 i built over the last month with a built-in Rust autorouter, one GPU window, and a 4-tool MCP server).

two upfront notes:
1. Kelvin itself was ported mostly with Claude Sonnet 5.5 + Claude Fable/Opus orchestrating (plus Gemini Neon on audits/copy and Muse Ember on cleanup), not Codex. i'm using Codex `gpt-6.3-astra` heavily right now to test Kelvin's MCP and review 0.2.1 code.
2. our first Codex run with Kelvin connected didn't help at all, and caught two real Codex MCP traps worth sharing here.

**runs (`gpt-6.3-astra` high, 25-part buck converter, 0 DRC / 0 unconnected to pass)**

| Run | Setup | Time | Cost | Input / Output | Kelvin calls | Judge |
| :--- | :--- | ---: | ---: | :--- | ---: | :--- |
| **B** | Plain KiCad (`pcbnew` + `kicad-cli`) | 507 s | $2.79 | 3.28M / 19.5k | n/a | PASS |
| **A** | Kelvin MCP registered, no hint | 510 s | $2.69 | 3.11M / 20.1k | **0** | PASS |
| **C (blocked)** | Told to use Kelvin (`approval_policy = "never"`) | 522 s | $2.99 | 3.96M / 19.2k | 10 (refused) | PASS |
| **C (fixed)** | Same, Kelvin tools pre-approved | 455 s | $2.50 | 3.17M / 17.3k | 52 | PASS |
| **D** | Steered to Kelvin's autorouter + pours | **346 s** | **$2.45** | 3.34M / **12.8k** | 62 | PASS |

*(n=1 per config, so the 2-4% spread between A and B is normal noise; Run D's slightly higher input comes from re-reading cached context over 62 turns even though output tokens dropped 35% and wall time dropped 32%.)*

**3 things the transcripts caught**

1. **`approval_policy = "never"` silently refuses non-read-only MCP tools.** In Run C (blocked), Codex refused Kelvin's write tools and Astra literally wrote its own stdio JSON-RPC client to work around it before falling back to `pcbnew`. Fix in `config.toml` under `[mcp_servers.kelvin]`:
```toml
default_tools_approval_mode = "approve"
```
2. **Astra defaults to hand-coding Python unless MCP instructions are loud.** In Run A, Astra made **0 Kelvin calls** and typed 106 lines of literal trace coordinates in `pcbnew` (where `SaveBoard` also silently wiped `.kicad_pro` clearance rules, costing 38 s to repair). Even in Run C, `search` pointed it to `board.add_track`, so it still typed tracks by hand.
3. **Once steered to Kelvin's native Rust autorouter, Astra split the job smartly.** In Run D, it hand-routed the gate drives and handed the rest to `board.autoroute`, pours, and `board.stitch_vias`: **32% faster** (`346 s` vs `507 s`) and **35% fewer output tokens** (`12.8k` vs `19.5k`), though cost only fell **12%** (`$2.45` vs `$2.79`) because of 62 turns of cached input. (Our separate 8-task blind file-mode test with Sonnet 5.5 saved 56.3% tokens / 68.5% cost; live/Codex multi-turn editing wasn't in that run and is getting a big steering + turn-batching pass in 0.2.1.)

**try Codex + Kelvin yourself**

Kelvin opens/saves normal KiCad 10 files (767 corpus files round-trip byte-identical, zero lock-in), puts all 6 editors in one `wgpu` window, beat KiCad 10.0.8 on 138/138 CLI/phase timings (Jetson Thor DRC `29.0 s` -> `1.39 s`), imports 11 formats (Altium, Eagle, EasyEDA, etc.), and packs JLCPCB / PCBWay / OSH Park fab zips (`kelvin pcb fab`).

One-line Codex setup:
```sh
kelvin ax setup --install codex
```
Press **Cmd+J / Ctrl+J** (or `kelvin mcp --attach`) on any open board to preview Codex's proposed edits right on copper with DRC diff, Accept/Reject, and one-click undo.

Early beta, solo maintainer, free GPL-3.0 (macOS Apple Silicon DMG notarized; Windows/Linux unsigned). Test on a git copy!

* Downloads: [trykelvin.app](https://trykelvin.app)
* Repo + full Codex baseline (`docs/ax/attach-baseline.md`): [github.com/hridaya423/kelvin](https://github.com/hridaya423/kelvin)
````

---

## 4. First Comment (Post Immediately After Submitting)

```markdown
couple extra notes from the buck converter transcripts that were kind of hilarious:

- in Run A, Astra actually passed the judge, parity, and DRC at `t=316 s` (5.2 minutes), and then spent the next **190 seconds (38% of the whole run!)** adding extra ground vias, silkscreen labels, pin-1 dots, and renders that `TASK.md` never asked for. adding a clean "stop when checks pass" nudge in your agent prompts saves a crazy amount of cached input cost on Codex.
- `docs/ax/attach-baseline.md` in the repo has the full raw breakdown (including the exact shell call counts, RSS, CPU seconds, and why a 25-part board is actually small enough that plain KiCad already finishes in ~8.4 min; we're testing larger boards like `iox32` and `nvme` next for 0.2.1).
```

---

## 5. Reply Bank (6 Most Likely Comments on `r/codex`)

### 1. "Wait, `default_tools_approval_mode = 'approve'` fixed blocked MCP tools in `approval_policy = 'never'`? Lifesaver."
> yeah that one cost us a whole run to catch! when `approval_policy = "never"` is on, Codex treats any MCP tool without `readOnlyHint: true` as refused, and `gpt-6.3-astra` is stubborn enough that instead of stopping, it literally wrote a Python stdio JSON-RPC client to call the binary behind Codex's back lol. adding `default_tools_approval_mode = "approve"` under `[mcp_servers.<name>]` fixed it immediately.

### 2. "Only 12% cheaper on Run D? Why bother over plain KiCad?"
> totally fair question on a small 25-part board! plain KiCad already took only 8.4 min / $2.79 on `buck`. the reason Run D only saved 12% on dollars even though it was 32% faster and used 35% fewer output tokens is that Astra took 62 individual MCP turns, re-reading cached context every turn. in 0.2.1 we're batching placement/routing calls and fixing the default MCP instructions so Codex doesn't burn 60 turns doing 10 calls of work, and testing denser boards (`iox32` / `nvme`) where hand-typing trace coordinates really falls apart.

### 3. "Does this work with my ChatGPT Pro / Plus Codex subscription or do I need API credits?"
> works right with your normal Codex CLI subscription (Plus or Pro)! Kelvin runs 100% locally as a free stdio MCP server, no extra API keys or cloud service required.

### 4. "Why did it take 62 Kelvin calls when you only have 4 MCP tools?"
> `open`, `search`, `do`, and `render` are the 4 tool definitions in `tools/list` (so we don't dump 686 schemas into context), and `do` can run batched scripts or individual edits. in Run D, Codex still made lots of small sequential `do` calls instead of batching placement and routing into fewer script calls, which is the exact thing we're tightening in 0.2.1.

### 5. "Will it mess up my existing KiCad 10 project or lock me into a weird format?"
> nope, zero lock-in is rule #1. Kelvin reads and writes standard KiCad 10 `.kicad_pro` / `.kicad_pcb` / `.kicad_sch` files directly (767 KiCad 10 corpus files load and re-save byte-identical), and it keeps its own config directory so it never touches your KiCad settings. still early beta though, so always test on a git copy and run KiCad's DRC before sending money to a fab.

### 6. "Wait, why did `pcbnew.SaveBoard` clobber `.kicad_pro` rules in Run A?"
> yep, `SaveBoard` rewrote `buck.kicad_pro` with default rules (`min_clearance` dropped from `0.15` to `0.0`), so Astra had to diff against the judge rules and patch the JSON back by hand. that's the exact kind of sharp edge agents hit when scripting KiCad's legacy Python API blind.
