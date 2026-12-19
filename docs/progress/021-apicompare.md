# 021-apicompare

Lane `apicompare` of Kelvin 0.2.1. Branch `021-apicompare`, PC seat `seat-eng2`. Task: `cargo xtask api-compare` on main gave 650 FAIL lines (teardrop lane, main 903c10b38); end at 0 unexplained failures.

## Groups, cause, decision

| Group | Count | Cause | Decision |
| --- | --- | --- | --- |
| DeleteItems of ids that are not there (schematics) | 422 | `70948f032` (S-2, 2026-12-10) made the schematic DeleteItems answer in request order with the client's text for a bad id and refuse a bad container. KiCad collects into `std::map<KIID, ItemDeletionStatus>` (sorted, deduplicated) and gives an id that does not parse a random one (`KIID(std::string)`, `common/kiid.cpp:110`). | Regression, restored to KiCad. The answer harms nothing: every id of the schematic handler is nonexistent in KiCad 10.0.8 too (`deleteItemsInternal` is a TODO), and a random id deletes nothing. No deviation entry. |
| DeleteItems of the ungrouped items (boards) | 213 | `c6b2f5a14` (S3c, 2026-12-10) did the same for the board handler (request order, duplicates kept, client text echoed). The compare expects KiCad's sorted map. | Same decision: restored the sorted `BTreeMap<Kiid, _>` and the random id of a bad id, for ids and for the container (`PcbHandler::validate_item_header_document`). The S3c plan said "do not write a deviation entry until it is ruled" and nobody ruled; `docs/progress/S3c.md` records it as an owner default, not a ruling. |
| footprint round trip object differs | 7 | `4a1a8266d` (2026-12-17) added `Footprint.generated_field_ids`, Kelvin's own bookkeeping for hidden fields made on load. It is not part of KiCad's footprint message, so the object compare saw a field the message cannot carry. The messages were equal. | Harness fix: `footprint_without_render_caches` clears the field (`xtask/src/api/expected.rs`). No API change. |
| issue24525, issue25089 (CreateItems of the deleted items, EndCommit, items after, board after, CreateItems of an existing item) | 8 | The range guard of `Engine::apply_typed` (S4a, `engine_apply.rs`) refused an item whose box, stroke included, passes `INT_MAX / 2`. KiCad's own data does that: the circle of `odb_circle_edge_cases` has its end at `INT_MAX / 2`; the rotated table cells of issue24525 come back through KiCad's own `PCB_TEXTBOX::Serialize` (`top_left = GetPosition()`, `bottom_right = GetEnd()`, the end of a polygon cell is `INT_MAX / 2`) as rectangles to `INT_MAX / 2`. The guard also had no deviation entry. | Guard now measures the box without the half stroke of a track, shape or table (`Extremes::beyond_range_without_stroke`, `range.rs`); an item whose points are at KiCad's own limit passes, an item one nm past it is still refused (`a_typed_batch_beyond_the_range_is_refused`). Two earlier forms were dropped: the 32-bit range (the track box wraps at `int`, so it never fired for a track) and a flat 25 mm allowance (it broke that engine test). Entry written in `docs/deviations.md`, section "Lane 021-apicompare (0.2.1)". |
| `pair GetBoundingBox / shape.bounding_box` on odb_circle_edge_cases (appeared once the circle is made again) | 1 | KiCad packs `GetSize()` (a `VECTOR2L`) through `PackVector2(VECTOR2I)`, which narrows to 32 bits. The message side of the pair does that, the Kelvin query answers in 64 bits. | Harness fix: the query side narrows to 32 bits as `PackBox2` does (`xtask/src/api/pairs_script.rs`). |

## Tests

- `delete_items_and_containers_follow_kicads_id_handling_for_a_bad_id` (`crates/api/src/tests.rs`) replaces `delete_items_echoes_a_bad_id_and_keeps_the_count`, `a_bad_container_id_is_named` and `a_bad_schematic_container_or_delete_id_is_not_replaced`, which pinned the deviation. It covers the board and the schematic handler: four ids with one duplicate and one bad give three answers in KIID order, none of them the bad text; a bad container gives "The requested container <id> does not exist in this document".
- `a_track_past_the_board_range_is_refused_and_one_whose_stroke_reaches_past_the_limit_is_made`: a track to `INT_MAX / 2` with a 0.2 mm stroke is made (refused before), a track to 1,200,000,000 nm is refused.

## For the orchestrator

Siblings of the same S3c decision that the compare does not reach, left as they are (rule 37 is the orchestrator's): `new_kiid_if_missing` refuses a present, unparseable item id of CreateItems/UpdateItems with IscInvalidData where KiCad gives the item a random id (`crates/api/src/utils.rs`), and InjectDrcError refuses an unparseable item id (`crates/api/src/pcb/document.rs:156`). Neither has a deviation entry. Either restore them to KiCad or write the entries.

## Gate numbers

Whole corpus, head `fbd9fdfb5` (debug build, seat-eng2, about 40 minutes, log `C:/kelvin-build/tmp-v02-seat-eng2/apifull.log` on the PC): 295 boards (9 over 4 MB, 3 that `kicad-cli pcb upgrade` cannot write, 0 unreadable), 422 schematics, responses 175,982, equal 175,982, failures 0. Round trips: arc 1,339, barcode 3, dimension 97, footprint 3,935, reference image 8, shape 7,325, table 3, text 1,108, textbox 14, track 31,263, via 5,615, zone 2,368, every message and object equal. The three skipped boards are the same three as in `docs/progress/ipc-api.md` (exit code -1073741819 of `kicad-cli`). Before: 650 failures on main `903c10b38`.

Other runs: `cargo test -p kelvin-api --lib` 54 passed; `cargo te pcb_range` 4 passed; both new tests fail on the code of main (seen) and pass on the fix. `python3 ~/kelvin-build/021-size-check.py`: 0 over.
