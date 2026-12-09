# R1-S1a Same input, same file; a pair breach cannot loop; tuned copper is checked

| | |
| --- | --- |
| Track | Autorouter, the new core. Stage A (correct, fast, measured) |
| Executor | **Sonnet 5.5**: a Sonnet builder lane of group R-2 (staffing ruling of 2026-12-09: this is one of the packages that stay with Sonnet). Sonnet 5.5: it edits the run loop and the commit identity of every new item, a shared mechanism where a wrong shape costs all later steps. |
| Reviewer | the orchestrator. Before the ruling: Neon (the loop-progress rule and the id derivation), then the orchestrator |
| Size | M, about 550 changed lines (engine 330, tests 220) |
| Depends on | R0a, R0b (same files: `pcb_route_auto.rs`, `pcb_route_verify.rs`, `pcb_route_limits.rs`; R0b defines `AutorouteReport` and `Routed.entries`) |
| Blocks | R1-S1b, R1-S2a rows that test determinism, R1-S10a |
| Owns | `crates/engine/src/core/pcb_route_limits.rs` (`Limit`, `limit`), `pcb_route_auto.rs` (`route` loop, `lay` pair filter, a new final step `canonical`), `pcb_route_couple.rs` (`match_lengths` caller only), a new `pcb_route_canon.rs`, a new test file `route_soundness_tests.rs` |
| Shares | `pcb_route_auto.rs` with R0a, R0b (they land first), R1-S1b (after this), R1-S10a (after this). `pcb_route_verify.rs` is read only here. |

## Outcome

- Two runs of `board.autoroute` on identical copies of a board give byte-identical `.kicad_pcb` text: new tracks and vias get ids derived from their place in the run, not random ids.
- A differential pair whose route breaks a rule that cannot be fixed by banning a layer is routed as two single nets on the next pass. Today the run repeats the same pair for ever.
- Skew tuning of a pair (`pairs: true`) is checked by the same gate as every other copper: a meander that cuts a zone or breaks a rule is taken back, and the pair says why its skew was not met.
- Closes: R24 (determinism, single thread), R33 (part: the tuner's output goes through the gate), R32 (part: no hang on a pair breach).
- Rows that turn green: `sonde xilinx` whole, two runs, `diff == 0` (today 209 lines differ, evidence 3.4); `StickHub` whole `pairs: true`: no DRC code from tuned copper.
- Risk experiment: none.

## Findings covered

| Id | Sev | One line | Current anchor (live tree, re-checked) |
| --- | --- | --- | --- |
| D1 | S1 | `Limit::no_pair` is set and never read: a pair breach re-lays the same pair for ever | `core/pcb_route_limits.rs:24` (field), `:162` `limit` (`if entry.of.len() > 1 { limit.no_pair = true; continue; }` at `:167-169`), `core/pcb_route_auto.rs:569` (`lay`: the `open` filter reads `refused`, not `no_pair`), loop in `route :664-691` |
| D3 | S1 | Pair skew tuning runs after the gate and nothing re-checks it | `core/pcb_route_auto.rs:694` (`match_lengths` after the loop), `core/pcb_route_couple.rs:314` `match_lengths` (its tuner checks placement and pair codes on its own copy; not zone connectivity, not the size codes, not the measured rules) |
| D11 | S2 | New items get `Kiid::random()`; the file order of tracks inside a net is by id, so identical copper is written in another order | `router/pns_kicad_iface/commit.rs:259` (`new_track`), `router/pcb_tuning_pattern/create.rs:225`; the file order rule is `pcb/track.rs:129` `cmp_tracks` (net, layer, type, then id) |

D5 (cancel inside the search) is R0b's ROUTE-04. D2, D4, D10 are R1-S1b and R1-S1c. D6, D9 are R1-S3a and R1-S3b. D8 is R1-S8b.

## How the code works today

**The run loop** (`route`, `core/pcb_route_auto.rs:652`). `lay` routes every connection once and returns a `Laid { log: Vec<Entry>, failed, ... }`. An `Entry { of: Vec<usize>, changes: Vec<BoardChange> }` is one routed connection (`of.len() == 1`) or one routed pair trunk (`of.len() == 2`, made by `route_group`). Then `loop { breaches(...) }` (`:664`) runs the gate. For each breach `(at, Breach { remedy, items, reason })`:

- `Remedy::Refuse`: `refuse(...)` drops the whole net from the log and records it as failed (`:668`).
- otherwise `limit(&mut limits, &laid.log[*at], breach)` (`:679`) records a ban per connection index, the log is cut at the first culprit, and `lay(.. Some(laid) ..)` (`:688`) re-lays the cut part with `narrowed(plan, limits)` (`pcb_route_limits.rs:123`) removing banned layers and vias.

**The defect.** `limit` (`pcb_route_limits.rs:162-177`) for an entry that holds two connections (a pair) only sets `no_pair = true` and `continue`s, so no layer is banned and no via is banned. `lay` decides which connections go to `route_group` with this filter (`pcb_route_auto.rs:569`): `!done.contains(index) && !limits.get(index).is_some_and(|limit| limit.refused) && source/target non-empty`. `no_pair` is not in it. So the same pair is routed the same way, the gate breaks the same way, `limit` is called again with the same result, and the `loop` never ends. `breaches` values that reach this path: a pair entry named by `DiffPairGapOutOfRange` (`attributed` gives `Remedy::Elsewhere`, `pcb_route_verify.rs:343-352`), or any placement code on a pair trunk.

**Tuning after the gate.** `match_lengths` (`pcb_route_couple.rs:314`) runs once, after the loop, for each pair that is fully routed. It builds `rest` (the board without the shorter net's own entries), calls `tune(&rest, inputs, &laid, short, &[window], job)` (`pcb_route_tune.rs:395`) and writes the tuned changes back into `log[last].changes`. `tune` rejects a meander that breaks `PLACEMENT` or `PAIRED` codes (`tune.rs` `Sheet::violations`), but it never refills zones, never checks `SIZES` or `MEASURED` codes, and nobody calls `breaches` on the result. KiCad's DRC would find what it misses.

**Ids and file order.** Every new item is made in `router/pns_kicad_iface/commit.rs:259` with `uuid: Kiid::random()` (`kiid.rs:12`, seeded by `RandomState`, so it differs per process). Tuning patterns do the same (`pcb_tuning_pattern/create.rs:225`). The writer sorts tracks with `cmp_tracks` (`pcb/track.rs:129`): by net, layer, type, then id. Two runs with the same geometry have different ids and so a different file order: 209 lines differ on `sonde xilinx` (router-evidence 3.4) although the sorted geometry is identical (135 of 135 segments, 1 of 1 via). `Kiid::from_name(&str)` (`kiid.rs:60`) already makes a version-5 style id from a name; it is the tool for this.

## Work, in order

1. **Write the three failing tests first** (see Proof) and watch them fail on the tree as it is after R0a and R0b.

2. **D1, make the pair filter read `no_pair`.** In `lay`, line `:569`, add `&& !limits.get(index).is_some_and(|limit| limit.no_pair)` to the `open` filter. Decision: a connection with `no_pair` falls through to the single-net loop (`:587`), which routes it as a single connection. Reason: the pair pass is an optimisation, the single route is always allowed; the spec says "pair failure cleanly degrades". Trap: `groups(...)` (`pcb_route_couple.rs`) lists both nets; if only one of the two connections has `no_pair` (limits are set per index, and `limit` sets it for every index in `entry.of`, so both) the filter drops the whole group because `open` is empty or shorter than the group; keep that: do not route half a pair as a pair. What stays unchanged: `match_lengths` still runs for the pair afterwards; it tunes two single-routed nets by the same rule.

3. **D1, the progress rule for the loop.** The hang is one instance of a general fault: a pass that changes no limit repeats for ever. Make `limit` return `bool`: `true` when it added a ban, set `no_vias`, set `no_pair` for the first time, or set `refused`; `false` when the limit was already there. In `route` (`:676-681`) collect `let mut changed = false; ... changed |= limit(..)`. If `!changed` after the `for`, convert every breach of that pass to refusal: call `refuse` with the breaches treated as `Remedy::Refuse` (build the `found` vector again with `remedy: Remedy::Refuse`) and `continue`. Reason: this makes the loop total: each pass either adds a limit (a finite set: layers x connections x flags) or refuses a net. Trap: `limit` has `continue` for pairs: it must still return `true` the first time `no_pair` turns on. Trap 2: `lowered(...)` and `truncate` run before `lay`; do the `changed` test before them so that a refused pass does not truncate twice.

4. **D3, check the tuned copper.** After `match_lengths` (`:694`), when `plan.pairs`: take a copy `before = log_copy(&log)` (an `Entry` is `{ of, changes }`; copy both fields) before the call, then after it run one `breaches(plan, base_board, inputs, &log, &mut fills)` on the tuned log. Collect the slots named by the breaches. For each slot that holds tuned changes (the slots of a pair group that `match_lengths` changed: return them from `match_lengths` as `Vec<(usize, Vec<usize>)>`, group index and slot list, instead of only the report rows; the report rows stay), restore that group's slots from `before`, and set that pair's report row `skew_unmet` to the breach `reason`. Repeat the check once more after the restore; a second breach there cannot come from tuning and is not this step's. Put the logic in a function `settle_tuned(log: &mut Vec<Entry>, before: &[Entry], tuned: &[(usize, Vec<usize>)], breaches: &[(usize, Breach)]) -> Vec<usize>` in `pcb_route_canon.rs` or `pcb_route_couple.rs`, with no I/O, so that it is testable with a hand-made log. Decision: restore, do not retry with a shorter meander. Reason: the tuner already searches amplitudes; a second search belongs to R1-S8b, which moves the check into the tuner. What stays unchanged: pairs that were not tuned.

5. **D11, canonical ids.** New file `core/pcb_route_canon.rs` with `pub(super) fn canonical(base: &Board, changes: Vec<BoardChange>) -> (Vec<BoardChange>, BTreeMap<Kiid, Kiid>)`. Algorithm:
   a. `fingerprint(base)`: FNV-1a 64 over, in this order, `base.nets.len()`, the count of tracks, and every existing track id in `cmp_tracks` order (the ids are stable inputs). Hex string.
   b. Walk `changes` in order with a counter `i`. For each `BoardChange::Add { item, group }` whose id is not in the base board: `key = format!("route/{fingerprint}/{i}/{kind}/{net}/{layer}/{geometry}")` where `kind` is `track`, `arc` or `via`, `geometry` is `x0,y0,x1,y1,mid` or `x,y,diameter,drill`. `new = Kiid::from_name(&key)`. Insert `old -> new` in the map. Two adds with an equal key cannot occur because `i` differs.
   c. A second pass applies the map to every id that names a new item: `Add.item.uuid`, `Modify(item).uuid`, `Remove(uuid)`, the group member lists inside `Add { group }`, and `Routed.entries[..].changes` (R0b) in the same way.
   d. Call `canonical` in `route` as the last step before the report is built (after `read_back`, before `explained` and `failures`: they print ids only through `items`, and the report holds none; if R0b's `warnings[].items` carry ids of new items, apply the map to them too).
   Decision: the id depends on the base board's fingerprint and the position in the run's own change list, not on the geometry alone. Reason: geometry alone would give two different items of one net the same id when two tracks coincide, and a re-run on the result of a first run must not collide with the first run's ids (the fingerprint changes because the base now holds them). Trap: the map must be applied to the `Modify` of a new item that a later step changed (tuning replaces the run's copper for a net: `close_lengths` writes `Add`s again with new ids; the id of the replaced `Add` is gone from the final list, so only final ids are mapped). Trap 2: `Kiid::from_name` hashes with SHA-1 truncated; a collision inside one board is not a concern at this size, but assert uniqueness of the new ids in a `debug_assert!`.
   Open for owner (see below): the owner's answer to "deterministic ids or random ids with canonical order". The default follows the recommendation.

6. **Keep other sources of run-to-run difference out.** Read the run once for `HashMap` iteration that reaches the output: `grep -n "HashMap\|HashSet" core/pcb_route*.rs`. `Worlds.untouchable` is a `HashSet` used by `contains` only; `FxHashMap` has a fixed hasher. `WorldStamp` uses `DefaultHasher::new()`, which is fixed-key SipHash. Report in the commit message that no other source was found, or fix it.

7. **Run the proof** and the gates in Proof, in this order: tests, `cargo check --workspace --all-targets`, `route-bench --set small --router auto --kicad-drc` twice with `--keep` and compare the saved boards.

## Proof

Each test is written first and seen to fail.

- **D1**, kind "pins a bug" (the audit finding): `a_pair_breach_that_cannot_be_banned_is_routed_as_two_single_nets`. Use the synthetic pair of `route_command_tests.rs:311` (`the_autorouter_routes_a_differential_pair_as_a_pair_when_asked_and_keeps_it_matched`) and call `lay` through the test seam with `limits` holding `no_pair: true` for both indices. Expected, from the intent and not from the code: the `pairs` array of the output is empty, `routed` equals the number of connections, and the two nets are routed. Before: `lay` routes the pair as a pair (the `pairs` array has one row). Mutation: remove the new `&& !..no_pair` from the filter; the test fails.
- **D1 progress rule**, kind "checks logic no gate reaches": `a_second_identical_breach_on_a_pair_changes_no_limit`: call `limit` twice with the same pair `Entry` and `Breach`; the first returns `true`, the second `false`; then drive `route` through a stub breach source (a closure seam, see the trap below) that always returns the same breach and assert that `route` returns within 3 passes with the net failed. Mutation: make `limit` always return `true`; the second assertion fails (the loop would run to a guard of 50 passes that the test sets). Trap: `breaches` is a free function; add a `#[cfg(test)]` parameter or a small trait to inject breaches. Do not add a production parameter that nothing sets; use a `#[cfg(test)]` function pointer in `route`.
- **D3**, kind "checks logic no gate reaches": `a_tuned_pair_that_breaks_a_rule_is_taken_back_and_says_why`: build by hand a `before` log and a tuned log whose tuned entry holds a track that overlaps a track of another net (a fixture board of three nets, hand-placed). Call `settle_tuned` with the breach list that `breaches` gives for that board. Expected: the restored log equals `before` for that group's slots and equals the tuned log for the slots of a second, clean pair in the same call. Mutation: skip the restore; the first assertion fails.
- **D11**, kind "pins a bug": `two_autoroutes_of_the_same_board_write_the_same_file`: open the synthetic board of `route_safety_tests.rs::the_same_autoroute_after_an_undo_gives_the_same_copper` twice into two scratch folders, run `board.autoroute {}` on each, save, and assert the two `.kicad_pcb` texts are equal as strings. Before: they differ in id and order. Mutation: return the old id from `canonical`; the test fails. The existing test checks copper only and stays.
- **Gate rows** (S2a harness when it exists; until then `route-bench`): `sonde xilinx` and `ecc83-pp`, whole board from nothing, two runs each: `cmp` of the saved `.kicad_pcb` is empty; with `RAYON_NUM_THREADS=1` and `=4` the same. Quote the byte counts. `StickHub` `pairs: true` whole: DRC count after the run with the engine DRC and with `kicad-cli pcb drc` (`--kicad-drc`) has no code from tuned copper; compare with the R0b numbers.
- Independent oracle for the file format: `cargo xtask roundtrip` on one routed output (save, reopen, save: equal).

Neon reviews: (1) is "no change of any limit means refuse" a sound termination argument, or does `lowered(...)` allow a limit to be set again for a different index so that the set of limits is still growing without bound; (2) are the ids stable when `close_lengths` or `tune` run twice in a run; (3) is the fingerprint input enough, or must it include zone and pad data (a board that differs only in a pad that moves must not give the same ids: it does not matter for safety, but say so).

## Out of scope

- Cancel inside the search: R0b (ROUTE-04, D5).
- The report type, `stopped`, phases, `warnings`: R0b. This package adds no key to the report except `skew_unmet` text on a pair row that already exists.
- A tuner that does not clone the board (D8) and a tuned result checked inside the tuner: R1-S8b. This package only puts the existing result through the gate.
- Making pair routing succeed more often: R1-S8a.
- `Worlds.kept` and the tile cache: R1-S3a.

## Owner decisions

1. **Deterministic ids or random ids with a canonical order** (spec section 9, question 1). Recommendation: deterministic ids. The file is byte-identical, a version-control diff of two runs is empty, and KiCad accepts any valid id. The cost: a track added by two different runs in separate boards can carry the same id (the fingerprint makes this unlikely inside one board and it cannot matter across boards). Default if no answer: deterministic ids, as written above. With the other choice, `canonical` only sorts: R24 is then tested on the file with `(uuid ...)` tokens removed and the tracks sorted by geometry, and the user-facing claim becomes "same copper", not "same file".

## Dropped

None. The evidence for D4 in `router-evidence.md` is checked in R1-S1b; D1, D3 and D11 hold in the live tree (line numbers above were read on branch `v02` at `10e46f52c`; the router files are unchanged since `98a8c364c`).
