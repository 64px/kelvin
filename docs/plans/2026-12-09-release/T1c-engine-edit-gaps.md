# T1c Move Exactly, arrays, Align and Delete refuse items they should handle

| | |
| --- | --- |
| Track | Tools and the hand |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group T-C (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Ember 1.1: three bounded engine fixes with the failing call spelled out for each. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group T-C (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 |
| Size | S, about 260 changed lines including tests |
| Depends on | none |
| Blocks | none |
| Owns | `crates/engine/src/core/pcb_swap.rs`, `core/pcb_edit.rs` (`item_move_exact` only), `core/pcb_select.rs` (`item_bbox`), `crates/engine/src/pcb/item_bbox.rs` (`drawing_bbox`), `core/commands.rs` (`item_move`, `item_delete`), new test file `core/pcb_edit_gaps_tests.rs` |
| Shares | `crates/engine/src/core/mod.rs` (one `mod` line for the test file). The engine-edit audit also lists ENGE-01 to ENGE-08 and ENGE-12 to ENGE-15; those belong to the engine-editing package of another writer, which may edit `pcb_edit.rs` and `pcb_array.rs`. If both run, this package goes second and re-reads `item_move_exact` first. |

## Outcome

- Move Exactly on one straight track segment moves it (today it fails with "the position of segment ... is not ported").
- Circular Create Array and Position Relative accept a straight segment.
- Align, Distribute and Move Exactly on a selection that holds a reference image or a length-tuning pattern work. A routed, length-tuned pair no longer blocks Move Exactly of the selection that holds it.
- `item.move` with a pad id listed twice moves it once.
- `item.delete` of a pad that is not deletable on its own says so instead of returning success with no change.

## Findings covered

| Id | Sev | One line | Anchor in the live tree |
| --- | --- | --- | --- |
| ENGE-09 | S1 | Move Exactly, circular arrays and Position Relative refuse one straight track | `core/pcb_swap.rs:40` `position` (arm `BoardRef::Track(BoardTrack::Track(track)) => track.mid.map(..)`); callers `core/pcb_edit.rs:484` in `item_move_exact`, `core/pcb_array.rs:184,192,337`, `core/pcb_position_relative.rs:69` |
| ENGE-10 | S2 | Align, Distribute and Move Exactly refuse a selection with a reference image or tuning pattern | `core/pcb_select.rs:578` `item_bbox` (`BoardRef::Generator(_) => None`), `pcb/item_bbox.rs:101` `drawing_bbox` (`Drawing::ReferenceImage(_) => return None`); users `core/pcb_align.rs` `bounding_box`, `core/pcb_edit.rs` `selection_center`, `core/pcb_pack.rs` |
| ENGE-11 | S3 | `item.move` moves a pad twice for a repeated id; `item.delete` of a pad succeeds with no change | `core/commands.rs:766` `item_move` (the `partition` at 777 and `for pad in pads`), `core/commands.rs:750` `item_delete` (`pcb_footprint_children::split(.., false)`) |

All three hold in the live tree (read at `7ea6faf8f`).

## How the code works today

**ENGE-09.** `pcb_swap::position(design, id) -> Result<V2, CommandError>` returns a rotation or array anchor for one item. For a track it returns `track.mid.map(|mid| calc_arc_center(..))`, so a straight segment (`mid == None`) gives `None` and the caller turns that into `CommandError::Refused("the position of segment <id> is not ported")`. It was written for Swap, which filters straight tracks out before calling it (`ids.retain(.. track.mid.is_none())`). `item_move_exact` (`pcb_edit.rs:464`) calls it for every item whatever `angle` is:

```rust
let centre = if anchor == "item" { position(commit.design(), id)? } else { centre };
```

KiCad's `PCB_TRACK::GetPosition()` is the start point (from the audit report, not re-read), and `PCB_ARC::GetPosition()` the arc centre, which the code already has.

**ENGE-10.** `item_bbox` (`pcb_select.rs:578`) returns `Option<Box2I>`; commands that need a box turn `None` into `the box of image <id> is not ported` or `the box of generated <id> is not ported` and refuse the whole call. `group_bbox` (line 569) merges the member boxes and inflates by 0.25 mm; one member without a box makes the group box `None` too. The tuning pattern is `BoardRef::Generator(&Generator)`, whose `members: Vec<Kiid>` are the tracks it owns (`pcb/generator.rs:23`). A reference image is `Drawing::ReferenceImage(ReferenceImage { pos, scale, data: base64 PNG, .. })` (`pcb/image.rs:15`). The renderer already derives its size: `render/src/pcb/paint/image.rs:20` decodes `data` with `kelvin_engine::sch::items::base64_decode` and reads `kelvin_engine::drawing_sheet::PngHeader::read(&bytes)` (fields `width`, `height`, `ppi`); the pixel size in internal units is `IU_PER_INCH / ppi * scale * width`, centred on `pos`, with `IU_PER_INCH = 25_400_000.0`.

**ENGE-11.** `item_move` splits `ids` into `pads` and `others` and moves each pad with `for pad in pads { ... move_pad ... }`. `expand_groups(&others)` de-duplicates the others, nothing de-duplicates `pads`. `item_delete` passes `board_ids` through `pcb_footprint_children::split(commit, &board_ids, false)`; with the third argument `false` (free pads off) a pad id is silently dropped, and the function returns `Ok(())` with an empty change set.

## Work, in order

1. **`position` for a straight track.** In `pcb_swap.rs:40` change the track arm to `BoardRef::Track(BoardTrack::Track(track)) => Some(track.mid.map_or(track.start, |mid| calc_arc_center(track.start, mid, track.end)))`. Reason: one change fixes all five callers (`item_move_exact`, both array paths, `arrange`, Position Relative). Swap is untouched because it filters straight tracks before the call. Trap: do not also change `place` below it; Swap's `place` sets `track.start` for arc tracks only by design.
2. **`item_move_exact` computes the anchor only when it is used.** Replace line 484 by `let centre = if angle.0 == 0.0 { centre } else if anchor == "item" { position(commit.design(), id)? } else { centre };` so a pure translation never asks for a rotation point (an item with no ported position, such as a generator, still moves). Unchanged: the `refuse(...)` call for rotation at line 470.
3. **Reference image box.** In `pcb/item_bbox.rs` replace `Drawing::ReferenceImage(_) => return None` by a call `reference_image_bbox(image)` written in the same file: decode `image.data` with `crate::sch::items::base64_decode`, read `crate::drawing_sheet::PngHeader::read`, compute the half-size `(width, height) * 25_400_000.0 / ppi * image.scale / 2.0` rounded to `i32`, and return `Box2I` centred on `image.pos`. When the data does not decode, return a zero-size box at `image.pos` (a point box), not `None`: the image is still a movable item. Reason: KiCad's `REFERENCE_IMAGE::GetBoundingBox` is the bitmap box about `GetPosition()` (from the report, not re-read); a point fallback keeps Align and Move Exactly working on a damaged image. Line 136 of the same file has `Drawing::ReferenceImage(_) => continue` in a second function; read it and leave it unless it is the same bounding-box question.
4. **Tuning pattern box.** In `pcb_select.rs:578` change `BoardRef::Generator(_) => None` to `BoardRef::Generator(generator) => group_bbox(board, lookup, &generator.members)`. Reason: `PCB_GENERATOR` derives from `PCB_GROUP` in KiCad, so its box is the group box. Trap: `lookup` must find tracks by id; it is the same closure `group_bbox` receives for groups, so no new plumbing is needed. A generator with no member left returns `None` from `group_bbox`'s empty merge; keep that (the refusal message then stays truthful).
5. **De-duplicate pads.** In `item_move` after the `partition`, `let pads: Vec<Kiid> = { let mut seen = BTreeSet::new(); pads.into_iter().filter(|id| seen.insert(*id)).collect() };` (use `BTreeSet`, the engine's rule for ordered output).
6. **`item_delete` says when it dropped a pad.** `split(..., false)` returns the children to delete and drops pads. Compute the dropped pads before the call (ids for which `pcb_item::pad_owner(commit.design(), id).is_some()` and whose owner is not also in `board_ids`) and if any exist and nothing else was deleted return `CommandError::Refused(format!("pad {id} is deleted only with free pads on; ..."))`. Copy the wording of `board_item.delete`'s refusal for the same case; grep `board_item.delete` in `core/` for its text and use the same sentence so an agent sees one message. If other items were deleted in the same call, delete them and refuse nothing. Reason: an agent must not believe a pad is gone.

No comments. No new public function except what the steps name.

## Proof

New file `core/pcb_edit_gaps_tests.rs`, declared in `core/mod.rs` next to `pcb_microwave_tests`. Use the board fixture helper that `pcb_array_tests.rs` uses. Break each fix first and see the test fail.

| Test | Call | Kind |
| --- | --- | --- |
| `move_exact_moves_one_straight_segment` | `board_item.move_exact {"ids":[segment],"dx":1000000}`: the segment start and end both moved 1 mm; fails today with "not ported" | pins ENGE-09 |
| `a_circular_array_of_a_straight_segment_makes_the_copies` | `board_item.create_array` kind circular, one segment: copy count equals the request | pins ENGE-09 |
| `position_relative_accepts_a_straight_segment_as_reference` | `board_item.position_relative` with `reference_item` a segment | pins ENGE-09 |
| `swap_still_refuses_straight_tracks` | `board_item.swap` of two segments: unchanged result (the existing test must keep passing) | regression |
| `move_exact_moves_a_footprint_with_a_reference_image` | add a reference image (PNG bytes from the clipboard test `pcb_clipboard_tests.rs:177`, or a 2x2 PNG literal) to the board; select footprint and image; run `align`, `distribute` and `move_exact` with several items: all succeed | pins ENGE-10 |
| `the_box_of_a_reference_image_is_its_bitmap_about_its_position` | known PNG of 100x50 pixels at 300 ppi, scale 1: box is `100/300 in` by `50/300 in` centred on `pos`, hand-computed | checks logic no gate reaches against a hand value |
| `move_exact_moves_a_footprint_with_a_tuning_pattern` | board with a tuning pattern (fixture of `pcb_meander_tests` if present, else build through `board.add_tuning_pattern`); `move_exact` on pattern plus footprint succeeds and the tracks move | pins ENGE-10 |
| `a_repeated_pad_id_moves_the_pad_once` | `item.move {"ids":[pad,pad],"dx":100000}`: pad moved 0.1 mm exactly | pins ENGE-11 |
| `deleting_a_pad_alone_is_refused_with_the_reason` | `item.delete {"ids":[pad]}` without free pads: `Refused`, message names the pad | pins ENGE-11 |

Commands: `cargo te pcb_edit_gaps`, then `cargo te pcb_array`, `cargo te pcb_align`, `cargo te pcb_swap`, `cargo to` (rule 64 of `docs/briefs/lanes.md`: an engine command change can fail app, CLI or MCP tests), `cargo xtask comments`. No gate: none of the three changes touches a file KiCad wrote.

## Out of scope

- Bounds and overflow of move offsets (ENGE-01 to ENGE-03).
- The stale autoplacer result, rules file reads, parity DRC and the other ENGE findings.
- The buttons and dialogs that call these commands.

## Owner decisions

None.

## Dropped

None.
