# 0.2.2 lane dialog-wait: an attached call says when it waits on a dialog (GitHub #36, ozkanerbatuhan's 45 s `job j1 running`)

Branch `022-dialog-wait`, seat `seat-router`; builds and tests on the PC through `pc-sh`, nothing on the Mac. Evidence under `~/kelvin-build/022/dialog-wait/`.

## Finding 1: the brief's mechanism does not exist (probe, PC, debug build)

`State::agent_events` (`crates/app/src/shell/attach.rs:257`) runs on every poll (`shell/mod.rs:3075`, inside `poll_shell`) and no code in it, in `route_agent_event` (`workspace/mod.rs:142`) or in `agent_call` (`attach.rs:439`) reads `s.confirm` (`grep confirm attach*` finds nothing). The rune runtime does not suppress `poll` for a modal either. Probe run (`dialog_wait_tests.rs`, `probe-3.log`):

| State when the call arrives | What the app does |
| --- | --- |
| project open, a `Dialog` open | the call runs at once (`reply_is_some=true`) |
| no project, "Recover unsaved changes" open (`after_crash`, `autosave.rs:333`) | the call is refused at once: `the app has no project open` (`attach.rs:449`) |

So a dialog does not hold a call today, and the recovery dialog can only stand between a call and its design, because `open_project` (`autosave.rs:608`) shows the dialog before `open::spawn`. Neither state gives a 45 s `running`; the reporter wrote that they "believe a dialog came up" (a guess, issue 36), and the 45 s is the CLI's own detach (`jobs.rs` `WAIT_SECONDS`) of a call that the app had not answered. I could not find the cause of an unanswered call on Linux/WSLg from the code and say so in the report.

## The fix (what changed)

The wait is now real and visible in the one case where a dialog stands between a call and its design:

1. App (`attach/dialog_wait.rs`, one `if self.hold_for_dialog() { break }` in `agent_events`): while the head of the queue is a call, no design is open and a `confirm` dialog is open, the call stays queued (not refused) and the session's note is published in the shared `Token` (`Token::hold`, `wire.rs`): `Kelvin is asking '<title>'; the person must answer it in the app`. Any other call, and any call while a design is open, goes to `agent_call` as before. When the dialog closes the call is dispatched and answered as any call is (with no design yet: `the app has no project open`; `agents_forget_project` refuses queued calls on a project switch, so a held call is never carried over to the project that the answer opens).
2. Wire (`wire.rs`): a client whose first line says `"held": true` gets `{"held": "<note>"}` ahead of the reply while the note is set and `{"held": null}` when it is gone (`tell_held`, checked at the 100 ms wait tick). A client that did not say so gets nothing new (an older `kelvin` binary would misread the line as the reply). The note is dropped when the call is answered.
3. Client (`remote.rs`, engine `Job::wait_on_person`/`waiting_on_person`): `attempt` reads held lines until the reply and stores the note in the call's `Job`; `jobs.rs` `Running::status` prints `state: waiting_on_person`, `phase: waiting on the person` and `asked: ...`; `mcp.rs` progress notes and the busy text say `waiting on the person`.
4. Docs: `docs/ax/mcp.md` (wire field `held`, the held line) and `docs/ax/long-jobs.md` (the job state).

No tool description changed: the new words are in results only.

## Modal states checked (what each does to an attached call)

| State | Effect on a call |
| --- | --- |
| `confirm` dialog (`confirm.rs`), project open | none: the call runs (probe, test `a_dialog_does_not_hold_a_call_that_has_a_design_to_run_on`) |
| `confirm` dialog, no project open (the recovery dialogs of `autosave.rs`, others shown before `open::spawn`) | was: refused at once with `the app has no project open`; now held with `waiting_on_person` |
| the ~35 panel modals of `modal_open` (`shell/mod.rs:3446`: preferences, setup, tables ...) | none: `attach` code never reads them |
| practice tour (`workspace/mod.rs:143`, `practice.rs:4`) | refused at once with the practice text |
| first-run screens | no listener yet (`attach.rs:233`), so no call can arrive |
| engine away on a command thread (`engine_away.rs:560`, `shell/mod.rs:3041`) | `poll_shell` returns before `agent_events`: the call waits with `running`; not a dialog |
| proposal card in the agent bar (`pending`, `proposing`) | the call waits for accept or reject with `running`; not a dialog, left as is on the brief's word |
