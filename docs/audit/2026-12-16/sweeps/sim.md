# Simulation returns the numbers needed to decide (first sweep)

State: implemented, **not compiled or tested**. No builds were allowed. `rustfmt` parses the five changed Rust files; nothing has type-checked them.

## Contract

### Shell

```sh
kelvin sch sim --command '.tran 1u 5m' --signal 'V(/out)' --brief board.kicad_sch
kelvin sch sim --command '.tran 1u 5m' --signal 'V(/out)' --at 1m --cross 1.65V board.kicad_sch
```

- `--brief`, `--at` and `--cross` replace the CSV with the same lines `kelvin sim netlist` prints: extremes and end value with their positions, AC peak and half-power crossings, readings with the interpolation interval, threshold crossings.
- They read `.op`, `.dc`, `.ac` and `.tran`. `--multi-run` gives one block for each step.
- Arguments that cannot work are refused before ngspice starts: no `--command` or `--signal`, more than 8 of `--signal`, `--at` or `--cross`, another analysis, `(phase)`, AC power, a wrong unit.
- A run with a solver failure in its log, a transient that stops before `tstop`, or a sweep that repeats (second DC source) exits nonzero with no summary.
- A signal with no data names the three nearest signals. All bad signals are listed together.
- The permission check, the CSV bytes and the default report are as before.

### Script

`kelvin.sim.run({..., brief: true})` leaves out `points`. Each trace is `{signal, unit, x_unit, min, min_at, max, max_at, final, final_at}`. An AC gain trace is `{signal, unit, x_unit, peak, peak_at, half_power_rising, half_power_falling, width}`, with `note` when the peak is at a sweep edge. With `brief` and an `.ac` command, a bare `V(/out)` is read as `V(/out) (gain)`, which saves a retry. With `brief`, a solver failure also sets `ok: false`.

## Changes to default behaviour

| Where | Before | Now |
| --- | --- | --- |
| `--tune`, `--multi-run`, `tune` | `abc` tuned to 0, `4k7` to 4000, `10Megohm` to 0.01 | refused with an example of a good value |
| `--signal` CSV | stopped at the first bad signal | lists all, with nearest names |
| `--signal` CSV | a tuned value that could not apply was silent | printed on stderr |
| Empty workbook error | no fix named | says to give `--command` |
| Script noise traces | unit `V` or `A` | `V/√Hz` or `A/√Hz` |
| Script noise reply | no integrated noise | `integrated_noise: [{name, value, unit}]` |
| Script `problems` | bad signals and tuners | also solver failure, early stop, a measurement with no value, traces or measurements cut to fit |
| Script limits | none | `signals`, `measure`, `tune` 32; `fourier` 8; entry 256 bytes, no line breaks; `command` 4096 bytes |
| Script traces with a non-finite sample | x and y could shift against each other | pairs are kept together |

No permission, level or file access changed.

## Changed

| File | Change |
| --- | --- |
| `crates/plugins/src/sim_summary.rs` | new: the number parser, crossings, band edges, log failure, axis and noise units, shared by both surfaces; 2 tests |
| `crates/plugins/src/sim.rs` | `brief`, limits, problems, units; 4 tests |
| `crates/plugins/src/lib.rs` | `pub mod sim_summary;` |
| `crates/ax/src/cli/sim.rs` | `--brief`, `--at`, `--cross`, errors |
| `crates/ax/src/cli/sim_tests.rs` | new: 5 tests |
| `crates/ax/src/cli/sim_netlist.rs` | uses the shared helpers, some functions `pub(super)`; output unchanged by intent |
| `crates/ax/src/cli/sim_netlist_tests.rs` | follows the new `swept_summary` signature |
| `crates/ax/src/cli/doc_args.rs` | three flags, so the help-match test holds (outside the assigned paths) |

## For the integrator: types and guide

These files are not in my paths.

`crates/plugins/kelvin.d.ts`, `KelvinSim`:

- Add `brief?: boolean` to the options of `run`.
- A trace is `{signal: string; unit: string}` plus either `{min, max, final: number | null; points: [number, number][]}` or, with `brief`, `{x_unit: string; sweeps?: number; min?, min_at?, max?, max_at?, final?, final_at?: number | null; peak?, peak_at?, width?: number | null; half_power_rising?, half_power_falling?: number[]; crossings_omitted?: number; note?: string}`.
- Add `integrated_noise?: { name: string; value: number | null; unit: string }[]` to the reply.
- Add to the comment: `brief: true returns extremes with their positions (AC: peak and half-power band) instead of points. Read problems even when ok is true.` Put `brief false` in the Defaults line.

`crates/ax/src/ax/shell.rs`, section "Simulation":

- Change the example to `return kelvin.sim.run({command: ".tran 1u 5m", signals: ["V(out)"], measure: ["max V(out)"], brief: true});`
- Replace "On `ok: false`, read `problems`, which names the nearest signals." with "Read `problems` even when `ok` is true. It names the nearest signals and says when a number cannot be trusted." The old sentence is wrong today: a missing signal returns `ok: true`.
- Add: "From a shell, `kelvin sch sim --command '.tran 1u 5m' --signal 'V(/out)' --brief FILE.kicad_sch` prints the same kind of summary, and takes `--at` and `--cross`."

After the text change, run `cargo xtask agent-text` if the guide is pinned by it.

## To verify

```sh
cargo test -p kelvin-plugins sim
cargo test -p kelvin-ax sim
cargo test -p kelvin-ax doc_args
cargo xtask test-bar && cargo xtask dead-pub && cargo xtask file-size && cargo xtask dup-fn && cargo xtask swallow && cargo xtask comments
```

The new tests have not run and have not been seen to fail. Break once each: return `SpiceValue::parse` unchecked from `tuned_value`; drop the `log_failure` call in `measured`; drop the `brief && failure.is_some()` term; return `"V"` from `noise_unit`; remove the `within_limits` call.

Then one live run with ngspice on the two fixtures in `crates/plugins/tests/fixtures`. It should confirm two things the unit tests cannot: that a normal schematic run has no log line that `log_failure` takes for a failure, and that `I(...)` and `P(...)` vectors are found by `--brief`.

## Limitations

- A schematic summary reads no `V(a,b)`, no `V(out)/V(in)` ratio, and no noise, FFT or other analysis. AC values are volts or amps for the source's AC value; they are gain only when that is 1.
- `brief` in a script adds `(gain)` only when `command` is given. For an `.ac` directive in the schematic, `problems` lists the `(gain)` names.
- A log line starting with `error` stops a shell summary. CSV export still works.
- The engine query `sim.run`, reached by a plan step, is unchanged: its reply is unbounded and its `tuners` still read `abc` as 0.
- The default shell report still prints `V` after integrated input noise when the source is a current source. It copies KiCad's report.
