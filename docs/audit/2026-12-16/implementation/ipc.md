# K-IPC-01, K-IPC-02, K-IPC-04

Status: written, not built, not run. Two wiring edits are needed before the `kelvin-ax` tests compile.

## Files

| File | What |
| --- | --- |
| `docs/ax/ipc.md` | Kelvin messages, commit behaviour, headless server, unhandled requests, `pcbnew` gap table |
| `crates/ax/src/ax/ipc_docs.rs` | `pub fn docs() -> Vec<Doc>`: 15 search docs with `via: "ipc"` (11 messages, 2 unhandled requests, headless, gaps) |
| `crates/api/tests/ipc_docs.rs` | 4 tests |

No handler was added or changed. `crates/api/src` has edits from another stream (`KelvinCheckedSave`, idle exit, `tests/extensions.rs`); this work did not touch them.

## Wiring (parent)

1. `crates/ax/src/ax/mod.rs`: add `pub mod ipc_docs;`.
2. `crates/ax/src/codemode.rs`, in `docs()`: add `docs.extend(crate::ax::ipc_docs::docs());`.
3. `crates/ax/src/ax/mod.rs`: keep the IPC docs out of ordinary searches. Add `"ipc."` to `EDITOR_GROUPS` (18 to 19). Add `"ipc"`, `"kiapi"`, `"pcbnew"` to `EDITOR_WORDS` (22 to 25).

Optional, not needed by any test: print the gap table from `kelvin plugin api --python` (`crates/ax/src/plugin.rs`), and name `docs/ax/ipc.md` or `search "ipc"` in the skill text.

## Source checks

KiCad 10.0.8 (`e432beac`) on `win-pc`, read only:

- No handler is registered for `UpdateBoardStackup` or `RefreshEditor` in `pcbnew/api`, `common/api` or `eeschema/api`. Nothing to port (K-IPC-01).
- Every request that KiCad registers there has a handler name in `crates/api/src`.
- `handleRefillZones` answers `AS_UNIMPLEMENTED` for a zone list.

## Where the audit text differs from the source

- K-IPC-02 says `KelvinCommand` and `KelvinQuery` reach every engine operation. `KelvinQuery` is a fixed set of `pcbnew` reads and refuses engine queries.
- `KelvinCommand`, `KelvinFillZones`, `KelvinImportSpecctraSession` and `RefillZones` apply at once inside an open commit; dropping the commit keeps the change. Documented, not changed.
- A Kelvin message with another board's file name answers `AS_UNHANDLED`, not `AS_BAD_REQUEST` (`KelvinCheckedSave` excepted).
- `KelvinMergePrimitives` has no `pcbnew` caller; `PAD.MergePrimitivesAsPolygon` uses `KelvinQuery`.

## PC proof

```
cargo test -p kelvin-api --test ipc_docs
cargo test -p kelvin-ax ipc_docs
cargo test -p kelvin-ax help_tests
cargo test -p kelvin-ax ax::tests
kelvin ax search 'ipc fill zones'
```

The last two test filters guard search ranking against the 15 new docs. `zone.fill` still ranks above `KelvinFillZones` for `ipc fill zones` (it is a guided hit); the message is in the results.

Run on this Mac, static only (Python, no build): handled Kelvin names equal documented names (11); doc arguments equal proto fields; the five engine operations named exist in `crates/engine/src/core`; the 69 gap rows equal the `raise NotImplementedError` sites found by the Python AST.

## Mutations

Not run. Each is one change that must make the named test fail.

| Test | Change |
| --- | --- |
| `contract_the_two_requests_that_kicad_leaves_unhandled_...` | `server.rs` `dispatch`: end with `Err(bad_request(""))` instead of `Err(unhandled())` |
| `contract_a_kelvin_command_applies_inside_an_open_commit_...` | `pcb/info.rs` `handle_kelvin_command`: return `Ok(())` without `apply_batch` |
| `contract_kelvin_query_refuses_an_engine_query_...` | `pcb/query_netclass.rs`: the `unknown query` arm returns `Value::Null` |
| `contract_the_gap_table_lists_each_method_...` | delete the `NewBoard` row of `docs/ax/ipc.md` |
| `contract_each_handled_kelvin_message_has_a_doc_...` | remove the `set_orientation` argument from the rotate doc |
| `contract_each_engine_operation_...` | write `zone.fill_some` for `zone.fill_selected` |
| `contract_a_search_for_an_ipc_task_names_its_message` | remove `"ipc."` from `EDITOR_GROUPS` |

## Coverage of the audit entries

| Entry | Recommendation | Covered by |
| --- | --- | --- |
| `UpdateBoardStackup`, `RefreshEditor` | K-IPC-01, 02 | docs, search docs, unhandled test |
| 10 `Kelvin*` messages | K-IPC-02, 04 | docs table with engine operation and `pcbnew` callers, one search doc each |
| `KelvinCheckedSave` (new, not in the audit) | K-IPC-02 | same |
| `kelvin api serve` | K-IPC-02 | headless section and `ipc.headless` |
| `pcbnew` module, Python worker | K-IPC-02, 04 | gap table and `ipc.pcbnew_gaps` |
| `plugin list`, `plugin trust` | K-IPC-04 | gap table and search only; the CLI output is unchanged |

## Limits

- The gap table lists methods that raise `NotImplementedError`. A method that answers a default in place of KiCad's value is not found by this scan.
- The table is kept by hand; the test compares method names, not the reason text.
- The source scan reads `def` and `class` lines by indentation. A raise after a nested `def` inside an inner block would get the nested name; no present site has that form.
- `docs/ax/ipc.md` is compiled into `kelvin-ax` (`include_str!`) for the gap list, so a PC copy needs `docs/`.
- `KelvinCheckedSave` is not built by `pcbnew/_kelvin.py`; a kipy client builds it from the proto.
