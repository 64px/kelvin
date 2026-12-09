# R1-S10a Existing copper stays, a good result can be kept by net or by region, and the rest run again

| | |
| --- | --- |
| Track | Autorouter, the new core. Stage B |
| Executor | **Sonnet 5.5**: a Sonnet builder lane of group R-1 (staffing ruling of 2026-12-09: this is one of the packages that stay with Sonnet). Sonnet 5.5: it changes what the router may touch; a slip loses the user's copper. |
| Reviewer | the orchestrator. Before the ruling: Neon (the protect rule), then the orchestrator |
| Size | M, about 900 changed lines (engine 450, tests 450) |
| Depends on | R0b (`Routed.entries`, the report, `max_seconds`), R0e (the board lock in the app), R0c steps 1 and 2 (engine part: `AutorouteInput::describe` and the `nets` filter of `board.merge_autorouted`; the panel part of R0c does not matter here), R1-S1a (`canonical` ids), R1-S4a (`intent_overrides` carries `protect`, `skip` per net), R1-S2a (the "existing copper unchanged" row) |
| Blocks | R1-S10b (repair uses protect), R1-S11a (`accept`), R1-S11b (Keep buttons) |
| Owns | new `crates/engine/src/core/pcb_route_protect.rs` (`Protect`, regions), `core/pcb_route_auto_job.rs` (`run_id`, retained result), new command `board.autoroute_accept` (in `core/pcb_route_auto_job.rs`, beside `MERGE_AUTOROUTED`) |
| Shares | `pcb_route_auto.rs` (`AUTOROUTE` args, `route`: the `untouchable` line at `:549`, three lines) with R0a, R0b, R1-S1a, R1-S1c, R1-S3b, R1-S4a, R1-S5a, R1-S5b; `pcb_route_auto_job.rs` with R0b, R0e (first) |

## Outcome

- Existing tracks and vias stay as they are by default (as today), and a run that is allowed to shove (`shove`, or `unlock_nets` and `unlock_regions_mm`) moves only what is unlocked: `keep_nets` and `keep_regions_mm` name what must not move even then. The router's world marks kept copper as locked, so the shover does not try it and fail late.
- A run that is not committed (`dry_run: true`, or the app's preview) is held under a `run_id`. `board.autoroute_accept` writes all of it, none of it, or only the kept nets and regions (`keep_and_reroute`), as one undo step, and returns the nets that were not kept so that one more run covers them. No hand-locking of tracks in the properties.
- Closes: R20 (non-destructive), R25 (accept per net and region, memory of good parts across reruns), part of R22.
- Rows that turn green: `onair.existing_copper_changed == 0` and `sonde.existing_copper_changed == 0` for runs with `shove` and with keeps (byte-identical copper of kept items by sha256; spec S10 row), `keep.rerun_changes_kept == 0`, `accept.partial_equals_manual == 1` (the kept subset written by `accept` equals the same subset written by hand, by file hash).
- Risk experiment: none.

## Findings covered

R0c step 2 already lets the app keep only some nets of a held result (`board.merge_autorouted` with `nets`). This package adds what the agent and the CLI need on top of it: a `run_id` that ties an accept to the run it was shown for, regions, the `keep_and_reroute` mode, and protection during the run. One filter, one owner (R0c writes it).

| Id | Sev | One line | Current anchor |
| --- | --- | --- | --- |
| R20, R25 | S2 | Protection is all or nothing (`shove` frees everything); no way to keep part of a result and run the rest again; no `run_id` | `core/pcb_route_auto.rs:548-550` (`if !*shove { main.untouchable = base_board.tracks...uuid() }`); `core/pcb_route_auto_job.rs:48` `hand_over_autorouted` keeps one pending result without an id |

## How the code works today

`route` (`pcb_route_auto.rs:~545`) makes `main = Worlds::new(tool, inputs, world_board)` and, when `shove` is false, sets `main.untouchable` to every uuid of the base board's tracks and vias. `Worlds::keep` refuses (`replaces`, `:187`) a change that removes or modifies an untouchable item and rebuilds the world: "it would change a track that was there". With `shove` true the router runs in shove mode (`command_tool(commit)`, `autoroute :480`) and may move any unlocked existing track; items with `locked` set are immovable (the interactive router's `MK_LOCKED`). The app's flow is `AutorouteInput::run(job)` off the main thread, `Engine::hand_over_autorouted(done)` (keeps one `pending_autoroute` if the board's stamp is unchanged, `:48`), and `board.merge_autorouted` (`:65`) applies it as one commit. R0b adds `Routed.entries: Vec<RoutedNet { net, net_name, connections, changes }>` so that a subset of nets can be kept; R0c's card uses it.

## Work, in order

1. **Tests first.**
   - `a_kept_net_is_not_moved_even_when_shove_is_on`: a board with two nets, `A` routed in the way of `B`'s connection; `shove: true, keep_nets: ["A"]`. Expected: `A`'s tracks are byte-identical after the run (sha256 of the serialised tracks of the net), `B` goes round or fails with a reason naming `A`. Today the arguments do not exist: the argument error is the first failure; then with the argument, mutation: skip the lock marking; the shover moves `A` or the run fails late with "it would change a track that was there".
   - `a_kept_region_protects_the_copper_that_lies_in_it`: same board, `keep_regions_mm: [[x1,y1,x2,y2]]` around `A`'s segment. Copper partly in the region: kept whole if any part of the item lies in the box (an item is the segment, not the net). Kind "checks logic no gate reaches" (hand-computed membership).
   - `accepting_a_subset_writes_what_writing_that_subset_by_hand_writes`: run with `dry_run`, accept `keep_nets: [X]`; the board file's hash equals the hash of a board to which the entries of `X` were added directly with the same ids (ids from `canonical`, so equal). Kind "guards a contract" (the user's files: the kept part is what was shown). Mutation: write all entries; fails.
   - `a_stale_run_id_is_refused`: edit the board between the dry run and the accept: `accept` refuses with "the board changed since the run; run again" and writes nothing. Kind "guards a contract" (no false saved). Mutation: ignore the stamp; the old copper lands on the new board; fails.
2. **Arguments** (`AUTOROUTE`): `keep_nets: Texts`, `keep_regions_mm: Json` (an array of `[x1, y1, x2, y2]`; mm, as the agent surface uses mm), `unlock_nets: Texts`, `unlock_regions_mm: Json`, `dry_run: Bool`. Unknown keys inside the JSON are an error. Parsing in `pcb_route_protect.rs` into `Protect { keep_nets: BTreeSet<i32>, keep: Vec<Box2I>, unlock_nets: BTreeSet<i32>, unlock: Vec<Box2I> }`; names resolved with `board.find_net_by_name` as `nets` is.
3. **The rule** (`Protect::movable(item_bbox, net) -> bool`, one function, the only place that decides): an existing track or via is movable when it is unlocked in the file (`!locked`), and ((`shove` and not kept) or unlocked by the arguments). Kept means: its net is in `keep_nets`, or its bounding box meets a `keep` region. Unlocked by arguments means: its net is in `unlock_nets`, or its bounding box meets an `unlock` region, and it is not kept (keep wins over unlock: say so in the argument description). `untouchable = existing items where !movable`. The mode: shove if `shove` or any unlock is given. The router's world is built from `world_board` with `locked = true` set on every item that is not movable (a copy; the written result and `base` never carry the flag). Zones are never modified by the router (they are refilled): there is no zone rule.
4. **`run_id`**: the first 12 hex digits of sha256 over `Engine::stamp()` (the board's edit stamp, `pcb_route_auto_job.rs:49` `self.stamp()`), the canonical form of the arguments and `intent_rev` (R1-S4a). Deterministic: the same board and arguments give the same id, which makes reruns comparable and tests simple. `dry_run: true` makes the command run the router and hold the result as `pending_autoroute` with its `run_id` (the field becomes `Option<(String, Routed)>`; `hand_over_autorouted` and `take_pending_autoroute` carry the id) and report `{ run_id, held: true }`, without changing the board. A second `dry_run` replaces the first.
5. **`board.autoroute_accept`** (a command, `effects` as `MERGE_AUTOROUTED`, reads `pending_autoroute`): args `run_id` (required), `mode: all | discard | keep_and_reroute` (default `all`), `keep_nets`, `keep_regions_mm`. Refuses when the id does not match the held run, or the stamp changed. `all`: as `merge_autorouted` (R0c step 2 gave it the `nets` filter: `accept` calls the same function for `keep_nets`, and adds the region test; do not write a second filter). `discard`: drops the held result. `keep_and_reroute`: applies only the entries (`Routed.entries`) whose net is in `keep_nets`, plus the entries all of whose copper lies in a `keep` region; drops the rest; returns `{ kept: [nets], reroute_nets: [nets of connections not covered by the kept entries], next: "board.autoroute {nets: [...], keep_nets: [...]}" }`. **Open for Neon**: whether `keep_and_reroute` must also start the second run (spec 10.7: "mode keep_and_reroute" next to `all` and `discard`); recommendation: it does not in this release, because a run is a job (A4b) and the command that writes must not hold the engine for minutes; the reply names the one call to make. The conflict with the spec's wording is listed in R1-S11a.
6. **Ledger rows** (R1-S2a, Ember): the four of Outcome; the existing-copper hash check is already part of the harness's gates (overclaim and "existing copper change") and is extended to the keep cases here.

## Proof

- The four tests of step 1, each with its mutation.
- Gate: on `sonde` and `One-Air-Max` (partial nets): route with `shove: true, keep_nets: [ground and power nets]`, and compare the sha256 of every kept item's serialisation before and after: equal; and the full-board `unconnected_items` is not worse than the same run without keeps by more than the kept nets' share (reported).
- Contract of R20: `route-bench` row `existing_copper_changed == 0` on all runs of the stage A and B sets with default arguments.

Neon reviews: the protect rule of step 3, especially "keep wins over unlock" and the region meaning ("any part of the item").

## Out of scope

- The app's Keep buttons and region drawing: R1-S11b (the app's per-net tick and Keep: R0c).
- Locking tracks in the board file (the user's own `locked`): untouched; the router respects it.
- Rip-up of the router's own copper from an earlier run: that is `board.unroute` or discard.
- Guides and layer bias drawing: stage C.

## Owner decisions

None.

## Dropped

The spec's session `ProtectMask` as a stored object that outlives a call: the protection is computed from the arguments and the file on every call (the arguments are the memory), which keeps the engine free of hidden state; the one retained thing is the held result of a dry run.
