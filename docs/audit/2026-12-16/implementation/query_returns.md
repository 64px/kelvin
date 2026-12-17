# SIG-NO-OUTPUT-SCHEMA: engine query return shapes

## Done

`crates/engine/src/ax/reference/query_returns.rs` has `pub(super) fn query_returns(name) -> Option<&'static str>` for the 154 operations of kind `query` in `access-1216/registry.json`. Shapes were written from the handler code. `reference.rs` already declares the module and reads it in `operation_guide`.

## How to read a shape

- `name?` means the key can be absent. `|null` means the key is present and can be null.
- A shape describes the value that `kelvin.query` returns: the engine value, plus `next_offset` on the paged queries, plus the `facade::answer` unit conversion on `setup`.
- The MCP `query` tool differs: it wraps a long top-level array of an unpaged query as `{showing,from,items}`.
- A script without board or schematic read permission gets empty arrays in parts of `components` and `summary`.

## Limits

- `unknown` marks values whose type the handler does not fix, or that I did not trace: the router diagnostic keys of `board.autoroute_failed` (copied from the router's JSON), the drawing-sheet property `value`, the fields of `sim.command_form`, and the two preset lists of the `bom_presets` setup page.
- Some lengths are not in nanometres: `schematic.net_navigator` item `at`, `schematic.bus_migrations` `driver_at`, and `sheet.drop_target` `body` are raw schematic units of 100 nm. The shapes say so. I read this from the code and did not run it. It looks like an inconsistency worth a separate fix.
- Only the exact-name search lookup carries `returns`. `setup` is about 5 KB there, `calc.transline` about 1.2 KB.
- The `vcs.*` reads are kind `git_read` in the registry, so they are outside the 154 and have no shape here.
- `rustfmt --check` reports differences on the file (it would expand the one-line match arms). The repository has no rustfmt config, and I left the arms compact.

## Verified

- A script over the source: 154 names in the match, 154 unique, none missing from or extra to the registry, brackets balanced in every shape.
- `rustfmt` parses the file (no error output).

## Not verified

No build and no test ran (task rule). The file has two tests for the Windows build:

- `every_engine_query_has_a_return_shape`: each entry of `core::QUERIES` has a shape.
- `the_listed_keys_are_the_keys_that_the_engine_returns`: runs 14 queries on `Engine::empty()` and compares the returned keys, nested ones included, with the shape. It does not reach array elements that an empty engine returns none of, unions, or queries that need a project.

The other shapes rest on reading the code only.

## Mutations for the parent

Run each, see the named test fail, restore:

1. Remove the `"history"` arm: the first test fails.
2. In `core/listing.rs` `history`, rename the `"applied"` key to `"count"`: the second test fails.
3. In `core/pcb_inspect.rs` `measure`, rename the `"angle"` key: the second test fails.
