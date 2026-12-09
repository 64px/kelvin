# O3c The front door that stays open, and the empty states

| | |
| --- | --- |
| Track | First run |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group O-L (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Ember 1.1: one Preferences page of buttons and one switch, one launch check, three empty states, a text report. Each step names its anchors and its copy. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group O-L (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 |
| Size | M, about 500 changed lines |
| Depends on | O2a (the commands and the screen), O2b (the ledger), O3a (nothing, but both add `Action` rows: O3a merges first) |
| Blocks | none |
| Owns | `crates/app/src/preferences/` (one new page, `pages.rs` rows and a handler file), `crates/app/src/first_run/report.rs` (new, the text report), the three empty-state strings named below |
| Shares | `crates/app/src/preferences/pages.rs`: append a page and its rows only. `crates/app/src/shell/tools/hint.rs`: one condition (step 2). `crates/app/src/gerbview/mod.rs:461` (a title string). `crates/app/src/shell/keymap.rs`: one `Action` row (step 5), appended after O2a's and O3a's. |

## Outcome

- Someone who skipped or regretted the first run finds it again in under 15 seconds: palette (**Bring in KiCad settings again**, **KiCad import**, **Show the first run screen**, all from O2a) and a Preferences page **First run** that holds the same buttons.
- One switch, **Show hints beside the pointer**, turns the pointer hints off; it is on by default.
- When KiCad settings of a newer version than the one Kelvin imported appear, the welcome screen says so once and offers to bring them over.
- An empty board, a library search with no result and the Gerber empty state each say what belongs there and give the button that fills it.
- **Save my setup report…** writes what this machine recorded about the first minute as a text file the user can read and send. Nothing is sent by Kelvin.

## Findings covered

| id | severity | one line | current anchor |
| --- | --- | --- | --- |
| UI-b3-55 (gerber part) | S3 | "Open Autodetected File(s)…" is jargon on the Gerber empty state | `crates/app/src/gerbview/mod.rs:461` (dialog title `"Open Autodetected File(s)"`); the button label is in the Gerber empty-state view of the same module (grep `Autodetected`). Still true. |
| KNOWN-65 (empty board) | S3 | An empty new board has no hint | No text in `crates/app/src/shell/*.rs` for a board with no footprints (grep "no footprints" finds only the BOM export error, `board_outputs.rs:295`). Still true. |
| UI-b5-13 | S3 | Empty-Gerber call to action uses "(s)" placeholder wording | same string as above; one fix covers both. |
| research P13, P19, P20 | S2 | Empty states; a front door that stays open; a local record the user can send | Anchors in the steps. |

## How the code works today

First-run state after O2a: `FirstRun` with `Mode::{First, Again, Report}` and three palette commands. The ledger (`crates/app/src/ledger.rs`, O2b) is the section `onboarding` of `kelvin.json` and `ledger::read()` returns it. Preferences pages are typed rows (`preferences/pages.rs`: `Row::Preset`, `Row::Button(label, Maintenance::X)` at lines 553, 682, 683 are the existing button rows; `PAGES`, `Row::KelvinUpdates` at line 76 and 669 is the only Kelvin-specific row; its label at line 860). `shell/tools/hint.rs` is the pointer hint of `docs/polish/principles.md` section 4: for the first three uses of a tool in a session (`NEAR_USES`), `shown` returns the tool's status clauses (`status(s)` split at " · ") and `view` draws them beside the pointer, away from the item, until the first click (`engaged`). It exists and is called from `route_hud.rs:309` and the tool loop (`tools/mod.rs:1291`, `shell/mod.rs:2945`).

The Checks panel already has a "Not checked yet" state (`shell/checks.rs:735`): do not rebuild it. The welcome screen's empty states are O2b's. The agent bar's are O3b's.

## Work, in order

1. **The Preferences page "First run".** New page after the Kelvin updates page. Rows, in this order, using the existing `Row` kinds (add one `Maintenance` variant each; the handler is a match arm in `preferences/maintenance.rs`):
   - checkbox **Show hints beside the pointer** (`Row::Check`-style as the other boolean rows; key `onboarding.hints` in `kelvin.json`, default on);
   - button **Show the first run screen** (runs the O2a command, `Mode::First`);
   - button **Bring in KiCad settings again** (`Mode::Again`);
   - button **Remove what was brought over** (enabled only when `carry-over.json` exists; disabled with the reason **Nothing was brought over.** otherwise; calls O1 `undo`; one toast **Removed what was brought over. Kelvin's own settings are back.**);
   - button **Save my setup report…** (step 4);
   - text row, muted: **Kelvin sends no usage data. This page and the report stay on this computer.**
   Trap: Preferences applies on OK and has Cancel (`preferences/mod.rs` `apply_preferences`, line 763 region). The three buttons that open the first-run screen or remove files act at once, as the existing maintenance buttons do (`ClearFileHistory`); read how they bypass Cancel and do the same. Do not put the destructive one behind OK.
2. **The switch.** In `shell/tools/hint.rs` `shown` return `None` when `!ledger::hints_on()` (new, reads the key). Nothing else in the file changes. Test, kind: guards a contract the page promises (`hint::turned_off_in_preferences_the_pointer_hint_never_shows`; break: ignore the key).
3. **A newer KiCad.** At start, after `check_first_run` found nothing to do, run `carry_over::scan` once on the background task (O1); if the ledger holds `imported.source_version` and the scan finds a version above it and not above 10.0 that the ledger has not told about (`onboarding.newer_told` list of version strings), show on the welcome screen only (not over a board) one line under the actions, `note` style: **KiCad 10.0 settings were found. Bring them over?** with buttons **Bring them over** (`Mode::Again` with that source selected) and **Not now** (records the version in `newer_told`). A user who started fresh and never imported does not get this line. It never shows over an open board and never twice for one version.
4. **The report.** New `first_run/report.rs`. `Save my setup report…` opens the existing save-file dialog (`FileDialogOptions`, as `start_wizard_browse` does for folders; default name `kelvin-setup-report.txt`) and writes plain text, one fact per line, from `ledger::read()`:
   ```
   Kelvin setup report
   Kelvin 0.2.0, macOS, 2026-12-09
   KiCad found: 10.0, 9.0
   Brought over: settings, keys, colors, libraries
   Failed: none
   Keys: KiCad keys, 37 custom
   First board: your own, opened in 0.38 s, 1,125 footprints, 10 layers
   First check: 1.8 s, 12 violations
   Agent: found, offered, first message, none accepted
   Hints shown: 3
   Sessions: 4 on 3 days
   Left the first run: not applicable
   ```
   No path, no project name, no machine name, no user name in the file. The old-format list in the ledger holds hashes, never paths (O2b step 5 stores a hash of the path; if it stored the path, change it: this package may edit that one line). Decision: a file the user saves and sends, not a button that sends, because `AGENTS.md` forbids any network contact from a scene or a test and the project's promise is "Kelvin sends no usage data"; consent is the user's own act of attaching the file. Test, kind: guards a contract (privacy): `report::contains_no_path_and_no_project_name` builds a ledger from a fixture whose paths contain the string `secret-project` and asserts it appears nowhere in the report. Break: write `old_format_told` into the report.
5. **Empty states.** Three, each with its scene:
   - **Empty board.** When the board has no footprints, no tracks and the project has a schematic, draw in the canvas centre (the canvas empty-state pattern the Gerber view uses, `gerbview` empty state, is the model: one sentence, one button): **This board has no footprints yet.** / **Update PCB from Schematic adds the parts of your schematic.** with the button **Update PCB from Schematic** (the existing command; key caps from the keymap, not typed) . Without a schematic: **This board is empty.** and no button. It goes away at the first item. Scenes `board-empty-with-schematic`, `board-empty`.
   - **Library search without result.** Find the chooser (`shell/chooser.rs`, `chooser_columns.rs`); check what a zero-result query shows today. If it shows an empty list only, show **No match for "xyz".** / **Search by value, footprint or description.** and a **Clear** button. If it already says something, leave it and record that in the PR. Scene `chooser-no-results`.
   - **Gerber.** Rename the button and the dialog title to **Open Gerber Files…** (`gerbview/mod.rs:461` and the button label in the same module). Scene `gerber-empty` already exists; re-render it.
6. **Ledger sessions.** In `check_first_run`'s caller (`shell/mod.rs:714`) call `ledger::record(Session)` once per launch (a no-op in headless runs, `session_only()`), so the report's session counts are true.

## Proof

- Front door: before, there is no command or page that reopens the first run (`grep -rn "open_start_wizard" crates/app/src` shows no caller outside the scene code). After, the palette query "first run" and the Preferences page both open the screen. Time it by hand in a scene run: palette to screen in two key presses and Enter.
- Switch: the test of step 2 fails before the condition exists, passes after.
- Newer KiCad: scene `welcome-newer-kicad` (ledger fixture with an imported 9.0 and a scan fixture with a 10.0 folder) shows the line and both buttons; a second render after **Not now** shows none (assert on the ledger value, not on pixels).
- Report: the test of step 4; scene `preferences-first-run` shows the page with **Remove what was brought over** disabled and its reason.
- Empty states: the four scenes above. The reviewer must see in each: one sentence saying what belongs there, one button that fills it, no invented sample data (design bar, section 3).
- Findings: UI-b5-13 and UI-b3-55: render `gerber-empty` before and after.

New tests (kinds as marked): the two named above and `newer_kicad_is_told_once_per_version` (contract: no nag; break: do not record the version).

## Out of scope

The first screen and its modes (O2a). The pointer hint's text and logic (exists, not touched except the switch). The first-week card, day-3 and weekly notes, H2, H3, H4, H6, H8, H9 (cut, below). Keys and words in the palette (O3a). The agent surfaces (O3b). The five-veteran study (L2).

## Owner decisions

none.

## Dropped

- Research 4.7 H1, the pointer hint, as new work: it exists. `shell/tools/hint.rs` implements `docs/polish/principles.md` section 4 (first three uses of a tool, beside the pointer, away from the item, gone at the first click). The research said "I found no code for it"; that was a miss. Only the off switch is new.
- Research 4.7 H2, H3, H4, H6, H8, H9 and the weekly shortcut report, and 4.9 "Your first week" card and day-3 and day-7 notes: cut for the first release. A KiCad veteran knows to click a violation and to find a command; the card and the notes are persistent surfaces whose effect nothing yet measures, and each adds counters to the ledger. Revisit after the five-veteran study (L2 row 22) shows a need. H5 is replaced by O2b step 5, H7 is an error message with an action and belongs to the library health of O1/O2a.
- Research 4.9 empty state "No DRC run yet" and "Clean DRC": exist (`shell/checks.rs:735`, `empty_page` at 537).

Not verified: the exact `Row` and `Maintenance` plumbing of Preferences, the chooser's current zero-result text, and the Gerber button label location (named by grep, not read). Nothing was run.
