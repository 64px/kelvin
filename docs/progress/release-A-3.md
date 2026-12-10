# Release 0.2.0, group A-3 (Agents: reach and the agent in the app)

Lead: thread `thread:delegated-task:command%3Amcp%3Aecd49ecc-e32f-4985-8129-a149e4b0dc7a%3Adelegate-task%3Ab1c55ec4-988d-4f69-9ade-72cf29d16c1d` (Sonnet 5.5), MacBook.
Integration branch `int/A-3` (worktree link `~/Honey/kelvin-wt/int-A-3`), cut from `v02` at `051e6bb96`. Seat: `seat-mac` through `~/kelvin-build/mac-seat` (shared with A-1, A-2, R-1 logic); app tests and renders on PC `seat-app1` / `seat-app2`.
Resume from this file, then `docs/plans/2026-12-09-release/LEAD-BRIEF.md` and `EXECUTION.md`.

## Packages

| Package | Builder | Level | After | State | Lane / branch / batch |
| --- | --- | --- | --- | --- | --- |
| A7c | lead | 2 | S3a, S1a | done, batch 1 (record done/A7c.md) | int/A-3 |
| A6e | Ember | 4 | A2b, A3f | accepted, batch 1 (done/A6e.md) | `t3/A6e` merged |
| A7b | lead | 4 | A2a, A3d, A3f | done, batch 1 (done/A7b.md) | int/A-3 |
| A6a | Ember | 4 | A2a, A3a, A7c (all in int/A-3) | done, batch 1 (done/A6a.md) | `t3/a6a` merged |
| A7a | Ember | 4 | A1a, A2a, A3a, A7c (all in int/A-3) | done, batch 1 (done/A7a.md) | `t3/a7a` merged |
| A6f | Ember | 5 | A3c (in v02) | done, batch 1 (done/A6f.md) | `t3/a6f` merged |
| A7d | Ember | 5 | A7a, A7b, A7c, U1a (U-1), W4A (W) | todo | |
| A6b | Ember | 9 | A3c, A4a, A4b, A6a, A8c | accepted, batch 3 (done/A6b.md) | `t3/a6b` merged |
| A6c | Ember | 9 | A3d, A3e, A8c | lane running (base v02 4fe61fb5f) | `t3/a6c` |
| A6d | Ember | 9 | A3c, A8c | accepted, batch 3 (done/A6d.md) | `t3/a6d` merged |

`crates/ax/src/do_tool.rs` and `crates/cli/src/surface.rs` are shared with A-2: check `docs/progress/release-A-2.md` before a lane of this group touches either.

## Decisions

- From the orchestrator (v02 `097c81ad0`, A9c): a batch that changes what an agent reads runs `cargo xtask agent-text --update` and adds a line with the new hash to `docs/ax/text-changes.md` in the same commit. Applies to A6e (new command) and A7c (tool refusals, setup text).
- No paid agent runs (EXECUTION.md section 5). A7a's launch path is proven by test and `--dry`.
- A7a: a changing `do` is a proposal only when its diff is not empty; the brief names no tool and says only to write lengths with `mm()` (reads give mm or nm by function, and the tool text says which).
- A6a, at the batch: attached, a Git command that rewrites files and the two project imports are refused (nothing there is a proposal); a reconnecting `--attach` session keeps its level.
- A6f: the plot settings are on the board, not in the project file, so the `plot_settings` page reads the board; no schematic title block page (no reader; a later package); a file state with HPGL plot format omits `format`, so setting the object back keeps it.

## A7c levels (the table to review)

`kelvin mcp --level` or `KELVIN_LEVEL`; default `project`; `<project>/.kelvin/agent-level` only lowers. Code: `plugins/src/policy.rs` (`Level`), `plugins/src/policy_gate.txt` (last column, one level per operation), `ax/src/access.rs`.

| Level | Permissions | Adds |
| --- | --- | --- |
| read | board.read, schematic.read, files.read | read boards, sheets and libraries, run checks, render, search |
| design | read + board.write, schematic.write | change and save board and sheets; page settings, symbol place/update/unit/library links |
| project | design + project.write, files.write | project settings, files inside the project folder, Git reads, local history snapshot/restore/tag |
| all | project + network, programs.open | part search and download, Git writes (`vcs.add amend branch clone commit fetch init pin_* pull push rebase remote remove* reset_to_upstream revert switch`), Python plugins, the simulator (every `sim.*`), paths outside the project folder |

Gate rows: 11 read, 6 design, 69 project, 36 all. A command that is not in the file needs design, a query read; a file argument raises it to at least project.

Decisions: attached sessions take the lowest of the hello level, `agents.json` `level` (default project) and the pin. `kelvin ax` shell commands keep every permission (a person runs them). AG-24: D3 default, no merge of an agent's file edits with a person's in 0.2.

## Batch 1 (sent 2026-12-10)

A6e, A7b, A7c, A6f, A6a, A7a. Next: A7d (A7a, A7b, A7c, U1a now met; check W4A in `v02`), then A6b, A6c, A6d (late; wait on A-2's A4b and A8c).

## Simulator fix (sent alone, based on `83e81a60a`)

SPICE text can run programs: at level `project`, `sim.run` with a `.control` block or a measurement holding `; shell` ran a shell command. All 15 `RunsSimulator` rows now need `all`; `kelvin sch sim` refuses when `KELVIN_LEVEL` is below `all`. The orchestrator agreed: no filtering of SPICE text, a person's simulator window is unchanged.

Other paths to ngspice:

- JS plugin host: refuses every `RunsSimulator` operation at any level (`policy::refusal`).
- Python plugins started by an agent: need `all` (`plugins/src/invoke.rs`).
- IPC API (`crates/api`): no simulator code, cannot reach ngspice.
- App: the simulator window is a person's; an attached agent goes through the same gate rows.

## Simulation for agents (A6b)

- `kelvin.sim.run` and the engine `sim.*` operations share one ngspice instance: a second run waits for the first. Stop latency is about 0.6 s (measured on `seat-eng`).
- A cancelled run replies `ok: false`, `cancelled: true` with the last partial points. Unknown signals name the three nearest by edit distance. On a run error the reply names the symbols without a simulation model (no test: no named proof).
- Fixtures: `crates/plugins/tests/fixtures/sim-divider` (V(/out) = 3 V by hand) and `sim-lowpass`.

## Later version

- Simulation at `project` through a real netlist check or a sandboxed ngspice.

## Open

- Batch 1 is in `v02`. A7d waits on W4A (todo). A6b, A6c, A6d lanes started 2026-12-10 after A8c (A-2 batch 10). Agent text on `v02` has 6 B free: a batch that adds a byte cuts one.
- My merged lane worktrees (A6e, A6a, A6f, A7a) are removed.
- A session below `all` can still write SPICE directives into a schematic; they run when a person or a level `all` session simulates it, as in KiCad.
- `kelvin jobset run` runs a jobset's `special_execute` programs under any `KELVIN_LEVEL`. Not an ngspice path; unchanged.
