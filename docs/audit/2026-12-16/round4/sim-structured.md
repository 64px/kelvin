# Structured sim measurements: `--json`

Status: written, not built. No cargo, blaze or compiler ran in this lane. `rustfmt --check` parsed all six touched Rust files (no syntax errors; it only reports its usual layout diffs). The root must build and run the tests below.

## What changed

| File | Change |
| --- | --- |
| `crates/ax/src/cli/sim_json.rs` (new, declared in `sim_netlist.rs` with `#[path]`, so `cli/mod.rs` is untouched) | Builds the JSON entries and the reply. Reuses `pick`, `crossings`, `band_edges` from `kelvin_plugins::sim_summary`, `magnitude_to_db`, and the readings and crossings code of the text path. |
| `crates/ax/src/cli/sim_netlist.rs` | `--json` flag. `measure` split into `sweep_axis`, `read_signal`, `gain_samples` (text output unchanged) plus `measure_json`. `readings` and `transitions` split into `reading_at`, `outside_range`, `level_crossings` (shared by text and JSON). |
| `crates/ax/src/cli/sim.rs` | `--json` flag. `measured` split into `sweep_axis` and `signal_values` (text output unchanged) plus `measured_json`, `summary_json`. |
| `crates/ax/src/cli/doc_args.rs` | `--json` listed for `sim netlist` and `sch sim`. |
| `sim_tests.rs`, `sim_netlist_tests.rs` | Focused tests (below). One struct literal gained `json: false`. |

Not touched: `crates/plugins/src/sim.rs` (the JS brief) and `sim_summary.rs`. The JS key names (`peak`, `half_power_*`, `width`, `min`, `max`, `final`, `*_at`, `problems`, `ok`) were kept where the meaning is the same, but CLI entries nest `{value, at}` and use full precision, not the JS 6-digit rounding.

## Contract

`kelvin sim netlist FILE --signal S... [--json]` and `kelvin sch sim FILE --signal S... [--json]` print one compact JSON object and a newline.

- `--json` implies the full structured summary. `--brief` is accepted and has no effect. `--at` and `--cross` add their own sections. `sch sim --json` needs `--signal`; without `--json` nothing changes (CSV, text, `-o`, workbook, `--fourier` all as before).
- `sch sim --json` is refused with `--workbook` and with `--fourier`.
- The shell permission check (`shell_allows_programs`) and the restricted-netlist parser run in the same order as before. A refusal is JSON when `--json` was given.

Reply:

```
{ "ok": bool, "exit_code": 0|2, "tool": "...", "basis": "sampled",
  "analysis": {"type": "op|dc|ac|tran", "command": "...", "x_unit": "s|Hz|V|A|ohm|C|sweep|"},
  "signals": [ entry, ... ], "problems": [ "..." ], "notes": [ "..." ] }
```

`basis: "sampled"` means every value is an ngspice sample point. `--at` between two samples is linear interpolation of the signal (complex for AC), labelled `source: "interpolated"` with `from` and `to`. Nothing is extrapolated.

Entry (one per signal; with `--multi-run`, one per signal and run, with `"run": {"R1": 1000}`):

- Always: `signal`, `unit`, `status` (`ok`, `partial`, `failed`), `warnings`, `problems`.
- Operating point: `value`.
- Transient and DC: `sweep {x_unit, points, first, last}`, `min`, `max` as `{value, at, edge, supported}`, `first` and `final` as `{value, at}`. `edge` is `"first"`, `"last"` or null. `supported: false` means the extreme sits at a sweep end, so a larger or smaller value may lie beyond the sweep (also listed in `warnings`). A flat trace has no edge.
- AC (a gain `V(a)/V(b)` has unit `V/V`): `peak {value, at, db, db_unit, phase_deg, edge, supported}`, `first`, `final`, `half_power {level, rising[], falling[], omitted, width, lower_edge, upper_edge}`. `width` is null unless both edges are `resolved`; a half-power edge that is `unresolved` also adds a warning. Lists keep 8 entries per direction and count the rest in `omitted`. An all-zero response gives `zero_at_every_frequency: true` and no band.
- `--at`: `at[]` of `{x, status, value, source, from, to}` plus `db`, `db_unit`, `phase_deg` for AC. A point outside the sampled range is `{x, status: "outside_sampled_range", sampled_range: [first, last]}`.
- `--cross LEVEL`: `crossings[]` of `{level, unit, rising[], falling[], omitted}` (same rules as the text: rising enters values at or above the level, AC uses magnitude, empty list means no crossing inside the sweep).

Failure behavior:

| Case | stdout | exit |
| --- | --- | --- |
| All requests answered | `ok: true` | 0 |
| A `--at` outside the range, or a signal with no data | `ok: false`; the other signals keep their numbers; the entry is `partial` or `failed`; `problems` names it | 2 |
| ngspice failed, produced no plot, stopped before tstop, repeated sweep | `{"ok":false,"exit_code":2,"signals":[],"problems":["..."]}`, no numbers | 2 |
| Bad arguments, refused netlist, missing file | same error shape, exit 1 (arguments, permission) or 3 (input file) | 1/3 |

Text mode keeps its old behavior for these cases (the whole command fails on the first problem). In `--json` mode stderr stays empty on every path and stdout carries the JSON, also with `-o` for errors.

## Hand cases (for the root's end-to-end check)

Text mode of the dev binary on these gives the baseline numbers below (observed with `$HOME/kelvin-build/paired-isolated-1217/r4-bin/kelvin`, which has no `--json`; its `--json` run says `Unknown argument: --json`).

`ramp.cir` = `V1 in 0 DC 0`, `R1 in out 1k`, `R2 out 0 1k`, `.dc V1 0 5 1` (V(out) = V1/2):

- Text `--brief`: `min 0 V at 0 V; max 2.5 V at 5 V; end 2.5 V at 5 V`.
- Text `--at 2.5V --cross 1V`: `1.25 V (interpolated from 2 to 3 V)`, `rising 2 V, falling none`.
- Text `--at 7V`: error, exit 2.
- Expected JSON for `--signal 'V(out)' --at 2.5V --at 7V --cross 1V --json`: `max {value 2.5, at 5, edge "last", supported false}`, `min {value 0, at 0, edge "first", supported false}`, `at[0]` value 1.25 interpolated from 2 to 3, `at[1]` outside_sampled_range `[0, 5]`, `crossings[0]` rising `[2]`, `ok false`, exit 2.

Operating point `div.cir` (5 V, 1k/1k): `value 2.5`.

## Tests added (not run)

`sim_netlist_tests.rs`: `logic_json_reads_sampled_extremes_readings_and_crossings_and_names_what_it_cannot_answer`, `contract_json_marks_an_extreme_at_the_sweep_edge_as_unsupported_and_a_flat_trace_has_none`, `contract_a_failed_or_short_run_is_never_reported_as_json_numbers_and_one_bad_signal_fails_alone`, `logic_json_operating_point_is_the_divider_value`, `logic_json_ac_peak_and_half_power_band_are_the_hand_values` (peak 1 at 4 Hz, edges 2√2 and 4√2 Hz), `contract_json_ac_names_an_unresolved_band_a_peak_at_the_edge_and_never_extrapolates`, `contract_json_is_one_optional_flag_and_its_errors_are_json_while_text_errors_stay_text`.

`sim_tests.rs`: `contract_json_needs_a_signal_and_refuses_what_it_cannot_carry`, `contract_json_errors_are_json_and_text_errors_stay_text`, `logic_json_reads_extremes_readings_and_crossings_of_a_run_and_one_missing_signal_fails_alone`, `contract_a_failed_or_short_run_has_no_json_numbers`, `contract_json_multi_run_labels_each_signal_with_its_run_and_keeps_the_schematic_note`.

Expectations are hand values (the existing text tests' numbers: 1.5 V at 0.5 ms, crossings 0.5 ms and 1.75 ms, the 2√2 and 4√2 Hz edges), not output of the code under test. The AGENTS.md mutation step (break one line, see the test fail) was not done because nothing could run. Suggested breaks: drop the `flat` test in `extremes`; return `Some` from `reading_at` outside the range; replace `edge(...)` in `passband` with `Value::Null`.

`doc_args_tests.rs` needed no edit: `contract_the_hand_listed_kelvin_flags_match_the_help_of_their_command` compares the flags in each `--help` to the listed flags, and both now name `--json`.

## Limitations

- Observed live: only the text baseline above. No `--json` run against ngspice happened; the synthetic-result tests cover the structure.
- Numbers are full `f64` precision, not rounded like the JS brief or the 6-digit text.
- `--json` for `sch sim` covers `.op`, `.dc`, `.ac`, `.tran` with `--signal` only. Noise, `--fourier`, workbooks and the signal listing stay text or CSV.
- A hard failure on one run of a `--multi-run` drops the whole reply (same as text).
- `extremes` mark the first and last sample as unsupported even when that is just the transient start value; that is intended, since the sweep cannot show what lies beyond.
- Open for the root (left alone on request): agent startup text and shell examples (`shell.rs`), recipes (`recipes.tsv`), declarations, the `crates/cli/tests/sim_netlist.rs` end-to-end tests (add a `--json` case from the hand cases above), and the JS `sim` tool (no change; it already returns structured data).
