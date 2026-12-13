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
| A7d | Ember, resumed on Astra 6.3 High | 5 | A7a, A7b, A7c, U1a (U-1), W4A (W) | ready, batch 6 | `t3/a7d` integrated |
| A6b | Ember | 9 | A3c, A4a, A4b, A6a, A8c | accepted, batch 3 (done/A6b.md) | `t3/a6b` merged |
| A6c | Ember | 9 | A3d, A3e, A8c | accepted, batch 3 (done/A6c.md) | `t3/a6c` merged |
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

## Jobsets and programs (orchestrator, batch 3)

- Under a `KELVIN_LEVEL` below `all`, `kelvin jobset run` refuses a jobset that holds a `special_execute` job before any job runs; `kelvin sch sim` refuses too (both through `shell_allows_programs`, `ax/src/access.rs`). Unset, both run as before.
- No agent operation runs a jobset: no engine command, MCP tool, script verb, IPC call or attached-app call reaches `jobset_run` (only the CLI and the app's Run Jobs, a person's click). Agent exports also refuse to write `.kicad_jobset` (`DESIGN_EXTENSIONS`, `plugins/src/outputs.rs`).
- `kelvin.sim.run` is a script verb, not an engine operation, so it carries no effect list; it requires `programs.open`, which only level `all` grants. `a_session_below_level_all_starts_no_simulator` (cli mcp) now calls it at `project`.

- `kelvin plugin run` and `plugin test` refuse a Python plugin under a `KELVIN_LEVEL` below `all` (orchestrator's ruling after batch 3, `ax/src/plugin.rs` `allowed_here`). `plugin trust` refuses to record trust for a Python plugin the same way (batch 5). JS plugins stay sandboxed and run as before. `kelvin plugin preview` never starts Python.

## A6d by hand

`kelvin.datasheet({file: "formulas.pdf"})` on `kicad/pcb_calculator/docs/tracks_width_formulas.pdf`: `pages: 11`, `outline[13]`: 1 "Temperature Rise in PCB Traces", 8 "Appendices", 8 "An Interesting Observation", 8 "ANOVA Tables Related to the Various Analyses", 9 "Table 2", 9 "Regression ofLn(I)vsLn(DT),Ln(W), and Ln(Th), DN Data", 9 "Table 3", 9 "Effects of Introducing Dummy Variable, D, Into The Regression (Refer to Table 2)", 10 "Table 4", 10 "Regression ofLn(I)vsLn(DT) and Ln(A), IPC (External) Data", 10 "Table 5", 10 "IPC (External) Results Using A = W*Th.", 10 "(Note almost no new information is obtained.)". No heading repeats; the missing spaces are the PDF's text runs.

## Batch 3 checks

- PC `int-A-3`: `cargo check --workspace --all-targets` 0; tests ax 106, cli 77 + mcp 6, engine 2659, plugins 177, render 85, no failures. The footprint border test fails with the `render/src/library.rs` fix removed.
- PC `seat-app1`: app 1090 passed, 1 failed (`state_stays_small_...`, also failing on `v02`, O-L's batch).
- App snapshots judged (the footprint preview change reaches the app): `footprint-viewer`, `footprint-viewer-filtered`, `place-footprint-chooser`, `sheet-chooser-many`. No page or drawing-sheet line in any preview, nothing else changed to the eye.
- Mac, merged head: source gates and `agent-text` 0.

## Batch 4 checks

- PC `seat-eng`: ax 106, cli 77 + mcp 7, no failures. Mac, merged with `v02` at `9f5ed6e67`: source gates, `kicad-cli-check` and `agent-text` 0. The new test fails without the gate.

## Batch 5 checks

- Mac seat: `cargo test -p kelvin-cli --test mcp -- a_shell_under` 3 passed; the trust test fails without the gate. Source gates and `kicad-cli-check` 0. Not run on the PC (every seat was busy).

## Later version

- Simulation at `project` through a real netlist check or a sandboxed ngspice.

## Open

- Batches 1, 2 and 3 are in `v02`; batches 4 (the Python plugin gate) and 5 (the trust gate) are sent. A7d is the last package. Agent text uses 4432 of 4500 B.
- The remaining worktrees are `a7d` and `int-A-3`. Keep both for review.
- A session below `all` can still write SPICE directives into a schematic; they run when a person or a level `all` session simulates it, as in KiCad.
- A jobset's `special_copyfiles` job and destinations can write outside the project under any `KELVIN_LEVEL`, as every CLI export with `-o` can. Levels confine paths for agent sessions, not shell commands.

## Batch 6, A7d recovery

A designer running a long job should choose a review mode once per project, see the changed items and pictures, then keep or undo the run once. Saving still needs a separate decision. Merged the existing lane through 54ab785f2. The inherited tests waited indefinitely when the first call reloaded Review.

- Baseline on seat-app1 with a bounded receive in move_step, 5 passed and 2 failed. Both the save and interrupted undo proofs timed out after the first call restored Review. The old export test also never looked for the written file.
- Lane dff710baf loads the project choice, splits a kept run from subsequent edits, checks staged paths before auto-apply, and pauses the script at a file operation. The comparison runs off the frame on a snapshot with dirty documents. The card uses the same pairs and renderer as A7b.

- Integrated through eb5cc47df at 7cce15209. Scripts pause before an export, with the original host permissions checked on resume. Scripts cannot export an unaccepted design. A changed draft commits under the run selected at settlement so the first script after Keep belongs to the new run. Stop now also denies later calls from an external session.
- Added scene checks for narrow activity, named changes, the warning and grouped history.

- Recovered the baseline log after the disconnect. No active A-3 job or newer result remained. The next compile found E0425 because the pinned Rune kit lacks CHEVRON_RIGHT. Switched history to the shared disclosure control at 1da92d713, integrated at ffebda8cd.
- Offline app proof on seat-app1, ffebda8cd. Eight focused tests passed in 10.33 s. Removing the activity, 80-character limit, read, save, host approval and undo checks in the PC snapshot failed all eight in 7.86 s. The export reached disk and the undo crossed the person's edit. Restored the snapshot and verified an empty diff. The attachment, plugin, stand-in agent, keyboard and run checks reported 61 passed, 0 failed, 2 ignored, 1140 filtered out in 20.69 s. The two ignored tests cover off-frame ghost construction and a randomized sheet highlight run.
- The PC measured tools/list at 4432 B and instructions at 2499 B. Pin and reason integrated from 633b710d7. The seat scratch folder holds `a7d-{base,initial,red,restored,text}.log`.
- After T-C and O-L finished, the integrated c5a59e9d5 ran on seat-app1. The CLI surface tests passed 3/3, the MCP design change and save passed 1/1 and agent-text matched the pin with no denied names. Local and attached tools/list measured 4432 B and 4121 B. The app built and the job exited 0. Run, presence and bar produced 9, 3 and 7 PNGs with 11 probes and zero failures.
- Judged the 19 images in PC seat scratch `a7d-shots`. Fixed the notice overlap, clipped project title and hidden part names at caa68d921, merged at 3c721847b. T-C took the next slot before the corrected scenes.
- Merged 27f9ec1ac at 06e73a164. Kept the focused bar, find and presence notices, automatic script tracking and manual acceptance feedback. Replaced the stale file approval toast with a refusal. No toast calls remain in changed app files.
- At 4a5f310d4, after O-L, 53 app tests passed, 0 failed and 2 were ignored in 11.47 s. App build and 20 PNGs across 12 probes passed. Judged all in PC seat scratch `a7d-final`, including focused split review. Logs `a7d-final.log` and `a7d-final-agent-*.log`. Released to T-C. Removed an unused import after the build.
- A7d ready. See `docs/plans/2026-12-09-release/done/A7d.md`. At the combined merge preserve the moved proposal card alongside the focused run card. Combined A9d host remains outside this proof.
