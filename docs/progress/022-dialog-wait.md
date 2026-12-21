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

## Tests (PC, seat-router, debug build)

App, `shell::attach::dialog_wait_tests` (4 tests):
- `a_call_made_while_the_recovery_dialog_is_open_is_held_and_names_the_dialog` (the bug: on main the call is refused at once with `the app has no project open`).
- `a_held_call_gets_its_usual_answer_and_no_note_once_the_person_has_answered`.
- `a_call_made_after_the_dialog_closed_runs_and_the_note_of_the_held_one_is_gone`.
- `a_dialog_does_not_hold_a_call_that_has_a_design_to_run_on` (the contract: no stall of an unattended run by an info dialog).

App, `shell::attach::wire::tests` (2 new): `a_held_call_gets_a_held_line_and_a_clear_line_ahead_of_its_reply_when_the_client_asked_for_them` (also: an answered call leaves no note), `a_client_that_did_not_ask_for_held_lines_gets_only_the_reply`.

CLI: `session::remote::tests::a_held_line_ahead_of_the_reply_sets_the_job_note_and_the_reply_is_still_the_answer`, `jobs::tests::a_job_that_waits_on_a_dialog_says_waiting_on_the_person_and_what_was_asked`.

## Break checks (one changed line each; `breaks-1.log`, `breaks-2.log`)

| # | Changed line | Failed |
| --- | --- | --- |
| B1 | `dialog_wait.rs`: `self.engine.is_none().then` to `false.then` (never holds) | the held, released and after-closed tests |
| B2 | same line to `true.then` (holds with a design too) | `a_dialog_does_not_hold_a_call_that_has_a_design_to_run_on` |
| B3 | `None => token.release(session)` to `None => {}` | the released and after-closed tests |
| B4 | `wire.rs`: no `.filter(|_| tells_held)` | `a_client_that_did_not_ask_for_held_lines_gets_only_the_reply` |
| B5 | `wire.rs`: the held line carries `"x"` | the held-line wire test |
| B6 | `wire.rs`: the cleanup of the note after an answered call deleted | the held-line wire test |
| B7 | `remote.rs`: the held line is taken as the reply | the remote test |
| B8 | `remote.rs`: the note is not stored | the remote test |
| B9 | `jobs.rs`: state stays `running` | the jobs test |
| B10 | `jobs.rs`: phase stays `working` | the jobs test |

The first version of the after-closed test did not fail under B1 or B3 (it held no call), and it removed its scratch folder, which failed on Windows when the installed project still held a file (6 of 8 runs). It now holds a call first and leaves the folder to the lane's scratch cleanup (8 of 8 clean runs).

## Notes for the orchestrator

- New deviation from KiCad: none (Kelvin-only agent plumbing).
- The existing test `practice_tests::an_agent_that_attached_before_the_tour_...` failed once in the wide `shell::attach::` run (232 tests in parallel, `heard` waits 10 s) and passed alone twice (0.6 s); not caused by this lane's change; it waits on sockets.
- `core::job` has no tests of its own (`cargo te core::job` runs 0); the two new `Job` methods are exercised through the cli tests.

## Gates on the final code (`final-1.log`)

- `kelvin-app` filters `shell::attach::`, `autosave::`, `shell::workspace::`, `shell::agentbar::`, `shell::plugins::`, `ai_switch`: 233 passed, 0 failed, 6 ignored (the practice-test flake did not recur).
- `kelvin-cli` (all binaries): ok, 146 unit tests in the main binary.
- `cargo check --workspace --all-targets`: finished, no error.
- `cargo xtask`: `comments` 0 forbidden, `dead-pub` 0, `dup-fn` 0, `swallow` 0, `test-bar` 0, `agent-text` ok (tools/list 3447 B, instructions 1238 B, hash unchanged `4d7f98b2db93684a15c676cc46aadf092123917df0b83cbe793eea97faf315dc`).
- `python3 ~/kelvin-build/021-size-check.py`: 0 over.

## Not done, with reasons

- After the person answers the recovery dialog the project still loads (`open::spawn`), so a held call is answered with `the app has no project open` at that moment and the agent must repeat it. Holding through the load would also meet `agents_forget_project`, which refuses queued calls at a project switch (`OTHER_PROJECT`), so it would need a design decision. Suggested follow-up: when `opening` is `Loading`, make `no_design_refusal` say `the app is opening <project>; repeat the call`.
- A call that waits on a proposal card in the agent bar (the person's accept or reject) is also a wait on the person but not on a dialog; it keeps `state: running` on the brief's word. The same `held` line would carry it.
- The cause of the 45 s of unanswered calls on Linux/WSLg is not found in the code and not reproduced; the probes show that a dialog does not hold a call. If it happens again, the first thing to read is `summary`'s `app: {pid, port}` and whether the app window is polled at all (a stuck `poll` on WSLg would give the same symptom and no note can come from a frame loop that does not run).
