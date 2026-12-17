# MCP pipelining (audit S-01)

State: written, **not compiled and not run**. `rustfmt` parses the three files and reports no difference in the new hunks. The "after" result and every mutation check below are still to be done.

## Before

Offline, isolated `HOME` and config folders, a copy of `first-checked` (SHA-256 `f05cb5ad1419f66ffa9574c2a0a5af603943d19025ef984c2b43f87792add07a`), all requests written at once to `kelvin mcp <board>`:

| Case | Result |
| --- | --- |
| two `search` | second: `-32000: a call is in progress` |
| two `do` title edits with `save` | second: `-32000`; the file holds `ALPHA` |
| four `search` | second, third and fourth: `-32000` |

Fixture: `$HOME/kelvin-build/tmp-tokens16/pipeline/probe.py`, log `before.log` beside it. Rerun with the new binary:

```sh
W=$HOME/kelvin-build/tmp-tokens16/pipeline
python3 -I $W/probe.py <kelvin> $W
```

Expected after: no `-32000`, ids in order, `edit-then-edit` ends with `['BETA']`.

## Design

`crates/cli/src/mcp/queue.rs` holds the requests that arrive during a call. `mcp.rs` still runs one call at a time on the one `&mut` session, so two writes cannot overlap.

| Input during a call | Result |
| --- | --- |
| `ping`, `tools/list` | answered at once (neither reads the session) |
| `search`, `do`, any other request, a batch | waits; runs in arrival order |
| cancel of a waiting request | removed; never runs, no reply |
| cancel of the running call, tool not read-only | waiting writes are answered "not run"; waiting `search` calls and job controls stay |
| cancel of the running call, read-only tool | nothing else changes |
| request 17 while 16 wait | `-32000`, and every later request until the server is idle |
| the running `do` becomes a job | each waiting request is answered as if it had just arrived: job controls work, other calls get "busy with job" and do not run |
| output write fails | `serve` returns; no further waiting call runs |
| stdin closes | waiting calls still run, so piped scripts finish |

Before each waiting call starts, the server first reads what has already arrived, so a cancel that is already there wins.

Nothing is run twice or sent again by the server. A refused request has to come from the client again. Permission checks are inside the tools and are unchanged.

A batch that arrived during a call used to be dropped without a reply. It now waits and is answered. During a job it is answered element by element.

## Limits

- A failed write does not stop the writes waiting behind it. Example: `do` edit fails, the waiting `do {save: true}` still saves the earlier state. Clients must not pipeline steps that depend on each other.
- The refusal after a cancel covers only requests read before the cancel. Requests read after it run.
- `do` with a read-only script counts as a write, because the tool hint is per tool.
- `wait` and `limit` start when the call starts, not when the request arrives. A client timeout includes the queue time. A waiting call sends no progress.
- `search` does not run beside another call. It needs the session.
- A batch runs through `handle`, which calls no `begin_call`, has no progress, cannot become a job and ignores cancel. This is old behaviour, but queued batches now reach it: after a cancelled call, a batch may see that call's cancelled job. MCP 2025-06-18 has no batches.
- The input channel between the reader thread and the server is unbounded, as before. The bound is on waiting requests (16, each line at most 4 MiB).

## Tests

Unit tests in `mcp/queue.rs` use a pipe and a `ping` as a barrier, so the server has read the input before the test releases the running call.

| Test | Mutation that must make it fail |
| --- | --- |
| `calls_that_arrive_during_a_call_wait_and_run_in_arrival_order` | in `admit`, answer `-32000` instead of `push_back` |
| `a_waiting_call_that_is_cancelled_never_runs` | delete the `retain` line |
| `a_cancel_received_between_two_calls_stops_the_waiting_one` | delete the `if !queue.is_empty()` read-ahead block in `run` |
| `a_cancel_of_a_running_write_refuses_the_writes_that_waited_behind_it` | replace the `refuse_writes` branch with `Vec::new()` |
| `a_full_queue_refuses_every_later_request_until_the_server_is_idle` | delete `self.full = true`; separately, delete `queue.reopen()` |
| `a_call_that_becomes_a_job_answers_the_waiting_calls_without_running_them` | delete the `for message in queue.take()` loop |
| `a_client_that_stopped_reading_gets_no_further_waiting_write_run` | ignore the error of the final `write_line` of a call |
| `tests/mcp.rs::requests_written_together_all_run_in_the_order_sent` | the pinned binary above is the failing side |

Two tests rest on a short sleep: the read-ahead test (100 ms for the reader thread) and the full-queue test (50 ms for the server to go idle).

The older tests in `mcp.rs`, `jobs.rs` and `catalog.rs` cover progress, ping, cancel of the running call, the late note, batches and job control. I read them against the change and expect them to pass.

## To verify

```sh
cargo test -p kelvin-cli --bin kelvin mcp::
cargo test -p kelvin-cli --bin kelvin jobs::
cargo test -p kelvin-cli --test mcp
```
