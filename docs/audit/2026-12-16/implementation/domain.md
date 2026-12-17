# Script intent vocabulary in operation search

State: written and wired into `discovery::intents`. Not compiled, no Rust test run. `rustfmt --check` passes with `max_width=200`.

## Cause

`intents()` scored the 677 engine operations and no script call. A query of three or more words gave engine commands an intent score of up to several million, while a script call had only its lexical score.

## Change

All paths are under `crates/engine/src/ax/reference/`.

| File | Change |
| --- | --- |
| `discovery.rs` | Scoring moved into `Index::score`, with the same formula. Script rows are scored beside engine rows. |
| `discovery/script.tsv` | Intent phrases for every callable `kelvin.*` helper in `kelvin.d.ts` except the unit helpers. Written from the doc comments there. |
| `discovery/script.rs` | Unit conversion rules for `mm`, `mil`, `toMm`, `toMil` (global and `kelvin.`), and three tests. |

- Word weights still come from the engine rows only, so engine scores are unchanged.
- A script row gets the same score formula and lone-word rule as an engine row. There is no added bonus.
- A unit helper scores only when the query asks for a conversion in its direction, such as `convert 50 mil` or `nm in mm`. `move R1 by 2 mm` and `change clearance to 0.2 mm from 8 mil` score none. Its score is fixed, because the direction cannot come from a bag of words.
- Read and write intent stays with the ranker's `fits` key, which sorts above the score.
- Namespace documents (`kelvin.export`, `kelvin.parts`, `kelvin.sim`, `kelvin.panel`, `kelvin.blender`) have no row: they are not callable.
- `intents()` keeps its signature. `index.rs`, `reference.rs` and `crates/ax` are untouched.

## For the ranker owner

- `access()` in `reference.rs` reports `kelvin.blender.open` as a read. It writes a script file and needs `files.write`, so add it to `SCRIPT_WRITES`.
- `kelvin.parts.datasheet` left `kelvin.d.ts` during this task, so it has no row. If the alias returns, add it to the `specFromDatasheet` line.
- Script calls now rank on intent in `kelvin-ax` searches. Run `ax::help_tests`, `ax::tests` and `codemode`; none was run or simulated here.

## Checked on the Mac

A Python copy of the new scoring, not the Rust:

- The four needs in the new test put the named helper first.
- The conversion cases in the new test give the listed helpers.
- The `kelvin.d.ts` parser of the coverage test found the same names as the two tables hold, after the alias row was removed.

The Python copy does not include the lexical score or the `TERMS` guide.

## Independence

No `search_needs*`, needs file, audit query, pilot data, rank result or benchmark file was opened. I did read the inline `NEEDS` table in `discovery.rs` (engine operations only), the assertions in `reference.rs`, and the handoffs `script-search.md` and `discovery.md`. The four test needs are mine, so they prove the wiring, not ranking quality.

## Parent run and mutation recipe

Run the `kelvin-engine` tests under `ax::reference`, then `cargo xtask comments`, `test-bar`, `dead-pub`, `dup-fn`, `swallow` and `file-size`. Apply each mutation alone, see the test fail, restore.

| Change | Test that must fail |
| --- | --- |
| Delete the `.chain(&index.script)` call in `intents` | `a_need_that_a_script_call_serves_best_is_not_left_to_engine_commands` |
| Delete any line of `script.tsv` | `every_callable_script_helper_in_the_type_file_has_intent_vocabulary` |
| Make `serves` in `conversions` always true | `a_unit_conversion_reaches_only_the_helpers_for_its_direction` |
