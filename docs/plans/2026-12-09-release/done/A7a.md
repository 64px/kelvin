# A7a The agent that the app starts uses the default surface
Lane: Ember lane of group A-3, A-3 lane A7a   Model: Ember 1.1   Branch: t3/a7a   Commits: e86c1b00f..de966d6b8
Files changed: 5; agentbar/tests.rs, attach/do_tests.rs, agentbar/agents.rs, progress/a7a.md, done/A7a.md (this file)
Steps done: 1, 2, 3, 4, and the no-agent part of 5   Steps not done: 5's live A1a measurement (EXECUTION.md section 5: no paid agent run while the plan is built; it is an arm of the one campaign after merge)
Anchors that had moved or were gone: BRIEF agents.rs:11 (was :10); KELVIN_MCP_TOOLS agents.rs:217 and :256 (was :205, :244); session.rs legacy_surface :260, attached_tools :264 (was 174-186); surface.rs attached() :81 (was :67); attach.rs agent_call :313, settle_proposal :652 (was :307, :632); ax/edit.rs gone, undo is crates/engine/src/ax/edit.rs:620. None gone.
Step 1 facts (written in docs/progress/a7a.md): a changing do is a proposal only when its diff is not empty (execute parks, preview never parks, empty answers at once; the edit path sends an empty diff to nothing_to_review); do {undo} is admitted only for the session agent's own top change; attached open forwards summary reads and search runs as a read, so neither proposes. No fact was false; attach.rs unchanged. A7c level admission untouched.
Ran:
- `~/kelvin-build/mac-seat check -p kelvin-cli` -> "Finished `dev` profile [unoptimized] target(s) in 44.14s" (pre-existing kelvin-ax warnings only)
- `~/kelvin-build/mac-seat test -p kelvin-cli -- the_default_surface_is_four_tools_within_4600_bytes an_attached_server_does_not_tell_the_agent_to_pass_path` -> "test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 61 filtered out"
- app tests and scenes: not run by the lane (EXECUTION.md section 4; batch builds the app on the PC)
Tests added:
- app_agents_launch_without_the_legacy_surface (agentbar/tests.rs, rewrites the old :79 test; pins AG-07 for Claude, Codex and Droid launches, the 300-char brief with no tool names, and keeps the hostile-session drop). Break: put `legacy` back in one launch. Seen failing: no, batch sees it
- a_changing_do_call_is_a_proposal_and_a_read_is_not (attach/do_tests.rs; changing do waits on the card, a do read and the summary read behind attached open make none). Break: start execute in Preview instead of Park. Seen failing: no, batch sees it
Scenes rendered and judged: none by the lane; no screen or rendering changed. For the batch: the proposal card during a do call and the presence line (agentbar-ghost scene), judged against nothing being lost
Deviations from the package:
- Step 5's live change/review runs replaced, per the efficiency ruling and EXECUTION.md section 5, by the launch test plus the cli default-surface tests above; the live runs are a campaign arm
- crates/cli/src/session.rs and surface.rs unchanged: the default attached path was already correct; only the app's opt-out env is removed. legacy_surface() kept for hand-set use
- BRIEF says "the design in front of the person" instead of "has open", so no tool name appears even as a word; 284 characters
Unsure about: tools/agentbar/stand-in-agent.py still speaks the legacy inner names over the direct socket the bar tests use (their test home names no kelvin binary, so the MCP path stays dark); if a run ever points it at a real kelvin binary it needs the four tools. The app accepting legacy inner names is unchanged and intended.
Lead's verdict: accepted into int/A-3 with changes at the batch: the brief no longer says reads are in mm (apply, query and board reads give nm), restating asserts removed; app_agents_launch_without_the_legacy_surface and a_changing_do_call_is_a_proposal_and_a_read_is_not seen failing on the PC; the agentbar-ghost scene was not rendered (no rendering code changed)
