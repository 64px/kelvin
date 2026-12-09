# C5 Tidy silkscreen: move the reference labels that sit on pads, one preview, one undo

| | |
| --- | --- |
| Track | Convenience: the work the software takes over |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group T-C (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5: a new placement algorithm with a hard rule about what it may move; a wrong rule moves what the user placed. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group T-C (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: orchestrator (opens the before and after pictures) |
| Size | M, about 950 changed lines (about 420 code, 90 app, 440 tests) |
| Depends on | C4 (the marker menu row pattern in `shell/checks/edit.rs`, first), W3C (stable marker ids) |
| Blocks | none |
| Owns | `crates/engine/src/core/pcb_tidy_silk.rs` (new: the command `board.tidy_silkscreen`), `crates/engine/src/core/mod.rs` and `commands.rs` registration lines only, `crates/app/src/shell/checks/edit.rs` (one row and one `CheckPick::MoveLabel`), `crates/app/src/shell/checks.rs` (the `CheckPick` variant only) |
| Shares | `crates/app/src/shell/checks/edit.rs` and `checks.rs` with C4 (C4 first) and W3C (first) |

## Outcome

- The command `board.tidy_silkscreen` (palette: "Tidy silkscreen") with `apply: false` returns one line per footprint reference label that sits on a pad, over another label, or past the board edge: `R5: over pad 1 of C3 -> moved 1.2 mm up`, and changes nothing. With `apply: true` it moves exactly those labels, in one undo step, and nothing else.
- A label that does not collide is never moved. A locked label is never moved. A label with no free place stays where it is and is listed as `U1: no free place`. No text, size, layer, visibility or footprint changes.
- On a DRC marker for silkscreen over a pad ("Silkscreen clipped by solder mask") whose item is a footprint's reference label, the marker menu offers "Move label off the pad". It moves that one label and says "Moved R5's label." with Undo.

## Findings covered

| Id | Score | One line | Live anchor |
| --- | --- | --- | --- |
| FRIC-07 | 80 | Reference labels are dragged off pads by hand on every board | no command moves footprint reference text for collisions: `rg -n "tidy\|silk" crates/engine/src/core/*.rs` finds none; the schematic placer is `item.autoplace_fields` (`core/sch_edit.rs:75`); the board's DRC reports and does not fix (`pcb/drc/code.rs:55` `SilkMaskClearance` "Silkscreen clipped by solder mask", `:56` `SilkEdgeClearance`, `:57` `SilkClearance` "Silkscreen clearance") |

## How the code works today

A footprint's reference label is a `Field` in `Footprint.fields` (`pcb/text.rs:237`: `{text: Text, id: FieldId, ordinal, name}`; `FieldId::Reference` is the reference). `Text` (`pcb/text.rs:199`) holds `base: EdaText` (pos, size, angle, mirrored, visible), `layer`, `locked: bool` and `uuid`. Its box on the board is `item_bbox::text_bbox(board, Some(&footprint), &text)` (`pcb/item_bbox.rs:58`); a pad's is `item_bbox::pad_bbox(&pad, max_error)` (`:71`); a footprint's body box without text is `item_bbox::footprint_bbox(board, &footprint, false)` (`:120`). `board.design.silk_clearance` (`pcb/design_settings.rs:37`) is KiCad's "minimum silkscreen item clearance".

The move command that exists is `board_item.offset {ids, dx, dy}` (`core/pcb_position_relative.rs:40`): it moves board items by an offset and refuses a locked item. The silk DRC is in `pcb/drc/`; the codes are above. The marker menu is `shell/checks/edit.rs:146` `marker_menu` (see C4). `State::toast(title, detail, undo: bool)` (`shell/mod.rs:1625`) shows a toast with Undo when `undo` is true.

KiCad's JLCPCB-published minimum distance from pad to silkscreen is 0.15 mm (the report cites `https://jlcpcb.com/capabilities/pcb-capabilities`; not re-read here).

## Work, in order

1. **The collision test, `pcb_tidy_silk.rs`.** For each footprint, for the field with `id == FieldId::Reference`, when `text.base.visible`, `!text.locked`, `text.layer` is `F_SILKS` or `B_SILKS`, and the shown text is not empty (`field_shown_text`, `pcb/text_vars.rs:279`): the label collides when its box (`text_bbox`) inflated by `gap` intersects (a) the box of any pad of any footprint, where `gap = max(board.design.silk_clearance, mm_to_iu(0.15))`; (b) the box of another footprint's visible silk label (kept or moved); (c) the outside of the board's Edge.Cuts bounding box shrunk by `gap` (use the outline bbox `fab::checks::outline` or the edge-cuts box helper; if the board has no closed outline, skip (c)). Decision: boxes, not the DRC engine, so the whole pass is one fast loop with no zone fill; the DRC runs only in the proof. Pads on the other side of the board do not count (compare `pad.layers` with the label's layer side: a front label ignores pads that are only on B.Cu and through-hole pads count on both).
2. **The candidate rule.** For a colliding label, build 8 candidate centres around `footprint_bbox(board, fp, false)` (body without text): above, below, left, right, then the four corners, each at `gap + 0.1 mm` from the body box so the label box clears it, aligned on the body's axis (above and below share the body's x centre, left and right its y centre; corners offset diagonally). Keep the label's angle, size, justification, layer, mirroring. Sort the candidates by distance from the current label centre, nearest first, ties in the order above, below, left, right, corners. Take the first whose box, inflated by `gap`, collides with nothing from step 1's list (pads, kept and already moved labels, edge). If none, the label is `no free place` and does not move. Process footprints in natural order of reference (`str_num_cmp_ignore_case`, as `assembly.rs` sorts), so the result is the same on every run. Trap: a moved label becomes an obstacle for the next; a label that stayed is already one.
3. **The command.** `board.tidy_silkscreen {refs?: [text], apply: bool = false}`. With `refs`, only those references are considered (the marker row passes one). With `apply: false` it returns `{moves: [{reference, from: [x,y], to: [x,y], why}], stays: [{reference, why}]}` in nanometres and `why` in words ("over pad 1 of C3", "over the label of R7", "past the board edge", "no free place"). With `apply: true` it performs the moves through `board_item.offset` on the label's uuid, one commit (so one undo), and returns the same list. If `board_item.offset` does not accept a field text's uuid, use the command the Properties dialog uses for a field's position (`rg -n "Position X" crates/engine/src/core/pcb_*.rs`) and say so in the PR; never write the struct. Description: "Moves the reference labels that sit on pads, on other labels or past the board edge to the nearest free place beside their part. Labels that do not collide, locked labels and hidden labels are never moved."
   Test: `a_label_that_does_not_collide_never_moves` (three footprints, one label on a pad: after apply, the two others are byte-identical in the written board; break: move every label). `a_locked_label_stays` (break: ignore `locked`). `the_nearest_free_place_is_taken` (hand-computed positions on a 2-pad part: the label on pad 1 goes above the body; compute the expected position from the part's boxes in the test, not through the function). `a_second_label_does_not_land_on_the_first` (two overlapping parts' labels end apart). `no_free_place_leaves_the_label` (a part boxed in by pads). `preview_changes_nothing` (apply false: the board is identical; guards the "show before" contract).
4. **The marker row.** In `marker_menu`, when `subject.code` is `DrcCode::SilkMaskClearance` or `SilkClearance` and the marker's items include a footprint's reference label (the marker subject lists its items; `rg -n "items" crates/app/src/shell/checks.rs`; read the item's uuid against `Footprint.fields`), add `item("Move label off the pad", CheckPick::MoveLabel(id))`. The handler calls `board.tidy_silkscreen {refs: [reference], apply: true}`; when the reply has a move: `s.toast("Moved label", format!("{reference}'s label moved off the pad."), true)`; when it has none: `s.toast("Label not moved", why, false)`. Trap: the marker stays in the list (W3C keeps ids stable); say nothing about rerunning.
5. **Nothing else.** No ghost preview, no automatic run on placing a footprint, no reference text size change: they are Later (C0). The palette command's `apply: false` default is the preview in this release.

## Proof

Environment as in C1.

- Before: copy a demo board with silk collisions (run `kelvin pcb drc <board>` through the ported command and pick one that reports `silk_over_copper` or `silk_overlap`; the demos under `D:/kelvin/ref/kicad/demos` with dense SMD boards usually do; name the one you pick and its counts). After `board.tidy_silkscreen {apply: true}` and save: the DRC counts of `silk_over_copper` and `silk_overlap` drop, and none of the other DRC counts change by one (quote both lists).
- Pictures: `--snap` the board region of two parts before and after the move (the scene name is the board scene with a fixed view; add `board_silk_before` and `board_silk_after` to `shell/scene_table.rs`). The reviewer must see: the label clear of the pads and the body, in the same size and angle, no other label moved.
- Preview: run with `apply: false`, then compare the written board byte for byte with the original: identical.
- `cargo xtask roundtrip` on the corpus is unaffected (the command writes nothing unless run); run it once and say the numbers. `cargo xtask test-bar`, `dead-pub`, `file-size`, `comments`.

## Out of scope

Setting every reference label to one size or weight (the Edit Text and Graphics dialog does it). Moving value or fab-layer text. A ghost preview in the canvas and a diff list panel (Later). Running quietly when a footprint is placed (Later; it needs the ghost). Polarity and pin-1 marks (C6 checks reference text only; the marks are Not building here: C0). Fixing silk over a pad by shortening a footprint's own silk graphics (never: that is the part's drawing).

## Owner decisions

1. The 0.15 mm floor for every house (the only figure read is JLCPCB's). Recommendation: keep it as a floor under the project's own `silk_clearance`. Default: that.

## Dropped

Nothing. Not verified: that `board_item.offset` accepts a field text uuid; how the marker's items name a footprint field; the exact helper for the Edge.Cuts bounding box. The report's "move each label to the nearest free spot ... four sides, then diagonal" is the candidate list above; its "pinned by moving it once" is replaced by "never move a label that does not collide", which needs no hidden state.
