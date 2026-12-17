# K-JS-01, 02, 03, 07, 08, 09: script declarations (`crates/plugins/kelvin.d.ts`)

Status: edited and type-checked on the Mac. No Rust build or test ran, and no example ran on the script host. One membership test is expected to fail for a reason outside this file.

## Parent action first

`reference::tests::the_docs_name_every_member_of_the_prelude_and_no_other` should fail with extra `kelvin.lib.footprint`, `kelvin.lib.libraries`, `kelvin.lib.pick`. A Python port of the test fails the same way before and after my edit.

Cause: `crates/plugins/src/prelude.js` now has a multi-line `symbol:` arrow inside `lib`. Its closing `},` sits at indent 6, and the test parser reads that as the end of the group.

Fix, for the owner of `prelude.js`: move the body of `symbol` into a named function and keep the member on one line.

## Baseline and edit history

| State of `kelvin.d.ts` | sha256 (first 8) | Lines |
| --- | --- | --- |
| When I first read it (already had uncommitted edits by others) | 2a8178d4 | 491 |
| Just before my main edit | 6f43c3e7 | 504 |
| Just after my main edit | 93934265 | 738 |
| After my small accuracy fixes | 5769a8b1 | 738 |
| Latest seen, after another editor changed `apply`/`query` | 9a03909f | 742 |

The file is shared and was still changing. Kept as written by others: `specFromDatasheet` and its `datasheet` alias, pin `x_mm`/`y_mm`/`length_mm`/`at_mm`, pick `alternatives?`, `setPoints` `id_changed: false`, the `fab.check` `<folder>-check/` text and `picture_folder?`, the `help` return union, and the typed `apply`/`query` overloads with their `Kelvin*` helper types.

## Signals for the other implementers

1. `drc` and `measure` are now `function` plus `namespace`, not `const` with call signatures. TypeScript reads them the same. `doc_signature` takes the last `name(` in the doc text, so an example such as `kelvin.drc()` replaced the signature of the `const` form. Do not change them back.
2. `doc_signature` also matches ` (` in prose. Keep a space-parenthesis out of comments on declarations that have no `name(`.
3. Example lines start with `Example:`. The `* kelvin.build(` line keeps its old form because two tests read it. The `find` text must still end `fields?: Row[] };` and the `build` text `fix: string }[] };`.
4. Each declaration stays on one line, which the line parser in `reference.rs` needs.

## Type changes (runtime behaviour unchanged)

| Declaration | Change | Can it break typed code? |
| --- | --- | --- |
| `summary`, `changes`, `parts.import`, `parts.create`, datasheet `spec`, `near`, `inspect` summaries, `plugins` params, `tryCopper` | `any`/`object` to named fields | Yes, where code read a field that is not declared and there is no index signature |
| `item` | `any` to three overloads; `string \| string[]` returns a union | Yes, a union argument needs narrowing |
| `plugin` | `any` to generic `<T = any>` | No |
| `near().near` | `string` to `Place` | Yes, if used as a string |
| `measure` | `layer`, `rule_mm`, `margin_mm` optional (the keys are absent, never null) | Yes, under strict null checks |
| `setOutline` | `radius?: number` to `radius?: 0`; the host refuses any other value | Yes, for code the host already rejects |
| `erc` | `options?: object` to three named keys | Yes, for unknown keys |
| `drc` | adds `severities?` | No |
| `find`, `lib.libraries`, `board.zonesAt` | accept the string and single-point forms the runtime already takes | No |
| `export.fab` | new `house: "kicad"` overload first; general overload gains `layers?`, `note?` | No |
| `Row` | values may be `number[]` or `null` | Yes, under strict null checks |
| `Footprint`, `SchSymbol`, `Item`, `Applied`, `Violation`, export and panel replies | added optional or reply fields | No |

## Coverage by operation

K-JS-03: `footprint`, `symbols`, `nets` and `layers` now have doc comments. K-JS-08: `radius?: 0` matches the refusal in `prelude.js`, which `tests_outline.rs` already asserts. The group entries `kelvin.export`, `parts`, `sim`, `blender` and `panel` carry no example of their own.

Columns: "had" means an example was there before, "added" means this pass wrote it. A dash under units means the comment names none. A dash under default means the comment does not use the word; the table is a text match, so it does not prove that every optional field has one.

| Call | Example (07) | Units named (01) | Default stated (09) |
|---|---|---|---|
| `kelvin.apply` | had | mm,nanometres,nm | yes |
| `kelvin.attempt` | added | mm | - |
| `kelvin.blender.open` | added | degrees,pixels | yes |
| `kelvin.board.opens` | added | mm | yes |
| `kelvin.board.outline` | added | nanometres | - |
| `kelvin.board.pours` | added | - | - |
| `kelvin.board.setOutline` | had | mm | yes |
| `kelvin.board.stitchPlan` | added | nanometres,nm | yes |
| `kelvin.board.zonesAt` | added | mm,nanometres | - |
| `kelvin.brief` | had | - | - |
| `kelvin.build` | had | mm | yes |
| `kelvin.changes` | added | KB | yes |
| `kelvin.checkpoint` | added | - | - |
| `kelvin.commands` | added | - | - |
| `kelvin.connections` | had | - | yes |
| `kelvin.datasheet` | had | KB | yes |
| `kelvin.documents` | added | - | - |
| `kelvin.drc` | added | mils,mm | yes |
| `kelvin.drc.local` | added | mm | yes |
| `kelvin.erc` | added | mils,mm | yes |
| `kelvin.export.fab` | added | bytes | yes |
| `kelvin.export.ibom` | added | bytes | yes |
| `kelvin.export.layers` | added | mm | yes |
| `kelvin.export.model` | added | bytes | yes |
| `kelvin.export.render3d` | added | - | yes |
| `kelvin.fab` | had | bytes | yes |
| `kelvin.fab.check` | had | bytes,mm | yes |
| `kelvin.find` | had | mm | yes |
| `kelvin.footprint` | added | nanometres | - |
| `kelvin.footprints` | added | nanometres | yes |
| `kelvin.help` | added | - | - |
| `kelvin.inspect` | had | - | yes |
| `kelvin.item` | added | mm,nanometres | - |
| `kelvin.items` | added | nanometres | yes |
| `kelvin.layers` | added | - | - |
| `kelvin.lib.create` | had | mm | yes |
| `kelvin.lib.find` | had | - | yes |
| `kelvin.lib.footprint` | had | mm | - |
| `kelvin.lib.libraries` | had | - | yes |
| `kelvin.lib.pick` | had | - | - |
| `kelvin.lib.resolve` | had | - | yes |
| `kelvin.lib.symbol` | had | mm | yes |
| `kelvin.log` | added | - | - |
| `kelvin.measure` | added | mm | yes |
| `kelvin.measure.coverage` | added | mm | yes |
| `kelvin.measure.neck` | added | mm | yes |
| `kelvin.mil` | added | mil,mils,nanometres | - |
| `kelvin.mm` | added | millimetres,mm,nanometres | - |
| `kelvin.near` | added | mm | yes |
| `kelvin.nets` | added | - | - |
| `kelvin.pads` | added | millimetres,nanometres | yes |
| `kelvin.panel.plan` | added | nanometres | - |
| `kelvin.panel.write` | added | - | yes |
| `kelvin.parts.create` | added | - | yes |
| `kelvin.parts.datasheet` | added | - | - |
| `kelvin.parts.import` | added | - | yes |
| `kelvin.parts.search` | added | - | yes |
| `kelvin.parts.specFromDatasheet` | added | - | yes |
| `kelvin.plugin` | added | - | yes |
| `kelvin.plugins` | added | - | yes |
| `kelvin.properties` | added | degrees,nanometres | - |
| `kelvin.query` | added | - | yes |
| `kelvin.review` | had | mm | yes |
| `kelvin.rules` | had | mm,nm | yes |
| `kelvin.selection` | added | - | - |
| `kelvin.setup` | had | mm,nm | yes |
| `kelvin.shape.setPoints` | had | mm | - |
| `kelvin.sim.run` | added | KB,seconds | yes |
| `kelvin.summary` | added | mm | - |
| `kelvin.symbols` | added | nanometres | yes |
| `kelvin.toMil` | added | nanometres | - |
| `kelvin.toMm` | added | millimetres,nanometres | - |
| `kelvin.tryCopper` | added | mm | yes |
| `mil` | had | mil,mils,nanometres | - |
| `mm` | had | millimetres,mm,nanometres | - |
| `toMil` | had | nanometres | - |
| `toMm` | had | millimetres,nanometres | - |

## Checks run on the Mac

| Check | Result |
| --- | --- |
| Python port of `reference::docs`, `doc_signature` and the string assertions of the doc tests | 78 `kelvin.*` entries, 84 examples; every callable has one; only the membership failure above |
| `node --check` on the 84 extracted examples | pass |
| `tsc` 7.0.2 `--noEmit --strict`: declarations with the examples; with a stand-in for the generated operation types; with a probe of older call forms | pass |
| `tsc` on a probe with four wrong calls: unknown `erc` key, `drc` severity `"fatal"`, `radius: 2`, unknown pad field | four errors, as intended |
| Port of the `agent-text` deny list over `kelvin.d.ts` | 0 hits |
| `git diff --check` | pass at 5769a8b1 |

The type probes cover the examples' argument types. They do not show that a reply has the declared shape.

## Tests for the PC run

Set `CARGO_TARGET_DIR` and `KICAD_CLI=D:/KiCad/bin/kicad-cli.exe`.

```
cargo test -p kelvin-plugins the_docs_name_every_member_of_the_prelude_and_no_other
cargo test -p kelvin-plugins every_call_a_recipe_names_exists
cargo test -p kelvin-plugins the_published_build_example_resolves_every_footprint
cargo test -p kelvin-plugins a_bad_argument_shows_the_signature_of_the_command
cargo test -p kelvin-plugins a_script_reads_the_part_spec_fields
cargo test -p kelvin-plugins outline
cargo test -p kelvin-ax the_documented_limits
cargo test -p kelvin-ax search_covers_the_engine
cargo test -p kelvin-ax search_by_a_kelvin_name_returns_its_typed_block
cargo test -p kelvin-ax the_queries_of_the_recorded_runs
cargo test -p kelvin-ax help_tests
cargo test -p kelvin-ax install
cargo xtask agent-text
```

Search ranking tests (`the_queries_of_the_recorded_runs`, `a_described_task`, `each_clause_of_a_compound_request`) are the ones most likely to move, because the doc text grew a lot.

## Mutations (not run)

Change one line in `kelvin.d.ts`, run the test, restore.

| Mutation | Test that must fail |
| --- | --- |
| Delete the `function nets()` declaration (after the prelude fix) | `the_docs_name_every_member_of_the_prelude_and_no_other` |
| Put a footprint that does not exist into the `* kelvin.build(` line | `the_published_build_example_resolves_every_footprint` |
| Remove the closing `};` from the `build` declaration's return type | `an_exact_name_gives_the_whole_text_of_the_build_example_and_of_every_argument` |
| Add a field after `fields?: Row[]` in the `find` return type | `search_by_a_kelvin_name_returns_its_typed_block` |
| Change `120 s in all` to `60 s in all` | `the_documented_limits_are_the_limits_of_the_sandbox` |

## Limits

- K-JS-02 is not fully met: `query` still returns `any`, from the typed overload another implementer added. There is no return type per query name, and `unknown` would break callers. `Applied.output` stays `any[]`, `properties` stays `Record<string, any>` (typed keys broke strict arithmetic), and `lib.create` `spec`/`package` and `params` stay loose.
- Reply shapes, units and defaults come from reading the code. No host run confirmed them, including the K-JS-01 check that `kelvin.pads("R1")[0].x / 1e6` equals the `x` from `kelvin.find`.
- No example ran on a demo project, and `guide_recipes.py` did not run.
- The audit's proposed help tests (no `any`, every call has a comment, an example and defaults) do not exist. I own only the declarations, and the repository's test bar rejects tests written only to close a row.
- `kelvin.help` text is longer for most calls. No run measured replies against the 6 KB script limit.
