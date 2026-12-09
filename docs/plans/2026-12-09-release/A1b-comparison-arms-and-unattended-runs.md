# A1b Comparison arms, pre-registered rules, and an unattended runner

| | |
| --- | --- |
| Track | Agents |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group A-1 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5: the arms decide whether "better than KiCad" is fair, and the runner touches money and long processes. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group A-1 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: orchestrator |
| Size | L, about 1,100 changed lines (runner and arms about 800, KiCad skill and arm notes about 250, docs about 50) |
| Depends on | A1a (the job generators, the grader, the record format) |
| Blocks | none; A5 and every release claim use its report |
| Owns | `xtask/src/bench_agent/arms/` (new), `xtask/src/bench_agent/suite.rs` (new), `xtask/src/bench_agent/stats.rs` (new), `xtask/src/bench_agent/claim.rs` (new), `docs/ax/bench-agent.md` (sections "Arms", "Running it unattended", "The claim") |
| Shares | `xtask/src/bench_ax/agent.rs` with A1a: A1a first (makes it `pub(crate)`, adds fields); this package then replaces the `Arm` enum use in `agent::run` by the `ArmSpec` below. `xtask/src/bench_agent/mod.rs` with A1a: A1a first, this package adds subcommands `suite`, `claim` |

## Efficiency ruling of 2026-12-09: no paid agent run in this package

The owner: "after all the changes we run the benchmark once, to not waste my subscription usage". `EXECUTION.md` section 5 wins over every step and proof below that starts a live agent (`claude -p`, `bench-ax`, `bench-agent run` or `suite`, a smoke, daily, weekly or nightly plan, a measurement of one text or surface against another). While the plan is built this package is proven without an agent: tests on fixtures and reference solutions, and a `--dry` mode that stops where the agent would start and prints the command. Every live measurement this package asks for is an arm or a family of the one campaign that runs after the whole plan is merged.

## Outcome

- Five named arms run the same generated job on the same model with the same limits: `kelvin`, `kelvin-bare` (the MCP tools with no instructions and no skill), `kelvin-cli` (the shell commands only), `kicad-bare` (kicad-cli, KiCad's Python, file editing), `kicad-skill` (the same plus a good KiCad skill), and, where a public one runs, `kicad-mcp` (a public KiCad MCP server, pinned). An IPC-API arm `kicad-ipc` runs on the Mac mini for the board families.
- `cargo xtask bench-agent claim --baseline kicad-skill --candidate kelvin <results>` prints the sentence that may be said, computed by rules fixed before the first comparison run: paired by job, bootstrap interval, a non-inferiority margin on finished-and-clean, failures counted at full spend.
- `cargo xtask bench-agent suite --plan <file>` runs a plan unattended with a per-run cap, a total cap, resume after a crash, and exit code 1 when the Kelvin arm regressed against a stored baseline. The cost per run and per plan is written down.
- The same job is run by the same model tier on every arm; results of a weaker model (Haiku 5.5) run as a description-quality canary.

## Findings covered

| Id | Severity | What | Current anchor |
| --- | --- | --- | --- |
| BEN-07 | S2 | Arms unequal: Kelvin arm has MCP instructions, an installed skill and `kelvin.d.ts`; the KiCad arm gets one sentence and `--setting-sources ""` | `xtask/src/bench_ax/agent.rs:35` (`tools_note`), `:126`, `:130` |
| BEN-08 | S2 | One model constant, one client | `xtask/src/bench_ax/agent.rs:9` (`MODEL`), `:111` (`claude_program`) |
| BEN-11 | S1 | "Better than KiCad" has never been measured against the strongest simple alternative: no skill arm, no public KiCad MCP server, no IPC arm, no ablation of Kelvin's own text | `xtask/src/bench_ax/agent.rs` (two arms only) |
| BEN-12 | S2 | No unattended runner: the three real jobs were run by hand with `~/kelvin-build/audit/ax-runs/run.sh`; each `bench-ax run` is one task and one arm; no resume, no total budget, no regression exit code | `xtask/src/bench_ax/mod.rs:195` `run_one`; `run.sh` |

## How the code works today

`bench_ax::agent::run(arm, run_dir, kelvin, limit)` (`agent.rs:99`) builds, per run: `<run>/mcp.json` (Kelvin arm: the server entry that `kelvin ax setup --install claude-code` registered in a private `CLAUDE_CONFIG_DIR`; KiCad arm: `{"mcpServers": {}}`), `<run>/bin/` with wrappers on PATH (`tool_path`: Kelvin arm one `kelvin` wrapper; KiCad arm `kicad-cli` and `kipython` from `crate::kicad_cli::agent_wrappers()`, which export the private `KICAD_CONFIG_HOME` and `KICAD_CACHE_HOME`), then runs `claude -p --model claude-sonnet-5-5 --output-format stream-json --verbose --strict-mcp-config --mcp-config <file> --permission-mode bypassPermissions --no-session-persistence --max-budget-usd 15` with the prompt on stdin and `CLAUDE_CODE_DISABLE_AUTO_MEMORY=1`. KiCad arm adds `--setting-sources "" --disable-slash-commands --tools Bash,Read,Write,Edit,Glob,Grep`; Kelvin arm adds `--setting-sources project --tools ...,Skill --add-dir <client>` and `CLAUDE_CODE_DISABLE_BUNDLED_SKILLS=1`. The process is bounded by `crate::oracle_run::run_child(&mut command, limit)` (default 1800 s). Nothing else retries, resumes or caps total spend.

`xtask/src/kicad_cli.rs` is the only source allowed to name the KiCad program (`cargo xtask kicad-cli-check`, rule 29 of `docs/briefs/lanes.md`, scans `*.rs *.py *.sh *.ps1 *.cmd *.bat`). Any script of this package that starts KiCad's Python or the CLI goes through `agent_wrappers()` or `command()`.

## Work, in order

1. **`ArmSpec` instead of `Arm`.** In `xtask/src/bench_agent/arms/mod.rs` define
   ```rust
   pub struct ArmSpec {
       pub name: &'static str,
       pub mcp: Vec<McpServer>,          // servers put into mcp.json
       pub path_tools: Vec<(String, String)>, // wrappers written into <run>/bin
       pub skill: Option<PathBuf>,       // a folder with SKILL.md, copied into <client>/.claude/skills/
       pub instructions: Instructions,   // Full | None (Kelvin arms only)
       pub note: String,                 // one sentence, see step 2
       pub claude_flags: Vec<String>,    // the flags that differ
       pub host: Host,                   // Any | Mini (needs a GUI session)
   }
   ```
   and `fn arms() -> Vec<ArmSpec>`. `agent::run` takes `&ArmSpec` and `model: &str` (the `MODEL` constant becomes the default). Existing arm names `kelvin` and `kicad` stay valid as aliases of `kelvin` and `kicad-bare` so `bench-ax` still runs.
2. **Equal footing.** One rule for every arm: the prompt is the job text, then one sentence naming the tools, then `CLOSING`. The sentence has the same shape for all arms: "Your tools: <what>. <Where the stock libraries are>." Lengths within 20 % of each other. Same tool list for the built-in tools (`Bash,Read,Write,Edit,Glob,Grep`; `Skill` only for arms that have a skill). Same `--max-budget-usd` (lower it from 15 to 6, which is three times the dearest run seen), same wall limit (1,800 s), same model, same `CLAUDE_CODE_DISABLE_AUTO_MEMORY=1`. Do not give any arm hints about the job. The Kelvin arms keep `kelvin ax setup --install claude-code` (this is the product's real install path).
3. **The Kelvin arms.**
   - `kelvin`: as today.
   - `kelvin-bare`: same MCP tools, but the server is started with an environment variable that sets the instructions to the empty string and no skill is installed. Add the switch in `crates/cli/src/session.rs:57` and `:164` (`let instructions = if bare_instructions() { "" } else {...}`) behind `KELVIN_MCP_INSTRUCTIONS=none`. Purpose: it measures what A5's always-on text buys. This is a code change in `crates/cli/`; it is two lines and A2a (which changes the same lines to a function of `attached`) goes first, so rebase on A2a.
   - `kelvin-cli`: no MCP server; `kelvin` on PATH; the skill installed by `kelvin ax setup --print` for the shell flavour (the skill that says "MCP not connected"). Note: `kelvin ax` has no edit verb (`bugs-ax.md` section 2.4, "There is no CLI way to edit a design"); this arm measures that. It is expected to do poorly on `design` and `change`.
4. **The KiCad arms.**
   - `kicad-bare`: the current KiCad arm (kicad-cli, `kipython` with `pcbnew`, Read/Edit/Write on `.kicad_pcb` and `.kicad_sch`).
   - `kicad-skill`: `kicad-bare` plus a skill at `xtask/src/bench_agent/arms/kicad-skill/SKILL.md`, 120 to 200 lines, written to the standard of Kelvin's own skill (`crates/ax/src/ax/shell.rs:377` `skill`). It must contain what an expert would hand a new colleague: where the stock symbols, footprints and 3D models are and how to list pins of a symbol with a 10-line Python function over the `.kicad_sym` text; how to write a `.kicad_sch` and `.kicad_pcb` skeleton that KiCad 10 opens, and the library tables; the `pcbnew` calls for placing, routing, zone fill, DRC, and `kicad-cli` recipes for DRC, ERC, gerbers, drill, BOM, position files; the three or four mistakes that every agent makes. The author must not be the agent that edits Kelvin; the reviewer is the orchestrator with the owner's KiCad-veteran notes (`docs/audit/2026-12-09/kicad-veteran.md`). Do not copy Kelvin's strings into it.
   - `kicad-mcp`: `kicad-bare` plus a public KiCad MCP server. Procedure for the executor: search GitHub once for public KiCad MCP servers; take the two with the most stars that have a commit in the last 12 months and a README that lists tools for PCB or schematic work; pin each at a commit SHA; install into a private virtualenv under `<run root>/arms/kicad-mcp/<sha>/` once (not per run); write `mcp.json` with its stdio command. Record in each `run.json` the server name, SHA, tool count and the byte size of its `tools/list`. The server must start through the wrappers of `kicad_cli::agent_wrappers()` so it uses the private KiCad config; if it hard-codes a path to a KiCad program, record that and run it against a symlinked install. A candidate that cannot be made to start within an hour is dropped and the report lists it as "could not run" (one line, with the error). I did not verify any server's tool list; the research file names `lamaalrajih/kicad-mcp` (S48) and says "per-tool behaviour not verified".
   - `kicad-ipc`: KiCad 10's IPC API (the `kicad-python` package, import name `kipy`) against a running board editor. It needs a GUI session and the API server enabled in KiCad's settings, so it runs on the Mac mini (`host: Mini`), never on the MacBook screen (AGENTS.md "Working defaults"). The arm is `kicad-skill` plus a short note on `kipy` and a launcher that opens the job's board in `pcbnew` before the agent starts, through the mini desktop tools. Scope: families `route`, `review`, `change` (board only). Whether KiCad 10.0.x exposes schematic editing over IPC is not verified; the executor checks the `kipy` documentation of the installed version and records it in `docs/ax/bench-agent.md`; if not, `design` is "not applicable" for this arm. If the GUI cannot be driven unattended, this arm stays manual and the report says so.
5. **Second model and second client.** `--model` flows from the plan. The plan for a release comparison runs Sonnet 5.5 (headline), Haiku 5.5 (canary: run `kelvin` and `kelvin-bare` only) and the strongest model the account has. A second client (Codex) is optional and not part of this package; leave `claude_program()` as the one seam (`BENCH_AX_CLAUDE`, `agent.rs:111`) and write down in `docs/ax/bench-agent.md` what a second adapter needs: its own MCP config file, its headless flag, and a transcript parser with the same record fields.
6. **Statistics** (`stats.rs`, about 120 lines, no dependency). Input: records of runs, paired by `(family, seed)`. Output per pair of arms: pass rates with counts, paired difference of finished-and-clean with an exact sign-test p, ratios of medians for cost-weighted tokens, calls, shell calls, wall, each with a 90 % bootstrap interval (2,000 resamples of jobs, seeded). An unfinished run counts at its full spend, not at zero, and its tokens go into the ratio; the table also gives the ratio over runs that passed on both arms, labelled "biased towards easy jobs". A job on which the baseline arm failed to start (setup error, not an agent failure) is excluded from both and listed.
7. **The claim** (`claim.rs`). `bench-agent claim --baseline <arm> --candidate <arm> <results>...` prints a sentence only when the pre-registered conditions hold, otherwise it prints which condition failed. The conditions are written into `docs/ax/bench-agent.md` before the first comparison run and committed: (a) at least 12 paired unseen jobs per family it speaks about, and at least 3 families; (b) non-inferiority: the candidate's finished-and-clean rate is not below the baseline's by more than 10 points (one-sided, exact); (c) efficiency: the upper end of the 90 % interval of the ratio of cost-weighted tokens is below 1.0 for "cheaper", likewise calls for "fewer calls"; (d) shell calls and tool errors reported, not gated; (e) only `generated` and `sealed` jobs count (A1a). The sentence is generated: "On N unseen jobs (families ..., Sonnet 5.5, seeds ...), <candidate> finished clean on a of N and <baseline> on b of N; cost-weighted tokens x.xx times (90 % interval lo to hi), calls x.xx times, shell calls m against n." The text of a release note quotes this output; nothing is rounded in its favour.
8. **The suite runner** (`suite.rs`). `bench-agent suite --plan plan.toml --root <dir>`. Plan fields: `arms`, `families`, `jobs_per_family`, `repeats`, `model`, `max_run_usd` (default 6), `max_total_usd`, `timeout_s`, `concurrency` (default 2; the PC is memory-bound, AGENTS.md "This machine"), `baseline` (path of a stored `baseline.json`). Behaviour: expand the plan into runs `(arm, family, seed, repeat)`; seeds for `generated` jobs are drawn from the OS once and written to `<root>/plan.lock.json` so that all arms get the same jobs and a restart gets the same ones; skip a run whose `run.json` exists; run the rest with a pool of `concurrency` workers; add each run's cost to a total and stop starting new runs when it passes `max_total_usd`, leaving a clear line in `suite.log`; grade every run when it ends (A1a grader); at the end write `report.md` and `regression.md`. Exit codes: 0 done and no regression, 1 regression (the `kelvin` arm's finished-and-clean rate fell more than 10 points below `baseline`, or its median cost-weighted tokens rose more than 25 %), 2 runner error, 3 stopped by the total cap. Results go outside the repository: default root `~/kelvin-build/bench-agent/<date>/` (on the PC `C:/kelvin-build/bench-agent/<date>/`, with the TMP rules of AGENTS.md: scratch in the stream's tmp folder, runs deleted after grading except transcripts of failed runs).
9. **Unattended schedule.** Three plans in `docs/ax/bench-agent.md`: `smoke` (kelvin only, one job per family, 4 runs, run daily when the lane merges), `weekly` (kelvin and kicad-skill, 3 jobs per family, 24 runs), `release` (all arms, 8 jobs per family, 2 repeats). The schedule itself is created by the orchestrator with `schedule_task`; the executor delivers the plan files and the command lines, not the schedule. Machine: the Mac mini for everything (it has Claude Code and a GUI for `kicad-ipc`); the PC only for `kicad-cli`-only arms if the mini lacks a KiCad 10 install (check `kicad-cli --version`; the audit ran 10.0.7 on the Mac and the harness expects 10.0.8: record the version in every `run.json`, and refuse to compare runs of different KiCad versions).
10. **Sealed transcripts.** For jobs from a sealed pool (A1a step 8) the runner writes the transcript to `<root>/private/` and only `run.json` (numbers, no text) to `<root>/results/`. Lane agents read `results/` only. This is a convention backed by the orchestrator's rule, not a technical barrier; say so in the doc.

## Proof

- BEN-07: after the change, `bench-agent list-arms` prints, for each arm, the exact prompt tail it receives, the tool list, the skill (path and byte size), the MCP servers; a reviewer reads them side by side. The note sentences differ in length by less than 20 %.
- BEN-11: one smoke run per arm on the `route` family with seed 1 (cost about 0.5 USD each) produces a `run.json` that has a `Grade`; `claim` on two arms prints either a sentence or the failed condition.
- BEN-12: start `suite --plan smoke.toml`, kill the process after the second run, start it again with the same command: it skips the finished runs and completes the plan; `plan.lock.json` is unchanged. Set `max_total_usd` to 1: the suite stops after the first run that crosses it with exit code 3.
- Tests under the bar of AGENTS.md "Verification", each broken once before commit:
  1. `a_failed_run_counts_at_its_full_spend_in_the_ratio` (hand-computed 6-job table). Kind: logic no gate reaches. Break: count a failed run as zero.
  2. `the_claim_is_refused_with_eleven_jobs_and_with_two_families` (pure function). Kind: guards a contract (what may be said). Break: lower the minimum to 6.
  3. `a_suite_restart_does_not_rerun_a_finished_job_and_keeps_the_seeds` (fake agent that writes `run.json`; no model call). Kind: logic no gate reaches. Break: ignore `run.json` on start.
  4. `the_arms_are_given_prompt_notes_of_similar_length` (property over arms). Kind: guards the fairness contract. Break: add 300 characters to one note.

## Cost, stated

From the three real jobs on Sonnet 5.5 (`ax-transcripts.md`): 1.88, 0.53 and 2.04 USD. For planning: `smoke` 4 runs about 5 USD per day; `weekly` 24 runs about 30 USD; `release` 4 families x 8 jobs x 2 repeats x 5 arms = 320 runs, about 400 USD at 1.25 USD per run (the KiCad arms may cost more per run; not measured). With `max_run_usd` 6 the worst case of `release` is 1,920 USD, so `max_total_usd` is a required field of the plan and has no default.

## Out of scope

- The job generators and the grader: A1a.
- Any change to what Kelvin tells agents: A5. This package only adds the `none` switch for the ablation arm.
- Writing the claim into the site or README: owner.
- A Codex adapter.

## Owner decisions

1. Release-comparison budget: about 400 USD per full comparison. Recommendation: approve one comparison before the launch and the `smoke` plan daily (about 5 USD). Default: the executor delivers the runner and runs only `smoke` and one `kicad-skill` against `kelvin` pair on `route` (about 15 USD) to prove it works.
2. Who reviews the KiCad skill for fairness. Recommendation: the person who wrote `kicad-veteran.md`. Default: the orchestrator.

## Dropped

Nothing dropped. Not verified: the existence and tool lists of public KiCad MCP servers other than the one named in the research file; whether KiCad 10.0.x IPC covers schematics; that the Mac mini has a KiCad 10 install.
