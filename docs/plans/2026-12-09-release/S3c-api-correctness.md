# S3c IPC API: ranges, text attributes and ids from the client

| | |
| --- | --- |
| Track | Safety of the user's work |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group S-2 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Ember 1.1: about 110 mechanical call-site changes with a spelled-out helper, plus two small, specified fixes. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group S-2 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 |
| Size | M, about 600 changed lines (utils.rs 80, board/*.rs 300 mostly `?` and signatures, pcb/*.rs 100, tests 120) |
| Depends on | S3b (it edits `pcb/mod.rs:58` and the handler signatures first) |
| Blocks | none |
| Owns | `crates/api/src/utils.rs`, `crates/api/src/text.rs`, `crates/api/src/board/*.rs`, `crates/api/src/pcb/{commit,document,geometry,info,move_items,mod}.rs` (except `board()` and `validate_document_internal`, which S3b owns) |
| Shares | `crates/api/src/pcb/mod.rs` with S3b: S3b changes `:58` and `:345`, this package changes `:178` and `:225`. S3b lands first. `crates/engine` range guard: S4a adds a limit in `apply_typed`; this package does not depend on it and uses the full `i32` range. |

## Outcome

- A client number outside the 32-bit nanometre range is refused, never wrapped: `CreateItems` with a track end at `x_nm = 3_000_000_000` returns an item error and creates nothing; `MoveItems` with such a delta returns `AS_BAD_REQUEST`.
- Hidden board text reads as hidden through the API, and a client that writes a text's `visible` flag changes it.
- A malformed item id in `DeleteItems` comes back as the client's own text with a "nonexistent" status, one result per requested id, in request order. A malformed container id is an error that names the value.

## Findings covered

| Id | Sev | One line | Anchor in the live tree |
| --- | --- | --- | --- |
| API-08 | S2 | Out-of-range coordinates wrap silently (API side) | `crates/api/src/utils.rs:30` `unpack_vector2`, `:39` `unpack_distance`; 110 call sites in `board/*.rs`, `pcb/*.rs`, `text.rs`, `utils.rs` |
| API-07 | S2 | Text attributes: `visible` misreported; `underlined` | `utils.rs:165` `pack_text_attributes`, `:185` `unpack_text_attributes`, `:201` `pack_text` (visible half holds; underline half dropped below) |
| API-10 | S3 | Malformed ids are replaced with random UUIDs | `utils.rs:22` `unpack_kiid`, `pcb/mod.rs:178` (container), `pcb/mod.rs:225` `handle_delete_items` (`unwrap_or_else(Kiid::random)` at `:229`), `pcb/commit.rs:435` |

API-08, engine side: the engine-side guard (items in a typed batch whose bounding box leaves the working range are refused) belongs to S4a step 6, which lists API-08 as covered there. This package is the unpack side.

## How the code works today

`utils.rs:30`:

```rust
pub fn unpack_vector2(v: Option<&ct::Vector2>) -> V2 {
    v.map_or(V2::default(), |v| V2 { x: v.x_nm as i32, y: v.y_nm as i32 })
}
pub fn unpack_distance(value: Option<&ct::Distance>) -> i32 {
    value.map_or(0, |d| d.value_nm as i32)
}
```

`as i32` wraps: `3_000_000_000` becomes `-1_294_967_296`. All 110 callers take client data: `board/track.rs` (19), `board/dimension.rs` (18), `utils.rs` (22, the shape, stroke, text and polygon unpackers), `board/zone.rs`, `board/items.rs`, `board/footprint.rs`, `board/graphics.rs`, `pcb/commit.rs:96` (text box margins), `pcb/move_items.rs:48` and `:54`, `pcb/document.rs:148`, `pcb/info.rs:371`, `pcb/geometry.rs:74`, `text.rs`. Each kind's `deserialize` builds a struct and returns it; `pcb/commit.rs:419` calls the dispatching `deserialize(kind, any, ...)`, which returns `Option<NewItem>`, and turns `None` into `Err(bad_request("could not unpack {class} from request"))`, abandoning the whole request. Per-item outcomes exist: `item_status(IscInvalidData | IscInvalidType | IscExisting | IscNonexistent, message)` at `commit.rs:420` to `:455`.

Text attributes: `pack_text_attributes` writes `underlined: false, visible: false`; `pack_text` then sets `visible = true` (`utils.rs:201`). `unpack_text_attributes` ignores both. `EdaText` (`crates/engine/src/pcb/text.rs:43`) has a `visible: bool` and no underline field; no file format of the board or the schematic stores an underline (only `text_polygons.rs` mentions the word).

Ids: `unpack_kiid` (`utils.rs:22`) returns a random id for a missing or unparseable value. `handle_delete_items` (`pcb/mod.rs:225`) builds a `BTreeMap<Kiid, ItemDeletionStatus>` from `request.item_ids` with that function and answers with the map's keys, so the client's text is gone and two bad ids give two unrelated random results.

## Work, in order

1. **Checked unpackers.** In `utils.rs` add `pub struct OutOfRange { pub field: &'static str, pub value: i64 }` with `Display` ("{field} is {value} nm, outside -2147483648..2147483647") and change the two helpers: `unpack_vector2(..) -> Result<V2, OutOfRange>` and `unpack_distance(..) -> Result<i32, OutOfRange>`, both with `i32::try_from`. The field names are `x_nm`, `y_nm`, `value_nm`. A missing message still gives zero. Keep the pack functions as they are (`i32` to `i64` cannot fail). Reason for `Result` and not a saturating clamp: a clamped value is still a wrong value the client did not ask for.

2. **Thread the error through the unpackers.** Let the compiler lead: every function that calls the helpers and builds an item becomes `-> Result<T, OutOfRange>` and uses `?`. The dispatching `deserialize(kind, any, container, board, board_uuid, nets)` in `pcb/commit.rs` returns an enum `Unpacked { Item(NewItem), Invalid(String), Undecodable }` instead of `Option<NewItem>`; `Invalid` carries the `OutOfRange` text. In the create and update loop (`commit.rs:419`) `Invalid(message)` pushes `item_status(IscInvalidData, message)` and `continue`s, exactly like the "no overlapping layers" case at `:447`; `Undecodable` keeps today's `Err(bad_request("could not unpack ..."))`. Reason: the request is a batch, and KiCad reports per item. Trap: items staged earlier in the same request stay staged (the same as today's per-item `continue`s); a client that wants all or nothing ends the commit with `CMA_DROP`.
   For the non-item requests, `?` into `ApiResponseStatus` through `impl From<OutOfRange> for ApiResponseStatus` (`AS_BAD_REQUEST`, the `Display` text): `move_items.rs:48`, `:54`, `document.rs:148`, `info.rs:371`, `geometry.rs:74`, `commit.rs:96` to `:100`.

3. **`visible` through the API (API-07).** First read `D:/kelvin/ref/kicad/common/api/api_text_attributes.cpp` and `common/eda_text.cpp` (`EDA_TEXT::Serialize` and `Deserialize`) and do exactly what they do for `visible`. Then: `pack_text_attributes` sets `visible: text.visible`; remove the override `attributes.visible = true` in `pack_text`; `unpack_text_attributes` sets `text.visible = input.visible` if KiCad's `Deserialize` does. Trap: a proto3 bool defaults to false, so a client that builds a `Text` without setting `visible` would create hidden text. If KiCad has the same behaviour, keep parity and say so in the progress file; if KiCad guards it, port the guard. Check every caller of `pack_text`: footprint field texts and board texts already carry their own visibility; the footprint field path must not turn a `(hide yes)` field visible.
   `underlined` is not done: see "Dropped".

4. **Ids from the client (API-10).** First read `D:/kelvin/ref/kicad/common/kiid.cpp` (`KIID::KIID(const std::string&)`) and `common/api/api_handler_editor.cpp` / `pcbnew/api/api_handler_pcb.cpp` (`HandleDeleteItems`, `validateItemHeaderDocument`). I believe KiCad maps an unparseable id to a nil id, not a random one, so the random fallback is already a difference from KiCad that has no deviation entry; report what you find in the progress file.
   Work: (a) `handle_delete_items` (`pcb/mod.rs:225`): keep the request order and the original text: a `Vec<(String, Option<Kiid>)>` of the requested ids; the response has one `ItemDeletionResult` per requested id, in order, with `id.value` the client's text for an unparseable or unknown id and status `IdsNonexistent`, and the canonical uuid string for a parsed one. Duplicates in the request give duplicate results (do not collapse). The existing "no valid items to delete were given" check stays for an empty list. (b) The container id in `validate_item_header_document` (`pcb/mod.rs:178`): an unparseable value returns `bad_request("the container id {value:?} is not a UUID")`, not a random id. (c) The ids of items to create or update: a missing id keeps getting a fresh one (a new item needs one); an id that is present and unparseable is `IscInvalidData` with "the id {value:?} is not a UUID". `unpack_kiid` stays only for the missing-id case; rename it `new_kiid_if_missing` so no one uses it for lookups. This changes what an API response says relative to KiCad, and none of the three reason classes of `docs/deviations.md` fits it cleanly, so do not write a deviation entry; follow the owner decision below.

5. Run the unit tests of `crates/api` and fix the ones that assumed wrapping or random ids.

## Proof

Commands: `blaze test -p kelvin-api`. Break one line of each fix and watch its test fail before keeping it.

| Finding | Reproduction before, after |
| --- | --- |
| API-08 | `a_track_beyond_the_32_bit_range_is_refused` in `crates/api/src/tests.rs` (pins the bug): through the socket, CreateItems with a track whose end is `x_nm = 3_000_000_000`; the item status is `IscInvalidData`, the text names `x_nm` and the value, and the board has no new track. Before: `IscOk` and a track end at `-1_294_967_296` nm. Also `a_move_delta_beyond_the_range_is_a_bad_request` for `MoveItems`. A property test over many values (`i64` values around `i32::MAX` and `i32::MIN`) that `unpack_distance` is `Ok` exactly when `i32::try_from` is (checks logic that no gate reaches). |
| API-07 | `a_hidden_text_reads_as_hidden` (pins the bug): board text with `visible = false`, GetItems, the packed attributes say hidden. Before: always visible. A second pack, unpack, pack round trip keeps `visible`. |
| API-10 | `delete_items_echoes_a_bad_id_and_keeps_the_count` (pins the bug): DeleteItems `["bogus", "<valid-id>"]` returns two results, the first with `id.value == "bogus"` and a nonexistent status, in request order. Before: one result with a random uuid. And `a_bad_container_id_is_named` for the header. |

## Out of scope

- The engine range guard and the limit constant: S4a (step 6 there).
- Token, connections, timeouts, panics: S3b.
- Underline: see below.

## Owner decisions

1. API-10 changes responses relative to KiCad (which, as far as I recall, answers with the id it parsed, nil for garbage). Recommendation: echo the client's text, because a client cannot act on a random uuid and a nil uuid collapses several bad ids into one. Default if no answer: implement as in step 4 and put the entry under "For the orchestrator" in the progress file; do not edit `docs/deviations.md` until it is ruled.

## Dropped

- **API-07, the `underlined` half.** `EdaText` has no underline field (`crates/engine/src/pcb/text.rs:43`), and neither the board nor the schematic file format keeps one, so a board file cannot lose an underline through Kelvin: the flag would exist only in a client session. Adding a field to `EdaText` touches every struct literal of the type for no persisted effect. Not done unless the owner wants the session round trip; if so it is a new package. The `visible` half holds and is covered in step 3. Evidence: `grep -rn underline crates/engine/src` finds only `pcb/text_polygons.rs` (font rendering). I did not check KiCad 10's own file writer for an `(underline` token; if the executor finds one in `D:/kelvin/ref/kicad/pcbnew/pcb_io/kicad_sexpr`, reopen this half.
