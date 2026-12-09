# U2d Scroll regions that show there is more

| | |
| --- | --- |
| Track | Screens |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group U-2 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5 builds the helper and the check; Ember 1.1 migrates the sites. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group U-2 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 (opens the pictures) |
| Size | M, about 450 changed lines (helper 60, check 60, sites about 120 of 139) |
| Depends on | U2b, U0f |
| Blocks | U4k1 (setup dialogs), U4o |
| Owns | `crates/app/src/shell/chrome.rs` (the `scrolled` helper), `xtask/src/theme_scan.rs` (budget `scroll_no_fade`), the scroll sites that the budget lists; the scene runner flag in `xtask/src/scenes` (`--scroll-bars always`, with U0a) |
| Shares | `shell/chrome.rs` with U2a, U2b. `vendor/rune/src/el/scroll.rs` is read, not edited. |

## Outcome

- A list or table that has more rows than it shows fades its cut edge and shows a thin scroll bar at rest; the last visible row is never cut in half where the height can be snapped (lists of fixed row height).
- A scroll region cannot be written without the cue: one helper, one check.
- Shared part: the scroll cue sits on the list rows and tables of `docs/design-bar.md` section 8 (U0f) (28 pt rows snap to the viewport); the bar is a thin neutral line.

## Findings covered

| Id | Sev | Finding | Scene anchor | Theme |
| --- | --- | --- | --- | --- |
| UI-b0-25 | S2 | Lists are cut at panel edges with no scroll or clear affordance | `scene_table.rs:60` `nets` | UIT-15 |
| UI-b2-108 | S3 | Checks list last row is clipped half-height by the detail card | `scene_table.rs:1054` `checks-drc` | UIT-15 |
| UI-b3-51 | S3 | Template browser duplicates recents and hides its scroll | `scene_table.rs:1411` `manager-template-recent` | UIT-15 |
| UI-b3-60 | S2 | Invisible scroll regions everywhere | `scene_table.rs:1308` `board-setup` | UIT-15 |
| UI-b5-26 | S2 | Hotkeys table truncates every description, shows no scroll cue, and its disabled buttons look enabled at a glance | `scene_table.rs:1864` `preferences-hotkeys` | UIT-15 |
| UI-b5-55 | S3 | Syntax Help has no bus example, unexplained grey results, and no scroll cue | `scene_table.rs:1935` `syntax-help-bus` | UIT-15 |
| UI-b6-13 | S2 | Library/viewer dialogs are centred modals covering the design; lists have no scroll affordance | `scene_table.rs:1985` `footprint-viewer` | UIT-15 |

### Screens this package must lift

_No D-graded screen and no screen of the fifty worst depends on this package alone._

## How the code works today

- `grep -rn "\.scroll(" crates/app/src | wc -l` counts 139 sites; `scroll_edge_fade` appears at 21 (the audit says only the palette form has it; that does not hold: project manager lists, jobset, template list, repository, image converter, start wizard have it). So 118 sites have none.
- Rune (`vendor/rune/src/el/scroll.rs:124 scroll_edge_fade`): the fade strength is the hidden extent over 15 points, so a region at its top shows the top edge hard; it needs no change.
- Scroll bars: `vendor/rune/src/platform/scroll_bars.rs` (`ScrollBars::{Always, WhenScrolling, Automatic}`); nothing in `crates/app/src` sets it, so the product follows the system (on macOS, hidden until a scroll) and the scene runner uses `when-scrolling` (`tooling/args.rs:330`). The audit's pictures therefore never show a bar.

## Work, in order

1. Add `scrolled(el, key) -> El` to `shell/chrome.rs`: `.scroll(ScrollSpec { stick_bottom: false }).scroll_edge_fade(24.0)`; a second form `scrolled_rows(el, key, row_h)` that also sets the viewport height to a whole number of rows (`min(room, n * row_h)`) for fixed-row lists and tables.
2. Bars: decide at the first step by trying `ScrollBars::Always` on `board-setup` in the scene runner. Recommended product behaviour: lists, tables and dialog bodies show a thin bar at rest on every platform; canvases and the page body follow the system. If Rune cannot set it per element, set the app-wide mode from a Preferences entry "Scroll bars: automatic or always" (default always) in the General page (U4l adds the row).
3. Replace every `.scroll(ScrollSpec ..)` that lacks a fade by `scrolled` (118 sites; the executor lists them by `grep -L`), except the canvas hosts and text editors that scroll themselves (list in the progress file with the reason).
4. Scene runner (U0a): add `--scroll-bars always` to its default flags so that the audit and the reviewer see the bars.
5. Budget `scroll_no_fade` in `theme_scan.rs`, to 0 with a short allow list of the exceptions.

## Proof

- Pictures: `nets`, `net-display-options`, `assembly-nothing`, `parts-offline`, `checks-drc`, `checks-excluded`, `manager-template-search`, `board-setup`, `palette-empty`. The reviewer sees, in each list longer than its box, a faded cut edge and a bar; and no half row at the bottom of a fixed-row list.
- A test of `scrolled_rows`: hand-computed heights for room 300, row 28 (10 rows, 280) and room 100 (3 rows, 84); mutation: round up instead of down; the second case fails.

## Out of scope

- Virtualised tables for thousands of rows: not in this release.
- Scroll position memory: not in this release.

## Owner decisions

1. Scroll bars at rest on every platform in lists, tables and dialog bodies? Recommendation: yes (the audit's finding is that a user cannot tell a list has more rows). A user who prefers the system look sets "automatic" in Preferences.

## Dropped

_None._
