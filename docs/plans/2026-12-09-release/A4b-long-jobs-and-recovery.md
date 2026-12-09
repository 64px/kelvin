# A4b Long jobs an agent can see, wait for, stop and resume; a session that does not die with its work

| | |
| --- | --- |
| Track | Agents |
| Executor | **Sonnet 5.5**: the lead of group A-2 builds this package itself, before it starts its Ember lanes (staffing ruling of 2026-12-09: this is one of the packages that stay with Sonnet). Sonnet 5.5: it changes the call protocol of `do`, a shared job table, and moves autosave code between crates |
| Reviewer | the orchestrator. Before the ruling: orchestrator |
| Size | L, about 1,300 changed lines (about 750 code, 550 tests); step 6 (recovery) is separable and can land as its own commit later |
| Depends on | A4a, R0b, S3f, A2a (the reply and `saved` structure), S1b (recovery on open, same `autosave.rs`) for step 6 |
| Blocks | A5 |
| Owns | `crates/cli/src/mcp.rs` (job polling paths), `crates/cli/src/session.rs` (`Session.jobs`, recovery hooks), `crates/ax/src/do_tool.rs` (`limit`, `wait`, `job`, `stop` arguments, reply fields), `crates/cli/src/surface.rs` (`do_schema`), `crates/plugins/src/clock.rs` (`Limits.wall` from the call), `crates/engine/src/vcs/autosave_write.rs` (new, step 6), `crates/app/src/autosave.rs` (step 6: call the moved functions, delete the originals), `docs/ax/long-jobs.md` (new) |
| Shares | `do_tool.rs` with A2a, A2b, A3f (all earlier); `autosave.rs` with S1b and S1e (they land first) |

## Outcome

- An agent that starts a long run learns within `wait` seconds (default 45) what the run is doing, how far it is, and how to go on: `job: j3`, phase, done of total, elapsed. It can poll, wait longer, or stop it, with the same tool it already uses.
- A run that hits its time limit stops cleanly and says what was kept and what is left, with the call that continues it.
- A reply that the client never received (client timeout, dropped connection) is not lost while the server lives: `do {job: "j3"}` returns it.
- An MCP session that dies, or whose client closes the pipe, no longer drops the unsaved work: a recovery copy exists and the next session offers it.

## Findings covered

| Id | Sev | One line | Anchor in the live tree |
| --- | --- | --- | --- |
| H2/H3 (research), agent half | S1 | A long call is blind to the model: no phase, no count, no way to stop, no way to continue; progress notifications reach people, not the model | `crates/cli/src/mcp.rs:38` `serve`, `crates/ax/src/do_tool.rs:285` `run` |
| ROUTE-06 (agent half) | S2 | An agent's autoroute has no time limit and no stop; the sandbox's own wall limit (120 s) is read only between `kelvin.*` calls, so one `apply` runs to its end | `crates/plugins/src/clock.rs:21,71` (`Limits.wall`, `over`), `crates/engine/src/core/pcb_route_auto.rs:486` |
| Brief item: job ids, time limits, partial results, resumption | | not an audit finding; the brief asks for them | see steps |
| Brief item: recovery | | an MCP session has no autosave: the app writes recovery copies, `kelvin mcp` never does | `crates/app/src/autosave.rs:252-310` (`snapshot`, `write`) is the only writer; `grep -rn "autosave\|LocalHistory\|recovery_offer" crates/cli crates/ax crates/plugins` finds nothing |

## How the code works today

**One engine, one thread.** The engine is owned by `Session` (`session.rs:16`, `Session { engine, views, docs, plugins, opened }`); a tool call is `fn(&mut Session, ...)` on the worker thread of S3f. While a call runs, nothing else can read the design. So a "background job" in the sense of MCP tasks (SEP-1686, experimental: a call returns a task handle at once and the client polls `tasks/get`) cannot let the agent read the design meanwhile; it can only let the agent stop waiting. This package gives exactly that and no more, and says so in the reply text ("the design is busy").

**What the client sees.** One call, one reply, blocking. A client with its own tool timeout gives up; Claude Code's default is long, other clients' are not verified (read their docs before quoting a number; I believe at least one client defaults to 60 s but did not confirm). After the client gives up the server still finishes and writes a reply that is thrown away.

**The sandbox clocks.** `Limits::agent()` is `Limits::default()`: script CPU 5 s, wall 120 s (`clock.rs:15-31`). `Clock::over` is read between `kelvin.*` calls (`clock.rs:71`, `must_stop` at `:90`). A single `kelvin.apply('board.autoroute', ..)` of 300 s completes, then the next `kelvin.*` call fails with the wall limit; `invoke.rs:203` gives built-in plugins 900 s. How the wall stop is worded in the reply: not verified.

**The router.** After R0b, a `Job` carries `stopped` (`time_limit` or a stop), the counts of `not_tried`, and a report with `failed[]` and `not_tried[]` per connection; stopping keeps what is routed after a check (`Finish`) or drops all (`Discard`). The router is the only command with partial results. `zone.fill` is one pass over all zones: a stop leaves zones as they were. A full DRC returns a report or nothing.

**The save and the files.** `save` goes through the guard (A2a). `Engine::modified()`, `project_modified()`, `drc_rules_modified()` say whether something is unsaved (`surface.rs:90` `has_unsaved`). The app writes recovery copies with `autosave.rs:snapshot` (`:252`, builds a `Snapshot` of changed boards and screens from the `Engine`) and `write` (`:281`, uses `HistoryManager`, `LocalHistory` and `write_board`, all in `kelvin_engine`); `LocalHistory::recovery_offer` (`vcs/recovery_offer.rs:176`) tells on the next open whether a newer copy exists, and `restore_commit_leaving` (`vcs/local_history.rs:395`) restores it. `crates/cli`, `crates/ax` and `crates/plugins` never call any of it, and `crates/cli` may not import `crates/app`.

## Work, in order

1. **The job table.** `Session` gets `jobs: Arc<Jobs>`; `Jobs` (new, `crates/cli/src/jobs.rs`, about 150 lines) is a `Mutex<Vec<Record>>` of the last 8 runs. `Record { id: String ("j1", "j2", ...), call: String (the first 80 characters of the call's code or plan), started: Instant, job: Arc<Job>, state: Running | Done | Stopped(Reason) | Cancelled, reply: Option<String> (at most 16 KB; longer is cut with "(cut; ask again with a narrower call)") }`. A record is created for every `do` call with `code` or `plan` and is kept (not dropped on completion) when the call ran longer than 3 s, did not end `Done`, or detached (step 2). The reply of a `do` carries `job: jN` only for such calls: a quick call's reply stays as it is today (the reply of a short call must not grow). The table is outside the engine, so the main thread of `serve` can answer polls while the worker holds the `Session`.
2. **`wait`, and the polling paths.** `do` gains `wait` (integer seconds, 1 to 300, default 45; schema in `surface.rs:38` `do_schema`, `TAKES` in `do_tool.rs:77`). In `serve`'s main thread, for a `tools/call` of `do`, wait for the worker up to `wait` seconds (the same `recv_timeout` loop as A4a's progress ticker). If it finishes: reply as today. If not: write the early reply and leave the worker running, with the record marked detached:
   ```
   job: j3
   state: running
   phase: Routing 5 of 12
   elapsed: 46 s
   design: busy until it ends; nothing else can be read or changed meanwhile
   next: do {job: "j3", wait: 120} waits; do {job: "j3", stop: true} stops it and keeps what is checked
   ```
   (TOON as every reply; `phase` from `job.label()` and `job.progress()`; for a script that is not inside a `Job`-aware command: `phase: script`, no counts.) While a detached run is going, the main thread answers, without the `Session`: `do {job: "jN", wait?, stop?}` (waits up to `wait` for the record to become final, or calls `job.cancel()` for `stop: true` (Finish: keep the checked part), then waits up to 10 s for the worker; `{job, stop: true, discard: true}` calls `job.discard()`), and every other `tools/call` with an `isError` text "the design is busy with job j3 (Routing 5 of 12); do {job: \"j3\", wait: 60} to wait, or {job: \"j3\", stop: true}". This replaces S3f's -32000 error for the case of a detached job (a call while a non-detached call is in flight stays as S3f has it). `ping`, `tools/list` and `notifications/*` are answered as now. A final record answers `do {job: "jN"}` with `state: done|stopped|cancelled` and the stored `reply` text verbatim, once the worker finished; asking again returns the same text until 8 newer runs push it out.
   - A client's `notifications/cancelled` for the request that went detached: A4a's rule applies to the request while it runs. After the early reply the request is complete, so a cancel of its id is ignored; stopping is `do {job, stop}`.
   - Trap: the worker finishing after the early reply must write nothing to the client; only the record. Keep one rule: the worker sends its reply through a channel, and the main thread decides whether to write it (still waiting) or file it (detached).
3. **Time limit.** `do` gains `limit` (integer seconds, 1 to 900, default 120). It sets `Limits.wall = limit` for the sandbox run (the `Clock` is built in `invoke.rs`/`codemode` for `do {code}`; read how `Limits::agent()` is reached from `do_tool` and pass the value through; the CPU limit of 5 s stays) and, through A4a's `engine.run_job()`, calls `job.set_limit(limit)` so that a `Job`-aware command stops at the same moment. Result: a run at its limit ends with `stopped: time_limit` from the router (R0b), and the script's next `kelvin.*` call ends the script. The reply says which: `stopped: time_limit after 120 s` and, for a script cut by the clock, what the clock said; make the reply name the limit and `limit:` (the argument that raises it). A `limit` above `wait` is normal: the call detaches at `wait`, the run goes on to `limit`.
4. **Partial results and resumption.** Define `left` in the reply of a call that ended `stopped` or `cancelled`:
   - Router: `left: 14 of 40 connections not tried` and `continue: do {code: "return kelvin.apply('board.autoroute', {nets: [\"GND\",\"VCC\"]})"}` built from R0b's `not_tried[]` (net names, at most 20, then "and N more nets"). R0b's report is the source; do not recompute.
   - `zone.fill` and a full DRC: `kept: nothing (zones as before)` / `kept: nothing`; `continue: run it again with a longer limit: do {code, limit: 600}`.
   - Anything else: `kept: what the script had done before it stopped (the design has those changes; do {undo: "undo"} takes them back)`.
   Put the strings in one function `stopped_text(&Job, &Output) -> Vec<String>` in `do_tool.rs` so that A3f's "what is left" lines and this one share one path (read A3f first and reuse its block if it already prints `left`).
5. **Not MCP tasks.** Do not implement `tasks/*`. Reason: SEP-1686 is experimental, clients that act on it are not verified, and its model (poll while the server stays usable) does not fit one engine owned by one thread. Revisit when a client is shown to support it; the job table of step 1 is the record such an implementation would read. Write this in `docs/ax/long-jobs.md`.
6. **Recovery of a session's unsaved work** (separable; land after S1b and S1e). Move `snapshot` and `write` of `crates/app/src/autosave.rs:252-310` and the types they use (`Snapshot`, `Content`, `Stored`) into `crates/engine/src/vcs/autosave_write.rs` as `pub fn snapshot(&Engine) -> Snapshot` and `pub fn write(Snapshot, &HistoryConfig, ...) -> bool`; the app calls them and its copies are deleted (the `dup-fn` gate fails on a copy). The move changes no bytes: show it with the existing app autosave tests unchanged and green. Then in `crates/cli/src/session.rs`:
   - after a `do` that changed the design (the revision moved), start a background write of the recovery copy at most once every 10 s (a thread; never on the call path), using `HistoryConfig` as the app's `Loaded` does (read `autosave.rs:52`, `:203-230` for how it reads settings; the engine owns `user_settings_dir`);
   - when the input closes (`serve` returns) with `has_unsaved`, write one last copy before exit (do not drop the design silently);
   - on `agent_open` (`session.rs:86`) and on the first `do {path}`, call `LocalHistory::recovery_offer()`; when it is `Some`, the reply gets `recovery: {autosaved: "<time>", files: [...]}` and `next: do {recover: true}`; `do` gains `recover: true` which calls `restore_commit_leaving` and replies with the files restored. Without `recover` nothing is restored and nothing is deleted. A `discard: true` open clears the offer as the app's "Keep current" does (`autosave.rs:428` `keep_current`).
   Trap: the project lock (S1a): an MCP session and the app may hold the same project; write the copy only when the lock check S1a adds passes, and read `docs/progress/` of S1a for its function names. Trap: the engine's `recovery_offer` is built for the app's "was there a crash" question (`written_by_an_unfinished_save`); run it against a project in which the MCP session itself wrote the last copy and saved afterwards, and assert it offers nothing.
7. **Docs.** `docs/ax/long-jobs.md` (new, one page): the protocol (`wait`, `limit`, `job`, `stop`), what is cancellable, the busy rule, recovery, the reason for no MCP tasks, "where Kelvin goes beyond the specification" in four lines: (a) the model gets the phase because Claude Code shows progress notifications to people only, so a poll result is the only way for the model to see them; (b) a lost reply is kept; (c) `stop` and `limit` are agent-callable because an agent cannot send `notifications/cancelled`; (d) a session's unsaved work survives its process.

## Proof

Each test is broken once and seen failing.

1. `a_call_that_outlasts_wait_returns_a_job_and_the_next_poll_gets_the_reply` (guards the call contract of `do`). Test tool that runs for 2 s with `wait: 1`: the first reply has `job` and `state: running`; `do {job, wait: 5}` returns `state: done` and the exact reply text of the call. Break it: drop the record on detach; the poll says unknown job.
2. `a_call_during_a_detached_job_is_told_the_design_is_busy_and_ping_still_answers` (guards the contract). Break it: let the call through; it would block or race.
3. `stop_on_a_job_ends_the_router_and_keeps_the_checked_part` (guards a contract; engine fixture of R0b): start `board.autoroute` with `wait: 1` on the corridor board; `do {job, stop: true}` returns `state: stopped`, `routed > 0`, a `left` line with a `continue` call; the board passes DRC for what was laid. Break it: `stop` calls `discard()`; `routed == 0` fails.
4. `a_limit_stops_a_script_and_names_what_it_kept` (pins ROUTE-06, agent half): `do {code: "kelvin.apply('board.autoroute', {}); return 1", limit: 1}` on a board that takes longer: the reply names `time_limit`. Reproduce first: on `main` the same call runs to its end (show the elapsed time).
5. `a_quick_call_has_no_job_line` (guards the token budget): a `do` of 100 ms has no `job` in the reply and its bytes equal the bytes before this package (compare against a stored fixture).
6. Recovery (step 6): `a_session_that_ends_with_unsaved_work_leaves_a_recovery_copy_and_the_next_open_offers_it` (guards the user's files): run an MCP session through `serve_lines`, make a change, close the input; reopen: `recovery` present; `do {recover: true}` restores; the files on disk are untouched until a save. Break it: skip the write at exit. And `a_session_that_saved_offers_nothing`. And the unchanged app autosave tests.
7. By hand: a real `do` with a 5-minute route on a real board (the audit's `openair` or `jetson` boards under `~/kelvin-build/audit`), with a client that has a 60 s timeout if one is at hand: show the transcript of the detach, one poll, one stop, one continue. I could not run any of this. State what the 5 s CPU limit does to the test script and what you saw.
8. Regression: `blaze test -p kelvin-cli -p kelvin-ax`, `cargo xtask dup-fn`, `cargo xtask file-size`, the A1b `smoke` plan. Bytes of `do`'s tool description grow: A5 owns the words; this package adds only the schema entries `wait`, `limit`, `job`, `stop`, `discard`, `recover` (about 330 bytes in `tools/list`: report the real number against the test's budget at `session.rs:436`).

## Out of scope

- The loop, ping, attached cancel: S3f. Router internals: R0b. Cancel points in zone fill and DRC: their owners.
- The words of the instructions and descriptions for the new arguments: A5.
- The project lock and disk stamps: S1a. Recovery on open in the app: S1b.
- MCP `tasks/*`, client-side timeouts, reconnecting a dead server process: not done; a session that dies keeps only its recovery copy.

## Owner decisions

1. Default `wait`: 45 s. A call that takes longer returns a job. Shorter means more polling turns (each turn costs the agent tokens); longer risks a client timeout (not verified for any client). Recommendation 45; the `limit` default is 120 s, the sandbox's own. Without an answer: 45 and 120.
2. Step 6 (recovery for MCP sessions) is about a third of the package and touches the app's autosave. Recommendation: do it in this release because an agent session killed with unsaved work is the worst outcome of a long run; if the date is tight, ship steps 1 to 5 and 7 first.

## Dropped

None.
