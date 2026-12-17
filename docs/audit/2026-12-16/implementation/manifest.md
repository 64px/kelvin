# S-PLG-01 and S-JS-05: manifest reference and typed params

State on 2026-12-16: implemented. `rustfmt` parses the changed files. Nothing was compiled and no Rust test ran.

## What changed

| File | Change |
| --- | --- |
| `crates/plugins/src/manifest.rs` | `MANIFEST_REFERENCE`: every key with type, default and meaning. An unknown key now gets `did you mean` with the nearest key of its table. 2 tests. |
| `crates/plugins/src/sim.rs` | `distance` is `pub(crate)`, reused for the nearest key. |
| `crates/plugins/src/scaffold.rs` | `params_types`, `stale_params_types`, `PARAMS_FILE`. A JS scaffold writes `params.d.ts`, refuses a folder that already has one, and references it from `index.js`. 1 test. |
| `crates/plugins/src/lib.rs` | Exports for the above. |
| `crates/plugins/kelvin.d.ts` | `params` is `KelvinParams`, an open interface that `params.d.ts` adds names to. It stays `any` for `execute` and `do`. |
| `crates/ax/src/plugin.rs` | `kelvin plugin api --manifest` and `api --params PLUGIN` (stdout only). `test` reports `params_types` when a generated file is out of date. |

## Deviation from the audit fix

The audit says `plugin test` writes `params.d.ts`. It does not: the task forbids side effects on test. The author refreshes it with `kelvin plugin api --params DIR > DIR/params.d.ts`.

## Evidence

`tsc` 7.0.2 (`site/node_modules`), with `kelvin.d.ts` and a hand-written `params.d.ts` in the generator's shape:

- `params.width.toUpperCase()`: TS2339, property does not exist on type `number`.
- `params.side === "left"` for `"top" | "bottom"`: TS2367.
- An undeclared `params.anything`, and `params.snapshot...` without `params.d.ts`, stay accepted.

The generator's own output was not run through `tsc`.

## PC proof for the parent

1. `cargo test -p kelvin-plugins`: the new tests are `contract_a_misspelled_key_names_the_nearest_field`, `contract_the_manifest_reference_lists_every_key_and_value_that_the_parser_takes` and `contract_params_types_follow_the_values_the_script_receives_and_scaffold_keeps_a_file_that_is_there`. Also run the `reference` doc tests, which read `kelvin.d.ts`.
2. Break each new test once (AGENTS.md, "Verification"): not done here.
3. `cargo test -p kelvin-cli --test help --test ax_gate`.
4. Scaffold, add a `length_mm` param, run `api --params`, then `tsc --noEmit --allowJs --checkJs --types "" *.d.ts index.js`.
5. In a manifest, write `permission` for `permissions`: the hint names `permissions`.
