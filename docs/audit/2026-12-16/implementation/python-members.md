# S-PY-12: exact search for pcbnew classes and methods

Status: written on the Mac on 2026-12-16, **not compiled and not run**. `rustfmt` parses both edited Rust files and `python3 -B tools/ax/pcbnew_index.py --check` passes. No Rust test and no mutation has run. No build, GUI, git write or network use.

## What changed

| File | Change |
| --- | --- |
| `crates/ax/src/ax/ipc_docs/python.rs` | `named` builds rows for an exact name from the existing index, on demand; three tests |
| `crates/ax/src/ax/mod.rs` | `search` pages those rows (`python_page`) and accepts them in a `;` list (`python_batch_rows`) |

`ipc_docs.rs` did not need a change. No method row is added to `codemode::docs()`, so the startup rows stay at one for each module function.

## Behaviour

| Query | Reply |
| --- | --- |
| `pcbnew.PAD.Flip`, `PAD.Flip`, `PAD.Flip()`, `api:PAD.Flip` | one row: signature, `Inherited from BOARD_ITEM.`, the gap reason, the shell command |
| `pcbnew.PAD` | the methods of the class with the inherited ones, in name order, 10 a page (`from`, `next_from`, `limit` up to 10) |
| `pcbnew.ARC_MID` (a class with no public method) | one row that says so |
| `PAD.flip`, `pcbnew.pad`, `PAD.Nope` | not found, with the name in the right case or the class as the next search |
| `pcbnew.F_Cu` | not found; the hint says that constants are not listed |
| `PAD`, `Flip`, `pad.flip`, `board.nope`, any query with other words | the ranked search, unchanged |
| `PAD.Flip; pcbnew.LoadBoard` | one row each; a `PAD.Flip` row keeps the name as asked |
| `pcbnew.PAD; pcbnew.LoadBoard` | the class row gives the method count and says to search it alone |

An exact name of an existing search row wins over all of these.

## Proof for the parent (Windows)

```sh
export CARGO_TARGET_DIR=C:/kelvin-build/target-<stream> KICAD_CLI=D:/KiCad/bin/kicad-cli.exe
cargo test -p kelvin-ax ipc_docs
cargo test -p kelvin-ax help
cargo check --workspace --all-targets
cargo xtask comments
cargo xtask file-size
cargo xtask dead-pub
cargo xtask dup-fn
cargo xtask swallow
cargo xtask test-bar
cargo xtask agent-text
cargo run --bin kelvin -- ax search pcbnew.PAD.Flip
cargo run --bin kelvin -- ax search pcbnew.PAD
```

| Test (all in `ipc_docs/python.rs`) | Change that must make it fail |
| --- | --- |
| `contract_an_mcp_search_gives_an_inherited_method…` | `method_row`: remove the `Inherited from` push |
| `contract_the_pages_of_a_class_search…` | `python_page`: replace `.skip(from)` with `.skip(0)` |
| `contract_a_wrong_pcbnew_name_is_refused…` | `cased`: replace `eq_ignore_ascii_case` with `==` |

## Limits

- A bare class (`PAD`) or bare method (`Flip`) is not an exact lookup, because these are also ordinary search words. A wrong class without the `pcbnew.` prefix goes to the ranked search.
- `PAD` has 394 methods, which is 40 pages. `kelvin plugin api --python PAD` prints all of them at once.
- A gap reason shows only on the method that holds the `raise`, as before.
- Constants and attributes are not listed.
- `docs/ax/ipc.md` still says that `search` finds module functions. It was outside the files of this task and needs one sentence for classes and methods.
