# S-IPC-03 and S-PY-12: IPC requests and the pcbnew API in search and help

Status: written on the Mac, **not compiled and not run**. `rustfmt` parses the edited Rust files. The Python generator ran here. No Rust test and no mutation has run. No build, GUI, git write or network use.

## What changed

| File | Change |
| --- | --- |
| `docs/ax/ipc.md` | "KiCad requests" table (70 rows) and a section on the `pcbnew` package |
| `crates/ax/src/ax/ipc_docs.rs` | one search row for each table row (`ipc.request.<Name>`, `via: ipc`); `beside` adds these rows to a search |
| `crates/ax/src/ax/ipc_docs/python.rs` (new) | one search row for each module function (`pcbnew.<name>`, `via: python`); the text of `plugin api --python` |
| `crates/ax/src/ax/ipc_docs/pcbnew_index.tsv` (new, generated) | functions, class lineages and methods with signatures, compiled in with `include_str!` |
| `tools/ax/pcbnew_index.py` (new) | imports the real package with `kipy` and `google` stubbed; `--check` fails on a stale list |
| `crates/api/tests/ipc_docs.rs` | each dispatch arm has a row that names its document type |

Caller wiring, applied in shared files:

| File | Edit |
| --- | --- |
| `crates/ax/src/ax/mod.rs` | `search` passes its hits through `ipc_docs::beside`; `"ipc."` left `EDITOR_GROUPS` |
| `crates/engine/src/ax/reference/index.rs` | `SearchIndex::needs` drops `ipc` and `python` rows from a mixed pool, so they change no common ranking or spelling correction |
| `crates/ax/src/plugin.rs` | `api --python [NAME]` branch and its usage line. `api [--operations]` keeps its text for `help.rs` |

## Scope of the new rows

A search shows them (5 at most, interleaved with the common hits) only when the query names `pcbnew`, `kiapi`, `ipc` (not `ipc d356`, `ipc class`, `ipc 2581`), `python`, "from a plugin", "action plugin", or a CamelCase call such as `SetBoardOrigin` or `LoadBoard`. An exact row name works as before.

## Differences from the recommendations

| Recommendation says | Found |
| --- | --- |
| Print "the SWIG docstring it already carries" | The package has almost none (18 of 3,594 listed callables). Signatures and gap reasons carry the text |
| About 150 module functions | 212 |
| 80 handled requests | 81 dispatch names: 70 KiCad and 11 Kelvin |
| A "KiCad handler line" column | The KiCad source is not on this Mac. The column names the KiCad source file only, taken from the port headers and, where a header does not list the handler, from the dispatcher that serves it. Check it against `D:/kelvin/ref/kicad` |

## Proof for the parent (Windows)

The package changed while this was written. Regenerate first, after the last `pcbnew` edit is in:

```sh
python tools/ax/pcbnew_index.py
cargo test -p kelvin-ax ipc_docs
cargo test -p kelvin-ax help
cargo test -p kelvin-api --test ipc_docs
cargo check --workspace --all-targets
cargo xtask agent-text
cargo xtask comments
cargo xtask dead-pub
kelvin ax search "set the board origin from a plugin"
kelvin plugin api --python LoadBoard
```

Run on the Mac: `python3 -B tools/ax/pcbnew_index.py --check` passed. A Python copy of the arm test reported 81 arms, 81 rows, no difference. The 34 first agent equivalents all exist in the registry snapshot of 2026-12-16; the six replaced afterwards exist in engine source.

| Test | Change that must make it fail |
| --- | --- |
| `contract_each_dispatch_arm_has_a_row…` (`crates/api`) | add a dummy arm `"kiapi.board.commands.Dummy" => …` in `pcb/mod.rs` |
| `contract_a_search_for_an_ipc_task…` | `ipc_docs.rs` `beside`: return `common` at once |
| `contract_each_operation_that_the_ipc_docs_name_exists` | rename `board.set_origin` in the table |
| `contract_the_compiled_pcbnew_list_matches_the_package` | add a public function to a `pcbnew` module |
| `contract_the_python_api_prints…` | `python.rs` `notes`: drop `.chain(load)` |

## Limits

- The ranking of the new searches is not observed. `set the board origin from a plugin` must show `ipc.request.SetBoardOrigin` in the first five.
- `contract_the_compiled_pcbnew_list_matches_the_package` needs `python` on `PATH` (`python3` off Windows), and fails after each change of a `pcbnew` signature until the list is regenerated.
- Constants are not listed. Methods are in `plugin api --python`, not in search.
- A gap reason shows only on the method that holds the `raise`. Methods that reach a shared helper (`_unsupported`, `ask`, `engine_collide`) show none.
- The headless and write columns come from reading the handlers. No request was sent to a server.
- `KelvinCheckedSave` and the other Kelvin messages keep their earlier rows. Sibling work S-IPC-01 changes the view requests in the app; the table describes `kelvin api serve`.
