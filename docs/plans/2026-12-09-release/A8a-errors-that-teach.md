# A8a Errors that teach: one contract and a sweep of the empty hints

| | |
| --- | --- |
| Track | Agents, second pass |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group A-2 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Ember 1.1: a mechanical sweep with a fixed contract and a table of examples that a test runs; a package of many small edits that need patience, not design. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group A-2 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: orchestrator (reads the 30 rewritten strings and the test) |
| Size | M, about 900 changed lines (about 450 strings and code, 450 test table) |
| Depends on | A2a (the hints that name tools that exist). Soft: A3c (more typed names to point at; the sweep uses the `kelvin.d.ts` that exists, and A3c's rows are added when it lands) |
| Blocks | A8d (the `document` message uses the contract), A9d |
| Owns | `crates/plugins/src/error.rs` (the `Failure` constructors), `crates/plugins/src/host.rs` (lines 116, 339, 363, 388, 395, 400 and the neighbours), `crates/plugins/src/outputs.rs`, `crates/plugins/src/invoke.rs`, `crates/plugins/src/stitch.rs`, `crates/ax/src/do_tool.rs` (hint strings), `crates/engine/src/ax/check.rs`, `crates/engine/src/ax/edit.rs`, `crates/engine/src/ax/find.rs` (strings only), `crates/cli/src/mcp.rs:85` (unknown tool), `crates/plugins/src/error_tests.rs` (new: the table) |
| Shares | strings with U3c and U3e (display names and errors; those packages own the user's words, this one the agent's); `host.rs` with A6a (the three refusal hints are A6a's, this package takes the rest) |

## Outcome

- Every failure that an agent can see has three parts: **cause** (what was wrong, in the agent's terms), **fix** (what to do), and either **choices** (the valid names or values, at most 8, nearest first) or **a callable example** in the syntax of the surface the agent is on (`kelvin.x(...)` in a script, `do {plan: [...]}` in a plan).
- The 7 C and 5 D strings of the grade in `AG0` section 4 become A or B. No `Failure::new` of the agent-facing crates has an empty hint (today 57 of about 180 sites have; the executor counts again with the command in step 1).
- A bad call to a typed operation says which argument, what type it wanted and what it got, and shows the signature from the typed API, instead of the raw serde text (`host.rs:116`).
- Hints never name a tool that the session lacks (the default surface has four).
- A test runs 30 seeded bad calls and fails if the reply does not teach: a hint is present, names an existing verb, and the example in the hint runs without the same error.

## Findings covered

| Id | Sev | One line | Anchor (commit `defff1147`) |
| --- | --- | --- | --- |
| AG-13 | S2 | of 30 sampled error strings 12 are A, 6 B, 7 C, 5 D; 57 of about 180 failure sites have an empty hint | `AG0` section 4 (rows 12, 14, 16, 20, 22 to 25, 27, 29, 30); `crates/plugins/src/error.rs:6-18` |

## How the code works today

- `Failure {error, target, cause, hint}` (`plugins/src/error.rs:6-13`); `hint` is omitted from the JSON when empty (`skip_serializing_if`). So an empty hint is a failure that ends in the cause.
- The worst five, from the grade: `host.rs:116` (`parse`: "bad arguments" with the serde text, no hint), `host.rs:339` ("unknown operation", empty hint, no list of operations), `host.rs:363,395,400` (file, simulator, Git refusals with empty hints; A6a owns these three), `host.rs:388` ("nothing to apply", empty hint), `cli/src/mcp.rs:85` (an unknown tool name is a protocol error `-32602` with no list of the tools). The C strings: `check.rs:352`, `units.rs:149`, `edit.rs:607` (names the tool `edit`, which the default surface lacks), `do_tool.rs:387`, `outputs.rs:47` (the operating system's text), `invoke.rs:120`.
- Good examples to copy: `names.rs:265` ("U3 has no pad 15", "its pads include 1, 2, ..."), `edit.rs:53` (nearest command name and a `search` call), `handles.rs:60` (the longer handles as choices), `do_tool.rs:96` ("Example: do {code: ...}"), `outputs.rs:88`.
- The engine has the data for choices: `engine_docs()` (`ax/reference.rs:28`) lists every verb with its arguments; `kelvin.d.ts` has the signatures; the nearest-name function of `edit.rs:53` exists.

## Work, in order

1. **Count and list.** Run `rg -n 'Failure::new\(' crates/plugins/src crates/ax/src crates/cli/src | rg ', ""\)'` and list every site in the progress file with its file and line. This list, not the number in this plan, is the work.
2. **The contract in code.** Add `Failure::teaches(&self) -> bool` (hint is not empty and is not the cause repeated) and two builders: `Failure::choices(error, target, cause, fix, &[names])` which appends "choices: a, b, c" with at most 8 names, and `Failure::example(error, target, cause, fix, example)`. They are thin: one string join each. A `Failure::new` with an empty hint stays possible for a failure where nothing can be said (a closed pipe); those are listed by name in an allow list that may only shrink (the pattern of `xtask/checks/`).
3. **The five D strings.** `host.rs:339`: list the operations whose name is near (the nearest-name function) and the call `search {query: "<name>"}`. `host.rs:116`: name the argument, the wanted type and the signature from the typed API (`kelvin.d.ts` is compiled into the plugin crate; read the member's line by name: a small function that returns the one-line signature of `kelvin.<op>`). `host.rs:388`: "pass at least one call: kelvin.apply([{command: \"item.move\", args: {...}}])" with a real command name. `cli/src/mcp.rs:85`: an unknown tool answers as a tool error (`isError: true`) with the list of the tools of the session, so the model sees it as text; keep the `-32602` for a request that is not a tool call at all. The file, simulator and Git refusals of `host.rs:363,395,400` are A6a's: do not touch.
4. **The seven C strings.** `check.rs:352`: "no check ran on revision N; run kelvin.check() first" (a callable example in script syntax). `units.rs:149`: "x is not a whole number; the value is 12 or 12.0, not 12.5 or "12"". `edit.rs:607` and the `undo` hints: name `do {undo: "undo"}` on the default surface and the tool name of the legacy surface only when the session is legacy (the session's surface is known to the caller; pass a flag, do not guess). `do_tool.rs:387`: "nothing was written; fix what is named, or pass save with verify: none to write anyway" (AXT-10's rule; check what A2a changed). `outputs.rs:47`: the operating system's error plus the path in project terms and the fix ("close the file in another program, or pick another name"). `invoke.rs:120`: the parameter's name, type and a call with it filled in.
5. **The sweep.** Every other site of step 1: write the fix, and a choice list or an example where the failure is about a name, a value or a shape. Read each failure's call site before writing; a hint that is wrong is worse than none (the D grade).
6. **The seeded test.** A table of 30 bad calls (the 30 strings of the grade, each as the call that produces it) in `error_tests.rs`. For each: run the call on a small fixture design; the reply must have `hint`; every identifier of the form `kelvin.x` or `do {...}` in the hint must exist in the typed API or in `engine_docs()`; the example, run again on the same fixture, must not fail with the same error. Trap: an example that names a part of the fixture, not of any benchmark (rule 2 of AG0 section 7).
7. **The allow list.** `xtask/checks/empty-hint.txt` (the sites that stay empty), checked by a gate that fails on a new empty hint and on a stale entry.

## Proof

| Finding | Before | After |
| --- | --- | --- |
| AG-13 | 12 A, 6 B, 7 C, 5 D; 57 empty hints | 30 of 30 are A or B by the test's definition; the allow list is smaller than 10 |

- `thirty_bad_calls_each_teach_and_the_example_runs` (pins AG-13; checks logic against an expectation that is not the code under test: that the hint's own example is callable). Break: write a hint example that names a verb that does not exist; the test fails.
- `no_new_empty_hint_is_added` (a gate in `xtask`, not a unit test): fails on a `Failure::new` with `""` outside the allow list.
- By eye: the executor runs the five D calls through a real `kelvin mcp` session and reads the replies. One line each in the progress file.

## Out of scope

The user's dialogs and messages in the app (U3c, U3e). The refusals of A6a. A typed error code for each failure (the `error` field is the code; a closed list of codes is AG-21's cousin, deferred).

## Owner decisions

None.

## Dropped

A localisation of agent errors: none. Not verified: that the typed API's signature lines can be read by name at run time (`kelvin.d.ts` is a text file: the executor checks how `search {query: "kelvin.find"}` of A3c finds a member and reuses that).
