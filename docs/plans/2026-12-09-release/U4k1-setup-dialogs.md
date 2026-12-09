# U4k1 Board Setup and Schematic Setup

| | |
| --- | --- |
| Track | Screens |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group U-3 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Ember 1.1. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group U-3 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 (opens the before and after picture of every finding) |
| Size | L, about 800 changed lines; two commits (shell first, pages second) |
| Depends on | U1a, U2b, U2d, U2f, U0f |
| Blocks | U4k2 (the rule editor sits inside Board Setup) |
| Owns | `crates/app/src/setup/mod.rs` (`WIDTH` 1040 and `HEIGHT` 620 at lines 51-52, tree 220 wide), `setup/net_classes.rs`, `setup/stackup.rs`, `setup/severities.rs`, `setup/constraints.rs`, the other pages in `setup/` |
| Shares | `setup/mod.rs` with U1a (frame) and U4k2 (rule editor entry). |

## Outcome

- Every finding in the table below is fixed in the picture, not in the code alone: 4 findings (0 of severity S0 or S1) in the 25-page Board Setup and the Schematic Setup dialogs. The target is grade A (U0a's scale, which now includes the measured bar of U0f) on every screen of this package, not B: the screen sits next to the approved mockup (`docs/design-bar/window-checks.png`) without apology.
- Screens that cannot reach A, and why: none known. The executor writes every screen that stays under A, with the cause (KiCad parity, a machine limit, a missing feature, an owner choice), into `docs/progress/u4k1/below-a.md`; the orchestrator decides each.
- Shared parts: the screens use the dock header, the inspector's label and field rows and the list row with one gliding hover (U0f, section 8); where a screen of this package draws its own version, the decision column says to replace it.
- The decisions of the table are the design; where the examiners offered two ways, one is chosen here (the Decision column). Shared causes are not fixed here: the dialog frame is U1a, controls U2, words U3, dark and small U5.

## Findings covered

| Id | Sev | Finding | Scene anchor | Theme |
| --- | --- | --- | --- | --- |
| UI-b3-36 | S2 | Board Setup is a 25-page dialog with no search and clipped sections | `scene_table.rs:1308` `board-setup` | UIT-14 |
| UI-b3-37 | S3 | Board Setup footer: import action reads as a label, OK/Cancel order is fine but lonely | `scene_table.rs:1308` `board-setup` | single |
| UI-b3-38 | S2 | Netclass and stackup tables cramp headers and hide units | `scene_table.rs:1311` `board-setup-netclasses` | UIT-14 |
| UI-b3-41 | S2 | Schematic Setup is Board Setup's sibling with the same faults, plus emptier pages | `scene_table.rs:1324` `schematic-setup` | UIT-14 |

### Decision per finding

| Id | Sev | Decision (the one design to build) | Size |
| --- | --- | --- | --- |
| UI-b3-36 | S2 | Add settings search at the top of the sidebar, visible scrollbars, and a minimum window size below which the dialog becomes a full-window page. | M |
| UI-b3-37 | S3 | Style footer actions as buttons; show a dot on changed pages in the sidebar. | S |
| UI-b3-38 | S2 | Units in the field suffix, not the header; searchable picker with row for "New net class…"; placeholder text in muted italic, real values in ink; swatch + name in colour rows. | M |
| UI-b3-41 | S2 | Share one settings-dialog shell with Board Setup (search, scrollbars, footer rules) and apply UI-b3-40 empty states. | M |

### Screens this package must lift

_No D-graded screen and no screen of the fifty worst depends on this package alone._

## How the code works today

- Both setups are one view in `setup/mod.rs`: a fixed 1040 by 620 card (`WIDTH`, `HEIGHT`), a 220 wide page tree, one page body. Pages are files of `setup/` (25 for the board, about 8 for the schematic). The card does not follow the window height (U1a's `fit`).
- The scenes of this package are registered in `shell/scene_table.rs` between lines 1308 and 1367 (35 entries).

## Work, in order

1. **Before pictures.** With the scene gate of U0a merged, render the 35 scenes of this package (list under Proof) into `docs/progress/u4k1/before/` and keep them; the reviewer compares against these.
2. **Shared parts first.** Check that U1a, and the U2 and U3 packages named under "Depends on", are merged. Findings in the table whose cause is one of them are marked "by U1/U2/U3" in the progress file and are verified, not re-fixed.
3. **Apply the decision table**, severity S0 and S1 first, then S2, then S3. One commit per five findings. For each finding the executor: opens its scene, finds the drawing or view code from the scene function (`scene_table.rs` line in the findings table, then the function it calls), makes the change the Decision column states, re-renders the scene, opens the picture and writes one line in the progress file: finding, commit, "seen: <what the picture shows>".
4. **KiCad first.** Where a decision says to read KiCad (`D:/kelvin/ref/kicad`), the executor reads that source before editing and writes the file and line in the progress file. Where KiCad's behaviour is the reason for the fault, the fault is kept and the finding is written down as "KiCad parity" in the progress file for the owner (no silent skip).

5. **Search and footer (UI-b3-36, UI-b3-37, UIT-14).** A search field at the top of the page tree that filters the tree by page name and by the labels of the page's fields (the labels are in each page's `view`; a `labels(&self) -> Vec<&str>` per page is added), a dot on a page with changed values, the footer actions drawn as buttons, a minimum window below which the dialog is the full window. Scroll bars through U2d.
6. **Tables (UI-b3-38).** Units go into the field (U2f); the net class picker is searchable with a "New net class…" row; placeholders in muted italic, real values in ink.
7. **Schematic Setup (UI-b3-41).** Same shell, same footer; the empty pages follow U2b's empty-page rule.

## Proof

- For each finding the reviewer opens the before and the after picture and ticks the decision in the table. Scenes to re-render and open: `board-setup`, `board-setup-constraints`, `board-setup-sizes`, `board-setup-netclasses`, `board-setup-severities`, `board-setup-removed-layer-items`, `board-setup-import`, `board-setup-maskpaste`, `board-setup-teardrops`, `board-setup-tuning`, `board-setup-formatting`, `board-setup-classes`, `board-setup-layers`, `board-setup-rules`, `board-setup-rules-complete`, `board-setup-defaults`, `board-setup-stackup`, `board-setup-finish`, `board-setup-hatch`, `board-setup-profiles`, `board-setup-tuning-profile`, `board-setup-netclass-picker`, `board-setup-stackup-color`, `schematic-setup`, `schematic-setup-netclasses`, `schematic-setup-textvars`, `schematic-setup-embedded`, `schematic-setup-formatting`, `schematic-setup-annotation`, `schematic-setup-fieldnames`, `schematic-setup-pinmap`, `schematic-setup-bom`, `schematic-setup-buses`, `schematic-setup-fieldnames-space`, `schematic-setup-import`.
- Snapshots that the orchestrator judges against the bar (`docs/design-bar.md` section 8): `board-setup`, `board-setup-constraints`, `board-setup-sizes`, `board-setup-netclasses`, `board-setup-severities`, `board-setup-removed-layer-items`, `board-setup-import`, `board-setup-maskpaste`, `board-setup-teardrops`, `board-setup-tuning`, `board-setup-formatting`, `board-setup-classes`; each at 1440 by 900 light, at 960 by 640, and dark; target A; the screens that stay below A are listed in `below-a.md` with the cause.
- The screens of the next section are the ones the reviewer judges first; each must reach the grade it names in the progress file (U0a's scale), with the grade of the other packages' work in the same picture counted.
- `cargo check --workspace --all-targets`, `cargo xtask theme-check` and `cargo xtask scenes` (U0a) pass; the numbers go in the report. No new unit test unless a finding is a logic fault (the decision column says so).

## Out of scope

- Rule editor screens (U4k2); the frame itself (U1a).

## Owner decisions

_None._

## Dropped

_None._
