# MCP transport: full-tools context

**State: written, not built and not tested.** No cargo, xtask or `kelvin` process ran. `rustfmt --check` parsed the new file, which proves syntax only. The Windows proof is open.

## Files

- `crates/cli/src/mcp.rs`: unknown name, missing name and `tools/list` now go through `mcp/catalog.rs`, including the path that answers beside a running job.
- `crates/cli/src/mcp/catalog.rs`: new, with 7 tests.

Other uncommitted changes in `mcp.rs` (`keeps_drafts`, `retract_draft`) were there before and are untouched.

## Behaviour

| Request | Before | After |
| --- | --- | --- |
| Misspelled, dotted or reordered name, full surface | every tool name, up to 13,833 B (baseline) | the exact name or up to 5 close names, asserted at 600 B or less |
| Name from another surface (`item.move`, `save`, `do`) | the tool list | the tool and argument shape of this surface |
| Missing `params.name` | -32602 with every name | -32602 with a count; names the field if the tool name came as `params.tool`, `params.toolName` or `params.arguments.name` |
| Unknown name while a job runs | "the design is busy" | unknown tool |
| `tools/list`, no cursor and no `_meta` | whole list | whole list |

Nothing is dispatched under a corrected name. Surfaces with 12 tools or fewer still list all their names. Successful calls are unchanged, and so are tool counts, CLI flags and `list_entry`, which the 3,800 B and 6,000 B gates measure.

The unknown-tool reply keeps its old envelope, a result with `isError: true`, so the model sees it. The MCP 2025-06-18 tools page gives unknown tools as a protocol error (-32602). That was so before this change.

## Full list only

- Queries with no declared effect and no output-file argument now carry `readOnlyHint: true` and `openWorldHint: false`. The source is the engine registry. Commands, Git operations and queries with effects stay unannotated.
- Opt-in filter and paging: `params._meta["dev.trykelvin/tools"] = {"prefix": "board_", "limit": 50}` (limit 1 to 500, default 100). `nextCursor` carries both, so the next request sends only `cursor`.
- One change for every surface: a cursor the server did not issue is now -32602. It was ignored before.

**The filter saves nothing today.** No MCP client sends that `_meta` key. If nothing will, delete `page` and `Page` under the repository rule against unused options. The plain full list is still the whole catalog (K-MCP-01).

## To prove on Windows

```sh
CARGO_TARGET_DIR=C:/kelvin-build/target-<lane> blaze test -p kelvin-cli --bin kelvin -- mcp:: session::tests
cargo xtask agent-text && cargo xtask comments && cargo xtask test-bar && cargo xtask dup-fn && cargo xtask file-size
python -B docs/audit/2026-12-16/access.py <kelvin.exe> <registry.json> <access.json>
```

In the `access.py` output, compare `full correction in first 512 characters` and `max bytes` with the baseline (31 of 682, 13,833).

No test has been seen to fail. One-line breaks to try:

| Break in `catalog.rs` | Test that should fail |
| --- | --- |
| `close` returns `Vec::new()` | `a_mistyped_full_tool_name_...` |
| `same` skips the word-order check | `a_dotted_or_reordered_name_...` |
| `elsewhere` returns `None` | `a_name_from_another_surface_...` |
| `NAME_BYTES` check removed and `echo` returns the whole name | `an_unknown_name_never_grows_...` |
| `unnamed` always joins `names(tools)` | `a_call_without_a_name_...` |
| `nextCursor` uses `offset` instead of `offset + limit` | `pages_of_the_full_list_...` (loops) |
| `reads_only` returns `true` | `only_effect_free_queries_...` |

## Follow-up

`catalog::distance` repeats the logic of the private `distance` in `crates/engine/src/ax/reference.rs`. The engine was outside this task.
