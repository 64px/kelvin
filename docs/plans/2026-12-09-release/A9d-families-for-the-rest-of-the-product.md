# A9d Benchmark families for the rest of the product: `setup`, `library`, `sim`, `fabcheck`, `app`

| | |
| --- | --- |
| Track | Agents, second pass |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group A-1 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5: the graders must not use Kelvin to judge Kelvin; designing a grader per family is judgement. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group A-1 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: orchestrator |
| Size | M, about 900 changed lines (about 600 code, 300 fixtures and tests) |
| Depends on | A1a (the family framework, `Grade`, `kicad-cli` grading), A6b (simulation) and A6c (fab read-back) for two of the five, A7a for `app`, A6f for `setup` |
| Blocks | none |
| Owns | `xtask/src/bench_ax/families/setup.rs`, `library.rs`, `sim.rs`, `fabcheck.rs`, `app.rs` (new), `xtask/src/bench_ax/spec.rs` (five generator registrations) |
| Shares | `bench_ax/mod.rs` and `spec.rs` with A1a, A1b (one line per family) |

## Efficiency ruling of 2026-12-09: no paid agent run in this package

The owner: "after all the changes we run the benchmark once, to not waste my subscription usage". `EXECUTION.md` section 5 wins over every step and proof below that starts a live agent (`claude -p`, `bench-ax`, `bench-agent run` or `suite`, a smoke, daily, weekly or nightly plan, a measurement of one text or surface against another). While the plan is built this package is proven without an agent: tests on fixtures and reference solutions, and a `--dry` mode that stops where the agent would start and prints the command. Every live measurement this package asks for is an arm or a family of the one campaign that runs after the whole plan is merged.

## Outcome

- Five more families exist beside `design`, `route`, `review`, `change`, each a generator of unseen jobs with a grader that does not run Kelvin:
  - `setup`: set the stackup, net classes, text variables and a title block from a prose spec; graded by reading the `.kicad_pro` and `.kicad_pcb` with `kicad-cli` exports and a JSON compare, plus `kicad-cli pcb drc` still clean.
  - `library`: make a symbol and a footprint for a part given by a description of its pinout and package (a generated one); graded by loading both in `kicad-cli` (a schematic and a board that use them pass ERC and DRC) and by pin count and pad geometry compared to the spec.
  - `sim`: a small analogue circuit and a question ("what is the cutoff frequency", "does the output settle in 1 ms"); graded by running the agent's saved netlist in ngspice (the same engine KiCad uses) and comparing the answer to the closed form of the generator, within 5 %.
  - `fabcheck`: a board with a seeded fault in its fab package (a layer missing, a drill file with the wrong units); the agent finds it; graded by comparing its report to the known fault.
  - `app`: the `change` and `review` jobs run through the app's launch configuration (A7a) on a headless attached session.
- The report ranks them separately and marks which are measured on unseen seeds. No family has a pass rate that an agent can reach by memory of a fixed answer: each answer is a function of the seed.

## Findings covered

| Id | Sev | One line | Anchor (commit `defff1147`) |
| --- | --- | --- | --- |
| AG-20 | S2 | 12 domains of the matrix that no benchmark job touches (setup, rules, library work, simulation, panelization, import, stackup, text variables) | `AG0` section 2, column g; `xtask/src/bench_ax/tasks.rs` (12 tasks, none of them a library, simulator or fab-read job: not re-read in full) |

## How the code works today

- The benchmark has 12 fixed tasks with graders in `xtask/src/bench_ax/` (`tasks.rs`, `oracle.rs`, `board.rs`, `fab_check.rs`, `plugin_check.rs`, `report.rs`, `agent.rs`, `seed.rs`). `fab_check.rs` already reads a fab package for a task, with Kelvin or KiCad code that A1a's rule 7 requires to be KiCad's, not Kelvin's: the executor reads it.
- A1a adds families with `Job {family, seed, prompt, setup, expect}`, the `Grade` record, and the rule that grading goes through `kicad-cli` (called only through `crate::kicad_cli::command()` of `xtask/src/kicad_cli.rs`, per `AGENTS.md`).
- ngspice is used by the simulator (`crates/engine/src/sim/simulator/ngspice.rs`: `run_with` at `:452`); whether the machine that runs the benchmark has a copy that is independent of Kelvin's wrapper is not verified.

## Work, in order

1. **The generators.** One function per family in `families/`, each takes a seed and returns a `Job`; the prompt names the intent and never a command (A1a step 5's rule). `setup`: random stackup (2, 4 or 6 layers with random thicknesses), 2 to 4 net classes with random widths, 2 variables, a title. `library`: a part with 8 to 24 pins and a package from a short list of standard families with random pitch within a known range. `sim`: an RC or RLC network with random values; the closed-form answer. `fabcheck`: a corpus board plus a fault from a list of 5, chosen by seed. `app`: wraps `change` and `review`.
2. **The graders.** Each grader is a function over the saved project and the `Job`'s expectation; none calls `kelvin` (the `grader-independence` check of A1a covers this: extend its list). `sim` uses ngspice directly; if it is not independent, the family is marked `unverified` in the report and says why.
3. **The `fabcheck` fault list.** Five faults that A6c's reader must be able to find, each a known edit of a generated fab package: a missing layer file, a drill in inches where the job says mm, an outline that does not close, a mask layer swapped, a silk layer that is empty. The expected answer is the fault's name.
4. **Report.** `report` prints a table per family with the unseen marker. Add the five to the nightly plan of A9c only after one manual run each (cost estimate in the progress file).
5. **Cost.** Run each family once with 3 seeds on Sonnet 5.5, with Kelvin only, and write the cost; the nightly gets the cheap ones first.

## Proof

| Finding | Before | After |
| --- | --- | --- |
| AG-20 | nothing measures setup, library, simulation or fab read-back | five families with first numbers |

- `each_generator_makes_a_job_whose_answer_the_grader_accepts_from_a_reference_solution` (checks logic against an expectation that is not the grader's own: a hand-built solution for one seed per family passes and a broken one fails). Break: make a grader accept an empty project.
- `the_sim_answer_matches_the_closed_form_within_5_percent` (property over 20 seeds with ngspice: the generator's formula against the simulator). Break: change the formula's factor.
- `a_grader_does_not_start_kelvin` (guards independence: scan the grader sources for the binary name and the `kelvin_engine` crate). Break: add a call.
- The numbers are the evidence: first pass rates, calls and cost per family.

## Out of scope

Panelization, import and impedance families (no verb or no grader yet: listed in the progress file with the reason). The sealed pool (A1a step 8).

## Owner decisions

None.

## Dropped

A `route` variant per router feature (the router track owns its own harness, R1-S2a). Not verified: that ngspice on the benchmark machine is independent of Kelvin's wrapper.
