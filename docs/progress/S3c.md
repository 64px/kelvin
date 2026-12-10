# S3c API correctness

Package: docs/plans/2026-12-09-release/S3c-api-correctness.md
Branch: t3/S3c. Seat: seat-eng (EXECUTION section 4 case 1).

## Done

- Step 1 (range): unpack_vector2 and unpack_distance in crates/api/src/utils.rs now
  return Result<_, OutOfRange> and refuse values outside the i32 range instead of
  wrapping with `as i32`. Threaded through the board builders, move_items, document,
  info, geometry and the query handlers. A refusal surfaces as AS_BAD_REQUEST with
  the field name and value. In create/update the refusal becomes a per-item
  IscInvalidData and the rest of the batch still applies.
- Step 2 (visible): kept at KiCad behaviour, see below. pack_text_attributes now
  sets visible: true (it set false, which also made every textbox pack hidden);
  the duplicate override in pack_text is removed; unpack is unchanged.
- Step 4 (ids): new_kiid_if_missing returns Err(BadId(text)) for a present but
  unparseable id instead of a random one. validate_item_header_document refuses
  an unparseable container id by name. handle_delete_items preserves request
  order and count, echoes the client's id text for unparseable ids with
  IdsNonexistent, and keeps duplicates.

## For the orchestrator

Step 4 deviates from KiCad by owner decision, not by port. KiCad's
KIID(std::string) assigns a random id when parsing fails (kiid.cpp:110), its
validateItemHeaderDocument returns KIID(container.value()) so a bad container id
silently becomes a random one, and handleDeleteItems collects into a sorted
std::map<KIID, ItemsDeleted> so results are deduplicated and sorted. Kelvin
instead echoes the client's text, preserves order and count, and names the bad
value. Recorded here only; no entry in docs/deviations.md.

Also outside step 4 scope and left untouched: document.rs maps InjectDrcError
ids with Kiid::parse(...).unwrap_or_else(Kiid::random), the same silent-random
fault class.

## KiCad visible parity (step 3, decided from the package)

KiCad forces visible=true on serialize (eda_text.cpp:185, attrs->set_visible(true)),
PackTextAttributes never sets visible, and Deserialize never reads it (ctor default
m_visible(true), eda_text.cpp:103). So a hidden text reads back visible in KiCad by
design. Update parity: KiCad's handleUpdateItems deserializes into a fresh item
(createItemForType + Deserialize, api_handler_pcb.cpp:373 internal) and copies it
over the existing item, so an update unhides there too. Kelvin builds a fresh item
and replaces, matching. No parity fault; the hidden-text test was dropped.

## Evidence

Seat runs pending (seat-eng contended since 2026-12-09 02:30 PC network drop).
Local compile check only: cargo check -p kelvin-api --all-targets clean.
