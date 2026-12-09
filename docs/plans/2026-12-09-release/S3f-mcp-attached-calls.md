# S3f Attached MCP calls: cancel, ping and one reconnect

| | |
| --- | --- |
| Track | Safety of the user's work |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group S-2 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5: a protocol change across two crates (MCP server on stdio, the app's TCP side) with a proposal that must be withdrawn exactly once. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group S-2 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: orchestrator |
| Size | M, about 500 changed lines (mcp.rs 120, session.rs 120, wire.rs 120, app proposal glue 40, tests 100) |
| Depends on | none |
| Blocks | none |
| Owns | `crates/cli/src/mcp.rs`, `crates/cli/src/session.rs` (`Remote`, `forward`, `attach` only), `crates/app/src/shell/attach/wire.rs`, `crates/app/src/shell/attach/wire/*`, the proposal-withdraw glue in `crates/app/src/shell/agent*.rs` that `wire.rs` calls |
| Shares | `crates/cli/src/session.rs` with the agent-surface package that owns AX-01 (`Session::new`, `opened`): different functions; whoever lands second rebases. |

## Outcome

- While the user decides on a proposal, the attached MCP server still answers `ping` and still reads `notifications/cancelled`.
- When the client cancels a `do` that is waiting for the user, the proposal is withdrawn from the user's screen, the design is as it was, and the next call is answered.
- A retried call is not queued behind the abandoned one and never proposes the same change twice.
- After the app restarts, the next call reconnects once; if the app is not there, the error says what to do and does not tell an agent to "restart this MCP server" when it could not.

## Findings covered

| Id | Sev | One line | Anchor in the live tree |
| --- | --- | --- | --- |
| AX-10 | S2 | Attached calls block the whole MCP server while the user decides; no cancel, no timeout, no reconnect | `crates/cli/src/session.rs:201` `forward` (blocking `read_line`), `crates/cli/src/mcp.rs:38` `serve` (one thread over `input.lines()`; no `notifications/cancelled`), `crates/app/src/shell/attach/wire.rs:219` `serve` (`answer.recv()` at `:243` while the stream is not read) |

## How the code works today

`kelvin attach` (`session.rs:attach`, `:131`) connects a `TcpStream` to the app, writes a hello line with name, run and token, then runs `mcp::serve(&mut remote, ...)`. `mcp::serve` (`mcp.rs:38`) reads stdin line by line, calls `handle` and writes the response before reading the next line. `handle` ignores any message without an `id` (`let id = request.get("id").cloned()?;`, `mcp.rs:59`), so `notifications/cancelled` is dropped on the floor, and `ping` is answered only between calls. A tool call is `forward(remote, tool, args)` (`session.rs:201`): write one JSON line, `read_line` the reply. On any I/O error the text is "the app did not answer ...; check that Kelvin runs, then restart this MCP server", and the next call fails the same way because `Remote` holds the dead stream.

In the app, `wire.rs:serve` (`:219`) handles one session per stream: after the handshake it loops `read_line` then `send(Event::Call{session, tool, args, reply})`, waker, `answer.recv()`, write the response. The call returns when the user accepts or rejects the proposal (`agents.pending`, keyed by `session`), so the loop does not read the stream during the wait. A second call from the client is written to the socket and waits unread; when the first finishes the second runs, which is how a retried `do` proposes twice. `plugins_opened` (`app/.../plugins/mod.rs`) shows the existing way to drop a pending proposal: take `agents.pending`, `reply.send(Err("..."))`, clear `doc.agent.proposal`.

## Work, in order

1. **Wire protocol.** Keep the line format and add one client message: `{"cancel": true}` (no id; one call is in flight per stream, so it names that call). The app answers a cancelled call with the usual `{"error": "cancelled"}` line, so the call/response pairing never breaks. Bump the version field of the hello if there is one (read `greeting()` in `wire.rs`); the app must still accept an old client (it never sends cancel).

2. **App side: read while waiting.** In `wire.rs:serve`, replace `answer.recv()` by a loop: `answer.recv_timeout(100 ms)`; on timeout poll the stream for a line without blocking (`set_read_timeout(Some(20 ms))` on the reader's stream; remember that `BufReader` may already hold a partial line, so keep `read_line` into a persistent `String` buffer across polls). A line `{"cancel":true}` sends `Event::Cancel { session }` to the UI and the loop keeps waiting for the reply (the UI answers it with the error). Any other line during a wait is a protocol breach: answer it at once with `{"error": "a call is already waiting; cancel it first"}` and do not queue it. This ends the double proposal. On the UI side, handle `Event::Cancel` with the existing withdraw path: if `agents.pending` has that `session`, take it, send `Err("cancelled by the client")` through its `reply`, clear `doc.agent.proposal`, and toast "The agent withdrew its proposal."; if nothing is pending (the call is still running or already done) set a `cancel` flag on the running call so its result is dropped, and let it finish (the app cannot abort an engine call). Trap: the proposal may be accepted at the same moment; decide on the UI thread in one place, first event wins, and the loser's message is ignored. Unchanged: how a proposal is shown and accepted.

3. **MCP side: two threads.** In `mcp.rs:serve` spawn a reader thread that sends each stdin line over an `mpsc` channel. The main loop receives lines; while a tool call is in flight it must keep receiving. Restructure as: main thread `recv()` a message; for a `tools/call`, run the tool on a worker thread (`std::thread::scope`) and keep servicing the channel on the main thread: a `ping` request is answered at once; `notifications/cancelled` whose `requestId` equals the in-flight id sets a cancel flag that the `Remote` forwards (`remote.cancel()` writes the cancel line from the main thread through a cloned `TcpStream`, which is why `Remote` already holds `writer: TcpStream`; give `forward` a second handle for this); any other request while a call is in flight is answered with a JSON-RPC error (-32000, "a call is in progress") rather than queued, because MCP clients send one at a time and a retry means the first was abandoned. When the worker returns, if the call was cancelled send no response (MCP: a cancelled request needs none); otherwise write the response. The local, non-attached server (`session.rs:serve`) uses the same `mcp::serve`; its tools are quick and synchronous, so the worker thread changes nothing for them: keep the `Recover` panic handling (`Recover::recover`) working inside the worker. Trap: stdout is written from the main thread only.

4. **Reconnect once.** `Remote` keeps `port` and `hello` (the greeting line) so it can reconnect. In `forward`, on a write or read error (not on an application `error` reply) reconnect once: `TcpStream::connect`, resend the hello, then resend the call only if the error happened while writing the request (nothing reached the app) or if the tool is read-only; for a call that may have been received (error while reading the reply) do not resend, return "the app closed the connection while the call ran; the change may or may not have been proposed: call `open` or ask for the state before retrying". Reason: a blind resend after a lost reply could propose the same change twice. If the reconnect fails: "Kelvin is not running on port N; start it and call again" (no instruction to restart the MCP server, because the next call retries the connection).

5. Update the tool descriptions that mention waiting (`session.rs:100`, `attached_note`) with one sentence: "Cancelling the call withdraws the proposal."

## Proof

Commands: `blaze test -p kelvin-cli attach`, `blaze test -p kelvin-app attach`. Existing patterns: `crates/app/src/shell/attach/do_tests.rs` and `wire/tests.rs`. Each new test is broken once to see it fail.

| Finding | Reproduction before, after |
| --- | --- |
| AX-10, cancel | `cancelling_a_waiting_do_withdraws_the_proposal` in `attach/do_tests.rs` (pins the bug): attach a client, send a changing `do`, wait until `agents.pending` is `Some`, send `{"cancel":true}`; assert `agents.pending` is `None`, the design is unchanged, the client reads `{"error":"cancelled by the client"}`, and the next `do` is answered. Before: the pending proposal stays until the user answers. |
| AX-10, ping | `ping_is_answered_while_a_call_waits` in `crates/cli/src/mcp.rs` tests: a fake tool that blocks on a channel; send `tools/call`, then `ping`; the ping response arrives first. Before: it arrives after the call. |
| AX-10, retry | `a_second_call_during_a_wait_is_refused_not_queued`: send two `do` lines on one stream; the second gets the "already waiting" error at once, only one proposal exists. Before: two proposals one after the other. |
| AX-10, reconnect | `the_next_call_reconnects_after_an_app_restart`: stop the fake app side and start it again on the same port; the first call after that fails or succeeds per step 4 and the second works. |

## Out of scope

- AX-01 and the rest of the agent-surface findings.
- The in-app plugin panel's own Cancel: S3d.

## Owner decisions

None.

## Dropped

None. Not verified: whether Claude Code or other clients actually send `notifications/cancelled` for a stalled `tools/call`; the MCP specification defines it, and the protocol versions in `PROTOCOL_VERSIONS` (`mcp.rs`) should be read to see that they include it.
