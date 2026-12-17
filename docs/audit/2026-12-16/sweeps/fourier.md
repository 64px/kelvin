# Simulation: Fourier results and honest failures

State: implemented, **not compiled or tested**. No builds were allowed. `rustfmt` parses the changed files. The ngspice behaviour below was observed on ngspice 47 (`/opt/homebrew/lib/libngspice.dylib`) and on `first-checked` (sha256 `f05cb5ad…add07a`), offline, in a private scratch, on copies of repo demos and fixtures. Every "after" result is expected, not observed. This builds on the uncommitted R2-06 work (`sim2.md`) and changes no permission or level.

## What was wrong

| Case | Before (observed) |
| --- | --- |
| `kelvin.sim.run` with `fourier` | no Fourier data in the reply, `ok: true` (from `sim2.md`) |
| Fourier of a signal that does not exist | ngspice logs only `Warning from checkvalid`; CLI exit 0, no table, no message |
| Fourier on a run shorter than one period, on `.ac`, on `.op`, or with fundamental `0`/`abc` | `Error:` in the log only; CLI exit 0, no table |
| Fourier on `.dc` | ngspice prints a table that treats the sweep as time, so the numbers mean nothing |
| `P(R1)` | `no such function as P`; the vector is `R1:power` |
| Solver failure with `brief: false` | `ok: true`, warning in `problems` |

## Contract now

`kelvin.sim.run`:

- New field `fourier`, one entry for each answered request: `{signal, unit, fundamental_hz, thd_percent, magnitude[], phase_deg[]?}`. Array index is the harmonic number (0 is DC). ngspice gives ten.
- `brief` leaves out `phase_deg`. A reply over its cap keeps harmonics 0 to 3 without phases and says so.
- `thd_percent: null` with a problem line when the fundamental is zero or lost in noise. ngspice prints a THD of 1000 % for such a signal (seen on `sallen_key`, which has no transient source).
- `ok: false` when any requested analysis has no result. The problem line gives the reason: not a `.tran` run, run shorter than one period, or no table (with the nearest signal names).
- A fundamental that is not a positive SPICE number is refused as `bad arguments` before the run.
- `ok: false` on a solver failure, with or without `brief`. ngspice's Fourier complaints do not count as solver failures.

`kelvin sch sim`:

- `--fourier` with a non-`.tran` `--command`, or a bad fundamental, exits with the argument error.
- A Fourier request without a table exits non-zero and names the signal and reason. In workbook mode every transient tab must answer, at least one tab must be transient, and no table is printed for a `.dc` tab.
- `--fourier` with `--signal` (CSV) now prints the tables on stderr. Before, they were dropped.
- A solver failure without `--brief` exits non-zero and prints no result. This applies to `--command` and to workbook tabs.
- `--command .op --signal X` without `--brief` says to add `--brief`.
- `--fourier I(R1)` and `P(R1)` are sent to ngspice as `R1#branch` and `R1:power`.

## Changed

| File | Change |
| --- | --- |
| `crates/plugins/src/sim_summary.rs` | Fourier table parser, signal to vector names, unfit reasons, `solver_reason`; 3 tests |
| `crates/plugins/src/sim.rs` | `fourier` reply field, `ok` rules; 3 tests |
| `crates/ax/src/cli/sim.rs` | the CLI contract above, help text |
| `crates/ax/src/cli/sim_tests.rs` | 2 tests |

No engine change. The reply of the engine already holds the ngspice log.

## Proposed edits (not made)

1. `crates/plugins/kelvin.d.ts`, `KelvinSim.run`:
   - Add to the return type: `fourier?: {signal:string; unit:string; fundamental_hz:number; thd_percent:number|null; magnitude:(number|null)[]; phase_deg?:(number|null)[]}[]`.
   - In the parameter text, after the `fourier` sentence: `It needs a .tran run that keeps at least one period. Replies hold magnitude and phase by harmonic number, 0 being DC; brief leaves the phases out.`
   - Replace the two added lines on `ok` with: `ok is false when a requested signal, measurement or Fourier analysis has no value, or the solver reports a failure. With brief:true the signals list appears only if no signals, measure or fourier were requested.`
2. `crates/ax/src/ax/shell.rs`, "Simulation": replace `A missing value sets \`ok: false\`. Read \`problems\` even on success for unreliable measurements.` with `\`ok: false\` means a value is missing or the solver failed; \`problems\` says which. For THD add \`fourier: ["V(/out)=1k"]\` to a \`.tran\` run.`
3. Run `cargo xtask agent-text` after 1 and 2.
4. Engine `sim_run` argument help (`queries.rs:57`) stays correct: that command still returns the log.

## Proof cases

Setup as in `sim2.md`. Also copy `demos/simulation/rectifier` (1 V, 1 kHz sine) to `$W/rect` and `crates/plugins/tests/fixtures/sim-lowpass` to `$W/lp`.

| Call | Expected after |
| --- | --- |
| `lp`: `{fourier:['V(/out)=1k']}` | `ok: true`, `magnitude[1]` 3.53552 (hand value 5/√2 = 3.53553), `phase_deg[1]` -45. The pinned CLI prints these numbers today. |
| `rect`: `{fourier:['V(/rect_out)=1k','I(R1)=1k','P(R1)=1k'], brief:true}` | three entries, `ok: true` |
| `rect`: `{fourier:['V(/nope)=1k']}` | `ok: false`, nearest names |
| `rect`: `{command:'.tran 1u 100u', fourier:['V(/rect_out)=1k']}` | `ok: false`, "one period is 0.001 s" |
| `rect`: `{command:'.dc V1 0 1 0.1', fourier:['V(/rect_out)=1k']}` | `ok: false`, "needs a .tran run", no `fourier` key |
| `demos/simulation/up-down-counter`: `{command:'.op'}` | `ok: false` without `brief` too (`.probe alli` and digital nodes) |
| `rect` shell: `--command '.tran 1u 10m' --fourier 'V(/nope)' 1k` | non-zero exit, "no Fourier result" |
| `rect` shell: `--command .op --signal 'V(/rect_out)'` | non-zero exit, "Add --brief" |

A sweep of the simulation demos with `brief:true` (schematic directive and `.op`) flagged solver failure only on three `.op` runs that did fail (`.probe alli` with digital nodes), so the stricter `ok` adds no false alarm there. `hv_converter` did not finish its own directive within the sweep's wait and `q17` fails netlist generation, so neither was checked.

## To verify

```sh
cargo test -p kelvin-plugins sim
cargo test -p kelvin-ax sim
cargo xtask test-bar && cargo xtask dead-pub && cargo xtask file-size && cargo xtask dup-fn && cargo xtask swallow && cargo xtask comments
```

The new tests have not run and have not been seen to fail. Break once each:

| Test | Break |
| --- | --- |
| `logic_a_fourier_table_is_read_only_for_its_own_signal_and_fundamental` | drop the fundamental check in `spectrum` |
| `logic_a_current_or_power_signal_is_asked_for_by_its_ngspice_vector` | return `signal` unchanged from `fourier_vector` |
| `contract_a_fourier_analysis_ngspice_cannot_answer_is_said_and_is_no_solver_failure` | ignore the `fourier` flag in `solver_reason` |
| `contract_a_requested_fourier_analysis_is_answered_or_the_reply_is_not_ok` | drop `!unanalyzed` from `ok` |
| `contract_a_solver_failure_is_never_ok_in_either_reply` | restore `!(brief && failure.is_some())` |
| `an_rc_low_pass_fundamental_is_the_hand_value` (needs ngspice) | do not pass `fourier` to the run request |
| `contract_a_fourier_request_no_run_can_answer_is_refused_before_it_starts` | drop the `.tran` check in `parse` |
| `contract_a_missing_fourier_table_or_a_failed_run_is_an_error_without_brief` | make `solved` return `Ok(())` |

## Limitations

- The parser reads ngspice's printed table (checked on ngspice 47). Another layout reads as "no table", which is a failure, not a wrong number.
- ngspice accepts a fundamental near or above 1/step and prints aliased values. Kelvin does not check the step.
- The THD threshold (fundamental at most 1e-9 of the largest harmonic) is a judgment, not an ngspice rule.
- A signal expression with spaces or commas goes to ngspice as given. `I(...)` and `P(...)` are rewritten only when they name one element.
- `kelvin sim netlist` is unchanged; it ignores `.four`.
- `kelvin sch sim` in workbook mode now stops at the first failed tab and prints no earlier tab.
