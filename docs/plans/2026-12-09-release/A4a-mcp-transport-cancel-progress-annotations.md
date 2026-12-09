# A4a A client's cancel reaches the running command; progress; tool annotations

| | |
| --- | --- |
| Track | Agents |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group A-2 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5: it adds a shared control object to the engine and edits the MCP loop that S3f restructures. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group A-2 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: orchestrator |
| Size | M, about 600 changed lines (about 300 code, 300 tests) |
| Depends on | R0b (`Job` with `discard`, `phase`, `progress`, `with_limit`), S3f (the two-thread `mcp::serve`), S2b (UTF-8 and batch handling in the same loop) |
| Blocks | A4b, A5 |
| Owns | `crates/cli/src/mcp.rs` (progress ticker, cancel mapping, `tools/list` fields), `crates/cli/src/session.rs` (`Recover` impl of `Session`; the `Tool` lists), `crates/cli/src/surface.rs` (hints per tool), `crates/engine/src/core/engine.rs` (the `run_job` slot), `crates/engine/src/core/pcb_route_auto.rs:486` (one line), `docs/ax/mcp.md` (new) |
| Shares | `crates/cli/src/mcp.rs` with S3f and S2b (they land first; rebase on them), `crates/engine/src/core/job.rs` with R0b (R0b first), `crates/cli/src/session.rs` with A2a (A2a first) |

## Outcome

- A client's `notifications/cancelled` for a running local call stops a command that watches its `Job` (the router once R0b lands; zone fill and DRC when their owners add the check) and leaves the design as it was before the call.
- A call that carries a `progressToken` gets `notifications/progress` about every 2 s with the phase and the counts.
- `tools/list` carries `title` and truthful `annotations` for every tool.
- A cancelled call that had already changed the design says so in the next reply instead of staying silent.

## Findings covered

| Id | Sev | One line | Anchor in the live tree |
| --- | --- | --- | --- |
| H2/H3 (research, `ax-research.md`) | S1 | No progress and no cancel for local calls: `initialize` declares only `{"tools":{}}`; nothing reads `notifications/cancelled` for a running call; no command can be stopped from MCP | `crates/cli/src/mcp.rs:66` capabilities, `:38` `serve`, `:56` `handle` |
| ROUTE-06 (MCP half) | S2 | The agent path runs the router with a `Job` that nothing can cancel | `crates/engine/src/core/pcb_route_auto.rs:486` `&Job::default()` (R0b owns the engine half: `max_seconds`, `Job::with_limit`) |
| RES-06 | S2 | `tools/list` entries have only `name`, `description`, `inputSchema`: no annotations | `crates/cli/src/mcp.rs:75-80` |

## How the code works today

`mcp::serve` (`mcp.rs:38`) is one loop over input lines. S3f turns it into a reader thread plus a main thread that services `ping` and `notifications/cancelled` while a worker runs the tool (`std::thread::scope`); S2b makes the reader byte-based. This package starts from that shape; do not restructure it again. Read S3f step 3 and S2b step 4 first.

`Tool<S> { name, description, input_schema, call: fn(&mut S, &str, Value) -> Result<ToolOutput, String> }` (`mcp.rs`). `Recover` is the trait `serve` needs of its state (`recover()` after a panic).

`Job` today (`crates/engine/src/core/job.rs`, 33 lines): three atomics, `cancel()`, `cancelled()`, `begin(total)`, `step()`, `progress()`. After R0b: `Stop {Run, Finish, Discard}`, `discard()`, `Phase`, `set_phase`, `begin_phase`, `label()`, `with_limit(Duration)`. This package uses `cancel`, `discard`, `label`, `progress`, `stop`.

The agent path of the router passes `&Job::default()` (`pcb_route_auto.rs:486`). R0b step 7 makes `autoroute` build `Job::with_limit(max_seconds)` and `AutorouteInput::run` take the job from the caller; the agent path (`Engine::apply` through `kelvin.apply` or `do {plan}`) has no caller that can hold a job, which is what this package supplies.

MCP 2025-06-18, utility "Progress": the request carries `params._meta.progressToken`; the server sends `notifications/progress {progressToken, progress, total?, message?}`, and `progress` must increase with each notification. Utility "Cancellation": `notifications/cancelled {requestId, reason?}`; the receiver SHOULD stop and SHOULD NOT answer the cancelled request. Claude Code shows progress to the person, not to the model (the model sees only the tool result): `ax-research.md`. So progress here helps people and logs, and A4b is what helps the agent.

## Work, in order

1. **A job slot in the engine** (`engine.rs`, about 25 lines). `Engine` gets `run_job: Arc<Job>` (default: a new `Job`), `set_run_job(&mut self, Arc<Job>)`, `run_job(&self) -> Arc<Job>`; the command context reaches it (`Commit::run_job()`; read how `pcb_route_auto.rs` gets its engine view and use the same path). In `pcb_route_auto.rs:486`, after R0b: when the call has `max_seconds > 0`, call `job.set_limit(Duration)` on the engine's job (add `set_limit(&self, Duration)` to `Job` if R0b made `with_limit` constructor-only: a mutex write; say so in the commit), then run with `&*job`. No other command changes in this package: each command that wants cancel reads `commit.run_job().cancelled()`, added by its owner (zone fill, DRC). The app and the CLI keep their own jobs and never call `set_run_job`.
2. **Cancel from MCP.** `Recover` gets `fn begin_call(&mut self) -> Arc<Job>`: `Session` creates a fresh `Job`, calls `engine.set_run_job(job.clone())` and returns it; the attached `Remote`, the legacy impls and the test sessions return `Arc::new(Job::default())`. In `serve`'s main thread call `begin_call` before it starts the worker for a `tools/call`, and keep the `Arc<Job>` beside the request id. On `notifications/cancelled` whose `requestId` matches the in-flight call: `job.discard()` (not `cancel()`: a client that cancels does not want half a run; `discard` returns at once and keeps nothing of the step, R0b step 1) and set S3f's cancel flag (which also makes the attached `Remote` send its cancel line). When the worker returns for a cancelled call, send no reply (specification).
   - Late change. A command that never reads the job finishes, and its change stays in the design. Record `engine.revision()` when the call starts. When a cancelled call returns and the revision differs, store `Session.late_note = "call <n> was cancelled after it had changed the design; the change is still there. do {undo: \"undo\"} takes it back"` and put that line first in the next `do` or `open` reply (once). The server never undoes by itself: an attached user may have edited in between.
   - Trap: S3f refuses a second request during a call with -32000; leave that (A4b changes it for job polling).
3. **Progress.** In the main thread's wait loop use `recv_timeout(2 s)` while a call with a `progressToken` runs; at each timeout write `notifications/progress {progressToken, progress: <elapsed milliseconds>, message}` where `message` is `"<job.label()> <done> of <total>"` when `total > 0`, else `job.label()`, plus ` (<elapsed> s)`. `progress` is elapsed milliseconds because the specification requires it to increase and the engine's counts do not always (a phase change resets `done`); `total` is omitted. No notification for a call without a token, none after the reply, none for a call that ends before the first tick. Servers declare no capability for progress; add nothing to `initialize`.
4. **Annotations and titles.** `Tool<S>` gets `title: &'static str` and `hints: Hints { read_only, destructive, idempotent, open_world }`. `tools/list` writes `title` and `annotations {title, readOnlyHint, destructiveHint, idempotentHint, openWorldHint}`. Values for the default surface:

   | Tool | readOnly | destructive | idempotent | openWorld | Reason |
   | --- | --- | --- | --- | --- | --- |
   | `open` | false | true | true | false | `discard: true` throws away unsaved work; the digest alone changes nothing |
   | `do` | false | false | false | false | edits the design; the save gate refuses writes that lose work (A2a step 6) |
   | `render` | false | false | true | false | with `save` it writes a PNG inside the project (A3d) |
   | `search` | true | false | true | false | reads the API reference |

   The legacy ten-tool surface and `--full-tools` use `Hints::unspecified()`, which omits the fields: nobody asked for their annotations. Annotations are hints that clients treat as untrusted (`ax-research.md`); nothing in Kelvin relies on them.
5. **Docs.** `docs/ax/mcp.md` (new, one page): what cancels today (the router once R0b is in; scripts between `kelvin.*` calls), what does not and finishes anyway (with the late note), the progress message format, the annotations table. State plainly that an agent cannot cancel, because it cannot send a notification: that is A4b's `do {job, stop: true}`.

## Proof

All in `crates/cli/src/mcp.rs` tests with the `serve` test helper of S3f. Each test is broken once and seen failing.

1. `a_cancel_for_a_running_call_discards_its_job_and_sends_no_reply` (guards the MCP contract). Test tool that loops until `job.cancelled()` then returns; send `tools/call`, then `notifications/cancelled`; assert no reply for the id, `job.stop() == Stop::Discard`, and a following `ping` is answered. Break it: call `job.cancel()` and the `Stop::Discard` assertion fails.
2. `a_cancelled_call_that_changed_the_design_is_named_in_the_next_reply` (pins the silent change). Test session whose tool changes a counter and ignores the job; cancel; the next `do` text starts with "call". Break it: skip the revision comparison.
3. `progress_notifications_increase_and_stop_with_the_reply` (guards the contract). A tool that waits for several ticks (the tick is a constant the test shortens); assert at least 2 notifications, strictly increasing `progress`, none without a token, none after the reply.
4. `tools_list_marks_only_search_read_only` (guards that no writing tool is ever marked read-only): the four default tools' annotations equal the table; the legacy surface carries none.
5. Engine, in the router tests of R0b (guards a contract): `an_agent_run_of_the_router_stops_when_the_engine_job_is_discarded`: a board with open connections; `engine.run_job().discard()` from another thread after 50 ms; `kelvin.apply('board.autoroute', {})` returns and the board text equals the one before. Break it: restore `&Job::default()` at `:486`; the test hangs or fails.
6. By hand with a real client (Claude Code, or the MCP inspector): start a long `board.autoroute`, send a cancel, see the design unchanged. I did not verify that Claude Code sends `notifications/cancelled` when the person presses Esc during a tool call; check with its MCP debug log before claiming it, and say what you saw.
7. Regression: `blaze test -p kelvin-cli`, `blaze test -p kelvin-engine route`, the A1b `smoke` plan.

## Out of scope

- The `mcp.rs` loop itself, ping, cancel of attached calls, reconnect: S3f (finding AX-10). UTF-8 and batches: S2b (AX-16).
- Cancel points inside the router's loops and `max_seconds`: R0b. Cancel points in zone fill and DRC: their owners; until then those calls run to the end and the late note applies.
- Job ids, polling, `wait`, `stop`, partial results, recovery: A4b.
- MCP "tasks" (SEP-1686, experimental): see A4b.

## Owner decisions

1. A `read` tool: `read {code}`, the same sandbox as `do`, unable to change the design, annotated read-only, so a client can approve it once. Cost: one more tool (about 250 bytes in `tools/list`) and a clause in the instructions. Benefit: fewer permission prompts for reads, if a client uses `readOnlyHint`; I did not verify that Claude Code, Codex or Cursor do (the benchmark runs with `bypassPermissions`, which hides the prompt cost). Recommendation: no, until a client is shown to use the hint. Without an answer: no.

## Dropped

None.
