# A7d The run in the app: what the agent is doing, apply and review at the end, undo the run

| | |
| --- | --- |
| Track | Agents, second pass |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group A-3 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5: a mode that applies an agent's change before the person has looked at it changes the safety story of the app; it needs judgement and scene review. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group A-3 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: orchestrator; the scenes are judged against `docs/design-bar.md` |
| Size | L, about 1,200 changed lines (about 600 code, 600 tests and scene seeds) |
| Depends on | A7a (the default surface, so the verbs are known), A7b (the run, `undo_run`, `changes`), A7c (the level), U1a (dialog shell, for the choice), W4A (one feedback system, for the toasts) |
| Blocks | none |
| Owns | `crates/app/src/shell/attach.rs` (`agent_call`, `settle_proposal`, the activity text), `crates/app/src/shell/agent.rs` (presence, a run card), `crates/app/src/shell/history.rs` (run label), `crates/app/src/shell/keymap.rs` (two actions), `crates/ax/src/do_tool.rs` (the optional `why` argument), scene seeds for `--snap` |
| Shares | `attach.rs` with S3f (cancel), O3b (the agent moment), A7a; `agent.rs` with O3b; `keymap.rs` with T2a (new actions go through its table) |

## Outcome

- The presence line says what the agent is doing in words the person understands ("Moving 6 capacitors near U3", "Running the check", "Reading the schematic"), not the tool's name ("execute", `attach.rs:213`). The text comes from the agent's own `why` (an optional argument of `do`, at most 80 characters) or, when it is absent, from what the call changed or read: the description of its calls (`describe(&calls)`, used by the toast at `attach.rs:660`) and, for a read, the verb name.
- A choice in the agent bar's settings: **Review each change** (today: every changing call is a proposal) or **Apply, review at the end**. The second applies each call to the open design as it comes, as the agent's change, and shows a **run card**: what the run changed (the change list of A7b: counts and items), the before and after picture, **Keep** and **Undo run**. Nothing is saved to disk in this mode until the person saves; an agent's `save` is itself held for the person's accept.
- **Undo run** takes back the whole run in one undo step (`undo_run`, A7b) and stops at a change by the person with a toast that says so. History shows the run as one line with the agent's name and the number of steps (`history.rs:44,134`).
- A run of 40 calls is 1 decision in the second mode instead of 40.

## Findings covered

| Id | Sev | One line | Anchor (commit `defff1147`) |
| --- | --- | --- | --- |
| AG-11 | S1 | every changing call is its own proposal; no "apply, review at the end"; no undo of a whole run | `crates/app/src/shell/attach.rs:632` `settle_proposal`; `crates/engine/src/core/mod.rs:890` `merge_undo_since` (used only by the plugin runner, `app/src/shell/plugin_runner.rs:431`) |
| AG-12 | S3 | the presence line shows the tool's name | `attach.rs:213-216` (`activity = tool.replace('_', " ")`); `agent.rs:34` `presence` |

## How the code works today

- An attached call arrives as `Event::Call {session, tool, args, reply}` (`attach.rs:216`). `agent_call` (`:307`) sends `execute` and `plugin` to `plugin_agent_call`, applies the outside-file bar (`outside::barred`), answers queries directly and turns a changing call into a `Pending` proposal: the call's reply waits until the person accepts or rejects (`settle_proposal`, `:632`). On accept it applies with `outside::apply_for_agent(engine, calls, Author::Agent, named)` and replies; on reject it replies with a refusal that names the next step ("ask the user what to change"). A stale proposal is shown again against the new design (`:650-660`).
- The activity string is the tool's name (`attach.rs:213-216`); `agent_status(activity)` stores it (`:300`); `presence` (`agent.rs:34`) draws "name, activity, elapsed" with "Waiting for your review" while a proposal is open; the proposal card is `agent.rs:72` (`answers`, Accept and Reject, with a "stale" variant); the ghost diff on the canvas is `start_ghost` (`attach.rs:578`).
- History shows the author (`history.rs:44,134`), Stop Agent is a keymap action (`keymap.rs:995`), and an agent takes back only its own change (`ax/edit.rs:618`).
- A script call (`execute`) goes through the plugin runner in `Mode::Park` (`app/src/shell/plugins/agent.rs:56`): the script runs, the result is parked, and the person decides (`Change::Parked`, `settle_parked`).

## Work, in order

1. **The words.** Add `why` (optional text, at most 80 characters, truncated not refused) to the `do` schema and pass it down as an argument of the inner call. In `agent_call` build the activity: `why` if given; else the verb of the call: for `execute` the first `kelvin.<noun>` or `apply` command name in the code is not reliably parseable, so use what the call is known to have done after it ran (the description of its diff: "Moved 6 items", `describe`) and, before it ran, "Working". For `render` "Looking at the board", for `search` "Looking for a command", for `open` "Opening the design", for `check` "Running the check". Keep the table of these in one place (`agent.rs`), with a test per entry pinned to the tool names of the default surface.
2. **The mode.** `doc.agent.mode: Review | ApplyThenReview`, stored with the agent bar's settings (`agentbar/store.rs`), default `Review` (today's behaviour). In `ApplyThenReview`, a changing call applies at once through `outside::apply_for_agent` with the run id (A7b), the reply is sent, and the run card is updated. The card is a small panel under the presence pill: counts from `changes::since(Disk)`, the strip picture from `render {changes}`, **Keep** (close the card; the changes stay as they are in the open design) and **Undo run** (`undo_run`). The agent's `save` in this mode stays a proposal.
3. **Safety rules of the mode.** (a) A call that the level (A7c) would refuse is refused before it applies. (b) The mode applies nothing for `plugin` calls that write files; those stay proposals. (c) If the person edits while a run is open, the card says "You changed the design during this run"; `Undo run` then stops at the person's change (A7b). (d) Stop Agent (`keymap.rs:995`) stops the next call and leaves what was applied; the card stays.
4. **History.** The entries of a run show as one expandable line "name, n steps" (the label of the folded entry of A7b), with the run's change list on hover.
5. **Keymap.** Two actions through the table of `keymap.rs` (so the palette, the menu and the shortcut sheet agree: T3d): `KeepAgentRun`, `UndoAgentRun`.
6. **Scenes.** Seeds for `--snap`: presence with a `why`; the run card with a 12-item change; the stale card; dark and light; narrow width. The executor opens each PNG and judges it against `docs/design-bar.md`, and lists the files.

## Proof

| Finding | Before | After |
| --- | --- | --- |
| AG-11 | a 40-call job needs 40 accepts; no undo of the run | one decision in `ApplyThenReview`; `Undo run` is one step |
| AG-12 | the pill says "execute" | the pill says what the call does |

- `an_undo_run_takes_back_every_step_and_stops_at_a_persons_change` (pins the safety rule; engine part is A7b's test, the app part is the wiring): in a scene with three agent steps and one by the person, `Undo run` takes back the steps above the person's and leaves the rest with a toast. Break: ignore the author check.
- `apply_then_review_never_writes_a_file_until_the_person_saves` (guards the user's files): an agent `save` in the mode is a proposal; no file changed while the card is open. Break: let `save` pass.
- `the_presence_line_never_shows_a_tool_name` (pins AG-12: for each tool of the default surface the text is not the tool's name). Break: remove one entry of the table.
- Scenes as in step 6.

## Out of scope

A live second view of the agent's reads (the presence text and a highlight are enough). A per-item "accept some" review (the run card keeps or undoes the run; a person who wants less accepts per call in `Review` mode). A diff between two runs.

## Owner decisions

The default mode. Recommended and default: `Review each change`, because it is what the app does now; a person who runs long jobs picks the other. The owner may prefer the new mode as the default for new projects; that changes what a first-time user sees and is a taste call.

## Dropped

Nothing. Not verified: how `plugin_agent_call` parks a script's result (`attach.rs:307-330` and `plugins/agent.rs:56` show the call, not the settle path); the executor reads `settle_parked` first and writes down how an applied script differs from a parked one.
