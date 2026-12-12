# A9a done record

Status: done (reviewer: lead). Not merged, not pushed.

## Commits

On `t3/a9a` (from `4fe61fb5f`, then merged `v02` twice: `cf4be39cb` with the surface.rs
conflict resolved in favour of the v02 render/search descriptions, and `c99a8964d`):

- `46c04ec89` A9a: review findings with ids, evidence, rubric; kelvin.review and render finding
- `2fca7237a` A9a: fix test footprint-move splice (kept the old x token)
- `852ad3f0f` A9a: restore breaks, trim tool text for agent-text ceiling, 1536B findings page
- final commit: agent-text pin (53cacf63…) + text-changes line + this record

## What was built

- `Finding` in `crates/engine/src/ax/review/mod.rs` now serialises
  `{id, n, check, severity, refs, nets, at_mm, what, evidence?, fix}` — the A1a grader names
  `refs, nets, at_mm, severity, what` with those meanings (bare part refs, net names, mm point).
  `id` is `F-` plus 4 hex digits of an FNV-1a hash over the check, the sorted refs and the
  position rounded to 0.1 mm. `n` stays for the text output. The old `items` text survives
  internally as the skip-serialised `label` (pins keys and review tests read it).
- Evidence (`{measured, limit, unit}`) where a check compares a number: decoupling far
  (distance mm vs 6.35), pairs (skew vs limit; unknown-limit pairs use the 0.127 mm trigger),
  crystal (loop area mm2 vs 50, or pin reach mm vs 10 when only reach fails), power thin track
  (width mm vs 0.2), thermal (solidly joined lead/part count vs 0). Findings with no measured
  pair (missing decoupler, single-pad rail, same-voltage names, missing load caps) have no
  evidence. Every finding carries a `fix` sentence; no fix names a call.
- `crates/engine/src/ax/review/rubric.rs`: 12 rows — the five checks as
  checked (looked_at, found) / not applicable (looked_at 0, with why) / not checked
  (not requested this run), then the seven unchecked areas below, each with its why line.
  The rubric is on the engine `Review`, so `check {review: true}` gains it and the ids
  while keeping its overview shape.
- Paging reuses A8c's pattern once, in the engine: `ReviewArgs {from, box}`; with `from`,
  `findings` is one flat budget page over all findings (JSON ≤ 1536 B of findings) with
  `next_from`, and the next hint pages with `check {review: true, from}`. `box` keeps
  findings whose `at_mm` lies inside it.
- `kelvin.review({checks?, box?, from?})` in the sandbox (`crates/plugins/src/{facade,host,prelude,reference}.rs`,
  `kelvin.d.ts`): returns `{rubric, findings, left_undone, next_from?}` where `left_undone`
  counts findings past the page. One recipe row: `review board findings rubric evidence`.
- `render {finding: "F-3c91"}` (`crates/ax/src/ax/picture.rs`, schema in `surface.rs`):
  resolves the id against a fresh full review, draws a labelled box (±3 mm) at the finding
  and says `finding F-…: <what>`; refuses with focus/violation/schematic view and names
  `kelvin.review()` for an unknown id.

## Gates (run by the lane, post-merge, built binaries from the seat)

- `agent-text`: `agent-text: ok, hash 53cacf63d723000a1ec8642abaac93afcb75d2f65ac1eb6e94741764e95ac67c (tools/list 4435 B, instructions 2499 B), no denied names`.
  Pre-merge the same change was over the old ceiling (`always-on text … is 8359 B, over the ceiling of 8322 B`);
  the check description dropped its scoped-cap numbers and, at the v02 merge, the v02 text
  (ceilings 4500/7000) absorbed the finding property. Pin updated with its line in
  `docs/ax/text-changes.md` in this commit.
- `comments`: `comments: 0 forbidden in 0 files`
- `dead-pub`: `dead-pub: 0 problems`
- `file-size`: `file-size: 0 problems`
- `test-bar`: `test-bar: 0 problems`
- `swallow`: `swallow: 0 problems`
- `dup-fn`: `dup-fn: 0 problems`

## Tests added (each seen failing against a one-line break, then restored)

- `an_injected_far_capacitor_is_found_with_its_distance` (engine review tests): moves the
  nearest decoupler of a far pin 3 mm directly away on a copy of pic_programmer and asserts
  the evidence equals the distance recomputed from the moved board's pad positions.
  Break: evidence measured `+ 1.0`. Failed with
  `assertion left == right failed: the distance to C1 computed from the moved board`.
- `a_finding_keeps_its_id_after_an_unrelated_edit`: moves R1 5 mm on the copy; the
  decoupling finding keeps its `F-xxxx` id. Break: id salted with the current time
  (an unstable salt standing in for hashing the revision in). Failed on the id equality assert.
- `the_rubric_never_says_checked_for_an_area_without_a_check`: every `checked` row matches a
  ran check with `looked_at > 0` and the same counts; the seven unchecked areas are exactly
  the list below; a power-only run marks decoupling `not checked` / `not requested this run`.
  Break: unchecked areas emitted as `checked`. Failed.
  The three breaks were applied together in one run (independent behaviours);
  result line: `test result: FAILED. 0 passed; 3 failed; 0 ignored`.
- `review_through_the_facade_returns_the_rubric_and_findings` (plugins facade kata).
  Break: facade returned `"rubric": []`. Failed; the docs/recipe tests beside it passed
  (`2 passed; 1 failed`).
- `a_picture_by_finding_id_draws_its_box` (ax tests): saves a PNG by id, asserts the box
  holds the finding point, the id is drawn, and `F-zzzz` is refused.
  Break: lookup `finding.id != id`. Failed (`0 passed; 1 failed`).

Final green, post-merge seat run (`test -p kelvin-engine -p kelvin-plugins -p kelvin-ax --lib -- review the_docs_name every_call a_picture_by_finding_id`):

- engine: `test result: ok. 14 passed; 0 failed; 6 ignored`
- plugins: `test result: ok. 6 passed; 0 failed; 0 ignored`
- ax: `test result: ok. 4 passed; 0 failed; 0 ignored`

## Suites

None run by the lane (section 4). No paid agent run.

## By-eye proof

`kelvin.review()` (via the MCP `do` tool) on a copy of `pic_programmer` in `/tmp`, post-merge
binary copied aside from the shared seat target (another lane's build overwrote it once;
the copy carries the `finding` schema property). Reply 2786 B, read in full; no false
statement spotted. Shortened quote:

```
findings[4]:
  - at_mm[2]: 115.57,111.76
    check: decoupling
    evidence: {limit: 6.35, measured: 33.283, unit: mm}
    fix: move C1 within 6.35 mm of U2.14
    id: F-04cf
    nets[1]: VCC
    refs[2]: U2,C1
    severity: warning
    what: 1 power pin on VCC has no capacitor within 6.35 mm; nearest is C1 (100µF) at 33.3 mm
  ...
left_undone: 1
next_from: 4
rubric[12]:
  - area: decoupling, found: 5, looked_at: 5, state: checked
  - area: crystal, found: 0, looked_at: 0, state: not applicable, why: no crystal is wired to a driver
  - area: impedance, state: not checked, why: no impedance is calculated from the stackup
```

Keys probe: `findings,left_undone,next_from,rubric | at_mm,check,evidence,fix,id,n,nets,refs,severity,what | 4 | 4 | 1`;
page 2 (`from: 4`) returns the 5th finding with `left_undone: 0`. The five warnings are the
known pic_programmer far-decoupler set (U2.14/C1, U6.1/C6, U5.14/C6, U4.5/C1, U1.8/C6).

## Deviations from the package text (decisions, per section 6)

- `items`, `x`, `y`, `detail` are gone from the serialised finding (the outcome shape wins);
  `what` replaces `detail`, `at_mm` replaces `x/y`, and the old items join lives on as the
  unserialised `label` for pin keys and the existing review tests.
- `left_undone` is a count of findings past the page (the codebase's existing meaning for
  the name), with `next_from` beside it.
- Thermal evidence encodes the count that was compared with 0 (`unit: "leads"` / `"parts"`);
  the pairs unknown-limit evidence limit is the 0.127 mm trigger threshold.
- In `from` mode the flat page sits in `findings` and `advisory` is empty; counts and
  rubric `found` still describe all findings.
- `kelvin.review` also accepts `box` (findings filtered by `at_mm` inside it), per the
  outcome signature `{box?, checks?}`.

## Unsure about

The areas the review does not check (the rubric's fixed not-checked list, verbatim):

- impedance — no impedance is calculated from the stackup
- return paths — return paths are not traced
- creepage — creepage paths are not measured
- thermal vias under a hot part — thermal vias under hot parts are not counted
- antenna keep-out — antenna keep-out areas are not checked
- silkscreen — silkscreen legibility and placement are not reviewed
- assembly — assembly and test-point coverage are not reviewed

Also:

- Finding ids are 16 bits of hash: collisions across a large finding list are possible by
  design (the package fixes 4 hex digits); `render {finding}` takes the first match.
- `render {finding, changes: true}` lets `changes` win and ignores the finding (the changes
  path never reaches the finding resolution).
- The seat target directory is shared between lanes: a kelvin binary copied from it must be
  rechecked for the `finding` schema property before use as proof.

## Follow-ups

None. `fix` stays a sentence; applying fixes is A9b's separate package.
