# Repeated MCP search: per-session search index

State: written, not compiled, no test run. `rustfmt` parses the changed files. `search-index.patch` reverses cleanly on the tree it was written against. No timing was taken, so no speed gain is claimed.

## Change

`needs` and `ranked` lowercased, split and stemmed every document again on each call, and `ranked` did it once per clause. `SearchIndex` now holds that work.

| File | Change |
| --- | --- |
| `crates/engine/src/ax/reference/index.rs` | New. `SearchIndex` (parsed terms and vocabulary), the body of `needs`, `Vocabulary` moved here, two tests |
| `crates/engine/src/ax/reference.rs` | `needs` builds a one-shot index; `ranked` reads parsed terms; 977 to 896 lines |
| `crates/engine/src/ax/mod.rs` | Exports `SearchIndex` |
| `crates/ax/src/ax/picture.rs` | `Views` holds one `SearchIndex` |
| `crates/ax/src/ax/mod.rs` | `search` uses the index in `Views` |

`Views` is already the per-session value that every tool call receives, so the standalone MCP server and the attached app both reuse the index. There is no global state and no change to a public signature outside `Views`. `discovery.rs` is unchanged.

## Why ranking should not change

The term and vocabulary code is the old code, applied once. Each search compares every document's name and description with the stored copy and rebuilds on any difference, including a change in count or order. Only those two fields are cached. Hits, arguments, `via` and the scope filter come from the documents of the current call, so dynamic documentation stays current.

## Limits

- The staleness check still costs one pass of string comparisons over all documents per search.
- The index keeps a copy of each name and description plus the split words. Its memory use was not measured.
- Still computed on every search: the pool vector, word weights and scoring over all documents, fuzzy spelling, `discovery::intents`, `recipe_for` and reply encoding. The warmed gain depends on their share, which was not profiled.
- Opening or creating a project resets `Views`, and so does MCP recovery. The next search rebuilds. In the app, a search made while a render job holds `Views` builds a temporary index.
- `search()` in the engine (unknown-name hints) and the script runtime's `kelvin.search` do not use the session index.

## Proof for the Windows run

1. Build `kelvin` from the current tree. For the baseline, copy the tree, run `git apply -R docs/audit/2026-12-16/implementation/search-index.patch` in the copy, and build it into another target directory. Do not reverse the patch in the shared tree.
2. `python docs/audit/2026-12-16/implementation/search_index_diff.py <before kelvin.exe> <after kelvin.exe>` with `KELVIN_OFFLINE=1`. It compares compact and detailed replies for the four non-held-out need files and the controls, then times 200 warmed searches on each binary. Expected: `differing: 0`. It does not read `search_needs_held_out.tsv`. Record both times here.
3. `kelvin-engine` tests under `ax::reference`, `kelvin-ax` tests `ax::help_tests`, `ax::tests` and `codemode`, then `cargo check --workspace --all-targets`.
4. `cargo xtask comments`, `test-bar`, `dead-pub`, `dup-fn`, `swallow`, `file-size`.

## Tests to see fail once

| Change in `index.rs` | Test that must fail |
| --- | --- |
| Drop `&& terms.about == doc.about` | `a_warmed_index_ranks_custom_docs_by_their_present_names_and_text` |
| Drop `terms.name == doc.name &&` | same test |
| Drop the length comparison | same test |
| Replace `if !current` with `if true` | `a_repeated_search_does_not_parse_unchanged_documents_again` |
