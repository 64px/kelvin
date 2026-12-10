# Release 0.2.0, group A-3 (Agents: reach and the agent in the app)

Lead: thread `thread:delegated-task:command%3Amcp%3Aecd49ecc-e32f-4985-8129-a149e4b0dc7a%3Adelegate-task%3Ab1c55ec4-988d-4f69-9ade-72cf29d16c1d` (Sonnet 5.5), MacBook.
Integration branch `int/A-3` (worktree link `~/Honey/kelvin-wt/int-A-3`), cut from `v02` at `051e6bb96`. Seat: `seat-mac` through `~/kelvin-build/mac-seat` (shared with A-1, A-2, R-1 logic); app tests and renders on PC `seat-app1`.
Resume from this file, then `docs/plans/2026-12-09-release/LEAD-BRIEF.md` and `EXECUTION.md`.

## Packages

| Package | Builder | Level | After | State | Lane / branch / batch |
| --- | --- | --- | --- | --- | --- |
| A7c | lead | 2 | S3a (S-2, not in v02 yet), S1a (in v02) | preparing; builds when S3a is in v02 | int/A-3 |
| A6e | Ember | 4 | A2b, A3f (in v02) | reviewed once, sent back (shared-sheet split, hidden power pins, `left` convention, preview arg, pad count) | `t3/A6e`, thread `thread:delegated-task:command%3Amcp%3A5f869713-5ce7-4aa5-856c-005849612fe5%3Adelegate-task%3Aa3-lane-a6e-1` |
| A7b | lead | 4 | A2a, A3f (in v02), A3d (A-2 next batch) | waits on A3d | |
| A6a | Ember | 4 | A2a, A3a (in v02), A7c | waits on A7c | |
| A7a | Ember | 4 | A1a, A2a, A3a (in v02), A7c | waits on A7c | |
| A6f | Ember | 5 | A3c (A-2) | todo; may share a lane with A8d | |
| A7d | Ember | 5 | A7a, A7b, A7c, U1a (U-1), W4A (W) | todo | |
| A6b | Ember | 9 | A3c, A4a, A4b, A6a, A8c | late | |
| A6c | Ember | 9 | A3d, A3e, A8c | late | |
| A6d | Ember | 9 | A3c, A8c | late | |

`crates/ax/src/do_tool.rs` and `crates/cli/src/surface.rs` are shared with A-2: check `docs/progress/release-A-2.md` before a lane of this group touches either.

## Decisions

- From the orchestrator (v02 `097c81ad0`, A9c): a batch that changes what an agent reads runs `cargo xtask agent-text --update` and adds a line with the new hash to `docs/ax/text-changes.md` in the same commit. Applies to A6e (new command) and A7c (tool refusals, setup text).
- No paid agent runs (EXECUTION.md section 5). A7a's launch path is proven by test and `--dry`.

## A7c design (prepared; build when S3a is in v02)

Read against `int/S-2` for `policy.rs`, `run.rs`, `host.rs`, `outside.rs`.

- `plugins/policy.rs`: `enum Level {Read, Design, Project, All}` (Ord), `parse`, `name`, `permissions()`. `Permissions` keeps the level it came from (`within` keeps the outer one), so `denied` says "needs level X; this session runs at Y" when the level lacks the permission, and the manifest message otherwise.
- `policy_gate.txt` gets a level column, read at run time with `include_str!` (`level_of(op)`); default for an unlisted operation: command = design, query = read. `export_vrml {copy_models}` is raised to project by argument. File-reading arguments (`file:Path`, `Reads`, worksheet embed) need project when given. A test fails on a row without a level.
- `Script::agent(source, permissions)`; the two production callers pass the session's level, test callers `Permissions::all()`.
- Enforcement is at the leaves, since `do` is a composite: scripts and plans by permissions (`host.rs::apply` also requires the level of each command); direct tools (`edit`, `apply_batch`, command, query, VCS, project, route-step, `save`, `undo`) by one `gate` in `ax/access.rs`, called from `mcp::serve` (via `Recover`'s sibling hook), `session::local_call` and the app's `agent_call`. Below project, direct command calls are previewed and their diff checked with `require_writes`.
- `Access {asked, root, level}` in `ax/access.rs`: root = the given project, else the first design opened or made; `open`/`do {path}` outside it needs all; pin `<root>/.kelvin/agent-level` read when the root is set and when another project is adopted, only lowers; a bad word is an error.
- `.kelvin` joins `KEPT_FOLDERS` in `outputs.rs`, so no export or plugin write reaches the pin. `plugin scaffold` still writes `.kelvin/plugins/` (a different path; its id cannot leave the folder) and needs project.
- A Python plugin run or test from an agent needs all (it is a program with no sandbox). A JavaScript plugin's permissions are cut to the level's.
- `--attach`: `--level`/`KELVIN_LEVEL` goes in the hello line; the app takes the lowest of that, `agents.json` top-level `level` (default project) and the pin. Read-only line in the agent settings.
- Shared with A-2: `cli/src/surface.rs` (`do_local`, `open_local`). A8a (A-2, running) may touch `do_tool.rs`; A7c does not.

## Open

- Nothing yet.
