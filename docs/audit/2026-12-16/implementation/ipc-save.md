# K-IPC-06 and K-IPC-07: checked save and extension contract tests

Status: written on the Mac, **not compiled and not run**. `rustfmt` parses the new files. K-IPC-06 is **not live** until a host installs the gate (see Wiring).

## Behaviour

New request `kiapi.board.commands.KelvinCheckedSave { document }`, the same shape as `SaveDocument`.

| Case | Status | Files |
| --- | --- | --- |
| The gate passes | `AS_OK`, `Empty` | written |
| The gate holds | `AS_BAD_REQUEST`, `nothing was written: <reasons>` | unchanged |
| No gate installed | `AS_UNIMPLEMENTED` | unchanged |
| The document is not the open board | `AS_BAD_REQUEST` | unchanged |

`SaveDocument` is unchanged and ungated, as in KiCad.

`kelvin-api` cannot call the gate itself: it lives in `kelvin-ax`, which depends on `kelvin-api`. The host passes it in through `ApiServer::set_save_gate(fn(&mut Engine) -> Result<(), String>)`.

## Files (all in `crates/api`)

- `proto/board/board_commands.proto`: the message, appended.
- `src/server.rs`: `SaveGate`, `ApiServer::set_save_gate`.
- `src/pcb/mod.rs`: module, `save_gate` field, one dispatch arm.
- `src/pcb/checked_save.rs` (new): the handler.
- `src/tests.rs`: `mod extensions;`.
- `src/tests/extensions.rs` (new): eight tests.

## Wiring (outside this task, required)

1. `kelvin api serve`, in `crates/ax/src/cli/api.rs`. Replace `let api = Arc::new(Mutex::new(ApiServer::new(engine)));` with:

   ```rust
   let mut server_api = ApiServer::new(engine);
   server_api.set_save_gate(super::gate::holds);
   let api = Arc::new(Mutex::new(server_api));
   ```

2. The app, in `crates/app/src/shell/api_host.rs`. After `ApiServer::for_session(engine, &token)`, call `set_save_gate(kelvin_ax::cli::gate::holds)`. This needs `pub mod gate` in `crates/ax/src/cli/mod.rs` and `pub fn holds` in `gate.rs`.

3. One test at the wiring site with the real gate: create a track that shorts two nets on a copy of `pic_programmer`, send `KelvinCheckedSave`, expect `AS_BAD_REQUEST` with a `new_error` reason and unchanged file bytes, then send `SaveDocument` and see the file change. The API tests use stand-in gates, so they prove the handler's contract and say nothing about DRC.

4. For the IPC document (K-IPC-02), next to `SaveDocument`: "`KelvinCheckedSave` saves only when Kelvin's `do {save}` gate passes; otherwise it writes nothing and returns the reasons."

## Tests (`crates/api/src/tests/extensions.rs`)

Each runs on a scratch copy of `pic_programmer`.

| Test | Pins | Mutation that must make it fail |
| --- | --- | --- |
| `a_held_checked_save_names_the_reason_…` | held: reason returned, bytes unchanged; `SaveDocument` writes | `checked_save.rs`: delete the `gate(engine)…?;` line |
| `a_checked_save_without_a_gate_is_refused_…` | fails closed | `checked_save.rs`: `self.save_gate.unwrap_or(\|_\| Ok(()))` in place of the `ok_or_else(…)?` |
| `a_passed_checked_save_writes_the_open_board_…` | pass writes; another document writes nothing | `checked_save.rs`: delete the `validate_document` line |
| `kelvin_export_specctra_dsn_…` | text equals the engine query and names the path | `specctra.rs`: pass `"path": ""` |
| `kelvin_import_specctra_session_…` | C2 at (20, 10) mm, 90°, one 10 mm track, equal to the engine command | `specctra.rs`: `return Ok(());` after the header check in the import |
| `kelvin_fill_zones_…` | the zone is filled, equal to `zone.fill_selected` | `document.rs`: `return Ok(());` after the header check in `handle_fill_zones` |
| `kelvin_merge_primitives_…` | the five corners of pad `3acb5a29`, read from the board file | `merge_primitives.rs`: `merged: None` |
| `kelvin_set_item_settings_…` | text box border and margins, dimension units | `item_settings.rs`: `return Ok(());` before `self.item_settings.entry` |

No mutation has been run.

## Commands (Windows)

With `CARGO_TARGET_DIR=C:/kelvin-build/target-<stream>`, `TMP` and `TEMP` set for the stream:

```sh
cargo test -p kelvin-api --lib tests::extensions
cargo test -p kelvin-api
cargo check --workspace --all-targets
cargo xtask comments
cargo xtask dead-pub
cargo xtask test-bar
cargo xtask file-size
cargo xtask dup-fn
cargo xtask swallow
```

## Limits

- Until wiring step 1 or 2 lands, `KelvinCheckedSave` answers `AS_UNIMPLEMENTED`, and `cargo xtask dead-pub` may report `set_save_gate`.
- The request takes no `accept` or `expected_rules`, so a changed design rule always holds. `do` or `SaveDocument` remain the ways to save it.
- The reasons are the text of the `do` refusal, which suggests `do {…}` calls that an IPC client cannot make.
- The gate runs DRC and ERC before the reply. A client that times out first (kipy's default is short) has not cancelled the save and must treat the outcome as unknown. The app host also has its own 30 s busy reply.
- Board documents only. A schematic-only server answers `AS_UNHANDLED`.
