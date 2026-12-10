# A4b Long jobs an agent can see, wait for, stop and resume; a session that does not die with its work
Lane: lead thread:delegated-task:7e8be061-a575-4f16-ac1d-224b0770659c   Model: Sonnet 5.5   Branch: int/A-2   Commits: 126e642f7..419e0ca69
Files changed: 20, +1025 -132; largest: cli/jobs.rs 320, cli/recovery.rs 293, engine/vcs/autosave_write.rs 101, cli/mcp.rs 99, docs/ax/long-jobs.md 69
Steps done: 1, 2, 3, 4, 5, 6, 7 (by a script, no paid client)   Steps not done: none
Anchors that had moved or were gone: the job table is in `serve` (mcp.rs), not `Session.jobs`; the sandbox clock needed no change in clock.rs
Ran: mac-seat test -p kelvin-ax -p kelvin-cli -p kelvin-plugins: ax 95, cli 73 and 4 (4 runs in a row), plugins 148, 0 failed
Ran: mac-seat test -p kelvin-engine --lib -- ax:: route: "338 passed; 1 failed" (the_reason_of_the_second_try_..., red on v02 too); -- vcs::: "114 passed; 0 failed"
Ran: PC seat-app2, cargo test -p kelvin-app -- autosave: "38 passed; 0 failed; 1 ignored" (the tests unchanged by this package); mac-seat check -p kelvin-app --all-targets finished
Ran: gates file-size/test-bar/dead-pub/comments/swallow/dup-fn/empty-hint/kicad-cli-check: 0 problems; agent-text pinned d530846f (tools/list 4388 B, instructions 3851 B)
Ran: own MCP script, 150-net board: job at 4.0 s, busy reply, poll, stop in 0.1 s with `left: 120 of 150`; limit 3 reply `stopped: time_limit`; a script that never ends is stopped by the 5 s CPU limit (7.8 s, "changed: nothing")
Ran: same on pic_programmer without copper: limit 1 left 35 of 86, `continue` routed them, server killed with the files untouched, next open offered, recover wrote 291 segments, third open offered nothing
Ran: same on jetson without copper (2,855 connections): job at 20 s, `phase: working`, stop answered "running" after 10 s and landed about 40 s after it was asked, nothing routed
Tests added: jobs.rs four (outlasts wait, quick call, stop keeps the routed part, limit); recovery.rs three (unsaved work offered and recovered, a save offers nothing, a discard drops the offer). Each seen failing: yes
Scenes rendered and judged: none (no screen changes)
Deviations from the package: the sandbox wall is `limit` + 1 s, and a command running when it passes hands back its result with 15 s to report it (batch 10; batch 9 discarded a routed result when the router finished more than 15 s late) (the package's "next kelvin call ends the script" would rewind what it kept); `restore_commit_leaving` writes the files at `recover` (proof 6 also says "untouched until a save": step 6 was followed); with a non-incremental backup format the offer is the auto-save files; `recover` sits on `do`, outside `do_tool` TAKES
Unsure about: the router's preparation has no stop point or count (jetson above), which belongs to the router group; a save during a session leaves the engine's own "written over since" check to hide the older copy; a killed process loses changes made under 10 s after the last copy; two sessions of one project share one local history
Lead's verdict: lead-built; for the orchestrator's review
