# U2c One checkbox, one radio, one switch

| | |
| --- | --- |
| Track | Screens |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group U-2 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Ember 1.1 (a list of twelve call sites with the target component named for each). The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group U-2 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 (opens the pictures) |
| Size | S, about 300 changed lines (12 sites, 4 deleted helpers, 1 words fix) |
| Depends on | U2b, U0f |
| Blocks | U4g (Gerber print), U4o (project manager) |
| Owns | `gerbview/print.rs:95`, `gerbview/draw_params.rs:145`, `project_manager/new.rs:90`, `project_manager/jobset.rs:347`, `shell/layers_panel.rs:162`, `shell/agentbar/view.rs:63`, `shell/palette/form.rs:1343,1538`, `shell/palette/form_many.rs:39`, `viewer3d/viewports.rs:94`, `viewer3d/appearance.rs:469`; the rune_kit components are not edited |
| Shares | none; `start_wizard/view.rs:70,79,122` belongs to O2a (the start wizard is rebuilt there). |

## Outcome

- Every check mark in the app is `rune_kit::Checkbox`, every radio choice is `RadioItem` (a dot, never a tick), every on-off setting is `Switch` (no words "On" and "Off" next to it). A radio looks round and a check looks square in every dialog (UI-X-01, UI-X-03).
- The twelve hand-built tick controls are deleted.
- Shared part: each check, radio or switch is one inspector label and field row (`docs/design-bar.md` section 8 (U0f)): label left, control right or leading, a 28 pt row, the whole row is the click target; the switch is 26 by 16 pt; the check mark is neutral (ink), not coloured.

## Findings covered

| Id | Sev | Finding | Scene anchor | Theme |
| --- | --- | --- | --- | --- |
| UI-X-01 | S2 | Radio buttons are drawn as a round orange check mark, the same control as a checkbox | `ui/findings` scene field (no entry of that name in `scene_table.rs`) | UIT-23 |
| UI-X-03 | S3 | Every boolean in a command dialog is a switch plus the word "On" or "Off" | `ui/findings` scene field (no entry of that name in `scene_table.rs`) | UIT-23 |
| UI-b3-47 | S3 | Jobset segment toggles read as buttons, not switches | `scene_table.rs:1402` `manager-jobset-drill` | UIT-23 |
| UI-b5-24 | S3 | The same kind of choice is drawn as stacked full-width buttons on one row and segmented pills on the next | `scene_table.rs:1856` `preferences-mouse` | UIT-23 |

### Screens this package must lift

| Scene | Grade | Rank in the fifty worst | What the screen is for | Other packages that lift it |
| --- | --- | --- | --- | --- |
| `preferences-mouse` | C | 18 | Set pan, zoom and drag gestures | U1a, U2f, U3d, U4l |

## How the code works today

- The twelve sites are the ones that draw `glyphs::CHECK_SMALL` by hand (`grep -rn CHECK_SMALL crates/app/src`: 14 lines, two are not controls: `start_wizard/view.rs:122` is a step badge and `shell/agentbar/view.rs:63` marks the current model in a list). `gerbview/print.rs:95 checkbox(on, round, c)` takes a `round` flag and draws a tick inside a circle for a radio choice (`:104 choice_row`); that is the audit's "a radio is a round tick".
- Components in `vendor/rune-kit/src`: `checkbox.rs` (75 uses in the app), `radio.rs` (`RadioItem`, 8 uses; the audit says 17), `switch.rs` (3 uses). `shell/palette/form.rs:1343 toggle_field` draws a switch plus the words On and Off at `:1347`.

## Work, in order

1. For each of the twelve sites, replace the hand-built element with the component: yes/no in a list → `Checkbox`; one-of-many → `RadioItem`; a setting that applies at once → `Switch`. `agentbar/view.rs:63` (current model) becomes a leading check mark in a menu row, kept as is if the menu helper of U2h has one.
2. `form.rs:1343 toggle_field`: use `Switch`, remove the On/Off word; the field label says what the switch does ("Show grid", not "Grid: On").
3. Delete the four local helpers (`checkbox`, `choice_row`, `radio_mark`, `tick`) once nothing calls them; `cargo xtask dead-pub` must stay green.
4. Hit areas: each component has a 24 pt row target; check that the label is part of the target (click on the label toggles).

## Proof

- Pictures: `gerber-print`, `confirm-unsaved`, `control-states`, `edit-text-graphics`, `update-footprints`, `import-netlist`, `reannotate`, `board-footprint-properties`, `manager-jobset-drill`, `3d-appearance`, `layer-viewports`. The reviewer sees round dots for radio choices, square checks for options, a switch without a word, in light and dark.
- `grep -rn CHECK_SMALL crates/app/src` lists only the badge and the menu mark.
- No test.

## Out of scope

- The start wizard's own controls: O2a.
- The look of the three components: U2b (states) and U5 (dark).

## Owner decisions

_None._

## Dropped

_None._
