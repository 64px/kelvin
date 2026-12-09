# A6a Plan steps for files, programs and Git: the 122 operations that a script refuses get a route

| | |
| --- | --- |
| Track | Agents, second pass |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group A-3 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5: it changes the call protocol of `do` and decides which level may run which step; a wrong gate lets an unattended agent write where it should not. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group A-3 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: orchestrator |
| Size | L, about 1,100 changed lines (about 500 code, 600 tests and fixtures) |
| Depends on | A2a (the `do` structure and `saved` reply), A7c (permission levels: the gate of step 3), A3a (`project.new` through `open`; this package leaves `project.new` and `project.create` to it) |
| Blocks | A6b (the simulator steps), A9d (the `library` and `import` families) |
| Owns | `crates/ax/src/do_tool.rs` (the `Plan` branch of `run`, `script_of`'s caller), `crates/plugins/src/policy.rs` (a public `route_of`), `crates/plugins/src/host.rs` (the three refusal hints), `crates/engine/src/ax/reference.rs` (`engine_docs`: add the operations that it leaves out), `crates/cli/src/surface.rs` (`do_local`: the project-operation route) |
| Shares | `crates/ax/src/do_tool.rs` with A2a (first), A2b step 5 (`script_of`, first), A3f (`next`, after), A4b (`wait`, `limit`, `job`, `stop`, after), A5 (text, last); `crates/plugins/src/policy.rs` with S3a (first) and A7c (after); `reference.rs` with A3c (first) |

## Outcome

- `do {plan: [{command: "project.templates"}]}`, a Git read (`vcs.diff`, `vcs.log`, `vcs.compare`), a design-block command, a library file command and an import (`board.import_netlist`, `project.import`) run on the default surface and return their result, in the same reply shape as any plan.
- The same operation called inside `code` fails with a hint that names the route and gives the call: `run it as a plan step: do {plan: [{command: "vcs.log", args: {...}}]}`. No refusal in `host.rs` has an empty hint.
- `search` finds the operations that it leaves out today (`PROJECT_OPS`, `VCS_COMMANDS`), and says "plan step" in `via`.
- Which level may run a step is decided by the session's level (A7c): file steps inside the project folder and Git reads at `project`; paths outside the project, Git writes, network and other programs at `all`; none at `read` or `design`.
- A plan of design steps stays all or nothing, as today. A plan with one external step runs in order, stops at the first failure, and says what ran.

## Findings covered

| Id | Sev | One line | Anchor in the live tree (commit `defff1147`) |
| --- | --- | --- | --- |
| AG-01 | S1 | 122 operations refused in a script have no route on the default surface; the refusals have an empty hint | `crates/plugins/src/policy.rs:148` `refusal`; `policy_gate.txt` (122 rows); `crates/plugins/src/host.rs:363,395,400`; `crates/ax/src/do_tool.rs:289-297`; `crates/engine/src/ax/reference.rs:28` `engine_docs` |

Rows of the matrix this closes: 1 (project operations), 3 and 4 (library files), 18 (BOM generator), 23 (Git), 25 (imports), 26 (design blocks).

## How the code works today

- `do_tool::run` (`do_tool.rs:285`) turns `code` and `plan` into a call of the inner tool `execute` (`:289-290`); `script_of` (`:48`) wraps a plan in a script that calls `kelvin.apply(step)` for each step. A plugin goes to `plugin`, undo to `undo`. No path goes to the inner tool `edit`.
- In the script host, `apply` (`crates/plugins/src/host.rs:379-404`) looks each command up in `COMMANDS` and asks `policy::refusal(def.effects, def.args)` (`policy.rs:148`): a simulator effect, a Git effect, a download, or any argument whose `FileArg` is `Path` or `TextPath` is refused with `Failure::new("not allowed in a script", target, reason, "")`. A query that is refused gets the same text (`host.rs:363`). `VCS_COMMANDS` and `VCS_QUERIES` are in `policy::operations()` (`policy.rs:195-200`) but not in `COMMANDS`, so `apply` reports them as unknown or as refused depending on the path (`host.rs:393-396`).
- The legacy tool `edit` runs the commands that a script cannot (`crates/ax/src/ax/surface.rs:33`). It is listed by `agent_tools()` (`crates/cli/src/session.rs:67`) and reachable as `local_call(session, "edit", args)` (`crates/cli/src/surface.rs` `local_call`), and in an attached session as `forward(remote, "edit", args)`; the app treats a lone file command that changes nothing in the design as `runs_alone` (`crates/app/src/shell/attach/outside.rs:74`, `crates/plugins/src/outside.rs:30` `runs_alone`) and sends it without a proposal.
- `PROJECT_OPS` (`crates/engine/src/core/project.rs:32`, 19 operations) have their own dispatcher `project_op(name, &args)` (`session.rs:370`) and are listed as tools only on `--full-tools` (`session.rs:293`).
- `engine_docs()` (`crates/engine/src/ax/reference.rs:28`) indexes `QUERIES`, `VCS_QUERIES` and `COMMANDS`. It leaves out `PROJECT_OPS` and `VCS_COMMANDS`.
- `policy::file_arguments(command, args)` (`policy.rs:143`) returns the arguments that name files; `outputs.rs:88` shows the project-folder containment that `kelvin.export.*` uses ("name a path inside the project folder").

## Work, in order

1. **Make the route of an operation one function.** In `policy.rs` add `pub fn route_of(command: &str) -> Route` with `Route::Script` (allowed in `code`), `Route::Step { needs: Level }` (refused in a script, allowed as a plan step) and `Route::Project` (a `PROJECT_OPS` entry). Derive it from `operation(name)` and `refusal`. `Level` is the enum of A7c; if A7c has not landed, use the three permissions `FilesWrite`, `ProgramsOpen`, `Network` and map them in A7c. Why one function: `host.rs`, `do_tool.rs` and `search` all need to agree, and today each re-derives it. Trap: `refusal` returns a reason string, not a kind; add the kind next to it, do not parse the string.
2. **Route plan steps.** In `do_tool.rs`, split a `plan` into consecutive groups: a run of `Route::Script` steps is one call of `execute` through `script_of` (unchanged, all or nothing); a `Route::Step` step is one call of the inner tool `edit` with `{calls: [step], preview}`; a `Route::Project` step is a call of a new inner tool name `project` that `do_local` maps to `project_op`. Run the groups in order and stop at the first failure. A plan with no external step takes the path of today with no change in its reply bytes. Why one `edit` per step: `edit` already makes one undo step per call and tells a lone file command from a design change; do not invent a second runner. Trap: `Inner<S>` is a function pointer type (`do_tool.rs:32`); the new tool names go through the existing `inner` parameter, so tests with a recording `inner` keep working.
3. **Gate by level.** Before running an external step, call the level check of A7c with the command, its `file_arguments` and the project folder. At `project`: allow when every file argument is inside the project folder (reuse the containment of `plugins/src/outputs.rs:88`, move it to `policy.rs` as `inside_project(path)`), the effect is the simulator, or the command is a `VCS_QUERIES` read. At `all`: allow the rest. Below `project`: refuse with the level named and the flag that raises it (`kelvin mcp --level project`). In an attached session the gate is the app's proposal: do not add a second gate there, only pass the step on. Trap: a `..` or a symlink must not leave the folder; use the same canonicalisation as `outputs.rs`.
4. **Reply shape.** A plan with an external step returns `{steps: [{n, command, ok, result | error}]}` after the usual fields; `result` obeys the 6 KB cap (A8c pages it). The design groups keep `applied`, `changed` and the verify delta. Files that an external step wrote go in `files_written` with sizes. A failure says `stopped at step n; steps before it ran and stay (undo takes back the design steps; files are not taken back)`.
5. **Refusal hints in scripts.** In `host.rs:363`, `:395`, `:400` replace the empty hint with `run it as a plan step: do {plan: [{command: "<name>", args: {...}}]}` (the real name; `args` from `kelvin.help(name)`'s first required argument when it has one). A `Route::Project` operation gets the same text. For `COMMANDS` entries that script refuses because of a download, keep the existing "use kelvin.parts.import" pointer in the cause and add the plan form as the hint only when the command can run as a step.
6. **Search.** In `engine_docs()` add `PROJECT_OPS` and `VCS_COMMANDS` with `via: "plan"` for every operation whose route is `Step` or `Project`, and keep `via: "edit"` for ordinary commands as today (A2a renames what the hint syntax calls them). A `search` hit for a refused operation prints the plan form. Why: today `search "import netlist"` finds the command and the agent then fails on call.
7. **Recipe rows** (rule 1 of AG0): one row each in `recipes.tsv` for "import a netlist", "compare with the last commit", "list project templates" and "use a design block", each a plan with generic names. No row names a benchmark part.

## Proof

| Finding | Before (watch it fail) | After |
| --- | --- | --- |
| AG-01 | `kelvin mcp` on a corpus project (a copy, in the stream's scratch folder), `do {plan: [{command: "project.templates"}]}`: error "not allowed in a script" or "unknown command". Same for `vcs.log` and `board.import_netlist` with a netlist from the corpus | the three plans return their data in `steps`; the same call inside `code` fails with the plan form in the hint |

New tests, each broken by one line:

- `a_plan_step_that_a_script_refuses_runs_as_its_own_step` (guards a contract: the `do` API). Mixed plan: a design step, then `project.templates`, then a failing external step. Expects three entries in `steps`, the design change in the undo stack as one step, and "stopped at step 3". Break: make the splitter treat every step as `Route::Script`; the test sees the old refusal.
- `a_file_outside_the_project_is_refused_below_level_all` (guards a sandbox limit). A `board.import_netlist` with `netlist: "../x.net"` and a symlink that leaves the folder, at `project` and at `all`. Break: drop the containment check; the `project` case passes the step.
- `the_refusal_in_a_script_names_the_plan_route` (pins AG-01, the empty hint). Break: restore the `""` hint.
- `search_finds_project_and_git_operations` (logic no gate reaches, hand expectations): `search("archive the project")` ranks `project.archive` first; `search("commit history")` returns `vcs.log`; `search("import eagle")` returns `project.import`. Break: remove `PROJECT_OPS` from `engine_docs`.

Gate runs: `cargo xtask oracle` kinds that touch `engine_docs` are not affected; no oracle applies. Run `cargo test -p kelvin-ax -p kelvin-plugins -p kelvin-cli` in the stream's build directory. Report real numbers.

## Out of scope

- The levels and how the flag is read: A7c. The simulator's result shape and job: A6b. `project.new` and `project.create`: A3a.
- Allowing these operations inside `code`: no. A script has no file system on purpose (`kelvin.d.ts` header); steps keep the review point (the app's proposal) intact.
- The legacy tool surface and `--full-tools`.

## Owner decisions

None beyond AG0 D1 (the default level). If D1 is `all` the gate of step 3 never refuses below `all`; the code is the same.

## Dropped

Nothing. I did not read the body of `edit` in `crates/ax/src/ax/mod.rs` (`facade::edit`); step 2 assumes it accepts one call with a file argument as the legacy surface does. The executor reads it first and, if it refuses file commands in some mode, says so in the progress file before going on.
