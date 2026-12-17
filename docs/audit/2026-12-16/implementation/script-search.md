# K-JS-05: a search need for every script call

State: needs and evaluator written. No ranking result exists for the real search. No build ran, and the evaluator has not met a compiled `kelvin`.

## Files

| File | Holds |
| --- | --- |
| `crates/engine/src/ax/search_needs_script_dev.tsv` | 72 rows: covered calls, `read` or `change`, need, other accepted calls (`-` for none). SHA-256 starts `c6363ba9` |
| `docs/audit/2026-12-16/script_search.py` | Checks the file against `kelvin.d.ts`, then ranks each need through `kelvin mcp`. SHA-256 starts `26505ab1` |

The rows are in a sibling file because `help_tests.rs` requires `search_needs_dev.tsv` to hold exactly 10 rows in each of 6 families. No existing needs file, Rust file or search weight changed.

## Parent run

```
python -B docs/audit/2026-12-16/script_search.py --kelvin C:/kelvin-build/target-<stream>/debug/kelvin.exe --json C:/kelvin-build/tmp-<stream>/script_search.json
```

It prints top-1 and top-3 counts, each miss with the three names returned, and each read need whose first hit is a script call that changes something. It exits 1 for a fault in the needs file or a declared call that the binary does not know. Misses alone exit 0: no pass mark is set.

Without `--kelvin` it only checks the file, and the Rust tests do not read this file. A later ranking change fails nothing until the evaluator runs again.

## Checked on the Mac

- File check: 77 declared calls, 72 rows, 0 problems. The 5 extra names share a row: the 4 `kelvin.` unit helpers with their globals, and `kelvin.parts.datasheet` with its target `specFromDatasheet`.
- With the `kelvin.log` row removed, the check reports `declared, no need` and exits 1.
- A stand-in MCP server (scratchpad, fixed replies) showed that top-1 misses, top-3 misses, a `not_found` reply, a write first on a read and an unknown call are each counted. Its numbers say nothing about Kelvin's ranking.

## How far the needs are independent

- I wrote them before any ranking output, then reworded some only to remove `and` and similar words that can split a query into two clauses. The file check now rejects those words.
- I had read `kelvin.d.ts`, the first 8 rows of each existing needs file (held-out rows among them) and a few synonym strings in `codemode.rs`. The set is development data, not held out. Do not tune `reference.rs` to it and then quote its score.
- Equivalent calls are accepted only for `kelvin.fab` and `kelvin.export.fab`. An engine operation that also serves a need counts as a miss, so read the miss list before calling one a defect.
- The write-first count sees only script calls marked `change`, not engine commands.
