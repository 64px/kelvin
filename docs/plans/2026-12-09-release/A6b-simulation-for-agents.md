# A6b Simulation for agents: `kelvin.sim.run` returns numbers, can be stopped, and is a job when it is long

| | |
| --- | --- |
| Track | Agents, second pass |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group A-3 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5: it decides what a simulation reply contains within a byte budget, and it ties a long external run to the job protocol. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group A-3 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: orchestrator |
| Size | M, about 800 changed lines (about 400 code, 150 d.ts and recipes, 250 tests and fixtures) |
| Depends on | A4a and A4b (a cancel flag and the job reply for runs over `wait`), A3c (the `kelvin.d.ts` block layout and `recipes.tsv`), A8c (the byte budget and paging), A6a (the plan route as the second way in) |
| Blocks | A9d (the `sim` family) |
| Owns | `crates/plugins/src/sim.rs` (new), `crates/plugins/src/host.rs` (one `"sim_run"` arm), `crates/plugins/src/prelude.js` (one block), `crates/plugins/kelvin.d.ts` (one block), `crates/engine/src/ax/recipes.tsv` (two rows) |
| Shares | `host.rs`, `prelude.js` and `kelvin.d.ts` with A2b, A3a, A3b, A3c, A3d, A3e, A6c, A6d, A6f (each adds a separate block; order A2b, A3a, A3c, A3b, A3d, A3e, then these, by package id) |

## Outcome

- `kelvin.sim.run({command: ".tran 1u 5m", signals: ["V(out)"], measure: ["max V(out)"]})` returns, in one call and under 3 KB: the simulation type, the signal names that exist, the operating-point table for `.op`, each measurement with its value and unit, and for each requested signal the minimum, maximum, final value and 64 evenly spaced points.
- A wrong signal name answers with the names that exist. A schematic with no simulation model on a part answers with the references that lack one.
- A run that outlives `wait` is a job (A4b): the reply carries `job`, phase and elapsed; `stop` ends ngspice and leaves the design untouched. A run never changes the design.
- The simulator needs no shell and no file: `kelvin sch sim` stays for people.

## Findings covered

| Id | Sev | One line | Anchor (commit `defff1147`) |
| --- | --- | --- | --- |
| AG-02 | S1 | The 15 `sim.*` operations are refused in a script; the shell command `kelvin sch sim` writes a file and has no result data on the default surface; no benchmark job needs simulation | `crates/plugins/src/policy.rs:149` (`RunsSimulator` refusal); `policy_gate.txt` (`sim.run`, `sim.probe`, `sim.signals`, `sim.trace`, `sim.workbook`, ... all `refused simulator`); `crates/ax/src/cli/sim.rs:19` |

## How the code works today

- The simulator is the engine's own port: `crates/engine/src/sim/simulator/`. `queries.rs:263` `run_request(loaded: &LoadedSchematic, request: &RunRequest) -> Result<Value, CommandError>` runs a simulation and returns the reply that the `sim.run` query returns. `RunRequest` (`queries.rs:87`) has `command`, `options`, `timeout`, `signals`, `tuners`, `multi_run`, `measurements`, `measurement_formats`, `user_signals`, `fourier`, `ngspice` (a path), a `cancel: CancelFlag` and a `live` callback. `loaded_schematic(engine)` builds the `LoadedSchematic` from the open design (`queries.rs`, used by `:255`). `Ngspice::run_with(session, cancel)` (`ngspice.rs:452`) takes a `&AtomicBool`.
- `run_reply` (`queries.rs:~290`) already builds `signals` (sorted), `operating_points`, `traces` for the chosen signals, and `measurements_json` (`row, expr, units, value, text`). Its output is not bounded by a byte budget.
- The script host refuses every operation whose effects contain `RunsSimulator` (`policy.rs:149`: "it starts the simulator, a separate program"). `kelvin.export.*` is the pattern for a host operation that is not a command: `host.rs:245` arms `"export_fab"`, `permissions.require(..)`, then a function in `crates/plugins/src/export/`; the JavaScript side is `prelude.js` and the type is in `kelvin.d.ts`.
- The CLI (`crates/ax/src/cli/sim.rs`) parses `--command`, `--signal`, `--tune`, `--multi-run`, `--fourier`, `--workbook`, `--timeout` and writes a file; `USAGE` at `:19` is the list of what a person can ask.
- Not read: how ngspice is found and loaded (`Ngspice` struct, shared library or program), and whether it is thread-safe next to the engine. Step 1 reads `ngspice.rs:1-120` first.

## Work, in order

1. **Read the loader.** Open `crates/engine/src/sim/simulator/ngspice.rs` and `crates/ax/src/cli/sim.rs`. Write down in the progress file: how ngspice is found, whether a second run can start while one runs, and what the error is when it is missing. The reply for a missing ngspice is a normal error with the fix ("ngspice is not installed; install it or set `ngspice` to its path"), not a panic.
2. **The host operation.** New `crates/plugins/src/sim.rs`: `pub fn run(engine: &Engine, args: SimRun, cancel: &AtomicBool) -> Result<Value, Failure>`. `SimRun` fields: `command` (text, required unless the schematic holds a `.tran`, `.ac`, `.dc` or `.op` directive: then default to it and echo it), `signals` (list), `measure` (list), `tune` (map of reference to value), `fourier` (list), `timeout` (seconds, default 30, at most 300), `points` (default 64, at most 256). Build a `RunRequest` and call `run_request`. Permission: `ProgramsOpen`, plus `SchematicRead`; in A7c's levels the simulator is allowed at `project`. Why a host operation and not a command: the engine command `sim.run` returns the whole reply with all traces; the verb must bound the reply.
3. **The reply.** From the engine's reply build `{type, command, ok, signals: [names, at most 40, then "n more"], operating_points?: [{name, value, unit}] (at most 40 rows), measurements: [{expr, value, unit, text}], traces: [{signal, unit, min, max, final, points: [[x, y]...]}], problems: []}`. Downsample by even index, and always keep the first, last, minimum and maximum points. Round to 6 significant digits. Hard cap 3 KB for the default, `detail: true` raises it to 12 KB and A8c pages the rest. A signal that does not exist: `problems` names it and lists the three nearest signal names by edit distance (reuse `names.rs` `similar` at `crates/engine/src/ax/names.rs:289`). A part without a model: list the references (the engine already knows: `sim.model_editor` query names them; read how and reuse it, do not parse the netlist).
4. **Cancel and jobs.** Take the cancel flag from the run's `Job` (R0b and A4a). Set `request.cancel` from it and pass the same flag to `run_with`. A run that crosses `wait` seconds becomes a job through A4b's table; `stop` sets the flag and the reply says `cancelled`, with whatever partial points the engine holds (if none, none). Trap: ngspice may not poll the flag for a long `.tran`; measure how long a stop takes on a 20 s run and write the number in the progress file. If it is over 2 s, say in the reply "stopped; ngspice took n s to end".
5. **JavaScript and types.** `prelude.js`: `kelvin.sim = { run(options) {...} }` with the same style as the `export` block. `kelvin.d.ts`: one `interface KelvinSim` and its doc comment, with a one-line example that uses generic names (a resistor and a capacitor, not a part of a benchmark task). Recipes: rows "simulate the circuit" and "measure a rise time" in `recipes.tsv`.
6. **The plan route.** `sim.run` as a plan step stays possible through A6a; its reply is the engine's unbounded one, so A6a's reply shape must pass it through A8c's cap. No work here beyond a test of that.

## Proof

| Finding | Before | After |
| --- | --- | --- |
| AG-02 | `do {code: "return kelvin.query('sim.run', {command: '.op'})"}` on an RC fixture: "not allowed in a script: it starts the simulator". `do {plan}` of the same: same refusal | `do {code: "return kelvin.sim.run({command: '.op', signals: ['V(out)']})"}` returns the operating point and a 3 KB or smaller reply |

New tests (the fixtures are a hand-made RC divider and an RC low-pass; no corpus board):

- `an_rc_divider_operating_point_is_the_hand_value` (checks logic against a value not from the code under test): R1 = 1 kOhm, R2 = 3 kOhm, source 4 V, so V(out) = 3 V; the reply says 3 within 1e-6. Break: change the signal index in the reply builder; the value is wrong.
- `a_long_trace_is_cut_to_the_point_budget_and_keeps_its_extremes` (property over many inputs): a 10,000-point trace in, 64 points out, minimum and maximum present, bytes under the cap. Break: take the first 64 points instead of even indices.
- `an_unknown_signal_lists_the_near_names` (pins AG-13 style teaching for this verb): `V(ouT)` answers with `V(out)`. Break: return the plain error.
- `a_stopped_run_ends_and_the_design_is_untouched` (guards a contract): start a 5 s transient with a short stub ngspice or the real one when installed, set the flag, expect `cancelled` and an unchanged engine revision. Marked `#[ignore]` when ngspice is absent, with the reason. Break: ignore the flag.

Gate: the engine's own simulator oracle runs are unchanged; run `cargo test -p kelvin-plugins`. The interactive simulator window is untouched.

## Out of scope

- A picture of a waveform: not built here. If `plot_tab.rs` (`crates/engine/src/sim/simulator/plot_tab.rs`) already rasterises, a follow-up adds `picture: true`; the executor writes the finding in the progress file and does not build a plotter.
- Editing sim models (`sim.set_model`, `sim.set_library_model`): reachable as plan steps through A6a, not wrapped.
- Workbooks (`sim.workbook`): A6a's route only.

## Owner decisions

None.

## Dropped

Nothing. Not verified: that `sim.model_editor` lists the parts without a model in a form that step 3 can reuse; the executor reads `queries.rs` for it.
