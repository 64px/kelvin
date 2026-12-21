# 0.2.2 lane dialog-wait: an attached call says when it waits on a dialog (GitHub #36, ozkanerbatuhan's 45 s `job j1 running`)

Branch `022-dialog-wait`, seat `seat-router`; builds and tests on the PC through `pc-sh`, nothing on the Mac. Evidence under `~/kelvin-build/022/dialog-wait/`.

## Finding 1: the brief's mechanism does not exist (probe, PC, debug build)

`State::agent_events` (`crates/app/src/shell/attach.rs:257`) runs on every poll (`shell/mod.rs:3075`, inside `poll_shell`) and no code in it, in `route_agent_event` (`workspace/mod.rs:142`) or in `agent_call` (`attach.rs:439`) reads `s.confirm` (`grep confirm attach*` finds nothing). The rune runtime does not suppress `poll` for a modal either. Probe run (`dialog_wait_tests.rs`, `probe-3.log`):

| State when the call arrives | What the app does |
| --- | --- |
| project open, a `Dialog` open | the call runs at once (`reply_is_some=true`) |
| no project, "Recover unsaved changes" open (`after_crash`, `autosave.rs:333`) | the call is refused at once: `the app has no project open` (`attach.rs:449`) |

So a dialog does not hold a call today, and the recovery dialog can only stand between a call and its design, because `open_project` (`autosave.rs:608`) shows the dialog before `open::spawn`. Neither state gives a 45 s `running`; the reporter wrote that they "believe a dialog came up" (a guess, issue 36), and the 45 s is the CLI's own detach (`jobs.rs` `WAIT_SECONDS`) of a call that the app had not answered. I could not find the cause of an unanswered call on Linux/WSLg from the code and say so in the report.
