# R1-S3a The tile cache survives a committed net

| | |
| --- | --- |
| Track | Autorouter, the new core. Stage A (correct, fast, measured) |
| Executor | **Sonnet 5.5**: a Sonnet builder lane of group R-2 (staffing ruling of 2026-12-09: this is one of the packages that stay with Sonnet). Sonnet 5.5: a cache that is wrong gives wrong copper with no error; the invalidation rule must be proven by a property test. |
| Reviewer | the orchestrator. Before the ruling: Neon (the invalidation bound, the lattice change, the second step), then the orchestrator |
| Size | M, about 650 changed lines (engine 380, tests 270) |
| Depends on | R1-S1b, R1-S1c (the key content), R1-S1d (D13: the cache numbers on rule boards), R0a, R0b |
| Blocks | R1-S3b, R1-S7a (the corridor router reads this cache), R1-gate speed rows |
| Owns | `crates/engine/src/core/pcb_route_field/store.rs` (rewrite), `pcb_route_field.rs` (`Field::corner`, `Field::board_tile`, the lattice), `pcb_route_connect.rs` (`route_on`: the `WorldStamp::of` call), `pcb_route_auto.rs` (`Worlds::keep`, `reset`, `forget`, `discard`, `rebuild`: one call each to the store), new test file `route_cache_tests.rs` |
| Shares | `pcb_route_field.rs`, `pcb_route_connect.rs`, `pcb_route_auto.rs` with R0a, R0b, R1-S1a, R1-S1b, R1-S1c (all land first). |

## Outcome

- The clearance tiles that the field search rasterises are kept across connections and across the committing of nets. A committed route invalidates only the tiles within reach of what it changed.
- The copper the router produces is the same as before (`result_hash` equal on every bench board): the cache changes speed, not results.
- Stamping time falls: `StickHub` (`pairs: true`) whole board, 44.7 s of 72.2 s in tile stamping today, reaches 3.0 s or under; `vme-wren` DDR4 Byte0, 16.8 s of stamping, reaches 1.5 s or under. If step 3 is needed to get there, it says so with numbers.
- Closes: R32 (part: speed), R13 (part: the time targets of T2). No requirement alone.
- Rows that turn green: `stickhub.whole.stamp_s <= 3.0`, `vme_byte0.partial.stamp_s <= 1.5`, `stickhub.whole.elapsed_s` falls at least 3x with completion and DRC unchanged (spec step S3).
- Risk experiment: none. The hit-rate measurement of step 1 is part of this package.

## Findings covered

| Id | Sev | One line | Current anchor |
| --- | --- | --- | --- |
| D6 | S1 | The cache key holds a hash of the whole list of kept changes, so every committed net empties the cache's usefulness; stamping is 44.7 of 72.2 s on `StickHub` | `core/pcb_route_field/store.rs:15-33` `WorldStamp::of(laid)`; `core/pcb_route_connect.rs:152` (`route_on`) and `:326` (`field_leg`): `field::WorldStamp::of(&worlds.kept)`; `store.rs:50` `Key { world, net, partner, probe, corner }` |

**Correction to the spec's mechanism.** The spec (section 4.7 item 1) assumes the tiles of two connections can be the same tiles and that a committed net only needs its dirty tiles restamped. In the live code they are not the same tiles: `Field::corner(tx, ty) = request.from + (tx, ty) * TILE * pitch` (`pcb_route_field.rs:202` `fn corner`), so the tile lattice is anchored at the start point of each connection, and `Key.corner` makes two connections with different start points never share a tile. The key's `world` stamp makes a hit impossible after a commit even for the same start point; but removing it alone would not give cross-connection reuse. A hit today happens only for the retries of one connection (pinch rounds, strict search, the second layer set), where the world is unchanged. So the work has two parts: invalidate by area, and anchor the lattice globally.

## How the code works today

- `TileStore` (`store.rs:70-97`) is a `FxHashMap<Key, Kept>` with a FIFO list `oldest` and a 256 MB budget (`BUDGET`). `get` and `keep` only. A `Kept` holds the 32 x 32 `i32` slack values (or `None` when every cell is `CAP`), and the counters `obstacles`, `stamped` that a hit adds back to `Work` so the totals look the same.
- `Field::board_tile` (`pcb_route_field.rs:223`) builds a `Key` from `request.world`, the net, the partner net, the probe and the tile corner; on a hit it adds the kept counters and returns a copy; on a miss it calls `raster` (`:206`: `visit_obstacles` + `stamp` per obstacle) and keeps the result. It reuses only when `pitch == PITCH && tool.clearances_read_only_item_classes()` (`:527`).
- `route_on` computes `field::WorldStamp::of(&worlds.kept)` for each connection (`pcb_route_connect.rs:152`) and `field_leg` the same (`:326`). `worlds.kept` is the list of `BoardChange` of the whole run so far, so the stamp is a hash of an ever longer list.
- The store itself lives in `FieldStats.tiles` (`pcb_route_connect.rs:80`, `struct FieldStats`) and is carried through `lay` and re-lays (`Laid.field`).
- The world changes in `Worlds` (`pcb_route_auto.rs:40-102`): `keep` appends, `clean` aborts the router (no change to `kept`), `forget` and `reset` replace the list, `discard` and `rebuild` rebuild the `RouterTool` from `base` plus `kept`.
- Measured (router-evidence 3.1, 3.2): `StickHub` `pairs: true` 329 M cells stamped, 44.7 s; `vme-wren` 9 nets 246 M cells stamped, 16.8 s. Cells stamped is the number of cells that an obstacle's inflated shape touches, summed.

## Work, in order

1. **Measure first.** Add to `Work` (`pcb_route_field.rs`, `struct Work`) the counters `tile_hits` and `tile_misses` (a hit is `store.get` returning `Some`), print them in `FieldStats::json` (`"tile_hits"`, `"tile_misses"`) and run `StickHub` whole `pairs: true` and `vme-wren` Byte0 with the harness. Report the hit rate. Expected from the reading above: close to the share of retries only. This number is the "before".

2. **Invalidate by area.** Replace `WorldStamp` and `Key.world` by a `TileStore` that owns its freshness:
   a. `Key` loses `world` and gains `exempt_hash` if R1-S1b put it in (keep what R1-S1b added). `corner` stays.
   b. `TileStore::invalidate(&mut self, area: Box2I)`: remove every tile whose rectangle `[corner, corner + TILE * PITCH)` intersects `area`. To avoid walking all tiles, keep a second map `by_cell: FxHashMap<(i32, i32), Vec<Key>>` from the coarse cell `(corner.x.div_euclid(COARSE), corner.y.div_euclid(COARSE))` with `COARSE = TILE * PITCH * 4` to the keys in it; `invalidate` visits the coarse cells that `area` overlaps. Drop the key from `oldest` lazily (a `FIFO` entry whose key is gone is skipped when popped, as `keep` already tolerates a missing entry).
   c. The area of a change is the bounding box of each item that was added, removed or modified, inflated by `bloat = max_clearance + max(request.width, request.diameter) / 2 + CAP`. `max_clearance` is the PNS world's `max_clearance` (`router/pns_node/mod.rs:217` `NodeData.max_clearance`, default 0.8 mm, set from the rules by `set_max_clearance :422`; the same value that `query_colliding_probe` uses at `pns_node/query.rs:75` to inflate its candidate search; expose it through a getter on `RouterTool`). Reason: a stamp reaches `obstacle.clearance + width/2 + CAP` from the obstacle shape, and no clearance exceeds `max_clearance`; a tile outside the inflated box cannot have changed. Item boxes: `crate::pcb::item_bbox::track_bbox(board, track)` (the helper that `pcb_route_verify.rs` uses). For a `Remove(uuid)` or `Modify` of an item that existed before the run, find the old item in the base board by id; for one that the run added earlier, in `kept`.
   d. Where to call it: a new `Worlds::changed(&mut self, old: &[BoardChange], new: &[BoardChange])` that computes the symmetric difference of the two lists by item identity and shape (`shape_of` hash per item, as `store.rs:33` does today) and calls `store.invalidate` for each box. `keep` calls it with `(kept_before, kept_after)`; `forget`, `reset` with the old and the new list; `discard` and `rebuild` with equal lists (no call: the world is rebuilt to the same content; a `Remove` of a base item in `kept` is already in the list). The store is reachable from `Worlds` through `FieldStats`: move the `TileStore` out of `FieldStats` into `Worlds` (it is the world's property) and pass `&mut TileStore` to `field_route` as `stats.tiles` is passed now. This is the only structural change outside `store.rs`.
   e. Remove `WorldStamp::of` and its two call sites; `Request.world` goes.
   Trap: `shove: true` runs may modify or remove items of the base board (`Remove(uuid)` / `Modify` of a base item). The base item's old box must be invalidated; look it up in `base` before applying. Trap 2: `reroute_around` (`pcb_route_auto.rs:208`) calls `worlds.reset(all(&trial))`: the symmetric difference of the old and new kept lists is the set of rips; it is the case that the list can shrink.

3. **Anchor the lattice globally, then measure again.** Only if step 1's hit rate stays under 50 % after step 2 (expected). Change `Field::corner` and the cell-to-point maps in `search_at` (`place`, `cell`, `goal`, the windows `min_x..max_y`, the `Grid`) so that the lattice origin is a fixed board point: `ORIGIN = (0, 0)` in board units, and a cell `(x, y)` is the point `(x * pitch, y * pitch)`. The start point is snapped to the nearest lattice point; `goal` likewise. Reasons and traps:
   - Waypoints are moved to exact best points by `refine` (rasters of 6 um, 600 nm, 60 nm, 6 nm, 1 nm, `REFINE`, `pcb_route_field.rs:32`), and `follow` starts the router at `connection.from` exactly and ends it at `connection.to`; the first and last waypoints are trimmed near the ends (`END_TRIM`). A start cell up to `pitch / 2` (25 um) from the pad centre is therefore not a geometric problem. It is a search problem when the start cell lies outside the pad copper of a 0.25 mm pad: `at_end` marks cells on the source pad as free of the start check (`cell.slack < floor` is skipped for the start only because the pad is the net's own). Keep the start rule: the start cell is accepted if its slack is at least `floor` OR the cell lies inside the source pad (`on_source`); say which in the code by using the existing `at_end` closure.
   - The bias for pairs (`PITCH / 2` when `request.bias.is_some()`, `search_at`) uses a finer lattice; `reuse` is false there already (`pitch == PITCH`); leave it.
   - The result may change: a path that began at the pad centre now begins up to 25 um off. Check `result_hash` on the bench boards; where it changes, the change must be in the cell sequence only and not in completion, DRC or length by more than 0.5 %. If completion falls on any board, the change is wrong: stop and report.
   Decision: global lattice at `PITCH` aligned to the origin, not a per-net or per-region lattice. Reason: one tile can then serve every connection of the same key.

4. **Second step, only if needed: share tiles between nets.** If after steps 2 and 3 `StickHub` stamping is still above 3.0 s, the key's `net` is the next cost: tiles are per net because `visit_obstacles` omits the net's own copper. When `clearances_read_only_item_classes()` holds, the clearance an obstacle asks depends on the net class pair, not on the net. Key by `(net_class_of(net), partner_class)` and store per cell the two smallest slacks with the net of the smaller (`slack1, net1, slack2`: the smallest over obstacles of any net, and the smallest over obstacles of nets other than `net1`); a query for net `N` reads `slack1` if `net1 != N` else `slack2`. This is exact: removing one net's obstacles removes at most the one that `net1` names. **Open for Neon:** is the class-pair clearance the only way the net enters `obstacle.clearance` for the corpus rule files (condition `A.NetClass`, `A.inDiffPair` read the net)? `clearances_read_only_item_classes` is the guard: keep it as the condition for sharing, and fall back to per-net keys otherwise. Do not write this step without the measurement of step 3.

5. **Keep determinism.** A cache hit and a miss must give the same slack. The `Work` totals (`obstacles`, `stamped`) are replayed on a hit; keep that. The result must not depend on the order in which tiles were cached: the property test below checks it.

## Proof

- **The invariant**, kind "property over many inputs" (the bar's second kind: logic no gate reaches, expectation independent of the code under test): `a_cached_tile_equals_a_fresh_tile_after_any_sequence_of_commits_rips_and_resets`. On a synthetic board with 30 pads of 6 nets (generated from a seed in the test), a random walk of 200 steps: route-like changes (`keep` of a random track or via), `forget`, `reset` to a random earlier list, and after every step rasterise 20 random tiles two ways: through the store and with `reuse` off. Assert bit-equal slack arrays. Run it for 50 seeds. Mutation: shrink the invalidation `bloat` by 1 um; some seed must fail (the walk includes a track exactly at the edge of reach: add a step type "place a track at the exact reach boundary"). This is the test that makes the cache safe; do not skip the mutation.
- **The hit rate**, kind "pins a bug" (D6): `a_committed_net_far_from_a_tile_does_not_empty_it`: raster a tile, `keep` a track 20 mm away, ask for the tile again, expect a hit (`tile_hits == 1`); `keep` a track within `bloat`, expect a miss. Mutation: invalidate everything on `keep`; the first assertion fails.
- **Results do not move** (gate): `result_hash` of `route-bench --set small --router auto` and `--set medium` before and after step 2 (equal), before and after step 3 (equal or explained, see step 3).
- **Speed** (gate, on the Mac, release, quiet machine; R1-gate): `StickHub` whole `pairs: true`: `stamp_ms` from the output `timing.stages` and wall; `vme-wren` Byte0; quote before and after and the hit rates. Spec step S3 asks for `StickHub` wall time down at least 3x with completion and DRC unchanged.
- **Memory**: peak live bytes (S2a) not above the 256 MB store budget plus the engine's own; quote it.

Neon reviews: (1) `bloat`: is `max_clearance + half the larger probe + CAP` a true bound on the stamp's reach (check `stamp`'s `limit = reach + CAP` and that `reach = clearance + width/2` for every probe); (2) the global lattice and the start-cell rule; (3) whether step 4 is needed and is exact; (4) that `Remove` of a base item in shove mode is invalidated with its old box.

## Out of scope

- Corridor-restricted search and multi-resolution tiles (100 um / 25 um): R1-S7a. This package leaves `PITCH = 50_000`.
- Any change to what `visit_obstacles` returns: R1-S1b.
- Dirty-region zone refill (the other half of D9): R1-S3b.
- The persistent R-tree of obstacles that the spec names: not built. The PNS world already owns an index (`pns_index`); a second one has no user.

## Owner decisions

None.

## Dropped

None. The mechanism of D6 is corrected (above): the spec's "tiles of different connections are the same tiles" does not hold until the lattice is global.
