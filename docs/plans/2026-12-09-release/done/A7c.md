# A7c Permission levels for agent sessions: read, design, project, all
Lane: lead of group A-3   Model: Sonnet 5.5   Branch: int/A-3   Commits: 7afa6d8f5, 007ad5edc, 199f7f972
Files changed: 35; ax access.rs 153 (new), app attach/level.rs 91 (new), cli session.rs 150, plugins policy.rs 119, policy_gate.txt 244
Steps done: 1, 2, 3, 4, 5, 6, 7   Steps not done: step 6's read-only line in the agent settings
Anchors that had moved or were gone: the app has no agent settings dialog; `outside::barred` now runs before the level check
Ran (`~/kelvin-build/mac-seat`; app tests on PC seat-app2): see the batch message for the final numbers
Tests added (each seen failing: yes):
- a_read_session_changes_nothing_by_any_tool (break: save skips the level check)
- a_session_below_all_opens_nothing_outside_its_project (break: the root check off)
- an_agent_cannot_write_the_pin_folder_and_a_running_session_keeps_its_level (break: `.kelvin` not kept)
- the_pin_of_a_project_lowers_the_level_and_never_raises_it (break: the pin taken as the level)
- a_python_plugin_does_not_run_for_a_session_below_level_all (break: Python needs only read)
- an_attached_session_at_level_read_changes_nothing (break: the app's level check removed)
By eye (`kelvin mcp --level read|project` on a copy of ecc83): read refuses a move, a save, a fab export, a part search and `/etc/hosts`, each naming the level and the flag, and the folder is unchanged; project moves, saves, writes 14 fab files and refuses the part search and the path
Scenes rendered and judged: none; no app screen changed
Deviations from the package:
- the level of each operation is the last column of policy_gate.txt (not the second); read-only commands that read a file need project
- history snapshot, restore and tag are project, not all: they write only `.history` inside the project
- `kelvin ax` shell commands keep every permission: a person runs them
- no separate every_refused_operation_has_a_level test: the gate-file test already fails on an operation without a row
- the level is not shown in the app yet (A7d shows it); the person sets `level` at the top of agents.json
Unsure about: a client that edits agents.json outside Kelvin can raise the attached level; Kelvin's own tools cannot write it
Lead's verdict: built by the lead; accepted in batch 1
