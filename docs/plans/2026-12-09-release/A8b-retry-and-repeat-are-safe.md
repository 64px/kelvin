# A8b A retried call changes nothing: duplicate references, a call key, deterministic ids

| | |
| --- | --- |
| Track | Agents, second pass |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group A-2 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5: a duplicate-reference rule on a placement command and an id source touch a port of KiCad; the decision where the rule is a KiCad deviation needs the deviations file. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group A-2 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: orchestrator |
| Size | M, about 700 changed lines (about 250 code, 450 tests) |
| Depends on | A2a (the `do` structure), A8a (the contract for the refusal text) |
| Blocks | A9d (the `change` family retries a call on purpose) |
| Owns | `crates/engine/src/core/pcb_create.rs` (the check in `place_footprint`), `crates/engine/src/core/sch_place.rs` (the same check for a symbol, if the executor finds the same gap), `crates/ax/src/do_tool.rs` (the `key` argument and its table), `crates/engine/src/kiid.rs` (the opt-in id source), `docs/deviations.md` (the entries) |
| Shares | `do_tool.rs` with A2a, A4b, A7b (this package after A4b); `kiid.rs` with nobody (352 call sites call `Kiid::random()`; none changes) |

## Outcome

- `board.place_footprint` with a reference that a footprint on the board already has is refused, with the existing part's position and the way out ("U3 is already on the board at (12.0, 8.5) mm; item.move moves it, or name another reference"). A retried call after a timeout no longer places a second copy.
- `do {key: "k1", code}`: a call with a key that was already applied in this session returns the first call's reply with `repeated: true` and applies nothing. A key is kept for the session (at most 200, oldest dropped, said in the reply when a key is dropped). Without a key nothing changes.
- With `KELVIN_DETERMINISTIC=<seed>` set at the start of a session, new item ids come from a counter that starts at the seed, so the same calls give the same file bytes and the same `#handles`. Off by default (decision D8).

## Findings covered

| Id | Sev | One line | Anchor (commit `defff1147`) |
| --- | --- | --- | --- |
| AG-14 | S2 | a retried call applies twice: no duplicate-reference check in `board.place_footprint`; no call key | `crates/engine/src/core/pcb_create.rs:137-190` (`place_footprint`: the footprint is added with `commit.add` at `:184`; the reference is set from the `reference` argument at `:155` with no check against the board) |
| AG-15 | S3 | the same call twice gives different bytes and handles | `crates/engine/src/kiid.rs:12` `Kiid::random` (a `RandomState` hash per call; 352 call sites) |

## How the code works today

- `place_footprint` loads the library footprint, resets uuids, sets `reference` and `value` from the arguments, adds it with `commit.add(DocId::Board, ...)`. It does not look at the footprints already on the board. KiCad itself does not forbid duplicate references on a board (DRC and the annotation tool find them), so the check is a Kelvin addition to a Kelvin-only command (`board.place_footprint` has no KiCad source), not a deviation from a port. The executor confirms in `docs/deviations.md` that the command is listed as Kelvin-only and writes "no deviation" or the entry.
- `Kiid::random()` is part of the port of `common/kiid.cpp` (the file's first line). Its behaviour in KiCad is random (a boost uuid generator). An opt-in deterministic source is an addition that changes no output when off. `Kiid` is `Copy` with no state, and `AGENTS.md` says "no global state": a counter behind an environment variable is global. The cheapest correct form is a `thread_local` counter set once by the session at start (`Engine` has no field that the 352 call sites can reach). The executor reads `docs/deviations.md` and asks the orchestrator before writing the counter (rule 37 of the lanes brief): it is a deviation entry, with the reason "reproducible benchmark and test runs", or the item is dropped.
- `do` has no memory between calls except the engine (`do_tool.rs`); a key table is session state, like the open design. The surface already keeps `Session.views` and `docs` (`session.rs:82`).

## Work, in order

1. **Duplicate reference.** In `place_footprint`, after the reference is known (the argument, or the library's value when `reference` is absent: then the default `REF**` is allowed as KiCad allows it), refuse if a footprint on the board has the same reference. The refusal: `CommandError::argument("reference", "U3 is already on the board at (x, y) mm; item.move moves it, or give another reference")`. Check the same gap for `schematic.place_symbol` (`sch_place.rs:45-80`): a symbol with a reference that another symbol already has is allowed in KiCad (annotation fixes it); do not add a check there unless the executor finds a retried call that duplicates a part with a numbered reference; write the finding in the progress file.
2. **Call key.** `key` in the `TAKES` list of `do_tool.rs:77` (a text of at most 64 characters). In `run`, before sending the call, look the key up in the session's table: a hit returns the stored text with `repeated: true`; a miss runs the call and stores its text on success only (a failed call is not stored, so a retry after a failure runs). The key is part of the `do` schema (A5 counts the bytes: one line). Trap: `preview` calls are never stored.
3. **Deterministic ids.** Only after the orchestrator agrees to the entry in step "Owner decisions". `Kiid::random()` reads the counter when set. The benchmark runner (A1a) sets it for its runs only. Assert in a test that two sessions with the same seed and calls write identical bytes, and that with the variable unset two runs differ (the property that makes merges safe, the reason for D8).
4. **Text.** One row in `recipes.tsv`: "retry a call safely" shows `do {key}`.

## Proof

| Finding | Before | After |
| --- | --- | --- |
| AG-14 | two `place_footprint` calls with `reference: "C5"` give two parts named C5 | the second is refused with the first one's position; a call with the same key answers `repeated: true` |
| AG-15 | two sessions with the same calls give different `.kicad_pcb` bytes | with the same seed the bytes are equal |

- `a_second_place_with_the_same_reference_is_refused_and_names_the_first` (pins AG-14). Break: remove the check.
- `a_repeated_key_applies_once_and_a_failed_call_is_not_remembered` (guards the contract of a retry; the second half pins the trap). Break: store failed calls too.
- `same_seed_same_bytes_and_no_seed_different_bytes` (property over 20 random call lists). Break: seed only the first id.
- Gate: `cargo xtask roundtrip` must be unchanged; the deterministic source is off in gates.

## Out of scope

Idempotency of every command by content (a general "do it once" rule would need item identity that KiCad lacks). A global dedupe of schematic references.

## Owner decisions

D8: deterministic ids opt-in only (default). If the orchestrator refuses the entry in `docs/deviations.md`, step 3 is dropped and AG-15 stays as written, S3.

## Dropped

Idempotent `sheet.add` and `wire.add` (a repeated wire is a duplicate wire that ERC and cleanup catch). Not verified: that `Session` can hold the key table without a change to the MCP loop's `Recover` trait (`cli/src/mcp.rs:38`); the executor reads it.
