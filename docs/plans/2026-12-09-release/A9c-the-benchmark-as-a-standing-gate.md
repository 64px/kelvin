# A9c The benchmark as a standing gate: nightly runs, a generated scoreboard, a deny list, a text hash

| | |
| --- | --- |
| Track | Agents, second pass |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group A-1 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Ember 1.1: scripts, a plan file and two gate checks, each with a fixed shape. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group A-1 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: orchestrator |
| Size | M, about 700 changed lines (about 400 code and scripts, 300 tests) |
| Depends on | A1a (the runner and the families), A1b (arms and the unattended runner) |
| Blocks | none; lands in wave 1 so that every later package is measured |
| Owns | `xtask/src/bench_ax/plan.rs` (new: the nightly plan), `xtask/src/bench_ax/scoreboard.rs` (new: the generated table), `xtask/src/agent_text.rs` (new: the deny-list and hash checks), `xtask/checks/agent-text-hash.txt` (new), `docs/ax/scoreboard.md` (generated sections), `.github` or the lane's scheduler file only if one exists (not verified) |
| Shares | `xtask/src/main.rs` registration with every xtask package (one line) |

## Efficiency ruling of 2026-12-09: no paid agent run in this package

The owner: "after all the changes we run the benchmark once, to not waste my subscription usage". `EXECUTION.md` section 5 wins over every step and proof below that starts a live agent (`claude -p`, `bench-ax`, `bench-agent run` or `suite`, a smoke, daily, weekly or nightly plan, a measurement of one text or surface against another). While the plan is built this package is proven without an agent: tests on fixtures and reference solutions, and a `--dry` mode that stops where the agent would start and prints the command. Every live measurement this package asks for is an arm or a family of the one campaign that runs after the whole plan is merged.

## Outcome

- `cargo xtask bench-agent nightly` runs a fixed plan: 4 families (`design`, `route`, `review`, `change`) x 3 seeds, one arm Kelvin, within a budget (A1b's runner stops at the budget), and writes `docs/ax/runs/<date>.json`. The plan file names the seeds' policy (fresh each night, written into the result).
- `cargo xtask bench-agent scoreboard` writes `docs/ax/scoreboard.md` from the result files; nobody edits the numbers by hand. A gate check fails when the file differs from what the result files produce.
- `cargo xtask agent-text` (a merge-gate check) fails if any text an agent reads (the `INSTRUCTIONS`, tool descriptions, `search` recipes, hints, `kelvin.d.ts`) contains a name from the deny list (parts, nets, footprints and commands of benchmark tasks and of the frozen real jobs), and fails if the hash of `tools/list` plus the instructions differs from the committed hash without a changed line in the same commit's note file (so a text change is a visible decision, not an accident).
- A result file that shows a drop of pass rate of 20 points or more against the median of the last 5 nights opens a note in `docs/progress/agent-regression.md` (a file, not a message to a person: the owner reads it).

## Findings covered

| Id | Sev | One line | Anchor (commit `defff1147`) |
| --- | --- | --- | --- |
| AG-19 | S2 | no standing gate: unseen jobs run by hand, the scoreboard is hand-written, nothing fails when product text names a benchmark part, nothing pins the text that every session pays for | `docs/ax/scoreboard.md` (hand-written tables; "Setup" names the run snapshot `9e5bb4119`); A1a step 1 (the leak removal) is a one-time edit, not a check |

## How the code works today

- `cargo xtask bench-ax` runs 12 fixed tasks in two arms; `docs/ax/scoreboard.md` is the hand-written result of one run (model, agent, Kelvin snapshot, KiCad version, a table per task). A1a adds `bench-agent` with families and unseen jobs, and a one-time removal of benchmark-shaped text (BEN-01 to BEN-03: `do_tool.rs:18-22`, `surface.rs:15`). Nothing re-checks that after A1a lands. A1b adds a budgeted runner that needs no one.
- The five merge-gate checks of `AGENTS.md` ("Verification": `test-bar`, `dead-pub`, `file-size`, `dup-fn`, `swallow`) have an allow-list pattern in `xtask/checks/` that may only shrink; `agent-text` follows it.
- The text an agent reads has one size that matters: the always-on text (A5 targets at most 7,000 bytes), and the `tools/list` was 9,881 B at the benchmark snapshot.

## Work, in order

1. **The plan.** `plan.rs`: a literal list of `(family, seeds, arm)`, the budget in dollars (default 20 per night) and a stop rule: three runs in a row that fail the same way end the night (a broken build is not three more bills). Output to `docs/ax/runs/<date>.json` with the Kelvin commit, the model id and the seeds.
2. **The scoreboard.** `scoreboard.rs` reads `docs/ax/runs/*.json` and writes the tables: per family the last night, the median of the last 5, pass rate, calls, shell calls, tool errors, cost, with the words "unseen" or "tuning set" per row (A1a's rule). The old 12-task section is kept as history with its note that it is the tuning set. A check compares the file to the generated text.
3. **The deny list.** `xtask/checks/agent-text-deny.txt`: the parts, nets, footprints, command strings and file names of tasks 1 to 12 and of the frozen jobs, one per line, written once by hand from `xtask/src/bench_ax/tasks.rs` and the three real jobs (the executor lists them; a reviewer checks for misses). `agent_text.rs` collects the agent-facing strings by their sources (the constants and files named in "Owns" of A1a step 1 and A5; one function lists them, so a new text source must be added there: a test enumerates `INSTRUCTIONS`, `DO`, the schema descriptions and `recipes.tsv`) and fails on a match with the line number.
4. **The hash.** `agent-text-hash.txt` holds the SHA-256 of the concatenation of `tools/list` (the four tools with their schemas) and the instructions, and their byte counts. A change of text changes the hash; the check fails until the file is updated in the same commit with a one-line reason in `docs/ax/text-changes.md`. A byte count above the ceiling of A5 (7,000 for the always-on text; the schema ceiling is the current size plus 5 %) also fails.
5. **The regression note.** After a nightly, compare to the median of the last 5; append to `docs/progress/agent-regression.md` when the pass rate drops 20 points or cost rises 50 %.
6. **How it runs.** The command is the whole feature. Whether the repository has a scheduler (a cron on a lane, a CI file) is not verified; if none exists, the package ships the command and a line in `docs/handoff.md` for the person who schedules it. Do not add a scheduler.

## Proof

| Finding | Before | After |
| --- | --- | --- |
| AG-19 | text can name `C50` again without a failure; the scoreboard is a hand-written page | `cargo xtask agent-text` fails on `C50` in `INSTRUCTIONS`; the scoreboard equals the generated one |

- `a_benchmark_part_in_agent_text_fails_the_check` (pins the deny list): add a line with a denied part to a fixture text source; the check fails with the line. Break: skip `recipes.tsv` in the collector; the fixture on that source passes, so the test, which covers each source, fails.
- `a_text_change_without_the_hash_and_the_reason_fails` (guards the pin). Break: compare the byte count only.
- `the_scoreboard_check_fails_on_a_hand_edit` (guards the generated file). Break: skip the comparison.
- `the_nightly_stops_after_three_equal_failures` (pins the bill rule) with a fake agent. Break: remove the stop rule.
- The gate itself is the run: `cargo xtask agent-text` and `bench-agent scoreboard` on the real tree; their outputs are the evidence.

## Out of scope

The scheduler. A web page for the scoreboard. A sealed pool (A1a step 8). Judging the cost of the nightly (A1a's estimate is 15 USD for one arm of 12 runs and is not measured).

## Owner decisions

The nightly's dollar budget. Recommended default: 20 USD per night, one arm. The owner can set 0 (the command exists and is run by hand).

## Dropped

A comparison with the KiCad arms every night (A1b's arms are for a release, not every night: 4 arms triple the bill). Not verified: that `bench-agent` exists under that name after A1a (A1a's spec names it; this package follows its final name).
