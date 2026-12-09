# U4o Project manager, welcome, calculators, language

| | |
| --- | --- |
| Track | Screens |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group U-3 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Ember 1.1. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group U-3 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 (opens the before and after picture of every finding) |
| Size | M, about 600 changed lines |
| Depends on | U0b, U1a, U2e, U0f |
| Blocks | none |
| Owns | `crates/app/src/project_manager/` (`view.rs`, `welcome.rs`, `new.rs`, `template_list.rs`, `files.rs`), `calculator/`, `shell/palette/about.rs`, `shell/language.rs` |
| Shares | `project_manager/view.rs` with O2a and O3c (the first screen and empty states); `project_manager/new.rs` with U2c. |

## Outcome

- Every finding in the table below is fixed in the picture, not in the code alone: 8 findings (0 of severity S0 or S1) in the project manager screen, the welcome page, the calculators and the language setting. The target is grade A (U0a's scale, which now includes the measured bar of U0f) on every screen of this package, not B: the screen sits next to the approved mockup (`docs/design-bar/window-checks.png`) without apology.
- Screens that cannot reach A, and why: the calculators' help texts (not swept) and German-language screens (the string table is partial, UI-b0-28)
- Shared parts: the screens use the dock header, the inspector's label and field rows and the list row with one gliding hover (U0f, section 8); where a screen of this package draws its own version, the decision column says to replace it.
- The decisions of the table are the design; where the examiners offered two ways, one is chosen here (the Decision column). Shared causes are not fixed here: the dialog frame is U1a, controls U2, words U3, dark and small U5.

## Findings covered

| Id | Sev | Finding | Scene anchor | Theme |
| --- | --- | --- | --- | --- |
| UI-b0-28 | S2 | German locale is half-translated | `scene_table.rs:112` `language-german` | single |
| UI-b0-47 | S3 | Update notice has no action | `scene_table.rs:264` `update-notice` | single |
| UI-b2-109 | S3 | Palette mode syntax (> / @ #) is footer-only trivia; an "Engine command" sits in Recent | `scene_table.rs:1055` `palette-recent` | single |
| UI-b2-110 | S3 | Palette engine rows: blank shortcut column and "Item(s)" naming | `scene_table.rs:1056` `palette-engine` | single |
| UI-b2-117 | S2 | "Copled…" — misspelled transient button label in About Version | `scene_table.rs:1063` `about-version` | single |
| UI-b3-24 | S2 | Two palettes overlap and search ignores the query | `scene_table.rs:1209` `palette-menus` | single |
| UI-b3-52 | S2 | Calculator takes over the window and strands its empty controls | `scene_table.rs:1413` `manager-calculator` | single |
| UI-b3-53 | S2 | Clone form: staged credentials, unreachable primary at small sizes | `scene_table.rs:1415` `manager-clone` | single |

### Decision per finding

| Id | Sev | Decision (the one design to build) | Size |
| --- | --- | --- | --- |
| UI-b0-28 | S2 | The language choice shows "Partly translated: untranslated text appears in English" for a language whose table is not complete; each surface falls back as a whole. No new string table in this release. | S |
| UI-b0-47 | S3 | Make the status item a button opening a small card: version, what's new (2 lines), "Install…", "Remind me later". S | S |
| UI-b2-109 | S3 | hint chips inside the search field left segment ("> command" mode pill); keep Recent human-only. | S |
| UI-b2-110 | S3 | "Select Items"; state shown as a trailing "Off" chip separate from the category; engine rows keep a muted "agent" tag per glossary ("Engine · …" ranks last). | S |
| UI-b2-117 | S2 | "Copied" with a checkmark, button label stable ("Copy Version Info"); capitalise macOS. | S |
| UI-b3-24 | S2 | Dim and disable the surface behind the palette, rank exact command-name matches first, and bold the matched substring in each row. | M |
| UI-b3-52 | S2 | The calculators use the standard dialog frame (U1b migrates it); empty dropdowns are disabled with the hint "Load a regulators file first"; the blank tolerance row is removed. | M |
| UI-b3-53 | S2 | Empty credential fields with placeholder guidance and a keychain note; pin the footer Clone button visible at small heights. | M |

### Screens this package must lift

_No D-graded screen and no screen of the fifty worst depends on this package alone._

## How the code works today

- The manager screen is `project_manager/view.rs` (recent list, file list) with `template_list.rs` and `welcome.rs`; the support popover sits over a three-column layout (UI-b6-08). Calculators are a window view in `calculator/`; the language choice is in `shell/language.rs`.
- The scenes of this package are registered in `shell/scene_table.rs` between lines 112 and 1418 (12 entries).

## Work, in order

1. **Before pictures.** With the scene gate of U0a merged, render the 12 scenes of this package (list under Proof) into `docs/progress/u4o/before/` and keep them; the reviewer compares against these.
2. **Shared parts first.** Check that U1a, and the U2 and U3 packages named under "Depends on", are merged. Findings in the table whose cause is one of them are marked "by U1/U2/U3" in the progress file and are verified, not re-fixed.
3. **Apply the decision table**, severity S0 and S1 first, then S2, then S3. One commit per five findings. For each finding the executor: opens its scene, finds the drawing or view code from the scene function (`scene_table.rs` line in the findings table, then the function it calls), makes the change the Decision column states, re-renders the scene, opens the picture and writes one line in the progress file: finding, commit, "seen: <what the picture shows>".
4. **KiCad first.** Where a decision says to read KiCad (`D:/kelvin/ref/kicad`), the executor reads that source before editing and writes the file and line in the progress file. Where KiCad's behaviour is the reason for the fault, the fault is kept and the finding is written down as "KiCad parity" in the progress file for the owner (no silent skip).

## Proof

- For each finding the reviewer opens the before and the after picture and ticks the decision in the table. Scenes to re-render and open: `language-german`, `update-notice`, `palette-recent`, `palette-engine`, `about-version`, `palette-menus`, `palette-menus-search`, `manager-calculator`, `manager-clone`, `manager-clone-ssh`, `manager-clone-local`, `manager-clone-error`.
- Snapshots that the orchestrator judges against the bar (`docs/design-bar.md` section 8): `language-german`, `update-notice`, `palette-recent`, `palette-engine`, `about-version`, `palette-menus`, `palette-menus-search`, `manager-calculator`, `manager-clone`, `manager-clone-ssh`, `manager-clone-local`, `manager-clone-error`; each at 1440 by 900 light, at 960 by 640, and dark; target A; the screens that stay below A are listed in `below-a.md` with the cause.
- The screens of the next section are the ones the reviewer judges first; each must reach the grade it names in the progress file (U0a's scale), with the grade of the other packages' work in the same picture counted.
- `cargo check --workspace --all-targets`, `cargo xtask theme-check` and `cargo xtask scenes` (U0a) pass; the numbers go in the report. No new unit test unless a finding is a logic fault (the decision column says so).

## Out of scope

- The first screen as a whole (O2a, O3c); the frames of the calculators (U1b).

## Owner decisions

_None._

## Dropped

- UI-b6-08 and UI-b6-09 (the project manager behind the support popover; the popover over the creation form): first-run and onboarding screens belong to the orchestrator's onboarding redesign; this package neither grades nor plans them.
