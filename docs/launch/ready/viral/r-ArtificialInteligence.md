# r/ArtificialInteligence (Day 3: Monday 2026-12-21, 14:30 UTC)

- **Target slot:** Monday 2026-12-21, 14:30 UTC (9:30 AM EST / 6:30 AM PST). Weekday technical/industry crowd reads detailed empirical breakdowns best.
- **Flair:** `🛠️ Project / Build` (explicitly governed by Rule 3: standalone technical/educational value independent of any outbound link).
- **Rule compliance:**
  - Rule 2 (High-Signal Only) & Rule 3 (Standalone utility): teaches two generalizable engineering lessons backed by raw measurements and failure modes, fully useful even if the reader never downloads Kelvin.
  - Rule 4 (No Repetitive Doom or Hype): zero hype adjectives, includes every caveat (p-value, cache-read breakdown, the 2 tasks KiCad won, and the live-mode failure we hit today).
  - Rule 7 (Title Standards): under 120 characters, specific who/what/why, zero ALL CAPS, zero clickbait.

---

## 1. Title Options (Ranked)

1. **`Porting 946k lines of KiCad to Rust with 15 agents: what oracle gating and shrinking 686 MCP tools to 4 actually did`** *(116 chars)*
   - *Why #1:* Under the 120-char ceiling, leads with exact scale and the two concrete technical findings, zero clickbait or hype, signals real empirical substance immediately.
2. **`We cut CAD MCP tools from 686 to 4 and tested Claude Sonnet 5.5 + Codex on real PCBs: token data and failure modes`** *(115 chars)*
   - *Why #2:* Super grounded research-report tone that matches `r/ArtificialInteligence`'s skeptical technical crowd; slightly less emphasis on the 946k-line multi-agent port story.
3. **`Lessons from porting a 30-year-old PCB CAD suite (946k lines of Rust) with 15 parallel AI agents in 31 days`** *(107 chars)*
   - *Why #3:* Clean and compliant, though less specific about the MCP token compression data shown in the attached chart.

---

## 2. Media to Attach (Exact Order)

Upload as a **3-image gallery** (ready right now, zero new recording needed):

1. `docs/launch/ready/x-tokens/chart.png` | *Lead visual!* Immediately shows the 8-task blind file-mode benchmark (56.3% fewer tokens, 68.5% lower cost, 4.0x faster) AND visibly displays the two tasks where Kelvin lost (`+12.0% more`, `+36.8% more`) in red/grey. Showing your own losses on slide 1 kills "marketing fluff" criticism on sight.
2. `docs/launch/ready/rpcb/01-board.png` | Real working board view (layers, inspector, Checks panel, light porcelain `wgpu` canvas).
3. `docs/launch/ready/rpcb/06-3d.png` | Studio 3D view in the same single window.

---

## 3. Post Body (Ready to Paste)

```markdown
over the last 31 days i ported KiCad 10 (a 30-year-old C++ PCB CAD suite) to Rust using up to 15 parallel coding agents (~946k lines of Rust, 13,886 commits, free GPL-3.0 under the working name **Kelvin**). it opens/saves normal KiCad 10 files (zero lock-in), puts all six editors in one `wgpu` window, adds a native Rust autorouter, and beat KiCad 10.0.8 on 138/138 timed CLI/phase jobs (9.3x faster median, 81% less peak RAM; Jetson Thor DRC `29.0 s` -> `1.39 s`).

most posts about big multi-agent builds hide what broke. two empirical findings from this project apply to almost any large agent codebase or domain MCP server:

**1. Multi-agent codebases only scale past 500k LOC when a deterministic oracle replaces self-grading**

our model split: up to 15 parallel Claude Sonnet 5.5 lanes on isolated git worktrees (each with its own `CARGO_TARGET_DIR`, plus a dummy file under the default target path so misconfigured builds fail immediately instead of overwriting a sibling lane), Claude Fable/Opus orchestrating and merging, Gemini Neon doing audits/copy, and Muse Ember doing cleanup.

the trap was LLM-written tests. auditing our 6,220 unit tests showed **~30% of engine tests and ~60% of UI tests proved nothing useful** (getter right after setter, `!is_empty()`, constant against itself). we deleted them, forced every surviving test to fail when you mutate one real line of code, and used our local KiCad 10.0.8 (`kicad-cli`) oracle harness to verify **767 byte-identical KiCad 10 round-trip files** (+ 349 legacy files) and diff Gerber, drill, DRC, and ERC outputs mechanically against KiCad.

**2. Compressing a 686-tool CAD MCP down to 4 tools worked in file mode, then hit a pretraining trap in live Codex testing**

exposing all 686 CAD operations flatly flooded context and caused argument retry loops. collapsing the default MCP to **4 tools** (`open`, `search`, `do`, and `render` with zoomed PNG crops like `look: "R1"`) showed sharp drops in our Dec 17 blind 8-task paired **file-mode** eval with Claude Sonnet 5.5 (drawn randomly from 35 newly authored tasks, frozen binary, fresh sessions, all 16 runs counted):
* **Pass rate:** 8/8 on both; all 18 copper, outline, and drill exports matched fresh KiCad geometry.
* **Total tokens (incl. cache reads):** `1,020,715` vs `2,334,646` (**56.3% fewer total**, 25.4% median drop).
* **Billed cost & wall time:** `$0.67` vs `$2.12` (**68.5% cheaper**, because generated output tokens dropped nearly 5x: `19.7k` vs `97.7k`), and `3m 19s` vs `13m 23s` (**4.0x faster**). Biggest drops: board design (`131k` vs `926k`), routing (`45.6k` vs `214.8k`), review (`89.1k` vs `247.0k`).

**Honest limits and today's surprise failure:**
* KiCad beat Kelvin on the two small tasks (fab check `+36.8%`, setup `+12.0%`), two board designs drove 75% of savings, cache reads were 1.09M of 1.31M tokens saved, and n=8 gives sign-test p=0.289 (an earlier 28-task build passed 26/28 vs 27/28 with 26.9% fewer tokens across shared passes).
* **Live interactive editing (`--attach`) was NOT in that 8-task eval.** In today's first Codex (`gpt-6.3-astra`) baseline on a 25-part buck converter, Codex made **0 Kelvin calls** and wrote a 106-line Python `pcbnew` script instead because pretraining knew `pcbnew` and our 892-char MCP instructions never steered it to `board.autoroute` (plus Codex's `approval_policy = "never"` silently blocked write tools). Once unblocked and steered to Kelvin's autorouter, wall time dropped **32%** (`346 s` vs `507 s`) and output tokens dropped **35%** (`12.8k` vs `19.5k`), though cost only fell **12%** (`$2.45` vs `$2.79`) across ~60 cached-input turns. We're doing a major live-editing pass in 0.2.1.

for others building domain MCPs: how are you getting models to pick compact MCP tools over familiar bash/Python scripts? *(Full GPL-3.0 source and raw JSON receipts are in the comments.)*
```

---

## 4. First Comment (Post Immediately After Submitting)

```markdown
links to the raw benchmark files and source (completely free, GPL-3.0-or-later, early beta, solo maintainer, independent derivative port crediting KiCad's 30+ years of contributors):

- **Repo:** [github.com/hridaya423/kelvin](https://github.com/hridaya423/kelvin)
- **8-task blind file-mode token report & caveats:** `docs/ax/agent-tokens.md`
- **Dec 18 Codex (`gpt-6.3-astra`) baseline showing the 0-call failure & Run D fix:** `docs/ax/attach-baseline.md`
- **138-job speed scoreboard vs KiCad 10.0.8:** `docs/speed/scoreboard.md`
- **Downloads (macOS Apple Silicon notarized DMG; Windows x64 / Linux x86_64 unsigned):** [trykelvin.app](https://trykelvin.app)
```

---

## 5. Reply Bank (6 Most Likely Comments on `r/ArtificialInteligence`)

### 1. "p = 0.289 on n=8 isn't statistically significant! You're cherry-picking."
> totally agree, that's literally why i wrote p = 0.289 and included the two losses right in the chart and post! n=8 can't prove a universal advantage across every PCB workflow. what it does show clearly (alongside the earlier 28-task run at 26.9% fewer tokens across 26 shared passes) is that the big wins concentrate in multi-step design, routing, and review where blind file retries explode, while tiny 2-call tasks don't benefit from MCP discovery overhead.

### 2. "1.09M of 1.31M saved tokens were just cache reads, so the headline is misleading."
> fair check on the breakdown! even stripping cache reads out completely, non-cache tokens dropped from 350,416 (KiCad) to 131,091 (Kelvin), generated output tokens dropped from 97,677 to 19,680 (nearly 5x less generation), and actual billed API cost dropped 68.5% ($0.67 vs $2.12). cache reads still matter in wall clock and billing, which is also why in our Codex buck test today, 60 turns of cached reads ate most of the cost win even when wall time fell 32%.

### 3. "Is this just another disguised product promotion post?"
> no pricing, no paid tier, no SaaS, no waitlist, no login. it's GPL-3.0-or-later open source and i put the links in the comment so the write-up stands alone. honestly the Codex 0-call failure and the 30-60% useless AI test audit are things i wish someone had posted before i burned a week discovering them myself.

### 4. "You say 138/138 speed wins, what about interactive GUI performance or real complex boards?"
> good catch: those 138 timings are specifically CLI and in-process phase jobs on KiCad's demo boards (Jetson AGX Thor, VME-Wren, ColdFire, Video, PIC programmer), not interactive GUI panel DRC. in `docs/release/0.2.0-notes.md` we also note explicitly that on a busy PC interactive panel DRC took 1.36x KiCad's time and selecting all footprints on Jetson paused 184 ms, while `wgpu` pan/zoom clocked 0.515 ms median CPU per frame on an M4 Mac mini (144.1 ms p95).

### 5. "How do you prevent copyright/license problems when porting a C++ codebase with agents?"
> Kelvin is an explicit derivative work under KiCad's exact license: **GPL-3.0-or-later**. we never pitch it as an independent rewrite. every ported `.rs` file starts with `// Port of KiCad 10.0.8 <path>.`, `NOTICE` and `docs/credits/KICAD-AUTHORS.txt` ship in the repo, and Kelvin is independent of and not endorsed by KiCad or LF Projects.

### 6. "Why did shrinking from 686 tools to 4 work so well, wouldn't `search` add extra turns?"
> it adds one fast local lookup (~0.84 ms median in our discovery benchmark), which is tiny compared to injecting 686 JSON schemas into every single turn's prompt and watching the model hallucinate parameter names across 20 retries. the bigger catch we just learned today on Codex is that a 4-tool surface has to make high-leverage tools like `board.autoroute` loud and obvious in its top-level instructions, or the model defaults to writing Python scripts over shell.
