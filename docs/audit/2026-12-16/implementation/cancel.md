# Attached stop, drop and cancel (item 3 of drop.md)

**State: written, not built and not tested.** No cargo, xtask, `kelvin` or app process ran, and no test has been seen to fail.

## Transport

An attached session sends the app one request line and reads one reply line. The only other message is `{"cancel": true}`. It has no reply, it asks the app to withdraw the call, and it cannot say "keep the checked copper" or "drop it". Nothing ties a request to an engine `Job` that the client can reach. So the transport cannot guarantee a stop or a drop, and no message or app handler was added. `crates/app` is unchanged.

## Behaviour

| Attached request | Before | After |
| --- | --- | --- |
| `do {job, stop: true}`, with or without `drop_copper` or `discard` | set a flag on a local job, sent nothing, later said `stopped` or `by: discarded` | refused: nothing was stopped or dropped, use "Stop the agent" in the app |
| Running and busy replies | offered `stop: true` | point to "Stop the agent" (Ctrl+period, Cmd+period on a Mac) |
| Kept job after a client cancel | `by: discarded`, `draft: none` | `by: client cancel`, what the app kept is not known |
| A client cancel between two requests of one `do` | the later requests, a save included, were still sent | no further request is written for that call |

Standalone sessions behave as before.

The transport moved from `session.rs` to `crates/cli/src/session/remote.rs`, which also brings `session.rs` below 1,000 lines. `mcp.rs` gains `Recover::stops_jobs` and one constructor call. `jobs.rs` holds the refusal and the wording.

## Tests to run

`kelvin-cli`, binary `kelvin`. New:

- `session::remote::tests::after_a_cancel_the_same_call_sends_the_app_nothing_more`
- `jobs::tests::a_stop_in_an_attached_session_sends_the_app_nothing_and_claims_nothing`
- `jobs::tests::an_attached_stop_is_refused_and_never_reported_as_done`
- `jobs::tests::a_cancelled_attached_call_is_never_reported_as_discarded`

Regression filters: `session::`, `jobs::`, `mcp::`, `surface::`. Then `cargo xtask comments`, `dead-pub`, `file-size`, `dup-fn`, `swallow` and `test-bar`.

## Mutations to try

| One break | Test that should fail |
| --- | --- |
| `Remote::stops_jobs` returns `true` | a stop in an attached session |
| `mcp.rs` builds `Jobs::default()` | a stop in an attached session |
| `take_call` drops the `self.in_app` refusal | an attached stop is refused |
| `status` always offers `stop: true` | an attached stop is refused |
| `left_by` drops the `in_app` branch | a cancelled attached call |
| `attempt` drops the `cancelled` check | after a cancel |
| the canceller no longer sets `cancelled` | after a cancel |
| `Remote::begin_call` no longer clears `cancelled` | after a cancel |

## Limits

These come from reading the source.

- A request written before the cancel may still apply in the app. The cancel line only asks the app to withdraw it.
- A cancel that arrives after a call became a job is ignored, as before. The rest of that `do` is still sent.
- "Stop the agent" turns the newest attached agent away and withdraws its waiting proposal. Nothing here proves that it interrupts a router in the middle of a step, so no reply promises that.
- `limit` bounds only the local job. The app never receives it.
- The `do` schema still lists `stop` for attached sessions. The `drop_copper` refusal in `do_tool/parse.rs` and the "Long runs" recipe in `ax/shell.rs` still suggest `stop: true`.
