# SIG-NO-SEARCH-NEED: intent ranking for operation search

State: written, not wired, not compiled. `rustfmt` parses `discovery.rs`. No Rust build or test has run. The numbers below come from a Python copy of the ranker, so treat them as predictions until the PC run.

## Files

| File | Holds |
| --- | --- |
| `crates/engine/src/ax/reference/discovery.rs` | `intents(query)`, a score for each operation that the query describes, and four tests |
| `crates/engine/src/ax/reference/discovery.tsv` | 673 rows: operation, tab, intent phrases split by `\|`, written from the handler descriptions |

## Wiring in `crates/engine/src/ax/reference.rs`

Beside the other `mod` lines:

```rust
mod discovery;
```

In `ranked`, after `let (guide, choices) = guide_scores(asked);`:

```rust
let intents = discovery::intents(&asked.whole);
```

In its `filter_map`, after the loop over `asked.words`:

```rust
let intent = intents.get(doc.name.as_str()).copied();
score = score.saturating_add(intent.unwrap_or_default());
```

Replace the `found` line:

```rust
let found = exact || guided > 0 || ((matched > 0 || intent.is_some()) && !asked.unmatched);
```

The order of the sort key does not change, so exact names, read or write fit, and the `TERMS` guidance still rank above the new score. No change is needed in `crates/ax`.

## What the heuristic does

- It runs only on a query with three or more content words. Short keyword lookups such as `route track` keep their old order.
- It folds inflections (`nudged`, `drilled`) and a short list of equal words (`pcb` and `board`, `pour` and `zone`, `rip` and `delete`).
- It weights each shared word by how few operations use it, then scales the sum by how much of the query the operation explains.
- One shared word counts at half value, and only when eight or fewer operations use it.
- An operation with no name or description match can now appear, unless the query is already judged unmatched.

## Measured in the Python copy

109 needs, written before the phrases existed. A hit is an accepted operation in the first five.

| Path | Before | After |
| --- | --- | --- |
| Engine `search()`, first five | 33 | 66 |
| Engine `search()`, first | 13 | 42 |
| MCP search (editor groups scoped), first five | 28 | 56 |
| `search_needs.tsv`, first three of 50 (engine documents) | 48 | 49 |
| `search_needs_dev.tsv`, first of 60 (scoped) | 60 | 60 |
| Compound and control rows that fail | 0 | 0 |

The other search assertions in `reference.rs` and `ax/tests.rs` that the copy can express also pass. It does not check reply byte budgets.

These 109 needs are not a held-out set. The same author wrote both files, and the constants and the equal-word list were adjusted while looking at these needs and the paired tables. A test rejects a need whose word set equals a phrase's word set.

## Expected gaps

- **The signal is only partly closed.** The needs accept 164 distinct operations. Every operation has a phrase row and a test that keeps it, but the other 509 have no ranking check. A test per operation from its own phrase would be circular and breaks the rule against one test per row.
- 43 of 109 needs still miss. Most use words that no phrase holds (`nagging`, `underneath`, `sticky comment`, `black orange gold`).
- MCP search hides `vcs.`, `calc.`, `sim.`, `lib_*`, `footprint.` and `design_block.` unless the query holds an editor word, so ten more needs miss there.
- `Vocabulary::spelled` in `reference.rs` rewrites ordinary words before lexical ranking: `thicker` to `checker`, `etch` to `fetch`, `will` to `fill`. The new score reads the original text; the lexical score does not.
- A verb such as `check` can mark a change request as a read, which ranks writes lower.
- `access()` returns `None` for route steps. Returning `Changes` for them is correct but changed no measured result.

## PC proof

Run the `kelvin-engine` tests under `ax::reference`, the `kelvin-ax` search tests (`ax::help_tests`, `ax::tests`, `codemode`), then `cargo xtask comments`, `test-bar`, `dead-pub`, `dup-fn`, `swallow` and `file-size`.

Watch `a_search_reply_gives_one_signature_line_per_hit_and_detail_stays_within_its_budget`. An earlier version of the score put `plot_settings.set`, with about 35 arguments, third for the export query. The coverage factor removes that in the copy.

The floors in the needs test are 38 first and 62 in the first five. If the real numbers differ from 42 and 66, record them here before changing a floor.

## Mutation recipe

Apply one at a time, see the named test fail, restore.

| Change | Test that must fail |
| --- | --- |
| `SCALE` to `0.0` in `discovery.rs` | `needs_said_in_a_users_words_reach_an_operation_that_does_them` (expect about 13 and 33) |
| Delete any line of `discovery.tsv` | `every_registered_operation_has_one_row_of_phrases_beyond_its_own_name` |
| Paste a `NEEDS` sentence into a row as a phrase | `no_regression_need_is_copied_into_the_phrases_that_rank_it` |
| `SENTENCE` to `1` | `a_short_keyword_lookup_keeps_the_order_that_names_and_descriptions_give` |
