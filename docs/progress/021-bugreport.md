# Lane 021-bugreport

Branch `021-bugreport`, PC seat `seat-app4`. Pictures: `~/kelvin-build/021/bugreport/` (round 1 in `snaps/`, round 2 in `snaps2/`). Owner approved on 2026-12-19, both delivery paths ("do both").

## Design (round 2, after the critique `review/critique-1.md`)

- Menu label "Report a problem"; action id `common.SuiteControl.reportBug` unchanged. Deviation entry in `docs/deviations.md`.
- Surface: `crates/app/src/shell/palette/report.rs` plus `report/{facts,draft,gh,agent,view,scenes,tests}.rs`. Stages: `Ask`, `Drafting`, `Draft`, `Checking`, `Confirm`, `Filing`, `Filed`, `Failed`, `Unknown`. With AI off or no agent the surface opens at `Draft`, with no agent wording.
- Problems: Kelvin has no log file. `feedback.rs` records a structured `Problem` (kind, id of the last command run, allowlisted error class, count, document, note) for each refusal, failed save and failed load; repeats are counted. The report lists only the summary. The note (free text with file, reference and library names) is added only when "Include my board details" is ticked and only for a problem of the document the report was opened from. Each problem row can be removed, the whole section can be left out.
- Redaction: home folders (any spelling), the user name, other users' folders, network paths, other absolute paths, e-mail addresses and token-like words.
- Agent drafting has no tools: `Agent::launch_text` (Claude: `--strict-mcp-config --tools ""`; Codex: the sandbox settings without `mcp_servers`; Droid cannot be tool-less and is not offered). The prompt goes on stdin and holds the person's line and the facts as plain text; board details only when ticked. Unticking the box throws away a draft written with them and stops a run in progress. Enter in the first field does not start the agent.
- gh: found as a native `gh.exe` on Windows. Pressing "Review and file" runs `gh api --hostname github.com user --jq .login`; the account is shown on the confirm step. Filing runs `gh issue create --repo github.com/hridaya423/kelvin --title <t> --body-file -` with the text on stdin and one deadline over the whole run. The returned address must be an issue of that repository. A timeout, a stop or a missing address is an unknown outcome: "Back to draft" waits for "Check GitHub". When no account can be named only the browser path is offered.
- Draft lifecycle: the draft is kept in memory per document (`palette.report_drafts`), restored on reopen, cleared by "Discard draft" or a filed issue. Esc follows the stage (Back, Stop, close).
- Browser: a review step shows the exact text; "Open on GitHub" opens the page (whole address, title included, capped at 7,000 characters); "Copy report" is the only thing that writes the clipboard; a failed launch says so.
- Version line uses `CARGO_PKG_VERSION`; KiCad compatibility is its own line.

## Round 3 (after critique-2)

- Document identity: `feedback::identify` keys notices, drafts and consent by the board file (`DocId::File`), or by a number unique to that open when nothing is saved (`DocId::Unsaved(engine_nonce)`). Never the folder. Problems carry stable ids; removal is by id; a repeat gets a new id.
- Return in the line field is consumed (`on_submit`). The recipient and scope sentence is pinned above the footer (`Body::Pinned`), beside the agent button, visible at 960x640.
- Consent withdrawal keeps the text. `Report::quarantined` (draft written with board details, box now off, text unchanged) blocks the link, the browser, the clipboard, gh review and filing; an edit, the box ticked again or "Draft again" lifts it. The facts sent to the agent are frozen while it works (toggles and removals do nothing in `Drafting`, the facts are read-only there). A failed redraft never replaces the person's text.
- gh: never killed (`run` detaches; waiter thread reaps the process). Account from `gh auth status --hostname github.com --active` (exactly one entry, marked active). `gh::file` reads the account again right before `issue create`; a change returns to Confirm with the new login. Nonzero exit after the report was handed over is Unknown unless the output shows a refusal before sending. `Check GitHub` is now "Open issue list": unlocked only when the browser opened, reset at each filing attempt. A detached filing shows "still running" with Open on GitHub. A stopped or late account lookup leaves browser delivery only.
- Isolation: Claude drafts with `--setting-sources ""`, `--settings {"disableAllHooks":true}`, `--strict-mcp-config`, `--tools ""`, `--no-session-persistence`; Codex adds `--ephemeral` (user config, hooks and tools were already off). Agents from `agents.json` (program and env overrides) never draft. Manual and deviation text say exactly this.
- Windows: `gh::find` looks for `gh.exe` in each PATH folder in order; shims are never looked at.
- Escape: the dialog's modal close is the stage-aware `escape` (Back from the review, Stop while drafting or waiting, close on the draft). Close button and the X close/step as before; tested with real Rune key events.
- Review step: Open on GitHub shows the title and body the address carries (`Link.title`, `Link.body`) and says when it was cut.
- Redaction: `path=/srv/...` and `file:/...`, `qa@example.invalid.`, and the value after `password:`-style labels.
- Nits: Unknown no longer repeats "Check GitHub" (button "Open issue list"); the draft fixture no longer mentions board details.
- Mutation runner `mutate_r3.py` backs up only the mutated file, restores it by copy and checks a hash; no `git checkout`.

## Evidence (PC seat-app4, debug build)

- `cargo test -p kelvin-app --bin kelvin-app palette::report`: 30 passed (`report::tests` 14, `report::flow_tests` 16). First run: 27 passed, 3 failed, all test faults (focus lookup on the wrapper, opener not recording, Escape during the account lookup is a different outcome than during `issue create`).
- Mutations: 58 isolated, each killed (`r3-mutations.log`, `r3-mutations-b.log`). Survivors found and fixed: G8 (a redundant reset, removed), V3 (the cut hint was not asserted, now it is). G5/G13 first failed to compile and were redone.
- Wider filters `shell::agentbar shell::view_action_tests shell::feedback shell::palette shell::keymap shell::web_help shell::workspace::tests shell::menu`: 156 passed, 0 failed, 7 ignored.
- `python3 ~/kelvin-build/021-size-check.py`: 0 over.

## Pictures (round 3, `snaps3/`, 12 scenes x 2 sizes x 2 themes)

Opened and judged: form, facts, quarantined, unknown, confirm at 960x640 light; facts and drafting at 960x640 dark; the 1440 set from round 2 (`snaps2/`) is unchanged in layout. At 960x640 the provider sentence sits right above the footer, in view. Quarantined scene shows the block and the reason on the disabled primary.

## Left

- No click-through of the real window with a real `gh` or a real agent (fakes stand in); never post a real issue.
- `offered` hiding a configured agent has no test of its own (`launch_text` refusing it is tested).
- Not run by me: whole-crate suites, xtask slop checks, scene harness.
