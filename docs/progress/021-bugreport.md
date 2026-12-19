# Lane 021-bugreport

Branch `021-bugreport`, PC seat `seat-app4`. Pictures: `~/kelvin-build/021/bugreport/`. Owner approved on 2026-12-19, both delivery paths ("do both").

## Design (decided here, no questions asked)

- Menu label "Report a problem" (keymap row and `HELP` menu `L(...)`); action id `common.SuiteControl.reportBug` unchanged. Deviation entry in `docs/deviations.md`.
- Surface: `crates/app/src/shell/palette/report.rs` plus `report/{facts,draft,gh,agent,view,scenes,tests}.rs`, a dialog in the palette slot (`s.palette.report`, like About). Stages: `Ask` (only with AI on and an agent offered: one line, board box, facts), `Drafting`, `Draft` (title, description, board box, facts), `Confirm`, `Filing`, `Filed(url)`, `Failed(error)`. With AI off or no agent the surface opens at `Draft` with empty title and description and no agent wording.
- Facts: version, system, graphics adapter (`Feedback.graphics`, set from the compositor's first frame), last problem, up to 50 recent problems; board file name and item counts only when ticked. Everything passes `Identity::redact`: home folder (all spellings, any case) becomes `~`, the user name becomes `<user>` (whole word), emails and token-like words are scrubbed. The person's own title and body are redacted when they are sent (`Report::outgoing`), the agent's reply and the fallback title when they enter the draft.
- There is no log file in Kelvin (it logs to stderr with `eprintln!`). The "log" is a ring of the last 50 notices of kind Refusal, SaveFailed and LoadFailed (`Feedback.problems`, recorded in `State::say`); "last refused or failed command" is its newest line.
- Agent run: a separate `Process` (not an Agent Bar turn, no conversation entry). `Ask.read_only` adds `--level read` to the `kelvin mcp --attach` arguments, so the server caps the session at Read. With the board box off the run id is denied up front (`Agents::deny`), so the agent's connection is refused. No MCP tool was added. The brief is `draft::BRIEF` plus one sentence about tools, under 600 characters (tested). Reply format: `TITLE:`, `STEPS:`, `EXPECTED:`, `ACTUAL:`; Kelvin appends the facts. A malformed reply, a failed run or a timeout (180 s) falls back to the form with the person's line as the title and a notice.
- Open on GitHub: `issue_link` caps the address at 7,000 characters; a longer body is cut at a character boundary, ends with a note, and the full title and body go to the clipboard (`tx.copy`). The address is built with the existing `escape` of `web_help.rs`.
- File it now: `gh::status` runs on a thread when the surface opens (`gh` found with `find_program` over the agent search folders, then `gh auth status`, 8 s limit). Ready shows File it now as the primary button and Open on GitHub as the second; otherwise Open on GitHub is primary and File it now is not drawn. File it now goes to a confirm step (repository, title, the exact text), then `gh issue create --repo <repo> --title <t> --body-file <tmp>` on a thread, argument vector, no shell, stdin null, 60 s limit; the result becomes `Filed(url)` or `Failed(error)` (with Open on GitHub and Try again). Closing is refused while gh runs, so the new link is never lost. Kelvin reads no token.

## Done

- All of the above; manual page (`docs/manual/window.md`, `site/manual/window/index.html` edited by hand because `site/node_modules` is absent on the Mac).
- Scenes: `report-form`, `report-facts`, `report-drafting`, `report-draft`, `report-draft-manual`, `report-draft-logged-out`, `report-confirm`, `report-filed`, `report-failed` (contract lines added; the scene table got them on one existing line to stay at 2,121 lines).

## Left

- Text in the form is lost when the surface closes (design bar: input is never lost). A later change could keep the draft in the session.
- The orchestrator runs the whole-crate suites and the slop checks.
