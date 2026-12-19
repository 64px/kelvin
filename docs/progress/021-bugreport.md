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

## Evidence (PC seat-app4, debug build)

- `cargo test -p kelvin-app --bin kelvin-app palette::report`: 13 passed. First run: 12 passed, 1 failed (the fallback notice named no agent when no run was held; fixed in `drafted`).
- Each test seen failing alone with one changed line (`~/kelvin-build/021/bugreport/mutate.py`, `mutate_c.py`, logs `mutate.log`, `mutate_c.log`): home folder redaction removed, user-name redaction removed, email scrub removed, board filter `|_| true`, URL cap `if true`, clipboard `None`, reply-form check `if false`, gh `--repo` to `-R`, `File it now` shown for every stage, `ask.read_only` ignored, the run not denied without the box, filing from the draft without confirm, closing during filing allowed, stage always `Ask`, brief padded past 600 characters, the gh timeout removed. The mutations were reverted with `git checkout`.
- Wider filters of the modules I touched: `shell::agentbar shell::view_action_tests shell::feedback shell::palette shell::keymap shell::web_help shell::workspace::tests`: 134 passed, 0 failed, 3 ignored.
- `python3 ~/kelvin-build/021-size-check.py`: 0 over.

## Pictures

`~/kelvin-build/021/bugreport/snaps/<scene>-<size>-<theme>.png`, 9 scenes x 1440x900 and 960x640 x light and dark (36 files, the final build; the `.json` trees stayed on the PC). Judged by eye with `docs/screen-grades.md`:

- `report-form` (the form), `report-facts` (board ticked: file name and item counts join the list), `report-draft`, `report-confirm`, `report-filed`: 1440x900 light and dark A. 960x640: A for form, facts, filed; B for draft and confirm (the body scrolls, the facts and the end of the text are below the fold, the footer stays in view).
- `report-draft-manual`, `report-draft-logged-out` (no File it now, Open on GitHub is the primary button): A at 1440, B at 960 (scroll).
- `report-drafting`, `report-failed`: A. The drafting scene shows the facts the agent was given, with Stop in the footer.
- Faults found in pictures and fixed: the content hugged its widest line and ran past the dialog edge (`w_full` on the stage bodies); the drafting scene had no agent name; the confirm text sat in a small inner scroll (now the dialog body scrolls).
- Not exercised: a real click through each button in a desktop session (the PC has none); the keyboard path (Esc, Enter in the first field) was not driven. Tests drive the state functions the buttons call, not pointer events.

## Left

- Text in the form is lost when the surface closes (design bar: input is never lost). A later change could keep the draft in the session.
- Not run by me: the orchestrator's whole-crate suites and the slop checks (`comments`, `dead-pub`, `dup-fn`, `swallow`, `test-bar`, `file-size`) and the scene harness.
