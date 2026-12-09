# A7a The agent that the app starts uses the default surface

| | |
| --- | --- |
| Track | Agents, second pass |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group A-3 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5: it changes the surface, the brief and the launch of three agent programs that no benchmark runs today, and it needs a measurement against the A1a jobs. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group A-3 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: orchestrator |
| Size | M, about 700 changed lines (about 200 code, 150 brief and text, 350 tests) |
| Depends on | A2a (the attached `do` syntax and hints), A3a (project creation by `do`), A7c (the level the app agent runs at), A1a (the runner that measures it) |
| Blocks | A7d, A9d (an app family) |
| Owns | `crates/app/src/shell/agentbar/agents.rs` (`BRIEF`, the `KELVIN_MCP_TOOLS` env at `:205` and `:244`, the Claude `--tools` argument at `:211`), `crates/app/src/shell/agentbar/tests.rs:79` (the launch test), `crates/cli/src/session.rs:174-186` (the attached tool choice), `crates/cli/src/surface.rs:67` (`attached()`) |
| Shares | `agents.rs` with U4n and O3b (the agent moment in the app); `session.rs` with S3f (attached cancel) |

## Efficiency ruling of 2026-12-09: no paid agent run in this package

The owner: "after all the changes we run the benchmark once, to not waste my subscription usage". `EXECUTION.md` section 5 wins over every step and proof below that starts a live agent (`claude -p`, `bench-ax`, `bench-agent run` or `suite`, a smoke, daily, weekly or nightly plan, a measurement of one text or surface against another). While the plan is built this package is proven without an agent: tests on fixtures and reference solutions, and a `--dry` mode that stops where the agent would start and prints the command. Every live measurement this package asks for is an arm or a family of the one campaign that runs after the whole plan is merged.

## Outcome

- The Claude, Codex and Droid that the agent bar starts talk to the same four tools (`open`, `do`, `render`, `search`) as an agent started from a terminal, so every package of A1 to A6 reaches them, and the in-app agent and the benchmarked agent are one thing.
- The brief is the one the default surface needs: at most 300 characters, no tool names (the tool descriptions say it), the one rule that is specific to the app: "a change is a proposal; the call returns when the person decides" (today: `agents.rs:10`).
- An agent in the app still has no shell; the verbs of A3c to A6e replace the shell calls that the transcripts show (AG0 section 4b, tally 2).
- A launch test per agent program and a measured run: the A1a jobs `change` and `review` run through the app's launch configuration against a headless attached session, and the pass rate is within the noise of the unattended run.

## Findings covered

| Id | Sev | One line | Anchor (commit `defff1147`) |
| --- | --- | --- | --- |
| AG-07 | S1 | the app starts the legacy ten-tool surface with no shell and a 700-character brief that names old tools: none of A1 to A5 reaches it | `crates/app/src/shell/agentbar/agents.rs:10` `BRIEF`, `:205` (`KELVIN_MCP_TOOLS: legacy`, used by Claude and Droid through `mcp_config` at `:206`), `:211` (`--tools ""`), `:244` (Codex env); `agentbar/tests.rs:79` (asserts `legacy`) |

## How the code works today

- `agents.rs:205` builds the environment of the MCP server (`KELVIN_AGENT_NAME`, `KELVIN_AGENT_RUN`, `KELVIN_MCP_TOOLS=legacy`) and the config for `kelvin mcp --attach <port>` (`:206`). `session.rs:174` `legacy_surface()` reads the variable and `:178` `attached_tools()` chooses `attached_legacy_tools()` or `crate::surface::attached()` (`surface.rs:67`). So the default attached surface exists and works; the app opts out of it.
- Why legacy: the brief at `agents.rs:10` names `edit`, `execute`, `plugin` and `kelvin.apply`, and the unit test at `agentbar/tests.rs:79` asserts `legacy` with the message "the brief names the ten tools". I did not find a written reason beyond that. The attached `do` takes `code`, `plan`, `plugin` and `undo` (`do_tool.rs:289-297`), so nothing in the app's proposal flow needs the legacy names (`attach.rs:307` `agent_call` maps tool names to proposals; the executor reads it to confirm that `do`, `render`, `open` and `search` are all handled: `attach.rs:213` is the presence text from the tool name, which A7d changes).
- Claude is started with `--tools ""` (no shell) and `--allowedTools mcp__kelvin`; Codex with `shell_tool` disabled and a read-only filesystem policy; Droid with `--only-tools MCP:kelvin` (`agents.rs:211-260`).

## Work, in order

1. **Read how a changing call becomes a proposal.** `attach.rs:307` `agent_call` and `:632` `settle_proposal`. Confirm that a `do` call that carries `code` or `plan` is classed as changing when its diff is not empty (the `preview` and `save` flags too), that `do {undo}` is allowed only for the agent's own change (`ax/edit.rs:618`), and that `open` and `search` need no proposal. Write the facts in the progress file; if one is false, fix `attach.rs` in the smallest edit, and name it.
2. **Switch the surface.** Remove `KELVIN_MCP_TOOLS=legacy` from the two places that set it: `agents.rs:205` (the server env that Claude and Droid share; Droid writes it to `.factory/mcp.json` at `:259`) and `:244` (Codex). Keep `legacy_surface()` for people who set it by hand.
3. **The brief.** Replace `BRIEF` with the new text: the person has the design open; names (U1, U1.3, +3V3, F.Cu); lengths in mm in reads and in `mm()` in scripts; "a change is a proposal the person accepts; the call returns when they decide"; "answer in two or three plain sentences". Nothing about tools. Measure its size; at most 300 characters. The tool descriptions, the A5 text and `search` carry the rest, and the always-on text of A5 is shared with the terminal agent.
4. **The launch test.** Change `tests.rs:79` to assert the absence of the variable, and add the three-program launch assertion for the new brief. Name what it pins: a session id that is no id is dropped (`hostile`, already there) stays.
5. **The measurement.** Run the A1a `change` and `review` jobs through `Ask`'s launch lines with a headless attached session (the harness of `crates/cli` attached tests; the executor finds the one that `S3f` uses). The comparison: the same jobs through plain `kelvin mcp`. The numbers go in the progress file with the cost. Over 10 points of pass rate lower in the app, stop and write why.

## Proof

| Finding | Before | After |
| --- | --- | --- |
| AG-07 | the app agent's `tools/list` has ten tools and `execute` is the verb; the brief is 700 characters | `tools/list` has `open`, `do`, `render`, `search`; the brief is at most 300 characters; the A1a `change` job passes through the app's launch |

- `app_agents_launch_without_the_legacy_surface` (pins AG-07 and the three programs' arguments; the test of `tests.rs:79` rewritten). Break: put `legacy` back in one launch; the test fails.
- `a_changing_do_call_is_a_proposal_and_a_read_is_not` (guards the contract of the app: the person decides each change). Break: class `do` as a read; the proposal is not made and the test fails.
- A scene check: with `--snap`, the proposal card and the presence line during a `do` call (A7d changes the text; this package only checks nothing is lost). The executor lists the snapshot files judged.

## Out of scope

The presence text (A7d), the run as a unit (A7d), levels (A7c), a shell for the in-app agent (no: the point is that verbs replace it).

## Owner decisions

None. The brief's wording is mine; the owner can edit one string.

## Dropped

Nothing. Not verified: why the app chose `legacy` (no note found); whether Droid's `MCP:kelvin` tool filter accepts the four tool names (it filters by server, `agents.rs:260`, so it should).
