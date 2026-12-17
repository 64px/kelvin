# Round 3, item 5: batched exact search returns every contract

Status: implemented, not built or run. The root session runs `cargo check` and the tests below. No Cargo, git write, network or benchmark run was made here.

## Fault

`search_names::batch` built every requested name's full contract (`exact_entry`) and cut the list when the running size passed `REPLY_RESULT_BYTES` (6,000 B). One huge contract cost the others their place and pushed them to `next_from`. Baseline `~/kelvin-build/target-tokens16/debug/kelvin`, `KELVIN_OFFLINE=1`, empty `HOME`, `kelvin ax search QUERY --json`:

| Query | Reply bytes | Contracts shown |
| --- | --- | --- |
| `board_item.set_track_via_properties; board.autoplace_selected; board.update_from_schematic` | 6,063 | 1 of 3, `next_from: 1` |
| `board.autoplace_selected; board.update_from_schematic` | 3,251 | 2 of 2 |
| `kelvin.build; kelvin.lib.resolve` | 4,611 | 1 of 2, `next_from: 1` (reproduced; `kelvin.lib.resolve` is paged out) |
| `board.autoroute` | 8,748 | 1 (single lookup, full) |

Full single-contract sizes: `board_item.set_track_via_properties` 5,942 B (47 args), `board.update_from_schematic` 1,857 B, `board.autoplace_selected` 1,366 B, `board.autoroute` 8,721 B (31 args).

## Change

Only `crates/ax/src/ax/search_names.rs` changed, plus four appended tests in `help_tests.rs`.

- The page (`from`, `limit`) is chosen first, as before. The unknown-name lines (`needs`) are measured, and the results get `REPLY_RESULT_BYTES - needs - 400` bytes (envelope), never under 1,200.
- A page of two or more contracts starts every entry at tier 0, the full `exact_entry`. While the page is over budget, the largest entry that can still shrink drops one tier:
  1. `explained`: first sentence of the doc, each argument with a 100-character gist, plus the guide fields (`call`, `returns`, `effect`, `read`, `example`).
  2. `compact`: gist, a signature with required arguments and up to six optional ones, plus `call`, `returns`, `effect`.
  3. Required arguments only with a count of optional ones, plus `call`, `returns`, `effect` and the level hint.
- `call`, `returns`, `effect` (policy and safety) and the `Requires level all.` hint survive every tier above 0, so the units and returns come from the same fields as the full contract.
- When any entry shrank, `showing` says "Contracts are shortened to fit: search one name alone for its full contract." It joins the paging sentence when both apply.
- Last resort: if tier 3 still overflows (many large names), trailing entries are dropped and `next_from` points at them, so pagination stays exact. At least one entry is always returned.
- A page with one contract (a lone name beside unknown names, or the last page of a longer list) gets the full contract, unchanged from before.
- Unchanged: the clause parsing, `needs` text (`NAME: no exact match`), dedupe, collection nouns (`tracks` becomes a `kelvin.find` hint), the single-name path in `typed`, and the `detail` retrieval of one name.

## Estimate for the opening case (from the baseline contracts, not a run)

Tier 3 of each contract is about 450 to 800 B (name, call line, returns, effect, required arguments). The three-name query should come out near 4 KB: the 5.9 KB contract shrinks first (two steps), the two small contracts stay full. Accept (README item 5): three contracts under 6 KB with no `next_from`. Root must confirm the real number.

## Tests added (`help_tests.rs`)

1. `a_batch_of_exact_names_lists_every_contract_in_one_bounded_reply_even_when_one_is_huge`: the three-name query plus an unknown name. All three names in order, no `next_from`, results at most 6,000 B, the unknown name in `needs`, the shortening note present, the two small contracts equal the single lookup byte for byte.
2. `a_shortened_contract_keeps_its_call_line_return_and_effect`: the five largest guided operations in one query. All five present, within budget, each `call`, `returns` and `effect` equals `operation_guide`, `args` not empty.
3. `paging_a_batch_of_exact_names_reaches_each_name_once_in_order`: nine operations with over twelve arguments at `limit: 4`. Pages follow `next_from`, each within budget, the union is the requested list once, in order, `matches` stays constant.
4. `a_named_contract_beside_an_unknown_name_is_still_given_in_full`: `board.autoroute; board.no_such_op` returns exactly the single lookup (8.7 KB, not shortened), no `showing`. This is the single-name control.

Existing tests that should stay green and cover the control: `compound_names_keep_the_exact_contract_including_types_across_pages` (limit 2 first page, last page equals `looked_up("constraints.set")`), `an_exact_lookup_returns_the_operation_and_its_calling_convention_in_one_result`.

## Mutation cases (root runs each, expects the named test to fail, then restores)

| Mutation in `search_names.rs` | Fails |
| --- | --- |
| In `within_budget`, break out of the shrink loop at once (no shrinking) | test 1, 2 (budget, names, `showing`) |
| In `with_guide`, do not copy `effect` (or `returns`, `call`) | test 2 |
| Remove the `if let [only] = docs` early return | test 4 (single contract shortened), and the old last-page assertion in `compound_names_keep_the_exact_contract...` |
| Compute `next_from` from the page length instead of the kept entries | test 3 when a page truncates |
| Remove the `showing` note for shortened entries | test 1, test 4 passes |
| Skip `seen.insert` dedupe (pre-existing) | `compound_names_keep_the_exact_contract...` |

## Limits and followups

- Not compiled. Likely friction points for the first `cargo check`: `Explained`, `compact`, `explained` are private items of `ax/mod.rs` imported through `super::` (same as the existing `exact_entry`); `guide.call` and the others are assumed `Option<String>`, `Option<&'static str>` as in `exact_entry`.
- Test 3 assumes nine operations with more than twelve arguments exist (it asserts at least six); and that the size of two or more pages forces paging (asserts at least two pages). If the first fails, lower the argument threshold.
- The 100-character argument gist can cut a unit. The unit phrase is usually in the first sentence; a shortened contract says to search the one name for the full text. If a check shows a unit lost for a name, widen `GIST_CHARS` for tier 1 only.
- The tier-3 row reports `N optional` arguments without names. Agents that need an optional argument must search the name alone. A later step could list optional names (about 10 B each) when budget remains.
- Python-plugin batch rows (`python_batch_rows`) pass through the same path; their rows have no guide, so only the doc text shrinks.
- Budget constants (`ENVELOPE_BYTES` 400, `MIN_BUDGET_BYTES` 1,200) are the one new tuning surface. They come from the reply envelope, not from any benchmark case.
