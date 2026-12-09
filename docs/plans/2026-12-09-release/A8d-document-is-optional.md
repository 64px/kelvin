# A8d The `document` argument stops being a wall: infer it, or list the choices

| | |
| --- | --- |
| Track | Agents, second pass |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group A-2 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Ember 1.1: one rule in one function, then a check of 14 commands. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group A-2 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: orchestrator |
| Size | S, about 350 changed lines (about 120 code, 230 tests) |
| Depends on | A8a (the contract of the refusal text) |
| Blocks | none |
| Owns | `crates/engine/src/core/engine_apply.rs` (`run_calls`, one step before `Args::parse`), `crates/engine/src/core/args.rs` (one helper), `crates/engine/src/core/sch_create.rs`, `sch_draw.rs`, `sch_import_graphics.rs`, `sch_place.rs` (the `DOCUMENT` argument text only) |
| Shares | `engine_apply.rs` with every package that adds a call-level rule (one step here) |

## Outcome

- A schematic command called without `document` runs when the design has exactly one schematic document, or when the call names an item (an `ids` or `of` argument) that lives in one. The reply says `document: "x.kicad_sch"` so the agent learns the name it did not give.
- When the design has several schematic documents and the call names none, the refusal lists them: "argument `document` is required: the design has 3 schematic documents: top.kicad_sch, power.kicad_sch, io.kicad_sch; give one".
- The transcripts' last post-tuning cause of error is gone: 3 of the 5 `axeff8` tool errors were `wire.add` without `document` in one task (`AG0` section 4b, tally 1).

## Findings covered

| Id | Sev | One line | Anchor (commit `defff1147`) |
| --- | --- | --- | --- |
| AG-25 | S2 | 14 schematic commands need `document` (`DOCUMENT.required()`) that the session can infer | `crates/engine/src/core/sch_create.rs:49,79,93,107,168,195` (6); `sch_draw.rs:36,55,78,109` (4); `sch_import_graphics.rs:36` (1); `sch_place.rs:45,64,79` (3); the argument text is `sch_create.rs:36`; the parse step is `args.rs:96-120` (`Args::parse`: "the argument is required" at `:113`); the caller is `engine_apply.rs:287` |

## How the code works today

- `DOCUMENT` is an `ArgDef` of kind text, "The schematic document, as summary names it." (`sch_create.rs:36`); a command lists `DOCUMENT.required()` in its `args`. `Args::parse(def.args, &call.args)` fails with `argument "document": the argument is required` when it is absent (`args.rs:113`). The parse has no access to the design: it works on the static table.
- The caller `run_calls` (`engine_apply.rs:280-296`) has the `Commit`, so the design: `commit.design().documents()` and `name(doc)` list the documents, and `screen_document(design, name)` (`sch_create.rs:258`) maps a name to a screen document. `sch_import.rs:37` and `sch_annotate.rs:41` have their own `DOCUMENT` argument (annotate's is already optional for the whole-schematic scope), and `pcb_draw.rs:127` is the board's.
- The single-document case is the common one for a design made by an agent from nothing; a hierarchy has several.

## Work, in order

1. **The rule.** In `run_calls`, before `Args::parse`, if the command's table has an argument named `document` that is required, the call's args are an object with no `document` and no `document` key at all, and the design has exactly one schematic document, set `document` to its name in a copy of the args. The count is `design.documents()` filtered to `DocId::Screen(_)`. Do not touch a call that gave `document` (even a wrong one: that is an error as today).
2. **An item names it.** If the call has `ids` or an `id`-like argument and the first id resolves to an item in one screen document, use that document. Read `Design::find_item`-style lookups in `core/design/` first; if the lookup is not cheap (a scan of every document), skip this clause and say so in the progress file: the single-document rule is the whole benefit.
3. **The refusal with choices.** When there is more than one document and none is given, replace "the argument is required" with the text above, built by one helper in `args.rs` that the rule calls (not a new error type: `CommandError::argument("document", ...)`).
4. **The reply.** The reply's `description` or `output` says which document was used when it was inferred, one clause.
5. **The text.** The `DOCUMENT` argument's own text becomes "The schematic document, as summary names it; leave it out when the design has one." The search signature of 14 commands now shows it as optional by text, not by type (the schema still lists it as required: the `required` flag stays true in the table for the schema; do not change the table for 14 commands; the engine-side rule is what accepts the call). The executor decides which is simpler: a `required` flag that the schema shows but the parser forgives is a lie to the agent; change the 14 tables to not required and have the 14 `run` functions get the document through one helper that does steps 1 to 3. The second is the smaller lie and is the default of this plan.

## Proof

| Finding | Before | After |
| --- | --- | --- |
| AG-25 | `wire.add` without `document` fails; after the failure the agent calls `summary` and tries again (2 calls) | the call runs; the reply names the document |

- `a_command_without_document_runs_on_the_only_schematic` (pins AG-25 for each of the 14 commands, by a loop over their names that places or draws a minimal item). Break: skip `DocId::Screen` filtering so the board counts as a document; the call fails.
- `with_three_schematics_the_refusal_lists_them_by_name` (pins the choice list). Break: remove the list.
- `a_wrong_document_is_still_an_error` (guards that inference never hides a typo). Break: infer when the name is unknown.

## Out of scope

The board's `document` (a board design has one board: `pcb_draw.rs:127` is its own question, and no transcript error names it). The mixed case of two boards.

## Owner decisions

None.

## Dropped

Inferring `sheet` or `page` arguments (hierarchy pages): the rule would guess between sheet instances, which is a design decision. Not verified: that the 14 commands are all the ones that a schematic agent uses (the transcripts show only `wire.add`).
