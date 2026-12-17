# K-MCP-09: render save keeps an existing picture

**State: written, not built and not tested.** No cargo, xtask or `kelvin` process ran. `rustfmt` parsed `view_tests.rs`, which proves syntax only. The Windows proof is open.

## Behaviour

`render {save}` to a path that holds a PNG is refused with `<path> exists and is not replaced`. The hint names `{"overwrite":true}`. With `overwrite: true` the picture is replaced by an atomic write, as before. A file that is not a PNG is still refused, also with `overwrite`. A new path needs no flag. The permission level (project) and the path checks are unchanged.

A file that appears while the board is drawn is also kept: without `overwrite`, the writer claims the name with `create_new` before the atomic write.

This covers each MCP surface that calls `kelvin_ax::ax::start` with `save`: the default `render` tool, the agent tools and the app attachment. The full-surface `render` in `crates/cli/src/render.rs` has no `save`.

## Files

- `crates/ax/src/ax/picture/save.rs`: the check in `resolve_save`, the claim in `write_save`.
- `crates/ax/src/ax/picture.rs`: `RenderArgs.overwrite` (file is now 982 lines).
- `crates/ax/src/ax/mod.rs`: `overwrite` added to `ARG_NAMES`, so a suggested retry keeps the flag.
- `crates/ax/src/ax/picture/view_tests.rs`: 2 new tests.

## Wiring needed

1. `crates/ax/src/ax/surface.rs`, `render_schema`, after `save`:

   ```rust
   "overwrite": { "type": "boolean", "description": "Replace the picture at `save`." },
   ```

   The argument already works without it. An agent learns it only from the refusal until the schema lists it. Rerun the tool-list byte budgets and `cargo xtask agent-text` after the edit.
2. Decide on `destructiveHint` for `render` in `crates/cli/src/surface.rs`. It says `false`, `crates/cli/src/mcp.rs` asserts that, and `overwrite: true` replaces a file.
3. No `session.rs` change.

## To prove on Windows

```sh
CARGO_TARGET_DIR=C:/kelvin-build/target-<lane> blaze test -p kelvin-ax --lib -- ax::picture ax::tests::a_save ax::tests::marks_on_a_schematic ax::tests::a_picture_by_finding_id
cargo xtask swallow && cargo xtask comments && cargo xtask test-bar && cargo xtask dup-fn && cargo xtask file-size && cargo xtask agent-text
```

The tests need `KELVIN_REF` and a GPU, like the other render tests. `a_save` also selects `a_saved_picture_is_a_png...` and `a_save_outside_the_project_is_refused`.

## Mutations

None was run. Each is one change that should make the named test fail.

| Break | Test that should fail |
| --- | --- |
| Delete `if !overwrite { return Err(taken(rel)); }` in `resolve_save` | `render_save_replaces_an_existing_picture_only_with_overwrite` (the refusal comes after the draw) |
| Delete the `create_new` block in `write_save` | `a_picture_that_appears_while_the_render_runs_is_not_replaced` |
| Pass `false` for `args.overwrite` in `picture.rs` | `render_save_replaces_...` (the overwrite call is refused) |
| Make the not-a-PNG refusal conditional on `!overwrite` | `render_save_replaces_...` (`notes.png` is replaced) |

## Limits

- No test reaches the removal of the claimed file after a failed atomic write, or the `ARG_NAMES` entry.
- A crash between the claim and the rename leaves an empty `.png`. Later calls refuse it as not a PNG, so the agent must pick another name.
- A file written over the claim in the instant before the rename is replaced. With `overwrite: true`, whatever is at the path at write time is replaced.
- In the app's apply-then-review mode, a save without `overwrite` to an existing picture is still proposed. It is refused after the user accepts. `crates/app/src/shell/attach.rs` was outside this task.
- `render {changes: true, save}` ignores `save`, as before.
- The shell command `kelvin ax render --out` (and its default `kelvin-render.png`) still replaces any file. It is not an MCP surface. The code is `write_picture` in `crates/ax/src/ax/shell.rs`.
