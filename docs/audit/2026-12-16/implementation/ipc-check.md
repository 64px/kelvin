# K-IPC-06 proof case 3: checked save with the real gate

Status: `crates/ax/tests/ipc_checked.rs` is written on the Mac, **not compiled and not run**. `rustfmt` parses it. No mutation has been run, so neither test has been seen to fail. It reports no result until the parent runs it on the PC.

It implements wiring item 3 of `ipc-save.md`. The test installs `kelvin_ax::cli::gate::holds` on an `ApiServer` and sends encoded IPC requests through `ApiServer::handle`, on a scratch copy of `pic_programmer`.

## What each test proves

| Test | Steps | Passes when |
| --- | --- | --- |
| `the_real_gate_holds_a_checked_save_of_a_short_…` | adds an F.Cu track from R1 pad 1 (`/VPP_ON`, 87.63, 118.11) to R1 pad 2 (`Net-(D2-A)`, 97.79, 118.11) with `board.add_track`; sends `KelvinCheckedSave`, then `SaveDocument` | the checked save answers `AS_BAD_REQUEST` with `nothing was written:`, `new_error` and `shorting_items`; every file that was in the project folder keeps its bytes; the track stays in the engine; `SaveDocument` answers `AS_OK`, changes the board file, and the reopened board has one more track |
| `the_real_gate_lets_a_checked_save_write_an_edit_that_adds_no_error` | sets the grid origin over IPC; sends `KelvinCheckedSave` | `AS_OK`, and the board file holds `(grid_origin 1.234567 -7.654321)` |

The second test is the control: without it, a gate that holds everything (for example, a check that cannot run on this machine) would pass the first.

## Run (Windows)

With `CARGO_TARGET_DIR`, `TMP` and `TEMP` set for the stream and `KICAD_CLI=D:/KiCad/bin/kicad-cli.exe`:

```sh
cargo test -p kelvin-ax --test ipc_checked
```

## Mutations to run before the commit

Make one change at a time, see the named failure, then restore the line.

| Mutation | Must fail |
| --- | --- |
| `crates/api/src/pcb/checked_save.rs`: delete the `gate(engine).map_err(…)?;` line | the held test: status is `AS_OK` |
| `crates/ax/src/cli/gate.rs`: the body of `holds` becomes `Ok(())` | the held test: status is `AS_OK` |
| `crates/ax/src/cli/gate.rs`: the body of `holds` becomes `Err("held".to_owned())` | the control test: status is `AS_BAD_REQUEST` |

## Limits

- The test installs the gate itself. It does not prove that `kelvin api serve` (`crates/ax/src/cli/api.rs`) or the app (`crates/app/src/shell/api_host.rs`) installs it. Both call sites are in the shared tree; deleting either leaves this test green. It also uses `ApiServer::new`, not the app's `for_session` with `handle_with`.
- It calls `handle` directly, so the socket, the client timeout and the app's 30 s busy reply are not covered.
- The reasons are matched as text inside the reply bytes, because `kelvin-ax` has no `prost` dependency to decode `error_message`. The status code is decoded.
- That the added track yields `shorting_items` comes from the board geometry and the project's severity (`error`), and has not been observed. If the gate holds with a different rule name, check the reply that the assert prints.
- One board, one kind of hold (`new_error`). Changed rules, capped rules and files that no check covers are not exercised over IPC.
- A failed run leaves its scratch folder `kelvin-ipc-checked-*` in `TMP`.
