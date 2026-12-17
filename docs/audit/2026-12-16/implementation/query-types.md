# K-JS-02: typed `kelvin.query` replies

With `kelvin-operations.d.ts` loaded, `kelvin.query` with a literal name returns a typed reply. Without that file it returns `any`, as before. TypeScript checks pass against a stand-in companion. No Rust was built or run.

## Changes

| File | Change |
| --- | --- |
| `crates/plugins/src/operation_types/query_results.d.ts` | New. `KelvinQueryResults` (158 queries) and `KelvinSetupPages` (28 `setup` pages). |
| `crates/plugins/src/operation_types.rs` | Appends that file in `declarations()`, updates the preamble, adds the test `every_script_query_and_setup_page_has_a_reply_type`. |
| `crates/plugins/kelvin.d.ts` | Adds the two empty interfaces and `KelvinReply<K, P>`. `query` returns `KelvinReply<K, P>`. |
| `crates/plugins/src/scaffold.rs` | `value.shown` to `value?.shown` in the plugin template: a typed `find` can return `undefined`. |
| `docs/audit/2026-12-16/strict-ts/query.ts` | New positive and negative proof, 12 `@ts-expect-error` cases. |
| `docs/audit/2026-12-16/strict-ts/strict.ts` | Same `?.` fix, drops one `any` annotation. |
| `docs/audit/2026-12-16/strict-ts/standalone.ts` | Adds standalone `setup` and unknown-field calls. |

The task named 154 queries. The tree now has 158: another editor added `board.origin`, `item.bounding_box`, `pad.polygon` and `text.extents` in `crates/engine/src/core/pcb_item_reads.rs`, and they are typed too.

`setup` uses a second type parameter, not an overload. An overload made `kelvin.query("item", { |` complete `page` in place of `id`.

## Where `query_returns.rs` differs from the handlers

The types follow the handlers. `query_returns.rs` is unchanged.

- `board.autoroute_intent`: `role_counts` holds only the roles that are present.
- `footprint.assignments`: `load_errors` is `string[]`, not `{name, message}[]`.
- Listed as unknown, but typed from the code: the `setup` page `bom_presets`, `sim.command_form`, and `ds_*` property values.

## Limits

- The types come from reading handler code. No engine run compared a reply with its type. A NaN number would serialize as `null`.
- The real generated companion was never type-checked. The checks used a stand-in: the real preamble, epilogue and result types, with hand-written argument types.
- The router diagnostic keys of `board.autoroute_failed` stay `unknown`.
- `calc.transline` returns an undiscriminated union: narrow with `in`. `board.statistics` needs narrowing even with the default format.
- A name held in a `string` gives `any`. Version-control queries have no types.
- The Rust test is not compiled.

## Checks run here (tsc 5.9.3)

| Check | Result |
| --- | --- |
| Query names against result keys | 158 of 158, none missing or extra |
| `setup` pages against page types | 28 of 28 |
| `strict.ts`, `query.ts` with the companion; `standalone.ts` without | exit 0 |
| Completion, standalone | same as without this change |
| `git diff --check` on `crates/plugins` and `docs/audit/2026-12-16` | clean |

Each mutation below made at least one check fail (error count in `query.ts`): reply is `any` (26), reply ignores the `setup` page (3), arguments ignore the page (3), standalone reply `unknown` (1, plus 2 in `standalone.ts`), `item.text` typed `number` (1), `next_offset` required (2), result file left out (29).

## Parent PC proof

```sh
kelvin plugin api > kelvin.d.ts
kelvin plugin api --operations > kelvin-operations.d.ts
F=docs/audit/2026-12-16/strict-ts
TSC="tsc --noEmit --strict --target es2020 --lib es2020"
$TSC kelvin.d.ts kelvin-operations.d.ts $F/strict.ts
$TSC kelvin.d.ts kelvin-operations.d.ts $F/query.ts
$TSC kelvin.d.ts $F/standalone.ts
cargo test -p kelvin-plugins
cargo xtask agent-text
```

Run `strict.ts` and `query.ts` separately: both declare `id` and `anyName`. `--lib es2020` keeps the DOM `Report` type out.

For the new Rust test, delete `"nets": KelvinNetsReply;` from `query_results.d.ts`. The test must fail. Then restore the line.
