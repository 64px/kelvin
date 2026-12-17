# Attached and schema items: K-MCP-05, 06, 07, 10, 12, 13 and K-DO-02

**State: written, not built, not tested.** No cargo, xtask, GUI or `kelvin` process ran. `rustfmt` parsed the edited files, which proves syntax only. Byte counts come from a Python copy of `list_entry` and the schemas, not from the Rust gates. **K-MCP-06, K-MCP-10, K-DO-02 and most of K-MCP-05 do nothing until `crates/cli` is wired (below).**

## Status

| Item | Live now | Needs `crates/cli` |
| --- | --- | --- |
| K-MCP-05 constraints | `find`, `render`, `search` | `constrain_do`, `constrain_open` |
| K-MCP-06 attached `open` refuses a path | no | `attached_open_args` |
| K-MCP-07 no shell-only fab check | yes (`do_tool/text.rs`) | |
| K-MCP-10 approval note on attached `render` | no | `attached_note` |
| K-MCP-12 attached digest shows view and selection | yes (app) | |
| K-MCP-13 typed marks | yes | |
| K-DO-02 attached `do` lists only its own keys | no | `attached_do_args` |

`discard` on `open` in the legacy `TOOLS` schema is unchanged. Plan and approval paths are untouched.

## Wiring

In `crates/cli/src/surface.rs`:

```rust
// open_schema(): bind the object, then
kelvin_ax::ax::constrain_open(&mut schema);
// do_schema(): before `schema` is returned
kelvin_ax::ax::constrain_do(&mut schema);
// attached(): make attach_open mutable, then
kelvin_ax::ax::constrain_open(&mut attach_open);
// attached(), the render/search map
description: format!("{}{}", tool.description, crate::session::attached_note(&tool.name)),
// open_remote(), first line
kelvin_ax::ax::attached_open_args(&args)?;
// do_remote(), after the deliver check, which keeps its own message
kelvin_ax::ax::attached_do_args(&args)?;
```

In `crates/cli/src/session.rs`, make `attached_note` `pub(crate)`.

Until this lands, `cargo xtask dead-pub` may report the four new functions.

`ATTACHED_DO_ARGS` in `ax/surface.rs` is `TAKES` without `setup`, `deliver` and `replace_missing`. A test reads `TAKES` from the unknown-key message and fails when the two drift.

## Byte budgets

| `tools/list` | Before | Live now | After wiring | Limit |
| --- | --- | --- | --- | --- |
| Default local | 3,773 | 3,772 | 3,792 | 3,800 |
| Default attached | 3,627 | 3,626 | 3,770 | 3,800 |
| Legacy | 5,661 | 5,660 | 5,660 | 6,000 |
| Legacy attached | 6,132 | 6,131 | 6,131 | 6,500 |

Default tools plus instructions: 4,470 local and 4,435 attached after wiring, limit 4,700.

The default local surface has 8 B left. Any longer text in the `cli` schemas fails the gate.

## What was cut to fit

- `render`: `size` has `minimum: 64` and no description (the engine clamps above 1000). `side` says "Not mirrored". `marks` types the required label, the one shape and the 4-number box; point lengths and the colour names are not typed.
- `search`: `limit` has `default: 5`; `detail` has no description.
- `constrain_do` shortens `snapshot`, `select`, `recover`, `plugin`, `expected_rules` and `deliver`, and removes the descriptions of `why` and `setup`.
- `open` `path`, `check` and `erc`: only `check` gets a description.
- `discard` on `do` is marked `deprecated`; `drop_copper` and `replace_missing` are added, the latter only where `create` exists.

## K-MCP-12 limits

- `selection` holds part references only, the same list as `kelvin.selection()`. Selected tracks, zones, labels and library-editor items are not listed.
- At most 20 references, then `selection_more`.
- `shown` is the view; `side` (front/back) on the board, `sheet` (page number) on the schematic.
- Both `open` and the legacy attached `summary` get the lines. `summary {of}` does not.
- `plugins/run.rs`: `selected_references` is now visible to `shell`.

## Test filters (PC)

`CARGO_TARGET_DIR`, `TMP`, `KICAD_CLI` and `KELVIN_REF` as usual.

```sh
blaze test -p kelvin-ax --lib -- ax::surface::tests do_tool::tests::the_instructions
blaze test -p kelvin-app -- shell::attach::seen shell::attach::do_tests shell::attach::tests
blaze test -p kelvin-cli --bin kelvin -- session::tests surface::tests
cargo xtask agent-text && cargo xtask comments && cargo xtask test-bar && cargo xtask dead-pub && cargo xtask dup-fn && cargo xtask file-size
```

`crates/ax/Cargo.toml` gains `regex` as a dev-dependency, so `Cargo.lock` changes by one line on the first build. The instruction and schema text changed, so `xtask/checks/agent-text-hash.txt` needs a refresh.

## Mutations to run

None has run. Break each, see the test fail, restore.

| Break | Test that should fail |
| --- | --- |
| `marks_schema`: `"required": []` | `contract_the_marks_schema_asks_a_label_and_one_whole_shape` |
| undo pattern `to:.*` | `contract_the_do_patterns_admit_exactly_the_words_do_reads` |
| replace `"select"` with `"deliver"` in `ATTACHED_DO_ARGS` | `contract_the_attached_do_takes_what_do_takes_less_the_standalone_keys` |
| add `"path"` to `ATTACHED_OPEN_ARGS` (length 4) | `contract_an_attached_open_refuses_a_path_it_would_ignore` |
| `seen.rs`: drop `selection.truncate` | `contract_the_attached_digest_says_what_the_person_has_selected_and_sees` |
| `attach.rs`: drop the `"summary"` arm | same |

K-MCP-07 has no new test. The `cli` test `every_name_in_the_always_on_text_exists` checks that `kelvin.fab.check` resolves. After wiring, add `cli` assertions that attached `render` says "waits for approval" and that `open {path}` is refused.
