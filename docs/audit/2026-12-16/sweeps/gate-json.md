# R2-08: plugin gate refusal as structured JSON

Status: code and test are written, **not compiled or tested**. Root builds and verifies.

## Baseline, reproduced

`~/kelvin-build/tmp-tokens16/first-checked`, `KELVIN_OFFLINE=1`, `HOME` and `TMPDIR` in scratch. Same board and `bridge` plugin as `crates/cli/tests/writers.rs`.

`plugin run bridge --board b.kicad_pcb --json` exits 3, leaves the board SHA-1 unchanged (`8199a62a...`), and puts the whole multi-line TOON reply (`blocked: true\npersisted: false\n...verify:...`) in the string `not_saved`.

## Interface after the change

Exit code 3 and the unwritten board stay as they were. `not_saved` stays a string. `gate` is new.

```json
{
  "not_saved": "new_error: an error is new; fix what verify names and save again (shorting_items: 1 more, unconnected_items: 1 more)",
  "gate": {
    "blocks": [{"no": "new_error", "why": "...", "differs": ["shorting_items: 1 more", "unconnected_items: 1 more"]}],
    "verify": {"drc": {"errors": [2, 3], "worse": [{"rule": "shorting_items", "severity": "error", "more": 1, "spots": []}]}},
    "rule_diff": []
  }
}
```

The values above are illustrative, taken from the baseline reply.

| Field | Contract |
| --- | --- |
| `gate.blocks` | Always an array. `no` is one of `new_error`, `capped`, `rules_changed`, `rule_mismatch`, `not_checked`, `parity`, `no_check`, `moved`, or `save_refused` |
| `gate.blocks[].differs` | Up to 5 lines and a count of the rest, when the block has any |
| `gate.verify` | Present when the checks ran |
| `gate.rule_diff` | Present when the design rules differ from the saved files |

`save_refused` covers a failure with no refusal reply, for example a file that changed on disk after the check. Its `why` is the engine's error text.

`accept` and `next` are removed from the blocks. They name `do {...}` calls, and `plugin run` has no override flag.

## Changes

| File | Change |
| --- | --- |
| `crates/ax/src/cli/gate.rs` | One private `run(engine, encode)`. `holds` keeps its signature and passes the TOON encoder. New `pub(crate) refusal(engine) -> Option<Refusal>` passes the JSON encoder |
| `crates/ax/src/plugin.rs` | `plugin run` calls `refusal` once, in place of `holds` |
| `crates/ax/src/do_tool.rs` (coordinate: outside the owned paths) | `run_request` takes the reply encoder. New `pub(crate) gate_save`. `run` and `legacy_save` still encode TOON |
| `crates/cli/tests/writers.rs` | The plugin gate test asserts the one-line summary, `gate.blocks`, no `accept`, and `gate.verify.drc.worse` |

The gate runs once for each plugin run, as before. `stitch`, `autoroute`, `update`, `api serve` and the app's IPC host still call `holds` and get the same text. The save decision and `checked_save_holds` are unchanged.

## Limitations

- A rules change still cannot be approved from `plugin run`. `rule_diff` shows what changed.
- Stale pours still hold the save as `not_checked`. The plugin can refill in its own script with `zone.fill_dirty`. No automatic refill was added.
- `KelvinCheckedSave` over IPC still returns TOON text in its error, on purpose.
- The `why` texts are shared with MCP, so some say "save again". For `plugin run` that means run it again.

## Proof steps for root

1. `cargo test -p kelvin-cli --test writers contract_plugin_test_exits_three`
2. Break check: in `gate.rs`, make `refusal` pass `toon::to_string`. Step 1 must fail (`new_error: ` prefix). Restore.
3. `cargo test -p kelvin-ax --test ipc_checked` and `cargo test -p kelvin-ax do_tool` (IPC text and `do` replies unchanged).
4. `cargo test -p kelvin-cli both_legacy_saves` (the MCP `save` tool).
5. Repeat the baseline run with the new binary and compare with the shape above.

## Schematic-only `api serve` (suggestion, not edited)

The earlier probe shows that `kelvin api serve <file>.kicad_sch` prints `KELVIN_API_READY=1`. From `crates/api/src/sch.rs`, the schematic handler has open-document, commit and item calls, item creation of unhandled types is refused, and it has no save handler. KiCad clients may use the calls that do answer, so refusing the file would break compatibility.

Suggested: in `crates/ax/src/cli/api.rs`, after `Engine::open`, when `engine.design().board.is_none()`, print one line on stderr and go on. The three stdout lines stay as they are.

```
kelvin api serve: no board is loaded; schematic editing and saving over IPC are not supported
```
