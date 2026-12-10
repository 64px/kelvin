# A7a The agent that the app starts uses the default surface

Branch: t3/a7a. Package: docs/plans/2026-12-09-release/A7a-the-app-agent-on-the-default-surface.md.

## Step 1 facts (read in code, anchors found by name)

- A changing `do` is a proposal only when its diff is not empty. Remote side: `do_tool::run` maps `code`/`plan` to one inner `execute` call carrying `preview` (crates/ax/src/do_tool.rs `run`), and `save` runs after, as the inner `save` tool. App side: `plugin_agent_call` -> `agent_execute` starts the script in `Mode::Park` unless `preview` is true (`Mode::Preview`) (crates/app/src/shell/plugins/agent.rs). A parked outcome becomes the proposal card via `propose_parked` and waits in `settle_proposal` (crates/app/src/shell/plugins/run.rs, crates/app/src/shell/attach.rs); no parked outcome means the run changed nothing and answers at once. The `edit` path says the same thing in other words: `proposed` sends an empty diff to `nothing_to_review`, no card (crates/app/src/shell/attach.rs, crates/app/src/shell/attach/outside.rs). No fact here is false; attach.rs needs no fix for step 1.
- `do {undo}` reaches the app as the inner `undo` tool and is allowed only for the agent's own change: `agent_tool` calls `facade::undo(engine, redo, Some(&author), ...)` with the session's agent author, and `undo` refuses when the history top's author differs (crates/engine/src/ax/edit.rs `undo`).
- `open` and `search` need no proposal. Attached `open` never reaches the app as `open`: `open_remote` forwards `summary` reads (crates/cli/src/surface.rs). `search` and the summary reads run as reads in `agent_start`; neither path calls `propose`.
- A7c stands: `admit_agent` (crates/app/src/shell/attach/level.rs) runs before dispatch and is untouched by this package.

## State

- Steps 2-4 in progress: remove `KELVIN_MCP_TOOLS=legacy` at both launch sites in agents.rs; new BRIEF (284 chars, no tool names); launch test rewritten; `a_changing_do_call_is_a_proposal_and_a_read_is_not` in attach/do_tests.rs.
- Step 5: no paid agent run (EXECUTION.md section 5). Proof by launch test + the cli surface test on seat-mac; the live A1a measurement is an arm of the one campaign after merge.
- App tests and scenes: batch on the PC (no lane app build). Scene to render there: the proposal card during a `do` call (agentbar-ghost), presence line at rest; nothing in app rendering changes here.
