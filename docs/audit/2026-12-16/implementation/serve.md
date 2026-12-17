# `api serve` ready line and idle exit (K-CLI-11, K-IPC-03)

Status: written, not compiled or run. The task allowed no builds. `rustfmt` parses the edited Rust files, which checks syntax only.

## What changed

The command lives in `crates/ax/src/cli/api.rs`, which the audit cites, not in `crates/cli`. The server shutdown is in `crates/api/src/nng.rs`. IPC dispatch is untouched.

| Area | Change |
| --- | --- |
| Help | The usage text says that the server runs until it is killed, lists the three stdout lines and documents `--exit-after-idle`. `crates/cli/src/help.rs` already answers `api serve --help` from it. |
| Readiness | After a successful bind, stdout gets `KICAD_API_SOCKET=`, `KICAD_API_TOKEN=` and then `KELVIN_API_READY=1`, in one write. The first two lines and their order are unchanged. |
| Idle exit | `--exit-after-idle SECONDS`, 1 to 86400, off by default. |
| Failures | Argument errors name the bad argument before the usage. Open, socket and bind errors start with `kelvin api serve:`. A bind error on a taken socket suggests `--socket` or deleting an unused file. Exit codes are unchanged. |
| Shutdown | `run` checks for a stop before it reports an accept error, so the dial that wakes it cannot turn a stop into a failure on Windows. |

Idle means that no request is being read or answered and that none ended and no client connected within the limit. An open connection that sends nothing does not hold the server. When the limit passes, the server refuses further requests under the same lock that made the decision, so no request is half-run at exit. It removes its socket, releases the project locks and exits 0. stderr says that it stopped, and says `discarded changes that no client saved` when the engine holds unsaved document or settings changes.

The two readers of this output, `crates/api/python/pcbnew/_session.py` and `xtask/src/kipy.rs`, read two lines and keep the pipe open, so the third line does not affect them.

## Tests

| Test | File |
| --- | --- |
| `an_idle_server_stops_and_removes_its_socket_although_a_client_stays_connected` | `crates/api/src/nng.rs` |
| `requests_closer_together_than_the_idle_limit_keep_the_server_up` | `crates/api/src/nng.rs` |
| `a_request_longer_than_the_idle_limit_is_answered_before_the_server_stops` | `crates/api/src/nng.rs` |
| `contract_api_serve_says_ready_once_it_accepts_and_exits_cleanly_when_idle` | `crates/cli/tests/api_serve.rs` |
| `contract_api_serve_on_a_taken_socket_names_it_and_never_says_ready` | `crates/cli/tests/api_serve.rs` |
| `contract_api_serve_refuses_an_idle_time_outside_its_bounds_and_opens_nothing` | `crates/cli/tests/api_serve.rs` |

## Proof owed on the PC

Run `cargo test -p kelvin-api nng`, `cargo test -p kelvin-cli --test api_serve --test help`, `cargo check --workspace --all-targets` and `cargo xtask kipy`. Then make each change below, see the named test fail, and restore it.

| Mutation | Test that must fail |
| --- | --- |
| delete the `if state.closing` block in `Activity::begin` | `an_idle_server_stops_...` |
| delete `state.since = Instant::now();` in `Answering::drop` | `requests_closer_together_...` |
| delete the `if state.answering > 0` block in `close_if_idle` | `a_request_longer_than_...` |
| drop `KELVIN_API_READY=1\n` from the ready text | `contract_api_serve_says_ready_...` |
| make `bind_hint` return `""` | `contract_api_serve_on_a_taken_socket_...` |
| widen the accepted range to `0..=MAX_IDLE_SECONDS` | `contract_api_serve_refuses_an_idle_time_...` |

## Limits

- A client that connects and never reads its reply keeps the request in progress, so the idle exit does not fire. Writes have no timeout.
- Changes in an open commit (`BeginCommit` without `EndCommit`) are dropped at exit without the unsaved warning.
- If something else deletes the Unix socket file, the dial that wakes the server fails and the process stays up.
- A killed server still leaves its socket file behind. An explicit `--socket` path is never deleted before bind.
- The `discarded changes` line has no test.
- The tests use real timers of 600 to 900 ms and can fail on a heavily loaded machine.
- The usage text changed, so `xtask/checks/agent-text-hash.txt` may need a refresh.
