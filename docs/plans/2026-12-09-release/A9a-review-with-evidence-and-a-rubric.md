# A9a A review that shows its evidence and its limits: `kelvin.review()`

| | |
| --- | --- |
| Track | Agents, second pass |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group A-1 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5: what a review covers, and what it says it did not cover, are judgement; a false "clean" is the worst outcome. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group A-1 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: orchestrator; a person who has reviewed a board reads one output |
| Size | M, about 900 changed lines (about 450 code, 450 tests and fixtures) |
| Depends on | A3d (`kelvin.measure` and picture marks), A3c (typed reads), A8c (budgets), A1a (the `review` family that grades it) |
| Blocks | A9d (the `review` rows of the new families) |
| Owns | `crates/engine/src/ax/review/mod.rs` (finding ids, the coverage table), `crates/engine/src/ax/review/rubric.rs` (new), `crates/plugins/src/prelude.js` and `kelvin.d.ts` (`kelvin.review`), `crates/ax/src/ax/surface.rs` (the `check` schema text only), `crates/engine/src/ax/recipes.tsv` (one row) |
| Shares | `review/mod.rs` with nobody known; `prelude.js` and `kelvin.d.ts` with A3c, A3d (order A3c, A3d, this) |

## Efficiency ruling of 2026-12-09: no paid agent run in this package

The owner: "after all the changes we run the benchmark once, to not waste my subscription usage". `EXECUTION.md` section 5 wins over every step and proof below that starts a live agent (`claude -p`, `bench-ax`, `bench-agent run` or `suite`, a smoke, daily, weekly or nightly plan, a measurement of one text or surface against another). While the plan is built this package is proven without an agent: tests on fixtures and reference solutions, and a `--dry` mode that stops where the agent would start and prints the command. Every live measurement this package asks for is an arm or a family of the one campaign that runs after the whole plan is merged.

## Outcome

- `kelvin.review({box?, checks?})` returns findings in the shape that a person pastes into a report and that the A1a `review` family scores: `{id, check, severity, refs, nets, at_mm, what, evidence, fix}`. The `id` is stable (a hash of check, refs and rounded position), so a finding keeps its id across calls and edits that do not touch it, and an agent can say "F-3c91 is fixed".
- `evidence` is a number from `kelvin.measure` (the pad-to-capacitor distance and the limit; the skew in mm and the limit), so the agent need not re-measure. `fix` is the call that would fix it when one verb does (A9b), else a sentence.
- The reply starts with a **rubric**: which areas the review checked, which it skipped and why, which do not apply to this board. Today it has five checks (`CHECKS`, `review/mod.rs:34`: power, decoupling, crystal, pairs, thermal); the rubric lists them with `looked_at` and `found` per check and names the areas it does not look at (impedance, return paths, creepage, thermal vias under a hot part, antenna keep-out, silkscreen, assembly), so "no findings" cannot be read as "clean".
- `render {marks}` draws one picture for a finding by its id (A3d marks), so a report is the list plus pictures with no hand drawing.

## Findings covered

| Id | Sev | One line | Anchor (commit `defff1147`) |
| --- | --- | --- | --- |
| AG-17 | S2 | five checks, no stable ids, no evidence value, no picture per finding, no statement of what was not covered | `crates/engine/src/ax/review/mod.rs:34` `CHECKS`; `:50-62` `Finding {n, check, severity, x, y, items, detail}` (`n` is a position in one list, not an id) |

## How the code works today

- `check {review: true}` runs the checks of `CHECKS` (five names with a one-line rule that cites its source: for decoupling, "within 6.35 mm in a straight line (Microchip ...)"), with per-rule limits as constants (`DECOUPLING_REACH_MM` `:24`, `USB2_SKEW_MM`, `CRYSTAL_LOOP_MM2`, ...). It returns `Finding` rows (`n`, `check`, `severity` Warning or Advisory, `x`, `y`, `items` as text, `detail` as text) and `CheckRow {check, looked_at, found, shown}` (`:70`) per check. So the rubric's per-check counts exist; the not-covered list and the ids do not.
- The files: `review/power.rs`, `rails.rs`, `signals.rs` (pairs, crystal), `layout.rs`, `pins.rs`, `parts.rs`, `tests.rs`.
- The A1a `review` family scores an agent's findings against injected defects with their positions (`A1a` step 5, the `review` generator); the grader reads `{refs, nets, at_mm, severity, what}` (A1a; the exact field names are the executor's to match from `xtask/src/bench_ax` once A1a lands).

## Work, in order

1. **Ids and shape.** Add `id` (the 4 hex digits of a hash of check, sorted refs and position rounded to 0.1 mm), `refs: Vec<String>`, `nets: Vec<String>`, `at_mm: [f64; 2]`, `evidence: Option<Evidence>` to `Finding`; keep `n` for the current text output. `items` becomes the join of `refs` for the text form.
2. **Evidence.** In each check, record the measured value and the limit it was compared with: decoupling (distance mm, reach 6.35), pairs (skew mm, limit), crystal (loop area, limit), power (track width, 0.2), thermal (the relief state). Use the helper of A3d if it is in the tree; the checks already compute these numbers to compare them, so the code keeps the number instead of dropping it.
3. **The rubric.** `rubric.rs`: a static table of areas with `checked_by` (a check name or none): the five checks plus the areas that have no check. The reply's `rubric` lists each area as `checked` (with counts), `not checked` (no check exists; one line each) or `not applicable` (a decision from the board: no crystal, no pairs). The not-covered list is a fixed text, written once and read by the owner; it must be true: each line is something a person doing a design review would look at and Kelvin does not.
4. **The verb.** `kelvin.review(opts)` in the sandbox returns `{rubric, findings, left_undone}` with the budget of A8c (findings 3 KB, `from` cursor). `check {review}` keeps its shape and gains the ids.
5. **Fix hints.** For a decoupling finding `fix` is the A9b call when A9b exists; until then a sentence ("move C5 within 6.35 mm of U2 pin 14"). Do not write a call that no verb accepts.
6. **Pictures.** `render {finding: "F-3c91"}` is a shorthand that A3d's marks make: box around the finding and a label. One line in `recipes.tsv`: "review the board".

## Proof

| Finding | Before | After |
| --- | --- | --- |
| AG-17 | a review of a board with an injected far capacitor lists it with `x`, `y` and no distance; "no findings" does not say what was not looked at | the finding has an id and `evidence: {measured: 9.1, limit: 6.35, unit: mm}`; the rubric lists seven areas as not checked |

- `an_injected_far_capacitor_is_found_with_its_distance` (checks logic against an expectation that is not the code: a board made by moving a capacitor of a corpus board by a known distance; the evidence equals the distance computed by hand). Break: compare to the wrong pin.
- `a_finding_keeps_its_id_after_an_unrelated_edit` (pins stable ids): move another part; the id of the finding is unchanged. Break: hash the revision into the id.
- `the_rubric_never_says_checked_for_an_area_without_a_check` (guards the honesty of "no findings"): every area marked checked has a check that ran with `looked_at > 0`. Break: mark all areas checked.
- By eye: the executor reviews one corpus board with `kelvin.review()` and a person reads the output once for a statement that is false.

## Out of scope

New checks (impedance, return paths and the rest are listed as not checked, not built here: each is a package of its own). Auto-fix (A9b). Severity re-grading.

## Owner decisions

The not-covered list is a public statement of what Kelvin does not review; the owner reads it before it ships.

## Dropped

A score or a grade for the board: a number would be read as a verdict. Not verified: the field names that the A1a `review` grader reads.
