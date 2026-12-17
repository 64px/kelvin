# S-JS-01..04: unit limits, warnings, `console` and `KelvinError`

State on 2026-12-16: written on `v02`, uncommitted. No Rust was compiled and no Rust test ran. The prelude ran under `node` with a stub host, the declarations pass `tsc` 5.9.3, and `rustfmt` parses the edited Rust files.

## What changed

| Item | Behaviour | Files |
| --- | --- | --- |
| S-JS-01 | `mm` and `mil` throw `KelvinError` when the rounded result is beyond ±2,147,483,647 nm. The hint reads `mm takes millimetres; 3000 mm is beyond a board`. | `prelude.js` |
| S-JS-02 | `toMm` and `toMil` throw on a number that is not whole. Their hints now say nanometres, where a non-number used to get a hint about millimetres. | `prelude.js` |
| S-JS-03 | The reply lists `console.warn` and `console.error` lines in `warnings`, and keeps them in `logs` as before. `console` is declared. | `prelude.js`, `sandbox.rs`, `logs.rs`, `report.rs`, `codemode.rs`, `app/src/shell/plugins/run.rs` (one call), `kelvin.d.ts` |
| S-JS-04 | `interface KelvinError` adds `reason`, `operation`, `effects`, `problems`, `total`, `candidates`, `next`, `stop`, each optional with its meaning. | `kelvin.d.ts` |

`warnings` holds a `warn` line without its prefix and an `error` line as `error: …`. It holds at most 20 lines and 8 KB (`WARNING_LINES`, `WARNING_BYTES` in `logs.rs`), counted apart from the 32 KB of logs, so a warning still arrives when the log is full. `warnings_dropped` counts the rest. Nested plugins share the list. A failed `execute` carries it too, through `codemode::failed_run`.

`console` is declared as `interface Console` plus `declare var console: Console`, which merges with the DOM and Node declarations. A `declare const` would clash with them.

## Compatibility and limits

- A script that passes a computed non-whole length to `toMm` or `toMil`, such as half of an odd width, now fails. The hint says to round. No built-in plugin or example does this: `align-to-grid`, `via-stitch` and `panelizer` pass engine integers or sums of them.
- A whole number of millimetres still passes `toMm` (`toMm(5)` gives 0.000005). Refusing small integers, as `zonesAt` does, was not asked for.
- `-2147483648` fits `i32` and is refused, as the recommendation's symmetric range says.
- `kelvin.shape.setPoints` keeps its own bound of 2,147,000,000. `setOutline` is unchanged.
- The `kelvin.find` "no part matches" line stays a log, not a warning.
- Python plugin output is not sorted into warnings.
- `help` and `search` gain two entries, `Console` and `KelvinError`. Search ranking tests have not run against them.
- `kelvin.d.ts` is one of the `agent-text` sources. The pinned hash covers `tools/list` and the instructions only, which did not change.

`kelvin.d.ts` changed under another writer during this task (`KelvinParams`, S-JS-05). Their declarations are kept and the fixtures pass with them.

## Tests and mutations

| Test | Mutation that must fail it | Seen to fail |
| --- | --- | --- |
| `tests_agent::a_length_no_board_holds_is_refused_and_the_last_one_that_fits_passes` | In `length`, `> 2147483647` to `> 3147483647` or `>=` | yes, in `node` |
| `tests_agent::millimetres_given_as_nanometres_are_refused_and_not_divided_again` | In `nanometres`, `Number.isInteger` to `Number.isFinite` | yes, in `node` |
| `tests_agent::warnings_and_errors_are_listed_apart_from_the_log_that_keeps_them` | `logger("warning: ", "")` to `logger("warning: ")`; in `sandbox.rs`, delete `wires.logs.warn(warning)` | prelude half in `node` |
| `logs::tests::warnings_stop_at_their_own_bounds_and_count_what_they_leave_out` | In `warn`, `> WARNING_BYTES` to `>= WARNING_BYTES` | no |
| `codemode::tests::a_failed_run_still_lists_its_warnings` | In `failed_run`, pass `&[]` for `&logs.warnings` | no |
| `strict-ts/limits.ts` (new) | Delete `candidates?`, `effects?` or `Console.warn` from `kelvin.d.ts` | yes, each gave one `tsc` error |

## Proof for the parent

```
cargo test -p kelvin-plugins
cargo test -p kelvin-ax
cargo check -p kelvin-app
tsc --noEmit --strict --target es2020 --lib es2020 crates/plugins/kelvin.d.ts docs/audit/2026-12-16/strict-ts/limits.ts
```

Then run `do {code: 'console.warn("x"); return 1'}` and expect `warnings: ["x"]`.
