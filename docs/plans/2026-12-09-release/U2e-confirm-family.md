# U2e Confirm dialogs and destructive buttons that cannot be mistaken

| | |
| --- | --- |
| Track | Screens |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group U-2 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5 (the shell and the rules are a design decision); Ember 1.1 for the thirteen caller sites and the three destructive-button sites. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group U-2 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 (opens every confirm picture) |
| Size | M, about 500 changed lines (confirm shell 150, 13 callers 120, 3 destructive sites 150, tests 80) |
| Depends on | U1a, U0f |
| Blocks | U4e (pin table), U4f (footprint checker), U4o (manager dialogs) |
| Owns | `crates/app/src/shell/confirm.rs` (`buttons` 198, `view` 703, `destructive` 322), `shell/confirm_tests.rs`, the callers of `confirm::Dialog::new` outside `confirm.rs` (13 sites), `shell/checks.rs` detail card, `footprint_editor` checker, `pin_table/view.rs` |
| Shares | `shell/confirm.rs` with U1a (U1a changes the frame constants only). Scenes `confirm-*` with U0e (it owns their seeds). |

## Outcome

- Every confirm dialog has the same button order: the escape choice leftmost, the affirmative one rightmost, and the Enter default is the rightmost button unless that button is destructive, in which case Enter has no default and the destructive button is drawn as a quiet button with the label in the error colour (a severity mark; never the near-black primary and never a filled red).
- One icon per severity, the same in all dialogs (Information, Question, Warning, Error); labels name what and how many ("Discard 3 changes", not "Discard").
- Destructive actions on a panel (delete rule, clear all, remove pins) need a selection, sit apart from the routine buttons, and answer with an undo toast, not another dialog.
- Shared part: the confirm dialog is U1a's dialog (dock header part, field and list rows, one filled near-black primary that is the safe choice; a destructive choice is a quiet button with the label in the severity colour, `docs/design-bar.md` section 8 (U0f)).

## Findings covered

| Id | Sev | Finding | Scene anchor | Theme |
| --- | --- | --- | --- | --- |
| UI-b1-20 | S2 | Footprint Checker offers Delete buttons with no marker chosen, over a giant footprint | `scene_table.rs:462` `footprint-checker` | UIT-30 |
| UI-b2-98 | S2 | Violation detail card: "Clearance Resolution" label shares a line with an unexplained Delete button; markers are tiny rotated arrows | `scene_table.rs:1038` `drc-path` | UIT-30 |
| UI-b2-120 | S2 | Conflict banner makes the dangerous choice the black primary button, and covers the button row | `scene_table.rs:1066` `hotkeys-conflict` | UIT-27 |
| UI-b3-49 | S2 | Destructive choices wear the primary-button costume | `scene_table.rs:1407` `manager-locked` | UIT-27 |
| UI-b6-60 | S1 | Confirm family: primary button position and Enter default flip between dialogs | `scene_table.rs:2087` `confirm-is-ok` | UIT-27 |
| UI-b6-61 | S2 | Confirm icons: warning shown as error (red ✕), question/error/warning all different colours per dialog | `scene_table.rs:2087` `confirm-is-ok` | UIT-27 |
| UI-b6-62 | S2 | Unsaved confirm: flag line is raw tool output, four buttons at one weight, "Don't Save" vs "Discard" ambiguous | `scene_table.rs:2091` `confirm-unsaved` | UIT-27 |
| UI-b6-65 | S3 | Reorder confirm: plain-text rows with floating up/down glyphs at right, no drag affordance | `scene_table.rs:2095` `confirm-reorder` | single |
| UI-b6-66 | S2 | HTML message confirm: inline link styled as a button that opens a save sheet; message is placeholder lorem | `scene_table.rs:2096` `confirm-html-message` | single |
| UI-b7-26 | S2 | Pin Table toolbar is dense, destructive-by-default, and clipped | `scene_table.rs:2233` `symbol-pin-table` | UIT-30 |

### Screens this package must lift

_No D-graded screen and no screen of the fifty worst depends on this package alone._

## How the code works today

- `shell/confirm.rs` (886 lines) ports KiCad's `KIDIALOG` and `wxMessageDialog` calls: `Dialog::new(title, message, on_reply)` with `.icon(Icon)`, `.buttons(&[(Reply, label)], default: Option<Reply>)`, `.show_check_box`, `.do_not_show_checkbox`, `.checklist`; `Reply` is `Ok | Yes | No | Cancel` (lines 28-31). Order and default come from the caller exactly as KiCad passes them, which is why `hotkeys-conflict`, `confirm-revert`, `confirm-unsaved` and the manager dialogs differ.
- The view (`view`, line 703-830): `destructive(&label)` (line 322) is a substring test on the label words delete, remove, discard, clear, erase, revert, overwrite. When the default button's label matches, it is drawn as a plain primary without the Enter key cap (line 793); otherwise `button_caps_if` with an Enter cap. So a destructive default is drawn the same black primary as a safe one: this is the audit's fault. `Key::Enter` (line 291) answers with `dialog.default` or the first button.
- Other uses: 13 call sites build a `Dialog` outside `confirm.rs` (`grep -rn "Dialog::new(" crates/app/src | grep -v shell/confirm`). The icons: `glyph(c, dialog.icon)` (line 681 draws a disc with one mark character), but dialogs written by hand in 43 files use their own.
- The destructive-button faults (UIT-30, from the examiners' text): UI-b1-20 the footprint checker offers Delete buttons with no marker chosen (`footprint-checker`); UI-b2-98 the violation detail card (`shell/checks.rs`) has "Clearance Resolution" and an unexplained Delete button on one line (`drc-path`); UI-b7-26 the pin table toolbar (`pin_table/view.rs`) is dense, destructive by default and clipped (`symbol-pin-table`). UI-b3-49 (`manager-locked`, `manager-overwrite`) and UI-b2-120 (`hotkeys-conflict`) are the same fault in dialogs.

## Work, in order

1. **Order by role, display only.** In `view`, sort the buttons for display: `Cancel` first, `No` next, `Yes`/`Ok` last; a dialog that has `Discard`/`Delete` as its `No` or custom reply shows them left of the safe choice. The stored order and the `Reply` values do not change, so KiCad's logic is untouched. (On macOS the platform convention is the same: the affirmative button is rightmost.)
2. **Default and Enter.** `Dialog::destructive(Reply)` is added to the builder (the Rust type, replacing the `destructive(&label)` substring test; the 13 callers and the KiCad ports pass it where KiCad's label is destructive: the list is the existing label-word hits plus the ports of `wxYES_NO` that discard work). In `view`: the default button is drawn primary only when it is not destructive; a destructive reply is drawn in the danger style (add `Weight::Danger` to `button_if` if the kit has none: `shell/chrome.rs` `button`), and `Key::Enter` answers with the default only when one exists. This changes which button Enter picks in dialogs where KiCad's default is the destructive reply: write the case in `docs/deviations.md` ("KiCad's default is Discard in the unsaved-changes dialog; Kelvin has none because the user's work would be lost on one keystroke") in the same commit.
3. **Labels.** The builder takes a count where the dialog is about N things: `buttons(&[(Reply::Yes, "Discard 3 changes")])`; the 13 callers and the `confirm-*` scenes' copy go through U3a's table; this package makes the shell able to show them and sets the labels for the five dialogs of UIT-27 (`manager-locked`, `manager-overwrite`, `start-wizard-cancel`, `confirm-override-lock`, `hotkeys-conflict`).
4. **Icons.** `glyph(c, icon)` returns one disc per severity with the same size and colours from `Colors` (danger, warning, accent, ink); the hand-built dialogs of U1b/U1c use it through U1a's `dialog()` header (they pass `Icon` there).
5. **Destructive panel buttons.** (a) Footprint checker: Delete is disabled with the reason "Select a problem first" until a marker is chosen, sits apart from the routine buttons (a gap of 24 pt, secondary weight, danger text), and gives an undo toast naming the count. (b) `checks.rs` detail card: the label gets its own line, Delete moves to the card's footer under the same rule. (c) `pin_table/view.rs`: Delete sits after a separator at the end of the toolbar, disabled without a selected row; the toolbar wraps instead of clipping (the width problem is U4e's). Reasons use U2b's `disabled_with`.
6. **Tests.** Hand-computed: for each of the five `Reply` sets of the 13 callers, the display order is (Cancel, No, Yes/Ok); a destructive default gets no Enter binding. Mutation: restore the substring test; the typed test (a destructive reply whose label has none of the words) fails.

## Proof

- Pictures: `confirm-unsaved`, `confirm-revert`, `confirm-override-lock`, `confirm-select`, `confirm-error`, `confirm-is-ok`, `hotkeys-conflict`, `manager-locked`, `manager-overwrite`, `start-wizard-cancel`, `footprint-checker`, `footprint-checker-chosen`, `checks-detail`, `symbol-pin-table`. The reviewer sees, in each confirm, Cancel left and the affirmative right, a red-toned destructive button without an Enter cap, one icon style, and a count in the label where the dialog is about items. In the checker and the pin table, "Delete" is disabled with a reason before a selection.
- The two unit tests above, with the named mutation.
- `docs/deviations.md` has the new entry in the commit.

## Out of scope

- The words of the dialogs (the copy table: U3a). Frame and size of the hand-built dialogs: U1b, U1c. The start wizard's cancel dialog layout: O2a.
- A confirm for every destructive action in the product: no; only the existing ones are fixed.

## Owner decisions

1. Enter on a destructive default: KiCad's unsaved-changes dialog defaults to the first button. Recommendation: no default on a destructive reply, with a deviation entry (the rule of AGENTS.md allows it where KiCad's behaviour loses the user's work). The other option, to keep KiCad's default exactly, keeps the audit's fault.

## Dropped

_None._
