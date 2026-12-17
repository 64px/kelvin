# Search recipe drift sweep

Source: `../round2/neon/README.md`, section 5, "Stale recipes.tsv".

The recipe table is rewritten. Its calls run on the pinned binary, with the exceptions under "Limits". The Rust changes are **not compiled and no test has run**.

## Old table

46 rows. 35 had no runnable `do`, `render` or shell call, only a list of names. Five taught forms that the server no longer offers as calls: `check {review:true}`, `summary {of}`, `setup {page}` and a bare `save`.

## Changes

| File | Change |
| --- | --- |
| `crates/engine/src/ax/recipes.tsv` | 48 rows. Each shows a `do`, `render` or shell call with its arguments. Added rows for creating a library part and changing project settings. |
| `crates/engine/src/ax/reference.rs`, `recipe_for` | The write test split calls on `;`, the old format. It now treats a row as writing when it has `save:true`, `undo:` or a writing `kelvin.*` call, so a question never gets a writing row. |
| same, tests | `a_question_gets_a_reading_recipe_and_never_one_that_writes` |
| `crates/plugins/src/reference.rs`, `every_call_a_recipe_names_exists` | No longer allows the legacy tool names. Checks every `kelvin.*` name, `apply` and `query` name and plan command against the live docs, and that rows using a level `all` call say so. |
| `crates/ax/src/cli/doc_args.rs` | `kelvin sch sim` docs say `--brief`, `--at` and `--cross` need `--command` and `--signal`, with an example. |
| `crates/ax/src/cli/doc_args_tests.rs` | Example count 7 to 8. New `contract_every_shell_command_in_a_search_recipe_is_accepted`. |

`reference.rs` and `plugins/src/reference.rs` held other uncommitted work. Only the hunks above are mine.

## Proof

Binary `~/kelvin-build/tmp-tokens16/first-checked` (`f05cb5ad`), `KELVIN_OFFLINE=1`, private HOME and KiCad config, designs made in a scratch folder. A harness cut each call out of the TSV text and sent it over MCP or the shell.

The start row creates, places, routes and saves a three-part board in one call (`persisted: true`). Most other rows ran on copies of that board.

Running the rows found these faults in my first draft, now fixed:

| Draft | What the binary did | Row now |
| --- | --- | --- |
| `lib.create` with `register:true` and `pad` | refused: needs `package` | uses `package` |
| mounting hole at a fixed point | held: 12 new DRC errors | uses `near` |
| unroute, then save | held: new open connections | unroutes and routes again in one call |
| move a part, then save | held: clearance and open connection | moves and repairs with `moved:[...]` |
| keepout, then save | held: `rules_changed` | says to approve with `expected_rules` |
| `design_block.place` without `document` | refused on a two-document design | passes `document` |

Behaviour seen with its precondition in place:

- Keepout: held, then saved with the returned `rule_id`.
- Drill row: all three calls saved; the net class one after approval.
- Differential pair: routed and saved on a `D_P`/`D_N` board.
- Netlist import, net rename, stitching on two poured layers, undo and undo all, `changes`, before and after pictures.
- `fab.check` after `deliver`, datasheet reads on a generated one-page PDF.
- `sim.run` at level `all` (`ok: true`) and `kelvin sch sim` with `--brief` and `--cross` on an RC circuit.

## Limits

- No build. The new and changed tests have not run, and none has been broken on purpose to see it fail, as `AGENTS.md` requires before commit. The new write test was replayed in Python over all rows: 21 read, 27 write. The new test queries were checked by reading the matcher.
- The binary predates the current source, and its `search` still returns the old rows. The new rows are unseen in a `search` reply until you rebuild.
- `parts.search` and `parts.import` reached the offline refusal at level `all`, so no real part was fetched.
- `vcs.diff` reached "not in a Git repository". No repository was made.
- `design_block.place` reached "Could not find design block". No block library was made.
- Byte budgets in `a_search_reply_gives_one_signature_line_per_hit_and_detail_stays_within_its_budget`: rows are longer. From replies of the old binary, the tightest query is at 2919 of 3000 B and its row grows by about 17 B. The three 1500 B queries have 309 B or more spare before the rows grow by up to 135 B. Run this test first.

## Found outside my paths

- `crates/ax/src/ax/mod.rs:569` (`access_hint`) still says `kelvin sch sim FILE --brief`, which exits 1. Use `kelvin sch sim --command '.tran 1u 5m' --signal 'V(/out)' --brief FILE.kicad_sch`.
- `fab.check` after a default (`house: "kicad"`) delivery reports `board_preflight: unchecked` (audit S-09). The fab check row says to read the unchecked items.

## To verify

```sh
cargo test -p kelvin-engine ax::reference
cargo test -p kelvin-plugins every_call_a_recipe_names_exists
cargo test -p kelvin-ax -- doc_args help_tests ax::tests
```

Use the lane's build wrapper and `CARGO_TARGET_DIR`.
