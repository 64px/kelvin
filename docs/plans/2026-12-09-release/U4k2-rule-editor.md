# U4k2 Rule editor and custom rules

| | |
| --- | --- |
| Track | Screens |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group U-3 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Ember 1.1. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group U-3 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 (opens the before and after picture of every finding) |
| Size | M, about 450 changed lines |
| Depends on | U0e, U1d, U2f, U4k1, U0f |
| Blocks | none |
| Owns | `crates/app/src/setup/rule_editor/` (`view.rs`, `draft.rs`, `bitmaps.rs`), `syntax_help/` |
| Shares | `setup/rule_editor/view.rs` with U1d (the syntax help step). |

## Outcome

- Every finding in the table below is fixed in the picture, not in the code alone: 3 findings (2 of severity S0 or S1) in the DRC rule editor overlays and the custom rule text. The target is grade A (U0a's scale, which now includes the measured bar of U0f) on every screen of this package, not B: the screen sits next to the approved mockup (`docs/design-bar/window-checks.png`) without apology.
- Screens that cannot reach A, and why: none known. The executor writes every screen that stays under A, with the cause (KiCad parity, a machine limit, a missing feature, an owner choice), into `docs/progress/u4k2/below-a.md`; the orchestrator decides each.
- Shared parts: the screens use the dock header, the inspector's label and field rows and the list row with one gliding hover (U0f, section 8); where a screen of this package draws its own version, the decision column says to replace it.
- The decisions of the table are the design; where the examiners offered two ways, one is chosen here (the Decision column). Shared causes are not fixed here: the dialog frame is U1a, controls U2, words U3, dark and small U5.

## Findings covered

| Id | Sev | Finding | Scene anchor | Theme |
| --- | --- | --- | --- | --- |
| UI-b6-74 | S2 | Overlay illustrations: lavender dimension lines nearly invisible; Conditions/Add-condition clipped by footer in half the overlays | `scene_table.rs:2120` `rule-editor-overlay-courtyard` | single |
| UI-b7-04 | S1 | Constraint values are unlabeled floating zeros, unit outside the field | `scene_table.rs:2146` `rule-editor-menu` | single |
| UI-b7-24 | S1 | Custom rule is a raw S-expression box with no help or validation | `scene_table.rs:2145` `rule-editor-new-custom` | single |

### Decision per finding

| Id | Sev | Decision (the one design to build) | Size |
| --- | --- | --- | --- |
| UI-b6-74 | S2 | Dimension lines in ink at 1.5 pt with end ticks aligned to the field (colour is for data only); one wording "Where this applies:"; the pane scrolls with the footer pinned. | M |
| UI-b7-04 | S1 | give every field a text label ("Minimum drill size", "Via diameter, min/max"), put the unit inside the field's right edge, validate >0 with an inline message and disable Save while invalid. | M |
| UI-b7-24 | S1 | syntax-highlighted editor with inline parse errors, three worked examples, and "Syntax help" present (as in every sibling scene). | M |

### Screens this package must lift

| Scene | Grade | Rank in the fifty worst | What the screen is for | Other packages that lift it |
| --- | --- | --- | --- | --- |
| `rule-editor-overlay-hole-to-hole` | D | 3 | Set hole-to-hole constraint | U1a |
| `rule-editor-overlay-silk-to-silk` | D | 19 | Set silk-to-silk constraint | U1a |
| `rule-editor-overlay-via-count` | D | 20 | Set via-count constraint | U1a |
| `rule-editor-new-custom` | D | - | Write a custom rule | - |

## How the code works today

- The rule editor draws KiCad's rule-editor panels with overlay illustrations (`bitmaps.rs`) and a draft model (`draft.rs`); the custom rule box edits the S-expression text and opens syntax help through U1d's step.
- The scenes of this package are registered in `shell/scene_table.rs` between lines 2110 and 2146 (12 entries).

## Work, in order

1. **Before pictures.** With the scene gate of U0a merged, render the 12 scenes of this package (list under Proof) into `docs/progress/u4k2/before/` and keep them; the reviewer compares against these.
2. **Shared parts first.** Check that U1a, and the U2 and U3 packages named under "Depends on", are merged. Findings in the table whose cause is one of them are marked "by U1/U2/U3" in the progress file and are verified, not re-fixed.
3. **Apply the decision table**, severity S0 and S1 first, then S2, then S3. One commit per five findings. For each finding the executor: opens its scene, finds the drawing or view code from the scene function (`scene_table.rs` line in the findings table, then the function it calls), makes the change the Decision column states, re-renders the scene, opens the picture and writes one line in the progress file: finding, commit, "seen: <what the picture shows>".
4. **KiCad first.** Where a decision says to read KiCad (`D:/kelvin/ref/kicad`), the executor reads that source before editing and writes the file and line in the progress file. Where KiCad's behaviour is the reason for the fault, the fault is kept and the finding is written down as "KiCad parity" in the progress file for the owner (no silent skip).

5. **Constraint fields (UI-b7-04).** A text label per field ("Minimum drill size", "Via diameter, minimum and maximum"), the unit inside the field (U2f), validation of > 0 with an inline message and OK disabled with its reason (U2b).
6. **Custom rule (UI-b7-24).** Syntax highlighting of the rule text, the parse error under the line it belongs to (the engine's parser already reports a position: use it), three worked examples under "Examples", "Syntax help" present as in every sibling scene.

## Proof

- For each finding the reviewer opens the before and the after picture and ticks the decision in the table. Scenes to re-render and open: `rule-editor-overlay-courtyard`, `rule-editor-overlay-physical`, `rule-editor-overlay-creepage`, `rule-editor-overlay-connection-width`, `rule-editor-overlay-copper-to-hole`, `rule-editor-overlay-absolute-length`, `rule-editor-overlay-permitted-layers`, `rule-editor-overlay-orientation`, `rule-editor-overlay-text-height`, `rule-editor-overlay-via-style`, `rule-editor-menu`, `rule-editor-new-custom`.
- Snapshots that the orchestrator judges against the bar (`docs/design-bar.md` section 8): `rule-editor-overlay-courtyard`, `rule-editor-overlay-physical`, `rule-editor-overlay-creepage`, `rule-editor-overlay-connection-width`, `rule-editor-overlay-copper-to-hole`, `rule-editor-overlay-absolute-length`, `rule-editor-overlay-permitted-layers`, `rule-editor-overlay-orientation`, `rule-editor-overlay-text-height`, `rule-editor-overlay-via-style`, `rule-editor-menu`, `rule-editor-new-custom`; each at 1440 by 900 light, at 960 by 640, and dark; target A; the screens that stay below A are listed in `below-a.md` with the cause.
- The screens of the next section are the ones the reviewer judges first; each must reach the grade it names in the progress file (U0a's scale), with the grade of the other packages' work in the same picture counted.
- `cargo check --workspace --all-targets`, `cargo xtask theme-check` and `cargo xtask scenes` (U0a) pass; the numbers go in the report. No new unit test unless a finding is a logic fault (the decision column says so).

## Out of scope

- Duplicate `rule-editor-new-*` scenes (U0e).

## Owner decisions

_None._

## Dropped

_None._
