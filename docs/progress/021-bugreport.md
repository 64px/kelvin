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

## Evidence (PC seat-app4, debug build)

- `cargo test -p kelvin-app --bin kelvin-app palette::report`: 22 passed. First run after the code compiled: 20 passed, 2 failed, both test faults (a scratch folder name matched my temp-file check; the address is percent-encoded).
- Mutations: each test seen failing alone with one changed line, 53 isolated mutations, none survived (`mutate_r2.py`, logs `r2-mutations.log`, `r2-mutations-b.log`). First run of the runner stopped on a wrong path (M9), rerun from M9.
- The end-to-end consent test (`a_real_failure_with_project_data_...`) runs a real `State::say` failure on the pic_programmer demo and follows it to the agent prompt, the address, the copy text and gh's stdin with the box off, on, off; it fails when the note filter (M52), the board rows filter (M53) or the document gate (M7) is removed.
- Wider filters `shell::agentbar shell::view_action_tests shell::feedback shell::palette shell::keymap shell::web_help shell::workspace::tests shell::menu`: 148 passed, 0 failed, 7 ignored.

## Pictures (round 2, `snaps2/<scene>-<size>-<theme>.png`, 11 scenes x 2 sizes x 2 themes)

Judged by eye with `docs/screen-grades.md`: form A, facts A, drafting A, draft A (960x640: B, the scope line, title and the primary button stay in view, the facts scroll), draft-manual A, draft-no-gh A, confirm (gh) A, confirm-browser A, unknown A, failed A, filed A. Looked at in full: form, facts, draft, confirm, confirm-browser, unknown, drafting, draft-no-gh, failed at 1440 light; draft 960 light; confirm and facts 960 dark; filed 1440 dark; unknown 960 dark. The others were not opened one by one.

## Left

- No pointer or keyboard run through the real window (the PC has no desktop session): tests drive the state functions the buttons call, and the scenes show the stages.
- A real `gh` and a real Claude or Codex run were not tried (never post a real issue); fakes stand in.
- Not run by me: the whole-crate suites and the slop checks (`comments`, `dead-pub`, `dup-fn`, `swallow`, `test-bar`, `file-size`) and the scene harness.
