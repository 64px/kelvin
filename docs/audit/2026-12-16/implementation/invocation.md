# SIG-NO-EXAMPLE: invocation calls

`crates/engine/src/ax/reference/invocation.rs` adds `invocation(name) -> Option<String>`. It returns one call for each command, query, Git operation, project operation and route step, 673 in all. `operation_guide` in `ax/reference.rs` uses it when no curated example exists.

Status: written and formatted. Not compiled and not run.

## Call forms

| Operation | Form |
| --- | --- |
| Script query | `kelvin.query("name", {...})` |
| Script command | `kelvin.apply("name", {...})` |
| Barred from scripts, Git, project | `do {plan: [{command: "name", args: {...}}]}` |
| Route step | `route_move {at: [x_nm, y_nm]} // needs kelvin mcp --full-tools` |

A bare name such as `ids` or `net` is a value the caller supplies. A script that leaves one undefined throws and changes nothing. `mm(x)` takes millimetres; `x_nm` is whole nanometres, used where there is no `mm()` (plan and route forms).

A script command that would run exactly as written carries `{preview: true}`, unless its arguments already say `dry_run: true` or `apply: false`.

## How a call is built

By default: the required arguments from the registry, with the first listed value for a required enum. Three tables override that:

- `ARGS` (134): the required arguments alone would do nothing, fail or act too broadly. Examples: `board.stitch_vias` needs `net` along the edge; `item.move` needs an offset.
- `CALLS` (16): the setter replaces a list or a block, so the call reads it first and writes it back with one change. Examples: `board.set_title_block`, `predefined_sizes.set`, `board.set_enabled_layers`.
- `NOTES` (16): a trailing `//` comment for destructive, replacing or internal operations.

## Checked on the Mac

A Python script compared the three tables with `registry.json` (`~/kelvin-build/release-exec/access-1216`): every operation name exists, every argument key is declared, every required key is present, quoted enum values are among the listed ones, and brackets balance. The script does not cover the route step keys or the generated (non-table) calls; the Rust tests do.

## Proof to run on Windows

With the usual `CARGO_TARGET_DIR`, `TMP` and `KICAD_CLI`:

1. `cargo te invocation` (6 tests).
2. `cargo check --workspace --all-targets`.
3. `cargo xtask comments`, `file-size`, `dup-fn`, `swallow`, `dead-pub`, `test-bar`.
4. Before accepting the tests, break one behaviour each and see it fail: drop the `preview: true` arm, rename one key in `ARGS`, and change `mm(` to an empty prefix in `required`.
5. On a copy of a demo project, run these through `execute` with values filled in, and confirm none is refused for its argument shape: every `CALLS` entry, `board.stitch_vias`, `calc.color_code`, `calc.resistor_combination`, `calc.spacing_iec60664`, `board.delete_items`.

## Limits

- No call was executed. Overrides come from reading descriptions and handlers.
- The tests check top-level argument names, not the shapes nested inside JSON arguments, and no JavaScript engine parses the calls.
- `custom_rules.set` needs a board with a project; `viewports_3d.set` and `layer_presets.set` take one whole entry whose fields the call does not spell out.
- Route steps are not in `engine_docs()`, so `search` does not show their calls. `invocation` returns them for any other caller.
- A new operation gets the generated call. If it needs an optional argument to do anything, add it to `ARGS`.
