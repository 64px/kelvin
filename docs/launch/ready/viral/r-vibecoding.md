# r/vibecoding (Day 1 / Tomorrow: Saturday 2026-12-19, 17:30 UTC)

- **Target slot:** Saturday 2026-12-19, 17:30 UTC (12:30 PM EST / 9:30 AM PST), 2.5 hours after `r/accelerate`.
- **Flair:** `Showcase/Project`
- **Rule compliance:**
  - Rule 1 (No low effort): human-written, zero AI slop phrasing.
  - Rule 2 (Vibe coding dev tools must be approved via X): Kelvin is a **PCB design app** (like the 1,076-pt "Minecraft in Rust" post), not a vibe-coding IDE/dev-tool startup. Frame it strictly as a vibecoded hardware CAD suite.
  - Rule 3 (No shilling): explicitly explains tools/models used, workflow, and build insights anyone running multi-agent builds can steal.
  - Rule 4 (No vibe coding pessimism): mods ban anti-AI trolls here, making it a super friendly high-upside crowd.

---

## 1. Title Options (Ranked)

1. **`I ran 15 parallel AI agents for 31 days to port KiCad (PCB design) to Rust (~946k lines, 21x faster DRC). Here's the exact setup that kept it from collapsing into slop.`**
   - *Why #1:* Hits the exact chord `r/vibecoding` is obsessed with right now (look at the front-page thread asking *"what does 'I have 15 agents doing X' even mean?"* with 178 comments, plus the 1,076-pt *"I made Minecraft in Rust"* post). Promises concrete takeaways right in the title, which satisfies Rule 3 before a mod even clicks.
2. **`I vibecoded a full Rust port of KiCad 10 (~946k lines, 13,886 commits) in a month with 15 parallel agents. Same project files, one GPU window, built-in autorouter, and what actually worked.`**
   - *Why #2:* Super clear on the whole product, echoes the successful "I made Minecraft in Rust" structure, slightly less punchy on the "how it didn't collapse" hook.
3. **`Everyone asks how people actually run 15 coding agents at once without creating a dumpster fire. I used it to port a 30-year-old PCB CAD suite to Rust in a month.`**
   - *Why #3:* Very conversational hook tied to that front-page thread, though slightly riskier if that thread has scrolled off the front page by Saturday afternoon.

---

## 2. Media to Attach (Exact Order)

Upload as a **6-image gallery** (ready right now! Distinct from `r/accelerate`'s video thumbnail, shows real working software immediately like the 1,205-pt Titanic gallery, and proves it isn't a mock):

1. `docs/launch/ready/rpcb/06-3d.png` | *Caption:* `3D Studio tab inside the same single wgpu window (KiCad's PIC programmer demo, synthesized stand-in models).`
2. `docs/launch/ready/rpcb/01-board.png` | *Caption:* `Main board view: layers + properties on the left, Checks panel on the right, editing tools pinned at the bottom.`
3. `docs/launch/ready/rpcb/02-cross-probe.png` | *Caption:* `Split view: schematic and PCB side by side with bidirectional cross-probing on U3 (7805 regulator).`
4. `docs/launch/ready/x-tokens/chart.png` | *Caption:* `Blind 8-task file-mode agent benchmark (Claude Sonnet 5.5): 56.3% fewer tokens, 68.5% lower cost, 4.0x faster (and yes, KiCad beat Kelvin on the 2 small tasks at the bottom).`
5. `docs/launch/ready/rpcb/05-length-tuning.png` | *Caption:* `Live length tuning right on the copper with target readout before placing.`
6. `docs/launch/ready/rpcb/03-checks.png` | *Caption:* `Checks panel jumping straight to broken traces and DRC markers.`

*(Optional alternative: if you record Clip 1 from `00-strategy.md` before 17:30 UTC, upload Clip 1 as a native video instead, since video also does huge numbers on `r/vibecoding`. Otherwise this 6-image gallery is already super sharp.)*

---

## 3. Post Body (Ready to Paste)

```markdown
saw a thread here this week asking what "running 15 parallel agents" actually looks like instead of Twitter hype. here's the exact setup i ran for the last 31 days.

i built **Kelvin**, a free GPL-3.0 desktop circuit board CAD app (not a coding startup or IDE, just a Rust port of KiCad 10): ~946,000 lines of Rust, 13,886 commits. opens/saves normal KiCad 10 files (zero lock-in), puts all six editors in one `wgpu` GPU window, adds a native Rust autorouter, imports 11 formats (Altium, Eagle, EasyEDA, LTspice, etc.), and beat KiCad 10.0.8 on **138/138** CLI/phase timings (9.3x faster median, 81% less peak RAM; Jetson Thor DRC `29.0 s` -> `1.39 s`, idle RAM `587 MB` -> `242 MB`).

**the model split**
* **up to 15 parallel Claude Sonnet 5.5 lanes** writing code in isolated git worktrees (using Sonnet on worker lanes instead of Opus kept usage sane)
* **Claude Fable / Opus** orchestrating, reviewing diffs, and merging compiling branch heads
* **Gemini Neon** for audits and docs/copy
* **Muse Ember** for dead-code cleanup passes

**5 habits that kept 946k lines from falling apart**

1. **Isolate build dirs and booby-trap the default.** Two agents sharing a Rust `target/` overwrite each other's binaries, and 15 compilers blew through a 64 GB Windows page file. Each lane got its own worktree and `CARGO_TARGET_DIR`, and `.cargo/config.toml` points the default target under a plain dummy file (`SET-CARGO_TARGET_DIR-lanes-rule-6`) so a misconfigured command dies instantly. Switching the edit loop from release (15 min) to incremental debug (~40 s) made everything move 20x faster.
2. **Never let an agent grade its own work.** We wired KiCad 10.0.8 (`kicad-cli`) in locally as an automated oracle: **767 KiCad 10 corpus files** load and re-save byte-identical, and Gerber, drill, DRC, and ERC outputs get diffed against KiCad.
3. **Delete fake AI unit tests ruthlessly.** At 6,220 tests, an audit showed **30% of engine tests and 60% of UI tests proved nothing real** (getter right after setter, `!is_empty()`). We ripped them out, required breaking 1 real line to prove each test fails, and added `cargo xtask comments` to reject narrating AI comments.
4. **Shrink MCP from 686 tools to 4.** When we added MCP so agents can design PCBs in Kelvin (`Cmd+J` live previews with undo), exposing 686 flat commands flooded context. Collapsing to `open`, `search`, `do`, and `render` (zoomed PNG crops like `look: "R1"`) cut Claude Sonnet 5.5 **file-mode** tokens **56.3%** (1.02M vs 2.33M), API cost **68.5%** ($0.67 vs $2.12), and wall time **4.0x** (3m 19s vs 13m 23s) across 8 blind tasks (8/8 passed both ways; KiCad beat Kelvin on 2 small setup/fab-check tasks in shot 4). Live `--attach` editing wasn't in that run and is getting a big steering pass in 0.2.1.
5. **Blunt rules beat long prompts.** Two lines in `AGENTS.md` carried the repo: *"Do not invent behaviour. If KiCad's code is unclear, read more of it"* and *"A row that only compiles is not done."*

early beta, solo maintainer, free GPL-3.0 (independent port crediting KiCad's 30+ years; macOS Apple Silicon DMG notarized, Windows/Linux unsigned). happy to answer anything about the 15-lane workflow!

* Downloads: [trykelvin.app](https://trykelvin.app)
* Repo + `AGENTS.md` + benchmarks: [github.com/hridaya423/kelvin](https://github.com/hridaya423/kelvin)
```

---

## 4. First Comment (Post Immediately After Submitting)

```markdown
if you want to poke around the exact orchestration rules and benchmarks i mentioned, they're all right in the repo:

- `AGENTS.md` at the repo root has the lane rules, test-bar rule (break one line to prove the test fails), and build isolation setup
- `docs/speed/scoreboard.md` has all 138 timings against KiCad 10.0.8
- `docs/ax/agent-tokens.md` has the 8-task blind file-mode token benchmark and raw caveats
- `docs/ax/attach-baseline.md` has our fresh Codex (`gpt-6.3-astra`) live test showing where agents still ignore MCP tools if you don't steer them right

happy to share more about what broke with 15 lanes (spoiler: disk space, pagefile OOMs, and merge conflicts in shared files were 80% of the pain).
```

---

## 5. Reply Bank (6 Most Likely Comments on `r/vibecoding`)

### 1. "Wait how do you actually manage 15 agents at once without losing your mind?"
> you don't babysit 15 chat tabs by hand, you'd fry your brain in 20 minutes. one orchestrator agent (Fable/Opus) reads every lane's progress file, checks which lane finished or stalled, reviews the diff, runs workspace check + slop gates, and merges into `main`. each lane only touches its own scoped module in its own worktree and keeps a `docs/progress/<lane>.md` file so if a session dies or hits context limits, a fresh agent picks right up from that file.

### 2. "How much did 31 days of 15 parallel agents cost?"
> way cheaper than running Opus on everything because the 15 worker lanes were Claude Sonnet 5.5, and cleanup/gardening passes ran on Muse Ember. Fable/Opus only ran as the single orchestrator reviewing and merging. still heavy usage across subscriptions over a month, no pretending it was $20, but the real cost killer in multi-agent builds isn't the base model price, it's infinite retry loops when there's no deterministic test oracle.

### 3. "How did you stop the 15 lanes from causing git merge hell?"
> two things: strict path ownership per lane (so lane A touches router, lane B touches fab exports, lane C touches schematic, nobody edits another lane's crate), and smallest-possible edits to shared files like `Cargo.toml` or `lib.rs`. the orchestrator merges heads continuously instead of waiting for huge week-long branches to diverge.

### 4. "Wait, why did you delete 30-60% of the tests? Isn't more tests better?"
> not when an agent writes them to make its own checklist turn green. we caught UI tests asserting that a button handler flipped a boolean field right after calling the setter, or checking `output.contains("ok")` when the actual board geometry was garbage. those fake tests burn compile time and give you false confidence. forcing every test to catch a real 1-line bug mutation + letting `kicad-cli` diff actual outputs cut noise way down.

### 5. "Wait, I know zero electrical engineering. Can I actually vibe a real PCB with this?"
> you can get surprisingly far on simple 2-layer boards (like an LED controller, macro pad, or sensor breakout) because Kelvin hooks into Claude Code / Codex / Cursor, checks DRC/ERC rules, and exports JLCPCB/PCBWay fab zips. just don't blindly order mains-voltage or high-speed RF stuff without learning the basics or having someone review it, because passing DRC means your traces don't short, not that your circuit math is electrically smart.

### 6. "Can I use `AGENTS.md` / your 4-tool MCP pattern for my own non-hardware project?"
> 100%, that pattern works on basically any domain with lots of actions. instead of registering 200+ MCP tools that eat your context before the model even reads your prompt, expose `open` (compact summary), `search` (ranked local lookup over your operations), `do` (batched execution that returns the diff + validation errors in one round-trip), and `render` (if your domain is visual). we saw huge token drops on multi-step tasks just from stopping schema bloat and blind retries.
