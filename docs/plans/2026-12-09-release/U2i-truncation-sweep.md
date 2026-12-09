# U2i The sweep: every cut line gets its tooltip

| | |
| --- | --- |
| Track | Screens |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group U-2 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Ember 1.1 (mechanical, a counted list, one rule per site). The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group U-2 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 (opens the pictures of ten scenes) |
| Size | M, about 600 changed lines in 112 files (about 250 sites by `grep`; each site is one line) |
| Depends on | U2a, U0f |
| Blocks | none |
| Owns | the 112 files that contain `.truncate()`; the budget line `bare_truncate` in `xtask/src/theme_scan.rs` |
| Shares | no file with another package; where a package edits the same file in parallel, rebase and re-run the check. Sites inside files that U1b and U1c migrate are done by those packages. |

## Outcome

- `grep -rn` for the three truncation calls finds 283 sites; 32 of them already carry `help_when_truncated`. After this package `cargo xtask theme-check` reports `bare_truncate = 0` and the budget is removed from the allow list.
- Each remaining site uses `cut` with the mode that the table below names, or does not truncate at all (a label that has room to wrap).
- The tooltip text of every cut line uses the tooltip of `docs/design-bar.md` section 8 (U0f) (ink fill, 12 pt).

## Findings covered

_No finding is assigned to this package alone (see the note below)._

## How the code works today

- `.truncate()` is Rune's tail ellipsis; it sets `truncate` on the text element and gives no tooltip by itself. The mode per site is not recorded in the code: it must be read from what the text is (a file name, a path, a net name, a sentence).
- Count per top-level folder at the time of writing (the three truncation calls): `shell` 83, `setup` 19, `project_manager` 15, `vcs` 12, `symbol_editor`, `pcm_dialog`, `footprint_assignment` and `calculator` 11 each, `gerbview` and `fields_table` 9 each, the rest 3 to 7 each. The executor recounts at the start and writes the counts in the progress file.

## Work, in order

1. Run `rg -n "\.truncate\(\)|\.truncate_middle\(\)|\.truncate_head\(\)" crates/app/src` and write the list into `docs/progress/u2i.md` (file, line, what the text is).
2. For each site choose by the text: names of files, libraries, symbols and footprints, net names, references: `Cut::Middle` (the end holds the number or the suffix); paths: `Cut::Head`; sentences, messages, descriptions: `Cut::Tail`. If the text is a message or a hint that has a line below it with room, drop the truncation and `.wrap()` it instead.
3. Replace the call with `cut(label, &full_text, mode)` where `label` is the element. Where the text is built from a `String` that is moved into `text(..)`, clone it once for the tooltip.
4. After each folder, run `cargo xtask theme-check` and the app's compile check; commit per folder.
5. Last: set the budget `bare_truncate` to 0 in `xtask/src/theme_scan.rs` and delete the allow-list line.

## Proof

- `cargo xtask theme-check` shows `bare_truncate = 0`.
- Ten scenes rendered with `--tree` and read: `plugin-form`, `plugin-failed`, `net-colors`, `net-inspector`, `workspace-bom`, `search-pane`, `chooser-header`, `layer-viewports`, `palette-commands`, `manager-template`: every element whose text ends with an ellipsis has a `help` with the longer text. The reviewer opens the pictures only to see that nothing grew or moved.
- No new test: the rule is held by the check.

## Out of scope

- Changing a layout so that the text fits: U4a to U4o by screen.
- Wrapping long messages: where a site turns into a wrap, the layout is checked in its picture by the reviewer, not redesigned.

## Owner decisions

_None._

## Dropped

_None._
