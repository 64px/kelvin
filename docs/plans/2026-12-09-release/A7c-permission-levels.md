# A7c Permission levels for agent sessions: read, design, project, all

| | |
| --- | --- |
| Track | Agents, second pass |
| Executor | **Sonnet 5.5**: the lead of group A-3 builds this package itself, before it starts its Ember lanes (staffing ruling of 2026-12-09: this is one of the packages that stay with Sonnet). Sonnet 5.5: it decides what an unattended agent may do on a person's machine; a wrong mapping is a safety fault, not a style fault |
| Reviewer | the orchestrator. Before the ruling: orchestrator, and the owner reads the table in step 1 |
| Size | M, about 800 changed lines (about 300 code, 500 tests) |
| Depends on | S3a (the plugin trust and sandbox, first), S1a (project lock) |
| Blocks | A6a (the gate for file, Git and program steps), A7a (the level of the app agent), A7d |
| Owns | `crates/plugins/src/policy.rs` (a `Level` type and `Level::permissions()`), `crates/ax/src/codemode.rs:310` and `crates/app/src/shell/plugins/agent.rs:56` (the permissions of `Script::agent`), `crates/cli/src/main.rs:19-30` and `crates/cli/src/session.rs:43` (flag and variable), `crates/cli/src/surface.rs:139` (`do_local`: the root), `crates/ax/src/ax/clients.rs` (the line that setup prints) |
| Shares | `policy.rs` with S3a (first) and A6a (after); `surface.rs` with A2a, A3a (before) |

## Outcome

- `kelvin mcp --level read|design|project|all` (and `KELVIN_LEVEL`) sets what the session may do. The default is `project` (owner decision D1; today's behaviour is `all`).
- `read`: the session reads boards, schematics and libraries, runs checks, renders and searches, and writes nothing. `design`: it also changes the board and the schematics in memory and saves those documents. `project`: it also changes project settings, writes files inside the project folder (fab outputs, reports, library files of the project), runs the simulator and reads Git. `all`: network (LCSC part download), Git writes, other programs and files outside the project folder.
- A project can pin a level lower than the session's: a one-word file `<project>/.kelvin/agent-level`. A pin can only lower. The folder `.kelvin/` is not writable by an agent at any level.
- `do {path}` and `open {path}` refuse a path outside the root (the project folder that `kelvin mcp <project>` was given, or the folder of the first design opened); `all` lifts the root.
- Every refusal names the level that would allow the call and the flag that sets it: "this needs level `project`; this session runs at `design`; start `kelvin mcp --level project`".
- `kelvin ax setup --install` prints the default level and how to raise it for each client.

## Findings covered

| Id | Sev | One line | Anchor (commit `defff1147`) |
| --- | --- | --- | --- |
| AG-10 | S1 | agent code runs with every permission; `do {path}` opens any path the process can read | `crates/plugins/src/run.rs:51` (`permissions: Permissions::all()`); `crates/cli/src/surface.rs:139` `do_local` |
| AG-24 | S2 | a person and an unattended session on the same files: decision D3 (no merge in 0.2) | `crates/engine/src/vcs/pcb_merge.rs:318`; S1a |

## How the code works today

- `Permission` has nine values (`policy.rs:10-30`): `board.read`, `board.write`, `schematic.read`, `schematic.write`, `project.write`, `files.read`, `files.write`, `network`, `programs.open`. `Permissions::all()`, `of(&[..])`, `within(outer)`, `has` and `require*` exist (`policy.rs:46-92`); a write permission implies the read of the same document (`has`). `require_writes(engine, target, diff)` maps a diff's changed documents to the permission needed: board, schematic, or `project.write` for anything else.
- `Script::agent` gives `Permissions::all()` (`run.rs:51`). Two callers build an agent script: `codemode.rs:310` (the stdio and shell paths) and `app/src/shell/plugins/agent.rs:56` (the attached app). Both set `external = true`, which turns on the containment in `plugins/src/outside.rs` (file arguments must stay inside the project folder, `:57,:95,:168`). So the folder containment exists for agents already; levels add the missing axis (read or write, project or network).
- Plugins carry a manifest with permissions that the user trusts (`policy.rs` `within`); an agent has no manifest. The simplest correct place for the level is the permission set of the agent's script: no new mechanism.
- `save`, `undo` and `open` are tools of the surface (`surface.rs`) and are not script operations; `do {save}` calls the inner `save` tool (`do_tool.rs:394`). Whether `save` checks any permission is not verified; the executor reads `crates/ax/src/ax/` `save` first. A `read` level that can still `save` is a failure of this package.
- `kelvin mcp` parses its words by hand (`main.rs:19-30`): `--attach`, `--full-tools`, and the first other word is the project.

## Work, in order

1. **The mapping, as a table the owner reads.** In `policy.rs` add `enum Level { Read, Design, Project, All }` with `Level::permissions()`: Read = `board.read`, `schematic.read`, `files.read`; Design = Read + `board.write`, `schematic.write`; Project = Design + `project.write`, `files.write`; All = Project + `network`, `programs.open`. Add `Level::parse(&str)` with the four names and nothing else, and the order `Read < Design < Project < All` (derive `Ord`). Put the table in the progress file as the thing to review. Trap: `files.read` is in Read because library reads (`library.item`) are file reads in the permission model; the executor checks that no write goes through a read permission.
2. **Operations by level.** For each of the 122 operations of `policy_gate.txt` and each effect of `Effect` (`effects` in `CommandDef`) say which level may run it, in a second column of `policy_gate.txt` (the file A6a also reads). The default rules: simulator and file reads inside the project and Git reads = Project; Git writes, download, other programs, a file outside the project = All; nothing outside Read at Read. A test reads the file, so that a new operation without a level fails the build.
3. **Wire the level.** The level is a field of the session (`Session` in `crates/cli/src/session.rs`) and of the app's agent state; `Script::agent` takes the permissions as an argument instead of calling `all()` (two callers change; the test helper keeps `all()`). The tools `save`, `undo`, `open` and `do {path}` check the level in `surface.rs`: `read` refuses `save` and `undo` and any change; `design` refuses project settings; `open {path}` outside the root refuses below `all`.
4. **Flag, variable, pin.** `--level <word>` before or after the project word; the variable `KELVIN_LEVEL`; the pin file `<project>/.kelvin/agent-level`. Effective level = the lowest of those that are set, computed once at session start and fixed for the session (an agent that edits the pin cannot change a running session; it cannot write `.kelvin/` at all: add the folder to the write refusal in `outside.rs`). An unknown word is an error that lists the four names.
5. **Refusals that teach.** One function builds every level refusal: `Failure::new("needs level project", target, "this session runs at design", "start kelvin mcp --level project; the owner of the project can pin lower in .kelvin/agent-level")`. Replace the generic "not allowed" for permission refusals (`policy.rs` `denied`).
6. **The app.** The attached agent runs at the level of the person's choice in the agent bar's settings, default `project`; the app passes it into `agent.rs:56`. A UI change is out of this package's size: the level is an `agents.json` field (`agentbar/agents.rs` already reads that file for the program, `CODEX_WITHOUT_CONFIG` shows its use) and the settings dialog shows it read-only until A7d.
7. **Setup text.** `ax/clients.rs` prints the default level (project) and the flag to raise it, per client, in the one line it already prints.

## Proof

| Finding | Before | After |
| --- | --- | --- |
| AG-10 | an agent can run any permitted operation, open `/etc/hosts` as a design path, and download a part | at `read`, a `do` that moves a part is refused with the level and the flag; at `project`, a download is refused; a path outside the root is refused |
| AG-24 | not decided | decision D3 recorded in the progress file; no code |

- `a_read_session_changes_nothing_by_any_tool` (guards the contract that read means read): through `do {code}`, `do {plan}`, `do {save}`, `do {undo}`, `open {discard}`, and the plugin action, each change attempt at level `read` fails and the files on disk and the engine's revision are unchanged. Break: let `save` skip the level check.
- `the_pin_lowers_and_never_raises` (pins the rule of step 4): a pin of `read` under `--level all` gives `read`; a pin of `all` under `--level design` gives `design`. Break: take the pin as the level.
- `every_refused_operation_has_a_level` (guards the file of step 2: a new operation without a level fails). Break: delete one row.
- `a_running_session_ignores_a_pin_written_by_the_agent` (pins the trap): the agent writes `.kelvin/agent-level`; the write is refused; the level is unchanged.
- No test that the table equals the table.

By eye: start `kelvin mcp --level read` and `--level project` on a corpus copy, call `do` with a move and a fab export, read the two refusals aloud.

## Out of scope

A network filter by host (the `network` permission is on or off). Per-tool permission prompts (a different product). Levels for plugins (they have manifests).

## Owner decisions

D1: the default level for an unattended session. Recommended and default: `project`. D3: no merge of an agent's file edits with a person's (default: none). Both are recorded in `AG0-agent-coverage.md` section 6.

## Dropped

A fifth tool `read` that cannot change anything (D4): the level gives the same safety for a client that can set an environment variable; a client that can only gate by tool name needs the tool, and no such client is known (AG-22, deferred).
