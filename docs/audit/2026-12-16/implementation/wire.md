# Attach wire: S-ATT-01 and S-ATT-02

**State: written, not built and not tested.** No cargo, xtask, GUI or `kelvin` process ran, and no mutation ran. `rustfmt` parsed the four edited Rust files, which proves syntax only. A Python read of the two doc tables matched them against `WIRE_NAMES` plus `TOOLS`, against the field names, and against the two refusal constants.

## Choice for S-ATT-01

The names are now a documented protocol. No name that was answered before is refused, so the legacy attach surface, `tools/agentbar/stand-in-agent.py` (it sends `find`) and raw scripts keep working.

The recommendation's own `verify` line is therefore **not** met: a raw `{"tool":"redo"}` is still answered.

The recommendation's list was short. The dispatcher also answers `apply_batch` and every engine command by tool name (`item_move`), through `calls_of`. The new section lists both.

## Changes

| File | Change |
| --- | --- |
| `docs/ax/mcp.md` | New section "The attach wire": port, token file, line limit, hello, call and cancel fields, handshake refusals, replies, names |
| `attach.rs` | `WIRE_NAMES` holds the seven names outside `TOOLS`, the commands and the queries. `answers()` gates the dispatch, so a new match arm cannot be reached until its name is in the table |
| `attach/wire.rs` | The parser reads through `HELLO_FIELDS`, `CALL_FIELDS` and `CANCEL_FIELD`; the busy text is `BUSY`. Same behaviour |
| `attach/tests.rs` | `contract_the_documented_wire_names_are_the_names_the_dispatcher_answers`, and the table reader `documented()` |
| `attach/wire/tests.rs` | `contract_the_documented_wire_fields_are_the_fields_the_parser_reads` |

`attach.rs` is 943 lines, under the 1,000 limit. The other uncommitted changes under `attach/` and in `mcp.md` were there before and are untouched.

## To prove on Windows

The name test copies `pic_programmer` and needs `KELVIN_REF`.

```sh
CARGO_TARGET_DIR=C:/kelvin-build/target-<lane> blaze test -p kelvin-app -- shell::attach
cargo xtask comments && cargo xtask test-bar && cargo xtask dead-pub && cargo xtask dup-fn && cargo xtask file-size && cargo xtask swallow
```

## Mutations to run

| Break | Expected failure |
| --- | --- |
| Add `"reload"` to `WIRE_NAMES` (length 8) | names test, table comparison |
| Delete the `redo` row from the doc | names test, table comparison |
| Delete the `"redo" =>` arm in `agent_call` | names test, `redo` answers `unknown tool` |
| Drop the `COMMANDS` clause in `answers` | names test, `item_move` |
| Drop the `QUERIES` clause in `answers` | names test, `history` |
| Delete the `level` row from the doc | fields test |
| `CANCEL_FIELD = "stop"` | fields test, and the existing cancel tests |
| Change one word of `BUSY` or `OUTDATED` | fields test |

## Limits

- Removing the `answers()` gate fails no test. Today every arm behind it has its name in the table, so behaviour is the same with or without it. The gate only matters for the next arm someone adds.
- Engine commands and queries are documented as two families, not listed. A new command or query widens the wire with no doc change.
- A parser line that reads `hello["x"]` directly, without the constants, would pass the fields test.
- The two `--attach sends it` columns were read from `surface.rs`, `do_tool.rs`, `do_tool/plan.rs` and `session.rs`. No test holds them: the app crate cannot see the CLI. The legacy names are pinned by an existing `kelvin-cli` test.
- The doc's prose (reply shapes, timeouts, connection counts, the token file) is not compared with the code. The existing wire tests cover the behaviour, not the wording.

## Seen on the way, not changed

Read in `attach.rs` and `attach/level.rs`, not run: `vcs` and `project` writes get a review card only in run mode (`ApplyThenReview`). In the default review mode they run at once after the level check, as `save` does. The attached `do` description mentions approval for saving in run mode only. Whether Git and project writes should ask in review mode is a separate decision.
