# Search: structural ranking for full-sentence requests

State: wired, not compiled, no Rust test run. `rustfmt` parses the new file. Every number below comes from a Python copy of the ranker, fed with operation docs dumped from `~/kelvin-build/target-tokens16/debug/kelvin`. Before the change, the copy matched that binary's top three on 23 of 24 queries.

The target of more than 90 % in the first three is not shown, and the sets here suggest it is not reached. The 677-request corpus was not run.

## Change

| File | Change |
| --- | --- |
| `crates/engine/src/ax/reference/discovery/structure.rs` | New. Scores name, description, first sentence, argument names and types, and namespace words, weighted by rarity, share of the request explained and share of the name asked for. Two tests |
| `crates/engine/src/ax/reference/discovery.rs` | Declares and re-exports the module |
| `crates/engine/src/ax/reference/index.rs` | `SearchIndex` builds the fields on the first sentence query and drops them when docs change |
| `crates/engine/src/ax/reference.rs` | `ranked` uses the new score for requests of three or more content words; 20 imperative first words ask for a change |

The sort key is unchanged: exact name, read or write fit, `TERMS` guidance, score. The set of operations found is unchanged; only their order moves. Requests of one or two content words rank as before. The score is structure, plus 0.32 of the phrase score, plus a fifth of the old word score.

## Before and after

| Set | Measure | Before | After |
| --- | --- | ---: | ---: |
| 110 new needs, engine docs | first / three / five | 59 / 85 / 87 | 65 / 89 / 90 |
| Same, MCP docs and editor scope | first / three / five | 55 / 82 / 86 | 62 / 86 / 89 |
| 109 `NEEDS` in `discovery.rs` | first / five | 41 / 67 | 47 / 74 |
| 204 phrases, each removed while asked | first / three | 17 / 30 | 32 / 52 |
| `search_needs.tsv` (50) | first / three | 47 / 49 | 46 / 49 |
| `search_needs_dev.tsv` (60) | first / three / forbidden first | 59 / 60 / 0 | 59 / 60 / 0 |
| Compound and control rows | pass | 20/20, 12/12 | 20/20, 12/12 |

The assertions in the `reference.rs` tests also pass in the copy.

None of these is a held-out result. I wrote the 110 needs, looked at their misses once and tuned the weights on them, the `NEEDS` and the removed phrases. I did not read `needs/*.tsv` or `search_needs_held_out.tsv`. I did see the `NEEDS` sentences and test queries in the source I had to read, and three rows of `search_needs_dev.tsv` while checking its column layout. Need files were otherwise scored by script, printing counts only.

## Tried and dropped

Verb and board or schematic facets, a penalty for shell duplicates, description length normalisation and prefix matching each moved two results or fewer.

## A regression found and fixed

With arguments at 0.6, `export gerber drill bom position placement render fabrication` led with `plot_settings.set`, which has about 35 arguments. Arguments now weigh 0.2 and the old word score a fifth; the three export shell commands lead again.

## For the parent

1. Run the `kelvin-engine` tests under `ax::reference`, then `kelvin-ax` `ax::help_tests`, `ax::tests` and `codemode`, then `cargo check --workspace --all-targets` and the slop checks.
2. Run `operation_search.py` against the old binary. Record top one, three and five here.
3. Watch `a_search_reply_gives_one_signature_line_per_hit_and_detail_stays_within_its_budget`. The copy cannot compute reply bytes. In it, one compound request now picks `netclass.assign` where it picked `board.swap_pad_nets` for `assign pad net`, and `default via size` no longer offers `board_defaults.set` among its first five.
4. Time the engine tests. Each one-shot `search()` now builds the fields for all docs, and nothing was timed.

Mutations, checked only in the copy:

| Change | Test that must fail |
| --- | --- |
| Delete the `vcs.` row of `NAMESPACES` | `a_word_that_only_the_arguments_or_the_namespace_hold_still_ranks_an_operation` |
| Empty the imperative list, or match a word anywhere in the request | `an_imperative_first_word_asks_for_a_change_and_the_same_word_later_does_not` |

## What limits the next step

Most remaining misses use words that no field holds. The next gain has to come from phrases written by someone who has not seen the need files. The editor scope in `crates/ax/src/ax/mod.rs`, outside this task, costs three of the 110 needs in the first three.

The Python copy (`port.py`, `final.py`, `safe.py`, `dev.tsv`) is in `/private/tmp/claude-501/-Users-hridyaagrawal-Honey-kelvin/3e1f6602-0e3a-4ce1-bcc0-0994250bbb70/scratchpad`. A reboot can clear it.
