# U0f The bar, written down: section 8 of `docs/design-bar.md`

| | |
| --- | --- |
| Track | Screens |
| Executor | **Sonnet 5.5**: the lead of group U-1 builds this package itself, before it starts its Ember lanes (staffing ruling of 2026-12-09: this is one of the packages that stay with Sonnet). Sonnet 5.5 (it measures the approved mockup and writes the reference; the token edits are small and listed). |
| Reviewer | the orchestrator. Before the ruling: orchestrator (compares the written bar with the three approved pictures) |
| Size | S, about 250 changed lines (doc section 180, token edits 50, three pictures and the template copied) |
| Depends on | none |
| Blocks | U0a (the grade A definition cites it), U1a, U2a to U2j, U3a to U3e, U4a to U4o, U5 (every later package and every reviewer reads it) |
| Owns | `docs/design-bar.md` (new section 8 only), `docs/design-bar/` (new: `window-checks.png`, `window-autoroute.png`, `window-focus.png`, `window-mock.tpl.html`), `crates/app/src/theme/mod.rs` (token additions and the `radius::ROW` change), `crates/app/src/theme/colors.rs` (no change; read) |
| Shares | `theme/mod.rs` with U2b and U1a (they add tokens after this package; they do not change the values written here without changing section 8 in the same commit). |

## Outcome

- One reference for the look of the whole app, measured from the approved mockup, so that a package and a reviewer ask "does it meet row N of section 8" and not "does it feel right". The owner's words: "that level of quality though, should be throughout the whole app, not just in a few places."
- The three approved pictures and the CSS they came from live in the repository (`docs/design-bar/`), next to the tokens that implement them.
- The theme tokens that differ from the measured bar are changed here once (the delta table below), so that every package builds on the same values.

## Findings covered

_No finding is assigned to this package alone (see the note below)._

## How the code works today

- The approved design is a mockup built from the app's own tokens: `docs/plans/2026-12-09-release/mockups/main.tpl.html` (CSS in the first 130 lines; the three pictures `window-checks.png`, `window-autoroute.png`, `window-focus.png`, 2880 by 1800). The tokens in `crates/app/src/theme` already agree with most of it: `ROW_H = 28` (`theme/mod.rs:42`), `ROW_PAD = 8` (:43), `ROW` radius 8 (:25), `BODY` 13/20, `LABEL` 12/16, `MICRO` 11/14 (`theme/text.rs:14-19`), `hover` ink at 0.04, `active` 0.07, `pressed` 0.09 (`theme/colors.rs`, porcelain), motion `FAST` 0.08, `MODERATE` 0.16, `PRESS_SCALE` 0.97, `TIP_ENTER` 0.08 (`theme/motion.rs`), and `chrome::glide` (`shell/chrome.rs:108`) already is the one hover highlight that moves between rows (80 ms).
- The existing `docs/design-bar.md` (99 lines) is qualitative: sections 1 to 7 say what to feel and what fails review (response, interaction, discipline, canvas, process, references, intro film). It has no numbers. Section 8 adds the numbers; it replaces nothing.
- W3A builds `chrome::panel(c)` (`fill(c.substrate)`, no shadow, no radius, a 0.5 pt rule on the canvas side) and the dock (`shell/dock.rs`); this package names that part as the "dock panel" and does not build it.

## Work, in order

1. **Copy the evidence.** `docs/design-bar/window-checks.png`, `window-autoroute.png`, `window-focus.png` scaled to 1440 pixels wide with `sips -Z 1440` (about 700 KB each), and `main.tpl.html` as `window-mock.tpl.html` (the CSS is the exact values; the `%%…%%` fields are the template's). Add one line to section 8 saying that the three pictures are the approved design and the template is its source.
2. **Write section 8, "The measured bar (owner-approved 2026-12-09)".** The tables below are the content; the author keeps the numbers and the words, and adds the code name of each value where one exists.

   *Colour (porcelain; the dark values are U5's).* ground `#f7f6f3`; panel oklch(0.985 0.003 85); raised oklch(0.995 0.002 85); overlay `#fff`; well oklch(0.948 0.006 85); ink oklch(0.215 0.006 85); muted oklch(0.52 0.008 85); faint = muted at 0.55; edge = ink at 0.11; rule = ink at 0.075; hover = ink at 0.04; active = ink at 0.07; pressed = ink at 0.09; accent oklch(0.62 0.135 48); error oklch(0.55 0.19 25); warning oklch(0.62 0.13 70); layer data colours top `#cb5343`, bottom `#427cdb`.

   *Layout.* left dock 244, right dock (inspector) 272, top bar 52, bottom dock 248, status rail 26; docks run full height with a 1 px hairline (rule) and no shadow; the window radius is 12.

   *Rows and lists.* row 28 high, radius 6, 8 pt inset left and right, 10 pt gap; the list container has 8 pt side padding; a selected row is the active fill with the name at weight 500; one hover highlight (hover fill, radius 6) glides from row to row in 80 ms; list group header 26 high, 12 pt, muted, with a count in tabular figures.

   *Controls.* icon button 28 by 28, radius 7; button 26 high, radius 7, 12 pt at weight 500, inset 1 px edge, raised fill; primary button = ink fill, near-white text, no inset (32 high in a form); segmented control 28 high, 2 pt padding, radius 9, buttons 24 high radius 7, padding 0 12, weight 500, a sliding thumb (overlay fill, 0.5 pt edge and a 1 px 2 px shadow); small segmented 26 and 22, radius 6; search field 28 high, radius 8, hover fill with a 1 px rule inset; key cap 18 high, min width 18, radius 4, 11 pt weight 500; switch 26 by 16, radius 8.

   *Fields and inspector.* header 14/16/10 padding, a 28 by 28 icon tile (active fill, radius 7), name at weight 600, one 12/16 muted line; sections padded 8 16 10 with a rule above, section title 12 pt weight 500 muted; label and value rows are a grid of a 76 pt label column and the value, 8 pt gap, minimum height 28; the label is 12 pt muted; a field is 24 high, radius 6, hover fill, no border, 0 8 padding, trailing unit or chevron in 12 pt muted; two fields in a row have a 6 pt gap; a warning line is 12/16 in the warning text colour with a 7 pt diamond; a list of pads in the inspector has 26 pt rows.

   *Docks and headers.* dock header 40 high, padding 0 8 0 16, rule below, tabs 18 pt apart with the selected one at weight 600 in ink and the others muted; counts and filters are small buttons 24 high, radius 6, 12 pt; one primary action per view at the right end.

   *Type.* body 13/20 weight 400; secondary 12/16; key caps and badges 11; headings inside a panel are 13 at weight 600; three sizes in a panel (13, 12, 11); Inter with its alternate digits (`cv11`, `ss03`); IBM Plex Mono at 12 only for coordinates; tabular figures for every number that changes; sentence case for Kelvin's own words, KiCad's capitals for KiCad's own names (glossary).

   *Elevation.* Docked panels, bars and dialog bodies have a hairline and no shadow. A shadow only on what floats: the tool strip (overlay fill, 36 high, radius 10, 0.5 pt edge, 1 px 2 px and 6 px 16 px at 16 percent), menus, popovers, tooltips (ink fill, 26 high, radius 6, 12 pt). Dialogs float and take the dialog shadow.

   *Colour use.* Colour appears only on data: layers, severity marks (error dot, warning diamond, ignored ring, 7 pt), net and layer swatches. Chrome (panels, buttons, selection, tabs, focus) is ink and its washes. One filled near-black action per view.

   *Motion (frequency decides).* a panel opened or closed with the pointer moves together with the board refit in about 240 ms on the drawer curve (0.32, 0.72, 0, 1); the same action from the keyboard is instant; layer and tool switches are instant; the list highlight glides in 80 ms; segmented thumbs slide in 160 ms; every pressable thing scales to 0.97; the first tooltip waits 450 ms and the neighbours show at once; a jump to a violation lands with one short ring (260 ms, no loop); reduced motion keeps opacity changes and drops movement.
3. **Write the delta table** into section 8 and make the token edits it lists:

| Bar value | Today | Change | Closed by |
| --- | --- | --- | --- |
| row radius 6 | `radius::ROW` 8 (`theme/mod.rs:25`, = `PANEL - INSET`) | `ROW` = 6; keep `INSET` | this package |
| field radius 6, button radius 7, segmented 9 and 7, icon button 7 | one `CONTROL` radius 10 (:31) | add `radius::FIELD` 6, `BUTTON` 7, `SEG` 9, `SEG_THUMB` 7; `CONTROL` stays for the cards that use it | this package |
| dock header 40 | `DIALOG_HEADER_H` 48 (:45) | add `space::HEADER_H` 40; dialogs move to it in U1a | this package, U1a |
| status rail 26 | `STATUS_H` 28 (:44) | `STATUS_H` 26 | this package |
| control heights 24, 26, 28, 32 | `CONTROL` 36 (:41) used for rows and buttons | add `FIELD_H` 24, `BUTTON_H` 26, `ICON_BUTTON` 28, `PRIMARY_H` 32; `CONTROL` kept for the tool strip height (36) | this package |
| inspector label column 76 | none | add `space::KV_LABEL_W` 76 | this package |
| dialog and inspector rows use the same parts | hand-built per dialog | `parts.rs` (field row, header bar) | U1a |
| selected, hover, pressed distinguishable | washes of 0.04 / 0.07 / 0.09 | the values stay (they are the approved values); U2b makes them read by weight and structure | U2b |
| panel motion 240 ms drawer curve, 450 ms tooltip delay, one ring | springs `FAST`, `MODERATE`, `SLOW`; `TIP_ENTER` 0.08; `breathe` loop | new tokens | U2j |
| dark theme | primary is the pale-blue accent | token pair | U5 |

4. **Name the three shared parts** in section 8: the *dock panel* (`chrome::panel`, W3A), the *label and field rows* of the inspector (`inspector.rs` rows; U1a extracts them into `shell/parts.rs` as `field_row(label, control)` and `section(title, rows)`), and the *list row with one gliding hover* (`chrome::glide`, `shell/chrome.rs:108`, plus U2b's row state). Dialogs, popovers and menus are built from these (U1a, U2h).
5. **Name the snapshots the orchestrator judges against the bar.** The three approved pictures; the scenes `default`, `checks-drc`, `checks-detail`, `selection`, `route-autoroute-running`; and for each package the list in its own Proof.
6. **Grade A.** Add to section 8 the sentence that links `docs/screen-grades.md` (U0a): a screen is A when the picture shows every row of section 8 that a picture can show and has no finding.

## Proof

- The diff of `theme/mod.rs` is exactly the delta table's token rows; `cargo check --workspace --all-targets` and `cargo xtask theme-check` pass.
- The orchestrator opens `docs/design-bar.md` section 8 next to the three pictures and checks ten values against the CSS in `window-mock.tpl.html` (the executor lists the ten it checked).
- Because `radius::ROW` and `STATUS_H` change every screen a little, the reviewer renders `default`, `checks-drc`, `selection`, `palette`, `about-version`, `hotkeys` before and after and confirms that no row clips or grows out of its container.
- No test: the values are checked by eye against the picture, as the user's order says for UI work.

## Out of scope

- Building the dock, the new main window, the inspector rewrite and the feedback system (W1A, W3A, W3B, W4A): they use this bar; this package does not.
- The motion tokens and their wiring (U2j). The dark values (U5).
- The measured bar for the editors' canvases (colours of items, handle sizes): U4a, U4b.

## Owner decisions

_None._

## Dropped

_None._
