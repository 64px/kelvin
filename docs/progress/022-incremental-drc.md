# 022-incremental-drc

Lane brief: `~/kelvin-build/briefs/022-incremental-drc.md` (replaces row 10 `022-speculative-checks`). Branch `022-incremental-drc` from `main` at e2f7c9b3b4. PC seat `seat-app5`. Evidence: `~/kelvin-build/022/incremental-drc/`.

## Findings before code

- The Checks panel runs `DrcInput::run` (core/checks.rs) after `DrcInput::refill_zones` when "Refill zones" is on (the default). That pair is the reference the incremental path must equal.
- The agent tool surface already has an incremental DRC: `ax/scene.rs` (`Scene`, `ScopedDrc`, `Narrowing`, `examine_items`, `examine_near`) with a random-edit walk test (`ax/tests/narrow.rs`). It is not the Checks result: it skips 18 codes (`REGION_SKIPS`: unconnected, isolated copper, creepage, parity, length, skew, slivers ...), reports every error (no error limits), forces `report_all_track_errors = true` and mm units, and returns `Found`, not `Violation`.
- KiCad 10 refills zones on edit only with `m_AutoRefillZones` (default false; board_commit.cpp:231). Kelvin has no such setting. Decision: the check after an edit refills on a scratch copy only; the document's fills never change without the user's refill (the explicit Run of Checks keeps its merge, as before).
- The full run's board marker uses a random board uuid per run (`BoardState.board_uuid`); the incremental state keeps one uuid across updates so marker keys stay stable.

## Design (engine first)

`crates/engine/src/pcb/drc/incremental/`: a `Checked` base (live board, checked board, provider-tagged violations without error limits, settings key) and `update`:

1. Board-wide change (settings, nets, layers, outline, rule areas, rules that read places, cross-referenced text, duplicate uuids, a key change) → full run.
2. Zones: refill only the zones whose area meets the edit, spread to zones a changed fill reaches (fixpoint); unchanged zones keep the checked fills.
3. DRC on the whole new board with the engine narrowed to the dirty boxes (changed items before and after, refilled zones, inflated by the largest clearance any rule asks); providers that honour narrowing are merged (old violations outside the dirty region kept, fresh ones inside taken); every other provider runs whole and replaces its old results.
4. Error limits: the update runs without limits; if any code reaches its limit (199, or 499 for clearance and unconnected) the update is dropped for a full limited run, so capped output stays exactly KiCad's.

## Done

- (nothing committed yet)

## Remaining

- Timing probe (full run split by phase) on pic_programmer and jetson.
- Engine module, differential test, app hook, proof bar.
