# O3b The agent moment, and connecting agents outside Kelvin

| | |
| --- | --- |
| Track | First run |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group O-L (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5: it changes how Kelvin writes into other programs' config files and decides what the first agent contact looks like. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group O-L (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: orchestrator (writes outside Kelvin's folders) |
| Size | M, about 800 changed lines |
| Depends on | O2a (the agent files move to `connect_agents/` there), O2b (the ledger) |
| Blocks | none |
| Owns | `crates/app/src/connect_agents/` (moved by O2a), `crates/app/src/preferences/` (one new page), `crates/app/src/shell/agentbar/view.rs` and `mod.rs` (first-use state only), `crates/ax/src/ax/clients.rs` (the installer's handling of an existing entry) |
| Shares | `crates/app/src/preferences/pages.rs` (a new page row): other Preferences packages add rows too; append only. `crates/app/src/shell/agentbar/`: the agent-bar packages of other writers (the bar's real-agent verification is L2). Order: O2a, O2b, then O3b. |

## Ruling of 2026-12-09: the first run asks about AI

The owner's order: the first-run screen asks "AI agents: Use AI agents / No AI" (O2a's ruling section has the screen). This changes three things here; the rest of this file stands.

1. **Connecting agents is no longer only a Preferences page.** With "Use AI agents" the first run connects every found agent that has no Kelvin entry. The Preferences page of step 4 stays for later changes and for agents installed later; its first row is now the AI switch of package O3d. On that page nothing is pre-selected, as written.
2. **The offer of step 1** runs only when the ledger says `ai: on`, and its text takes into account that the agents are already connected (it does not offer to connect them again).
3. **With `ai: off`** none of this package's surfaces appear: no offer, no bar, no first-use state (O3d hides them). The installer fix of step 6 is unchanged; the first run depends on it, because it now writes into other programs' files for most users.

## Outcome

- The first agent contact is the Agent Bar (`Ctrl J`), which already starts the user's `claude`, `codex` or `droid` with Kelvin's tools attached and writes no config file. After the user's own board is open, Kelvin tells them once that an agent was found, and the bar's first state offers three things to try, one of which is an edit that arrives as a proposal.
- With no agent on the machine the bar says so in plain words and says Kelvin works without one.
- Connecting agents that run outside Kelvin (the user's terminal, Cursor, Zed) is a page in Preferences, reachable from the palette. Nothing is pre-selected, every row says which file changes, a different existing entry shows old and new, and a row can show the exact change before it is written.
- An existing `kelvin` entry of the wrong type is no longer kept half-edited.

## Findings covered

| id | severity | one line | current anchor |
| --- | --- | --- | --- |
| KNOWN-72 | S2 | Preferences has no page that connects agents; the first-run setup was the only one-click place | `crates/app/src/preferences/pages.rs` has no agents page (`KelvinUpdates` at line 76 is the only Kelvin-specific row). Still true. |
| UI-b5-64 | S2 | Agents pre-checked: pre-consent to writing other tools' config | `crates/app/src/start_wizard/agents.rs:62` `Agents::of` (`ticked: seen.found && seen.link == Link::Absent && exe.is_some()`). Still true until O2a moves the file. |
| UI-b6-02 | S2 | Replace has no consequence and no diff | `start_wizard/view_agents.rs` conflict row. Still true. |
| UI-b6-03 | S3 | Mixed selection glyphs, small icons, checkboxes read as status | `view_agents.rs`, `marks.rs`. |
| UI-b6-04 | S3 | Show files reveals a second list that does nothing | `view_agents.rs` (`Agents.files`). |
| KNOWN-32 (installer part) | S2 | An existing `kelvin` entry of `type: http` keeps its type when `command` and `args` are added; a disabled entry stays disabled | `crates/ax/src/ax/clients.rs:357` is the test helper `file_client`; the writer is `connect` in the same file (line 311 `survey` is the reader). Not traced in the live tree: step 6 starts with a failing test. |

## How the code works today

**Two ways an agent reaches Kelvin.** (1) Inside Kelvin: `agentbar::toggle` (`shell/agentbar/mod.rs:147`) runs `scan`, which looks for `claude`, `codex`, `droid` on `PATH` and in the user's `agents.json` (`agents::detect`, `agents::configured`), and a request starts that program with the Kelvin tools passed on its command line: `shell/agentbar/agents.rs:206` builds `{"mcpServers":{"kelvin":{"type":"stdio","command":kelvin,"args":["mcp","--attach",port],"env":...}}}` and passes it as `--mcp-config` with `--strict-mcp-config` and `--tools ""` (Claude), as `-c mcp_servers.kelvin...` (Codex, line 242) or in a `.factory/mcp.json` inside a work folder (Droid, line 259). Nothing in the user's own config is touched. (2) Outside Kelvin: `kelvin_ax::ax::connect(machine, client, exe, skill, replace)` (`crates/ax/src/ax/clients.rs`) writes a `kelvin` server entry into the client's own config (`~/.claude.json`, `~/.cursor/mcp.json`, ...) and a skill folder, keeping a `.bak` of the old file. `survey` (line 311) reports each client as found or not and its link as `Absent`, `Connected` or `Different(text)`.

The old wizard page for (2) is `start_wizard/agents.rs` (state: `Agents`, `Row`, `Progress`, a background connect that reports through a channel), `view_agents.rs` (164 lines) and `marks.rs` (brand glyphs). O2a moves them to `crates/app/src/connect_agents/` and mounts them as a modal from one palette command.

**The bar's states** (`shell/agentbar/view.rs:262`): no project (`no_project`), no agent (`no_agent`, line 188: "No agent found on this computer ... or to an agent you list in <path to agents.json>"), and the input row. The proposal mechanism is in `BRIEF` (`agents.rs:9`): an edit becomes one proposal the user accepts or rejects on the canvas.

Consequence for this package: the research proposal had the first agent step as "Connect it" with a diff sheet and a config write. That would put a write into the user's Claude config in front of the one agent path that needs no write. The first moment is therefore: offer the bar, write nothing.

## Work, in order

1. **The offer.** A new `agent_offer` check in `shell/agentbar/mod.rs`, run once when the ledger has `first_board` (O2b) with `own: true`, the receipt toast is gone, and 90 seconds have passed since it, or the first checks finished, whichever is earlier. It calls `scan` on the bar's own state (a few `PATH` lookups; run it on the background task the bar already uses, or when the scan is under 10 ms in a release build, inline; measure). If an agent was found and the ledger has no `agent.offered`, raise one toast: **Claude Code is on this computer.** / **Ask it about your board. It sees the board through Kelvin and changes nothing until you accept.** with the action **Open the agent bar** (`Action::AgentBar`). The agent name is the one the bar would choose first (`bar.agent().name`). Record `ledger::record(Agent { stage: "offered" })`. Never again, whatever the answer; the palette still lists **Ask an agent**.
2. **The bar's first use.** In `view.rs`, when `bar.agents` is non-empty, there is a project and `bar.conversation.turns` is empty and the ledger has no `agent.first_message`, show under the input three suggestion buttons (muted text buttons that fill the input and do not send):
   - **Review this board and list the three biggest risks.**
   - **Check the power nets and tell me what looks wrong.**
   - **Try an edit: add a ground pour on the bottom layer.** (arrives as a proposal; label the button text, not a tooltip: "arrives as a proposal you accept or reject")
   Decision: three, with exactly one edit, because the research's goal is that the user's first agent experience of a change is a proposal they can refuse (Wroblewski, "observe then refine"), and a read-only review first removes the fear. Enter sends the filled text, as it does for typed text. On the first send call `ledger::record(Agent { stage: "first_message" })`; when the first proposal is accepted, `Agent { stage: "first_accepted" }` (find where `ghost` proposals are accepted, `shell/ghost_diff.rs` and `agentbar/mod.rs`, and add one call). Trap: the three texts are copy, keep them in one `const` with the other bar strings; they are not a command list.
3. **No agent.** Rewrite `no_agent` (`view.rs:188`): title **No agent found on this computer.** body **Kelvin works without one. To use the bar, install Claude Code, Codex or Droid, or list another agent in the file below.** then the path in mono, then **Look again** (exists) and **Connect agents outside Kelvin** (opens the Preferences page of step 4). On Windows Codex is withheld (`agents.rs:156` `CODEX_UNFENCED_ON_WINDOWS`); when `withheld` is set show its sentence as a muted second paragraph, as `problem` already does.
4. **The Preferences page.** New page **Agents outside Kelvin** in `preferences/pages.rs` (read how `Row` variants and `PAGES` work; if the typed rows cannot hold a custom list, add one `Row::Custom` whose view calls `connect_agents::view` and keep that the only exception). Content, from the moved `view_agents.rs` with these changes:
   - One list, every known client (`Client::ALL`) in one row each, found or not. Left: brand mark in a 20 px box (`marks.rs`), name, and the files it would change as 11 px mono secondary text under the name (**~/.claude.json and ~/.claude/skills/kelvin**). Right edge, one state element only: **Connect** (button) when found and absent; **Connected** (text with a tick) when linked; **Replace…** when a different entry exists; **Not found** (muted, with **Look again** once at the top of the list) when not on the machine. No checkboxes anywhere, and nothing connects except a press on its own row's button. This removes the pre-ticked default (UI-b5-64), the three meanings of the left mark (UI-b6-03) and the second list (UI-b6-04).
   - **Replace…** opens an inline two-line explanation in the row: **Cursor already starts kelvin-old from ~/.cursor/mcp.json (/usr/local/bin/kelvin-old mcp). Replace it with this Kelvin?** and the buttons **Keep existing** and **Replace in ~/.cursor/mcp.json** (UI-b6-02). A `.bak` of the old file is already kept by `connect`; say so in the row: **The old file is kept as mcp.json.bak.**
   - **Show the change** (text button under a found row): expands the exact lines that will be added, read from a new `kelvin_ax::ax::preview(machine, client, exe, skill) -> Preview { file, before: String, after: String }` that produces the new config text without writing (refactor `connect` so the text is built in one function that both call; do not duplicate the JSON shape). Show before and after in two mono blocks, 12 lines at most each.
   - A block at the top, `note` style: **Kelvin's own agent bar (Ctrl J) needs none of this.** with the cap glyphs of `Action::AgentBar` and **Connect an agent here only if you use it outside Kelvin.**
   - The command line for any other agent stays: **kelvin mcp --attach** with a Copy button (exists in the old page).
   - Keep the background connect and its progress/failed states of the old `Agents` code unchanged.
5. **The palette command** of O2a (**Connect an agent outside Kelvin**) now opens Preferences on this page instead of the modal; delete the modal mount.
6. **The installer.** `crates/ax/src/ax/clients.rs`: write a test first, `a_kelvin_entry_of_the_wrong_type_is_a_different_entry_and_a_disabled_entry_is_not_connected`: config with `"kelvin": {"type": "http", "url": "..."}` for Cursor and Factory/Droid; today `connect` adds `command` and `args` and keeps `type: http`, which the client then rejects (KNOWN-32). Expected: `entry_link` returns `Different`, `connect` without `replace` refuses (as the `theirs` case in `file_client` does), with `replace` writes a clean stdio entry. A `"disabled": true` entry is `Different` as well. Break the new check, watch the test fail, restore.

## Proof

- Before: render `start-wizard-agents` (old scene, until O2a deletes it) and note both rows pre-ticked; or read `agents.rs:62`. After: render `preferences-agents` (found Claude Code and Cursor, Zed not found, Cursor with a different entry): no row is ticked, the Cursor row shows the two-line replace explanation, states sit at the right edge.
- KNOWN-72: from the palette, run **Connect an agent outside Kelvin** and reach the page without the first run. Scene `preferences-agents` is that page.
- Bar: scenes `agent-bar-first-use` (three suggestions, the third naming the proposal), `agent-bar-none` (new copy), and `agent-offer-toast`.
- Installer: the test of step 6, kind: pins a bug that the ledger names (KNOWN-32). A second test, `preview_shows_the_text_that_connect_writes` (contract: what is shown is what is written: run `preview`, then `connect` into a scratch home, compare the file text to `after`).
- Reviewer must see: no pre-ticked row, the file path under each name, the replace row naming file and old value, the bar's first-use state not covering the board.

## Out of scope

Real-agent verification of the bar with `claude`, `codex` and `droid` in a window (L2 rows 4 to 6). Droid's project-entry precedence (KNOWN-33, L2). Codex on Windows (KNOWN-50, L2 rows 5 and 18). The `--attach` path end to end (KNOWN-29, L2 row 7 and L3). Agent surface faults (the AXT list, the AX packages). The first screen (O2a).

## Owner decisions

1. May the first agent offer appear as a toast after the first board? Recommendation: yes, once, because the owner's bar is a product that explains itself without a tour. Default: yes.

## Dropped

- Research 4.8 steps 1 and 2 ("Connect it", consent sheet with a diff, config write) as the first agent moment: wrong for the in-Kelvin path (nothing is written there). The diff view survives only for the outside-Kelvin page, where a write happens.
- Research 4.8 step 3 "a prefilled read-only prompt with a Go to button on each problem": the bar's brief asks for two or three plain sentences (`agents.rs:9` `BRIEF`) and I found no structured problem list with canvas links in the reply path. The suggestions fill the input; whether the agent's text can link to items is a separate feature.
- Research 21 "guided review with canvas attention": later.

Not verified: that `scan` is cheap enough to run inline; the exact `Row` shape of Preferences pages; how proposals are accepted in code (named from `ghost_diff.rs`); no agent was run.
