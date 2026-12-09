# O3d The AI switch: Kelvin without any AI

| | |
| --- | --- |
| Track | First run |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group O-L (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5: one setting that must reach every agent surface of the app; a missed surface breaks the promise "no AI at all". The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group O-L (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: orchestrator |
| Size | M, about 500 changed lines |
| Depends on | O2a (the question on the first-run screen), O2b (the ledger), O3b (the Preferences page and the offer) |
| Blocks | none |
| Owns | `crates/app/src/ai_switch.rs` (new), the `ai` key of the ledger section in `kelvin.json`, two palette commands, one row on O3b's Preferences page |
| Shares | `crates/app/src/shell/agentbar/mod.rs` and `view.rs` (the bar does not mount when AI is off), `crates/app/src/shell/attach.rs` (the listener does not start), `crates/app/src/shell/keymap.rs` and `palette.rs` (agent commands are not listed): one guard at each place, append only. A7a (the app agent on the default surface) adds agent surfaces: each of them reads the same function. |

## Outcome

- A user who answers **No AI** on the first run gets a Kelvin with no agent bar, no agent command in the palette or the menus, no agent key, no agent offer, no proposal UI, and no listener for agents: the app opens no port for them and writes into no other program's files.
- A user who answers **Use AI agents** gets what the first run promised: Kelvin's entry in every agent found, the bar on `Ctrl J`, the offer of O3b.
- The answer can be changed at any time: **Turn AI on** and **Turn AI off** in the palette (the only two agent commands that are always listed), and one switch at the top of the Preferences page **Agents outside Kelvin**. Turning it on later offers to connect the agents found (nothing pre-selected, O3b's page); turning it off asks once whether Kelvin's entries should be removed from the other programs' files, lists the files, and removes them only on a yes.
- The owner's words (2026-12-09): "no i dont want ai to be part of it at all, in that case we just turn off mcp and hide agent bar simple yes? just for preference yk some people still boomers."

## Findings covered

| id | severity | one line | current anchor |
| --- | --- | --- | --- |
| (owner order, no audit id) | S2 | There is no way to use Kelvin with every AI surface off | `crates/app/src/shell/agentbar/mod.rs` (the bar always mounts), `crates/app/src/shell/attach.rs:26` (`listen` is always started), the agent commands in `shell/keymap.rs` and `shell/palette.rs` |

## How the code works today

Read these before any edit; the line numbers are from 2026-12-09 and may have moved.

- The agent bar lives in `crates/app/src/shell/agentbar/` (`mod.rs`, `view.rs`, `scenes.rs`); `shell/agent.rs` runs the agent process; `shell/attach.rs` holds the attach server (`pub use wire::{Event, Listening, PORT_VAR, Token, listen, port}` at line 26; `listening` at line 92 stores the port and the token) through which `kelvin mcp` reaches the open app.
- The agent commands and keys are registered in `shell/keymap.rs` and listed in `shell/palette.rs`. Find them all with `grep -rn "agent" crates/app/src/shell/keymap.rs crates/app/src/shell/palette.rs crates/app/src/shell/menu*.rs`.
- The first run stores its answer in the ledger (O2b: the section `onboarding` of `kelvin.json`, written through `update_notice::remember_in`).
- The MCP server itself is the `kelvin mcp` command of `crates/cli`. Another program starts it only when its config names Kelvin. With no entry written, nothing starts it. A user who runs `kelvin mcp` by hand in a terminal still gets a server: that is their own act and this package does not block it.

## Work, in order

1. **One function.** `crates/app/src/ai_switch.rs`: `pub fn on() -> bool` reads the ledger's `ai` key once at start and after each change (a field on `State`, not a global). A missing key means on for a user who came from 0.1 (they had the bar) and is set by the first run for a new user. `pub fn set(state, on: bool)`.
2. **The guards.** With AI off: the bar does not mount and its key does nothing; the attach listener is not started (and is stopped when the switch goes off while the app runs: close the listener, drop the token); every agent command is left out of the palette, the menus (W1B) and the key list; O3b's offer and first-use state do not run; the proposal UI of A7a does not appear. Make the list of guarded places from the grep above and name each in the PR text.
3. **The two commands and the switch.** **Turn AI off** and **Turn AI on** in the palette (app commands with no engine part, registered like `Action::SwitchKeymap`). The same switch is the first row of O3b's Preferences page, label **AI agents**, sentence **Off: no agent bar, no agent commands, and Kelvin accepts no connection from an agent.**
4. **Turning off removes on request.** A confirm in the app's confirm family (U2e): title **Remove Kelvin from your agents too?**, body: the list of files with a Kelvin entry, primary **Remove**, secondary **Keep them**. Removal uses the installer's existing remove path in `crates/ax/src/ax/clients.rs`. "Keep them" leaves the files alone; the entries then start `kelvin mcp` as before, which works on files without the app.
5. **Turning on later.** Sets the key, starts the listener, mounts the bar, and opens O3b's Preferences page with the agents found, nothing pre-selected.
6. **Scenes.** `ai-off-main` (the main window with AI off: no bar, no agent entry in the open palette, typed "agent"), `ai-off-preferences`, `ai-turn-off-confirm`, `ai-on-main`. Judge each against design bar section 8.

## Proof

- **By hand, on the Mac mini, never on the owner's laptop screen:** first run with **No AI**, then: `Ctrl J` does nothing; the palette finds only **Turn AI on** for "agent" and "ai"; `lsof -iTCP -sTCP:LISTEN -P | grep -i kelvin` prints nothing; no file of another program has a newer write time (list the candidate files of `clients.rs` with `ls -l` before and after). Then **Turn AI on**: the bar opens, the listener is there.
- **Test, kind "guards a contract" (the promise that No AI writes nothing and listens to nothing):** `with_ai_off_no_agent_command_is_listed_and_no_listener_starts`: build the shell state with the ledger key off, assert that the palette's command list has no command of the agent group except the two switches and that `attach` holds no port. Mutation: remove the guard in the palette; the test fails. One more, same kind: `turning_ai_off_and_keeping_entries_changes_no_file_of_another_program`, on a temp home with one client config; compare the file bytes.
- **Scenes** of step 6 rendered and judged; list them in the report.
- **Gates:** `cargo xtask comments`, `cargo check --workspace --all-targets`, `cargo xtask theme-check`.

## Out of scope

- The first-run screen itself (O2a) and the Preferences page (O3b).
- Any change to `kelvin mcp` or the agent tools (track A).
- Hiding the word "agent" from the website or the README.

## Owner decisions

1. **What a user who upgrades from 0.1 gets.** As written: AI stays on, because they had the bar and nothing asked them. Without an answer: as written.

## Dropped

None.
