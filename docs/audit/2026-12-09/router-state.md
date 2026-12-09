# Kelvin autorouter: state report

Frozen worktree `/Users/hridyaagrawal/Honey/kelvin-wt/audit`, commit `98a8c364c` (branch `v02`). Read-only audit; nothing was built or run. Every statement carries one of these evidence tags:

- **code**: read in the code at this commit (path:function).
- **record**: a number or claim from a history file (progress file, critic report, release note), not re-measured here. The file and the commit it was measured at are named.
- **unverified**: claimed in a history file, not seen in the code and not measured.

Paths are under the worktree. `E/` = `crates/engine/src/core/`, `A/` = `crates/app/src/shell/tools/`.

Short answer for the owner: the autorouter is a point-to-point connection router (A* over a 50 um grid on every copper layer, then laid by KiCad's push-and-shove router), wrapped in a check-and-retry loop that runs KiCad-style DRC on its own result. It completes small and medium boards' re-routed nets (CM5: 12 nets, 25 of 25 connections) and finishes 6 of 8 connections on the largest board it was timed on in 209 s. It has never been run on a whole board from nothing. It has no power-plane handling, no blind/buried/micro vias, no BGA/QFN escape logic, no T-junction topology, no arcs, no net-class-by-area sizes, and pair routing is an opt-in experiment that the app cannot turn on. Cancel, progress and time limits are weak. Details below.

---

## 1. Pipeline as built

Two entry points reach the same core: the app button (`A/route/autoroute.rs:autoroute_selected`, background thread) and the command `board.autoroute` (`E/pcb_route_auto.rs:autoroute`, synchronous, used by MCP/agents). Both call `route()`.

0. **Entry, app.** `autoroute_selected` (`A/route/autoroute.rs:33`) requires a non-empty selection. `start` (`:59`) keeps only routable ids (`Engine::routable_items`, `E/pcb_route_auto_job.rs:33`: footprints, pads, tracks, vias), calls `Engine::autoroute_input` (`:40`: parses args, clones the board `Arc`, builds `RouterInputs`, records the engine `Stamp`), spawns thread `kelvin-autoroute` (8 MB stack) that runs `AutorouteInput::run` (`:58`). Only `items` and `shove` are ever sent (`A/route/autoroute.rs:arguments`, `:51`). **Entry, agent.** `board.autoroute {nets, items, vias, pairs, skew, explain, shove, field, via_cost, variants, timing}` runs `autoroute` (`E/pcb_route_auto.rs:474`) on the engine worker with `Job::default()` (never cancelled).
1. **Read the plan** (`Plan::read`, `E/pcb_route_auto.rs:446`). Input: board, args. Resolve `nets` names and `items`; take the board's open connections from `ConnectivityData::build(..).unconnected_edges()` (the ratsnest, one minimum-spanning edge at a time per net, between nearest anchors of the unconnected clusters); drop every edge with a zone or shape at either end (`connections`, `:242`); keep edges of the requested nets/items; sort by Manhattan length, ties by net and coordinates. For each connection compute `Layers`: copper layers of the source and target item, `middle` = `signal_layers` (`:264`), `planes` = `plane_layers` (`:276`).
2. **Read the rules** (`read_spec` -> `Spec::read`, `E/pcb_route_spec.rs:374`; called from `route`, `:652`). Builds the DRC rule engine on a board with dummy tracks; per routed net finds class, diff-pair partner (`is_net_a_diff_pair`), `length` windows (several rules allowed, `fromTo` included, time-domain skipped), `skew`, `via_count`, `diff_pair_uncoupled`. `Spec::order` (`:546`, `rank` `:333`) re-sorts connections: pairs with a length rule, then pairs, then nets of one length rule (longest way first), then singles shortest first. `Spec::json` is printed as `spec` in the output. `Spec::sizes`, `allows_track`, `allows_via` exist but nothing calls them (grep over `crates/engine/src`: only the definitions and `evaluate_*` themselves). `time_limit::deterministic()` is switched on: the router's wall-clock limits become collision-pair counts (`PAIRS_PER_MS = 500`).
3. **Build the routing world** (`build_world`, `E/pcb_route_auto.rs:516`; `RouterInputs::build`, `E/pcb_route.rs:184` -> `RouterTool::new`). This is KiCad's PNS world: every pad, track, via, zone rule area, drawing. Without `shove`, every existing track and via is marked locked, and `Worlds::keep` (`:55`) refuses any change that would remove or modify one (`untouchable`). The project file and `.kicad_dru` are read from disk.
4. **Optional pair pass** (`pairs: true` only; `lay`, `:564`): per diff-pair group `route_group` (`E/pcb_route_couple.rs:250`): up to 8 attempts (`ATTEMPTS`), each with another leader net / leg order / via price; attempt 0 tries `trunks` (`field_leg`, `E/pcb_route_connect.rs:297`: search the centre line as one track of width 2w+gap, lay it with the pair placer); other attempts route the two nets as `Duet`s, the second net biased to run beside the first (`Bias`, `E/pcb_route_field.rs:67`). Best trial by coupled share (target 0.55) then fewest vias.
5. **Per connection, field search** (`try_connection` `:369` -> `field_route` `E/pcb_route_connect.rs:108` -> `route_on` `:127`):
   a. Choose layers (`field_layers` `:66`): `middle` plus the single layer of an end that has only one. First attempt on "quiet" layers (planes excluded unless an end sits only there); if it fails, second attempt with every layer both ends share.
   b. Read track width, via diameter and drill once, from the router started at the source pad (`tool.route_sizes()`), i.e. the net class values. One width for the whole path.
   c. `field::search` (`E/pcb_route_field.rs:486`, `search_at` `:505`): A* on a grid of 50 um (`PITCH`), 8 directions, window = bounding box of the two ends plus 12 mm (`REACH`). The grid is filled lazily in 32x32-cell tiles per layer: each tile asks the PNS world for all obstacles (`RouterTool::visit_obstacles`, `router/router_tool/field.rs:40`) and stamps their clearance-inflated shapes into a slack raster (`pcb_route_field/stamp.rs`); tiles are kept across retries (`store.rs`, 256 MB FIFO) when no clearance rule reads more than item classes. Cost per cell: 100 straight, 141 diagonal, +80 for a 45 degree turn, +500 for a 90 degree turn, 135 degrees and sharper forbidden, +600 in cells with less than 5 um of slack, via = `via_cost` (default 30 mm of track). Vias are through vias only (F.Cu to B.Cu probe), at allowed points (`ViaBan`, `E/pcb_route_limits.rs:78`: not within hole-to-hole distance of a hole, not in an SMD or connector pad, not in an edge-connector courtyard), not within 200 um of either end. Budget 3 M cell expansions with a mild goal bias; if spent, 30 M with a strong bias. A start or end pad with no room fails at once.
   d. `waypoints` (`:661`): keep corners, vias, and the first/lowest/last cell of every tight stretch. Each such point is moved to the exact point of largest slack inside its cell by `refine` (`:301`, rasters 6 um, 600 nm, 60 nm, 6 nm, 1 nm); a bend is chosen between two moved points. A point with negative slack is a "pinch" (proven neck).
   e. Lay (`follow`, `E/pcb_route_connect.rs:35`): drive the PNS interactive router in walkaround mode through the waypoints (`move_to`, via layer events `ViaType::Through`, `fix`), three tries with different end trims (`END_TRIM` 400 um). A laid via that the router moved onto a place that takes none discards the attempt. The changes are kept in the world (`Worlds::keep`).
   f. If the lay fails: close the pinch cells and search again (up to 4 rounds, `PINCH_ROUNDS`), then once "strict" (5 um margin). If no path exists, `widest` (`:382`) runs a minimax search to name the narrowest place ("N um too narrow ... on F.Cu: net X is d um away and the rules need r um") and returns it as the neck.
   g. If the field gave nothing and `variants` (default true): the older fixed variants (`direct_variants`, `hop_variants` `:315`): same layer straight, one through via at a free site near either end, two vias with a middle layer, within 1.5 M collision pairs.
6. **Rip-up** (`reroute_around`, `:208`): only for a failure with a proven neck and no limit: remove up to 2 routes of this run (single-connection entries within 1 mm of the neck), route the failed connection first and the removed ones after it; keep only if all of them route.
7. **Shove pass** (`shove: true` only, `lay :625`): connections still failed are retried in shove mode, which may move, merge or replace existing copper of any net.
8. **Length closing** (`close_lengths`, `E/pcb_route_close.rs:35`): for each net with a length window and no open connection left: `tune` (`E/pcb_route_tune.rs:395`) places KiCad tuning patterns (`pcb_tuning_pattern::place`) on up to 6 of the longest straight stretches the run laid, both sides, 3 amplitudes, up to 12 patterns, correcting the aim up to 4 times; a pattern is kept only if the net stays connected, does not touch its own copper elsewhere (`self_touches`), and adds no placement/diff-pair violation (`Sheet::violations`). The result replaces the run's copper for that net.
9. **Verify loop** (`breaches`, `E/pcb_route_verify.rs:333`; loop in `route :664`). On a board = base + the run: (a) one whole-board DRC, zones hidden, codes limited to placement (clearance, hole, edge, short, soldermask bridge, tracks crossing, allowed items, hole colocation/too close), sizes (track width, via diameter, drill, annular width, segment length), diff pair gap and uncoupled length, and the measured rules (length, skew, via count); keep the violations that name a new item. (b) The measured rules are compared with the base board by identity; a skew violation refuses every net of that rule that was routed. (c) Zones near new copper (5 mm reach, plus higher-priority overlapping zones) are refilled and the count of unconnected items per zone net is compared with a base filled with the net's own new copper; the culprit is found by bisection over the run log (`first_prefix`). (d) After the fill, only soldermask bridge is checked. Remedy per breach: ban that layer for that connection, or ban its vias, or refuse it; the run is truncated at the culprit and `lay` runs again for the connections removed (`limits`); repeat until no breach.
10. **Pair skew** (`pairs: true`; `match_lengths`, `E/pcb_route_couple.rs:314`): for each fully routed pair, tune the shorter net so the lengths are within the skew limit (argument `skew`, else the board rule, else 150 um).
11. **Output** (`route`, `:700-725`): `{routed, connections, vias, failed[{net, at, to, reason, neck?}], passes, field stats, floor {length_nm, vias}, cancelled, spec, pairs?, timing?}` and `Routed{changes, output}`.
12. **Hand back.** App: the worker's result waits until the select tool is at rest and no other tool is active (`A/route/autoroute.rs:take :103`); `Engine::hand_over_autorouted` keeps it only while the engine `Stamp` (revision) is unchanged; `board.merge_autorouted` applies it as one commit (`keep` -> `apply`: Add/Modify/Remove tracks and vias, groups); dirty pour zones are refilled and appended to the same undo step when the "fills" setting is on (`crates/app/src/shell/engine_away.rs:EngineCommand::run`); the result card opens (`autoroute_card::report`); if connections failed, the interactive Route tool is started at the first failure with the user's selection cleared (`hand_over`, `:170`). Agent: `autoroute` calls `keep`, and refills **every** zone of the board (`zone_fill`) when the base board had a filled pour and anything was routed.

Not in the pipeline (searched, absent): net ordering by congestion, negotiated rip-up of the whole board, re-reading the ratsnest after each kept route, routing to a zone or plane, via-count minimisation pass, clean-up pass, time budget.

---

## 2. Capability matrix

Status: **works** (does what a designer expects, within the limits column), **partial**, **missing**.

| Capability | Status | Evidence | Limits |
| --- | --- | --- | --- |
| Whole-board routing from zero | **partial, never measured** | code: `Plan::read` takes every open edge when no `nets`/`items`. record: no bench set routes a whole board from nothing (`xtask/src/route_bench.rs:pick_nets :270` strips only routed nets of 2-8 pads with no zone; sets `small/medium/jetson/pairs/ddr4/partial/openair`; planned set `full` was never built). Closest: critic c-router2, "all tracks of up to 60 nets removed" (openair-max 60 of 169 at the old head, 131 of 169 after fixes, `perf-pf-router.md` "Head 2") | GND/power nets with pours are skipped (no zone ends, ROUTE-02). Layers with a pour and no tracks are not searched (ROUTE-01). Time unmeasured |
| Partial routing: selection | **works** (app) | code: `A/route/autoroute.rs:autoroute_selected`; engine `items` filter `connections :247` | Needs a non-empty selection; silent no-op otherwise (ROUTE-03) |
| Partial routing: net | **partial** | code: `nets` arg (`Plan::read :447`); agent only. App never sends `nets` | No UI for it |
| Partial routing: class | **missing** | code: no net-class argument | Agent must list the nets |
| Partial routing: area | **missing** | code: no area argument | Select items inside a box instead |
| Protection of existing copper | **works** | code: `build_world :518` locks all tracks/vias; `Worlds::keep :55`; tests `a_default_autoroute_keeps_every_stub_the_same_item` (`E/route_safety_tests.rs`), `a_default_autoroute_of_cm5_moves_no_track_or_via_that_was_there` (`E/route_world_tests.rs`). record: critic c-router2 "Default run changes nothing that was there" on 10 boards | Teardrop zones were regenerated by the commit on 2 boards (critic c-router2, RAN at `2b916063c`, not re-checked). With `shove` anything may move |
| Rip-up and reroute | **partial** | code: `reroute_around :208` (<= 2 own routes within 1 mm of a proven neck); `shove` pass `:625` | Only routes of this run are ripped; no whole-board negotiation; acceptance count at this head never recorded (0 accepted on every bench board in the older version, `perf-pf-router.md` "Failure census") |
| Shove | **works** | code: `shove` arg, `PnsMode::Shove` retry `:633`; app tick "May move existing tracks" (`autoroute_card.rs:251`) | Off by default; moves tracks of any net; shove-failed attempts are the slowest part (jetson 3.2 M collision pairs, `perf-pf-router.md`) |
| Multi-layer with vias | **partial** | code: `field_layers :66`, field via transitions `search_at :591-616`, `ViaBan` | Through vias between any two layers only; poured layers without tracks excluded (ROUTE-01); via cost fixed 30 mm unless agent passes `via_cost` |
| Via minimisation | **partial** | code: via cost in the search (`via_cost`); plan step 10 "via removal pass" not built (`grep` finds none). record: CM5 15 vias vs designer 16 (`perf-pf-router.md` head 2 bench; `tmp-ar/plan.md`: designer 16 vias 399.65 mm) | No post-pass; CM5 other heads 16-18 vias |
| Blind / buried / micro vias | **missing** | code: every via is `ViaType::Through` (`E/pcb_route_auto.rs:363`, `E/pcb_route_connect.rs:55,278`) | |
| Net classes (width, via, clearance) | **works** | code: `route_sizes` from the router started at the pad (`E/pcb_route_connect.rs:134`); clearances come from the PNS rule resolver per obstacle | Sizes from the start pad apply to the whole path |
| Custom rule widths / clearances | **partial** | code: clearances: the PNS rule resolver evaluates `.kicad_dru` per obstacle (works). Widths/vias by area: `Spec::sizes` unused (ROUTE-08). record: vme-wren DQ0-DQ2 0 of 3 routed, ddr4 set 0 of 9 (`perf-pf-route3.md` table) | Release notes admit it. Rules are read from disk: unsaved edits ignored (ROUTE-14) |
| Rule areas / keepouts | **works** (copper keepouts) | code: PNS world syncs rule areas (`pcb_route_spec.rs:read_areas`, router `syncZone`); `ViaBan.contacts` for edge-connector courtyards. record: critic c-router1 keepout test passes | Only what the PNS world models; pours are not obstacles (checked after) |
| Differential pairs | **partial / experimental** | code: `pairs` arg default false, `route_group :250`, `field_leg`. record: StickHub USB pair: 25-50 % complete in 66-92 s with 1-4 violations (`perf-pf-router.md` "Differential pairs"); later `pairs` bench 3/4, 41-60 s (`perf-pf-route3.md`); synthetic pair test passes (`the_autorouter_routes_a_differential_pair_as_a_pair_when_asked_and_keeps_it_matched`) | App never sends `pairs` (ROUTE-09). Without it, pair nets are routed as two independent nets (ordered first) |
| Via pairs | **partial** | code: `field_leg` uses a via pair width `2*via+gap` for the pair centre line | Same as pairs; no corpus case with both legs coupled |
| Length matching (rule windows) | **partial** | code: `close_lengths :35`, `tune :395`, post-run measured check `verify.rs:outside_lengths :173`. record: 12 mm net tuned to 29.93 mm, 3 corpus tune runs (`perf-pf-route2.md`) | Only when the whole net is connected; pair entries are not tuned for length; only straight stretches >= 1 mm of the run's own copper; plain meanders, not tuned in tight areas; ddr4 set routes 0 of 9 so never exercised on a real DDR board |
| Skew matching | **partial** | code: pairs: `match_lengths :314` tunes shorter net (needs `pairs: true`); non-pair groups: skew is checked and the whole rule group refused, never tuned (`verify.rs:added :191`) | Release notes say "not covered" (ROUTE-12) |
| Buses (group routing) | **missing** | code: no bus/group concept; only `Spec::rank` groups nets of one length rule for ordering | |
| BGA / QFN fanout and escape | **missing** | code: nothing dedicated; escape is whatever the field search finds from the pad centre. `explain` only reports whether a pad can be left (`E/pcb_route_explain.rs`). record: a QFN pair exit needs "a staggered via-pair finder" (`perf-pf-router.md` "Differential pairs: not solved") | Fine-pitch parts fail on width (ROUTE-08) |
| Power nets: width | **works** | code: net class width via `route_sizes` | Width of one net class for the whole path |
| Power nets: planes / zones / via to plane | **missing** | code: edges to zones dropped (`connections :245`); planes only a search penalty (`plane_layers`, `field_route :110`). record: critic "Plane layers: a route sent onto a ground plane loses no ground connection" (checked, c-router3) | Pads that need a via to a pour are never planned or listed (ROUTE-02) |
| Multi-pin topology: T junctions | **missing** | code: edges are computed once in `Plan::read`; each is pad-to-pad (or existing-copper to pad); `Request.from/to` are points. `tmp-ar/plan.md` step 6/7 "Ends are copper, not pads" not built | Total length at least the pad MST |
| Multi-pin topology: star, daisy chain | **partial** | code: whatever the ratsnest MST gives (nearest-neighbour chain/tree) | No choice of topology |
| 45 degree style | **works** | code: grid directions 8, turns tables `pcb_route_field.rs:TURNS`; PNS corner mode default (`RouterTool::command_settings :314`) | Hard-wired; user router settings (corner mode, smoothing) not read |
| Arcs / curved corners | **missing** | code: waypoints are straight segments; settings default | |
| Teardrops | **missing** | code: nothing in `pcb_route*.rs`. record: commit regenerates existing teardrop zones (critic c-router2) | |
| Post-route clean-up | **missing** | code: none; only the PNS placer's own simplification | |
| DRC-clean guarantee | **partial** | code: `verify.rs:30-45` code lists. record: KiCad DRC found no new violation on CM5 and Jetson (release notes, `18e6b18bd`); openair +3 isolated copper; critic c-router2: starved thermal +1..+2 on interf_u/multichannel; track-not-centered-on-via +2 on kit-dev | Unchecked codes: starved thermal, isolated copper, copper sliver, track angle, via annular on zones, silk, courtyard (ROUTE-11) |
| Determinism | **works** (claim tested at an earlier head) | code: work-count clock `time_limit::deterministic`, ordered maps, no wall-clock in decisions. record: critic c-router3 identical digests on 8 boards with 1, 2 and default threads at `0cddfe834`; `perf-pf-route3.md`: "unverified: determinism across 1 and 2 rayon threads at this head" | Cancel is the only time-dependent input |
| Cancel | **partial** | code: `Job::cancel`, checked between connections only (`lay :566,588,629`) and in `tune`, `close_lengths` | Not inside a search, a lay, or the verify loop (ROUTE-04). Agents cannot cancel (ROUTE-06) |
| Progress | **partial** | code: `Job::step` per connection in the first pass (`lay :618`); card `progress_view` | Bar sits at N of N during re-lay and verify (ROUTE-05) |
| Time budget | **missing** | code: no argument; only work caps per search (3 M / 30 M cells, 1.5 M pairs per variant set) | Jetson 8 connections 209 s (record) |
| Failure explanation | **works** | code: `neck_report`, `in_the_way`, per-failure `neck` JSON, card rows with blocker net and shortfall in um (`autoroute_card.rs:why`), `explain` flag | Reason strings for non-neck failures are long and technical (ROUTE-10) |
| Preview before commit | **missing** (app), **available to agents** | code: app applies on completion; no ghost. Agent: `preview_batch` runs the whole autoroute then reverts (`crates/cli/src/session.rs:349`; attached sessions turn runs into a proposal) | Preview costs a full run |
| Undo as one step | **works** | code: one `merge_autorouted` commit, zone refill appended (`engine_away.rs`); app test `the_connections_that_a_run_autoroutes_without_a_failure_are_one_undo_step`; critic: undo returns board text byte-identical | |
| Agent tool | **works** | code: `board.autoroute` in `crates/ax/src/do_tool.rs:22` (`{nets:[...]}`, `{nets, pairs:true}`), MCP generic apply | No cancel, progress or time limit (ROUTE-06); `shove`, `vias`, `via_cost`, `explain`, `field`, `variants`, `timing` are not in the tool text |
| CLI | **partial** | code: no dedicated subcommand (`grep autoroute crates/cli`: none); reachable through the generic command/MCP edit path | |

Not a router feature but adjacent: `board.autoroute_selected` (KiCad's "Attempt Finish Selected", `E/pcb_autoroute.rs`) is a faithful port of one KiCad action, is not the app button any more, and "never places a via" (`perf-pf-router.md`).

---

## 3. Measured numbers

Every number found in the history, in time order. "PC" = the Windows test PC (record says release-like `perf` profile unless noted). "Mac" = debug build, so seconds are only indicative. All are **record**, none re-measured.

### 3.1 Before the field router (algorithm: KiCad's finish + fixed variants)

Source `docs/progress/perf-pf-router.md`, lane pf-router, dated 2026-12-06 (baseline) to 2026-12-08; commit `e68d4ba1d` + counters; PC under load. Nets stripped and re-routed (not the whole board):

| Board | Nets stripped | Connections | `board.autoroute_selected` completion | s | Vias (designer's) |
| --- | ---: | ---: | --- | ---: | --- |
| ecc83 | 8 | 14 | 92.9 % (13/14) | 0.05 | 0 (0) |
| pic_programmer | 8 | 22 | 90.9 % (20/22) | 0.75 | 0 (3) |
| multichannel_mixer | 12 | 21 | 95.2 % (20/21) | 0.66 | 0 (0) |
| CM5_MINIMA_3 | 12 | 25 | 52 % (13/25) | 5.30 | 0 (16) |
| jetson-agx-thor-baseboard | 8 | 8 | 37.5 % (3/8) | 10.77 | 0 (10) |

After the shared routing world (stage 2): 0.05 / 0.15 / 0.05 / 0.79 / 4.12 s.
First `board.autoroute` (variants + rip-up): ecc83 100 %, pic 100 %, multichannel 100 %, CM5 68 % (4 vias, 16.2 s, 25.3 M collision pairs), jetson 37.5 % (10.4 s), StickHub USB pair 75 % (2 vias, 3.1 s); with `pairs` on StickHub 25-50 % in 66-92 s adding 1-4 violations.
2026-12-08 01:57, code `6e7a7e727` (handoff table): default run ecc83 14/14 0.01 s; pic 22/22 0.09 s; multichannel 21/21 0.03 s; CM5 23/25 (24 with shove) 1.92 s, 16 vias; jetson 6/8 1.83 s, 6 vias; StickHub 3/4. The same board set through v02's button: 13/14, 20/22, 20/21, 13/25 (1.14 s), 3/8 (3.40 s). Interactive route start on jetson: cold 532 ms to 547 ms, after a commit 0.5 ms.

### 3.2 Field router and checks

`perf-pf-router.md` "Bench of this head" (PC, code `48c0dc302`, `route-bench --router auto --kicad-drc`): ecc83 14/14, 0 vias, 0.34 s; pic_programmer 22/22, 1 via, 2.02 s; multichannel 21/21, 0 vias, 0.49 s; CM5 25/25, 15 vias, 3.47 s; jetson (8 nets) 6/8, 10 vias, 327 s (the earlier `ar` lane head had 8/8 in 17-24 s but cut a `+1V8` zone); ddr4 0/9, 56 s (`ar` head 2/9, one length violation); openair `--nets 60` 86/92, 17 vias, 66 s; pairs (`--pairs`, off by default) 3/4, 4 vias, 41 s; partial StickHub 11/12, 7 vias, 0.64 s. `existing_changed` 0 and `other_nets_cut` 0 on every row; no added DRC type except `unconnected_items`.
Where the time goes (same file): jetson 327 s = 211 search (77 tiles) + 6.4 laying + 3.3 world builds + 107 "rest" (verify, re-lay); openair 66 s = 15 search + 51 rest; pairs 41 s = 40 rest.
`perf-pf-route3.md` (code `fcae10fb6`, PC, one interleaved run, loaded machine): jetson 8 nets 304.39 -> 217.93 s (6/8); ddr4 100.95 -> 72.03 s (0/9); openair `--nets 60` 85.56 -> 77.62 s (86/92); CM5 4.82 -> 6.37 s (25/25); pairs 52.12 -> 60.59 s (3/4); pic 2.44 -> 2.2 s; ecc83 0.7 -> 0.54 s; multichannel 1.07 -> 0.87 s; StickHub partial 0.68 -> 1.08 s (11/12). Medians of 3 were not run.
`perf-pf-router.md` "Head 2" (`18e6b18bd`, 2026-12-08, PC perf): CM5 25/25, 15 vias, 3.54 s; jetson 6/8, 10 vias, 209 s; openair every net up to 60: 131 of 169 connections, KiCad 10.0.8 DRC added `isolated_copper` 3 (KiCad's own refill leaves the same islands), `unconnected_items` 190 -> 59. These three rows are the release notes' table.

### 3.3 Critic runs (Mac debug unless noted)

- c-router1 (`8064feef5`, `critic/pf-router-round1.md`): `route-bench --router auto --nets 8` debug: ecc83 14/14, pic 22/22, multichannel complete, CM5 20 % complete (8 left); DRC added 0 on each.
- c-router2 (`54355185d`, `critic/pf-router-3.md`), all tracks of up to 60 nets removed, as shipped then (broken verify): StickHub 54 of 124 in 362 s; openair-max 60 of 169 in 1,073 s; multichannel 110 of 127 in 76 s; interf_u 74 of 97 in 1,075 s. With the zone check off (test switch): 119/124 in 20 s, 167/169 in 20 s, 123/127 in 7 s, 91/97 in 36 s. The verify defects behind this were fixed (`3b50c8867`).
- c-router3 (`0cddfe834`, `critic/pf-router-4.md`): RoyalBlue 42 connections 157 s on default threads, 431 s on one thread (debug). Determinism digests equal on 8 boards.
- c-router2 corpus DRC, every 3rd track of 20 nets removed, 10 boards: nothing added except starved thermal +1 on interf_u.
- `docs/progress/perf-pf-router.md`, via-move fix census (Mac debug): CM5 24/25, 18 vias, `IsolatedCopper +1`; jetson 6/8, 6 vias.
- ar lane plan (`tmp-ar/plan.md`, section 4 figures): CM5 15 vias at 381.40 mm (30 mm via price), 17 vias at 355.32 mm (12 mm); designer 16 vias, 399.65 mm; jetson CSI pairs: designer 629.94 mm, single shortcuts 236 mm.
- Cells: jetson search expanded 380 M cells (492 M queue pops) before pf-route3 (`perf-pf-route3.md` profile); one search can be 3.8 M collision pairs (`perf-pf-router.md`).

### 3.4 Release-notes table, as written

| Board | Routed | Time | Notes |
| --- | --- | --- | --- |
| CM5 Minima | 25 of 25 connections | 3.54 s | 12 nets stripped and re-routed |
| Jetson AGX Thor baseboard | 6 of 8 connections | 209 s | 8 nets |
| AirGradient Open Air Max | 131 of 169 connections | not timed | 60 nets, every net up to 60 |

### 3.5 Never measured

- A whole board from an unrouted state (every net, power and ground included, all tracks and vias gone). No bench set does it (`route-bench` `pick_nets` skips nets with zones and nets over 8 pads); the nearest is the critic's "up to 60 nets" run. There is no completion, time, via or length figure for any board in that condition at the current verify code.
- Any time for the Open Air Max form of the release notes' row ("not timed").
- Any run at the current commit `98a8c364c`. Latest bench code is `fcae10fb6` (route3) and the release row `18e6b18bd`; later changes (tuner wiring, identity checks, zone bisection speed cut) had "no bench rerun" (`perf-pf-router.md` last line of "Violations are compared by identity").
- `jetson` full board; DDR4 beyond the 9-net bench (0 of 9); pairs beyond StickHub; boards with blind/buried vias; boards over about 170 connections except openair.
- Memory use at the current head (peak 338 MB on jetson at the old head only).
- Rip-up acceptance count at the current head; determinism across thread counts at the current head (route3: unverified).
- Edge-case boards: no rule files at all, very large (> 200 mm) connections, pours on signal layers without tracks.

---

## 4. Known defects and unsound code

### 4.1 Status of earlier findings at this commit

"fixed" means the fix is visible in the code or the progress file names a test that exists (checked for a sample, marked). "open" means still in the code. IDs are the critic's.

| Source | Finding | Status |
| --- | --- | --- |
| pf-router round1 B1 previewed route stays in kept world | fixed (progress "RouteSession::keep stamp"; test names in file) |
| round1 B2 cancelled drag leaves track unlocked | fixed (progress; `dirty` flag) |
| round1 I1 failed route drops user's route sizes | fixed (progress) |
| round1 I2 pair pass counts N leg unchecked | fixed: `lands` (`E/pcb_route_auto.rs:729`), code read |
| round1 M1 work limit only between variants | partly: wall-clock replaced by pair-count clock; one variant still bounded only by router iteration limits. Open (progress) |
| round1 M3 pair code without a working corpus case | still true: `pairs` is opt-in with 3/4 on StickHub |
| pf-router round 2 B1 rule read by kept world | fixed (`committed` false with custom rule; test `a_rule_that_reads_a_committed_track_holds_for_the_next_route` named in progress) |
| round 2 B2 default run replaces tracks | fixed: code read (`build_world :518`, `untouchable`) + test exists |
| round 2 I1 run ends in another view starts router | fixed: `finished :148` checks `View::Board`; test `a_run_that_ends_while_another_view_shows_starts_no_router_there` exists |
| round 2 I2 graphic in selection refuses run | fixed in the app (`routable_items`); agents still get the error (by design) |
| round 2 I3 hole to hole | fixed: `ViaBan.holes`; test `the_autorouter_drills_no_hole_too_close_to_another` exists |
| round 2 I4 `disallow` ignored | fixed via layer ban; test `a_layer_that_a_rule_closes_to_tracks_gets_none` exists |
| round 2 I5 undo then same run gives other copper | fixed (progress); test `the_same_autoroute_after_an_undo_gives_the_same_copper` exists |
| round 2 Minor: cancel only between connections | **open** (ROUTE-04) |
| round 2 Minor: `mem::forget(send)` leaks a sender for a snapshot scene | **open**: `A/route/autoroute.rs:28` |
| round 2 Minor: `forget()` drops a run with no message | **open**: `:96` |
| round 2 Minor: `board.merge_autorouted` is a listed command titled "Autoroute"; both autoroute commands claim `pcbnew.InteractiveRouter.Autoroute` | **open**: `E/pcb_route_auto_job.rs:65`, `E/pcb_route_auto.rs:146`, `E/pcb_autoroute.rs:39` |
| round 2 Minor: router reads `.kicad_dru` from disk | **open** (ROUTE-14) |
| round 2 Minor: global counters `pns_counters` are production code | open (design; progress says load-bearing) |
| c-router2 B1 deadlock on 1-2 threads | fixed: code read, the two fills run one after the other (`verify.rs:318`, `:326`) |
| c-router2 B2 one cut zone refuses every crossing connection | fixed: bisection `first_prefix`, code read |
| c-router2 B3 cut zone behind higher priority / outside box / cancel | fixed: priority loop, `FILL_REACH`, cancel branch, code read |
| c-router2 B4 skew not held | fixed: identity comparison + `in_skew_rule`, code read |
| c-router2 I1 unfilled zone refuses signals | fixed (`own` copper in base fill), code read |
| c-router2 I2 via count not checked | fixed: `MEASURED` has `ViaCountOutOfRange`, code read |
| c-router2 I3 via in SMD pad | fixed: `ViaBan.pads` for all SMD/connector pads, code read; the laid-via re-check is `E/pcb_route_connect.rs:197` |
| c-router2 I4/I5/I6 rules-file race, merge, net-0 world | fixed per progress; not re-read |
| c-router2 Minor: refusal ends "the start pad is on no signal layer" even when untrue | **open** (ROUTE-10) |
| c-router2 Minor: re-lay passes do not step the progress | **open** (ROUTE-05) |
| c-router2 Minor: `StarvedThermal`, `TrackNotCenteredOnVia` added | **open** (ROUTE-11) |
| c-router2: teardrop zones replaced by the commit | open, unverified at this head |
| c-router3 I1 from-to race | fixed per progress (`is_on_from_to_path` answers from found paths); not re-read |
| c-router3 I2 vias below board minimum | fixed: `keep_vias_at_board_minimum` called in `Worlds::new`/`rebuild` (`E/pcb_route_auto.rs:51,98`) and implicit via-size violations count; test `a_class_drill_under_the_board_minimum_gives_a_via_with_the_minimum_drill` exists |
| c-router3 I3 card follows into next project | fixed: `forget` closes card (`A/route/autoroute.rs:97`) |
| c-router3 M1 via moved onto pad by the router | fixed: `connect.rs:197`; code read |
| c-router3 M2/M3/M4 stale neck, neck after undo, pinch layer | fixed per progress (`follow_board`, `a_neck_beside_a_via_names_the_layer_that_has_no_room`) |
| c-tune B1 routed with no copper | fixed: `lowered`, `close.rs:24` code read |
| c-tune B2 meanders cross own net | fixed: `self_touches`, `tune.rs:271` code read |
| c-tune I1 outside window reported routed | fixed by the post-run `outside_lengths`; the `Err(_) => {}` swallow in `close_lengths :75` remains but is backed by the check |
| c-tune I2 pair violations from tuning | fixed: `PLACEMENT` in tune and `PAIRED` in verify, code read |
| c-tune I3 part of a net meandered to whole length | fixed: `open_edges > 0 -> continue` (`close.rs:58`), code read |
| c-tune I4 skew not tuned | **open** for non-pair groups; pairs path tunes (`match_lengths`) |
| c-tune M1 no cancel in tune | fixed: `tune` takes `job` (`tune.rs:395`) |
| c-tune M2 sizes by rule area unused | **open** (ROUTE-08) |
| c-tune M3 time-domain `min` not seen | open, unverified (progress: "no test") |
| pf-router "Differential pairs: not solved": StickHub U1 leg | **open** (`pairs` stays opt-in) |
| pf-router "Interfaces": `Worlds::clean` rebuilds after every failed attempt that fixed something | **open** (perf; `E/pcb_route_auto.rs:68`) |
| pf-router "Step 4 per-edit world update: open" | **open** (cold build 0.47 s on jetson; dropped on undo, redo, move) |
| pf-route2 Remaining: "A neck marker stays until the card closes also after the user routes that connection by hand" | fixed by `follow_board` (`autoroute_card.rs:75`), per c-router3 M3 |
| pf-route2 Remaining: `spec` not shown in the app before a run | **open**: no app code reads `spec` (`grep` over `crates/app` finds none) |
| route3 "unverified: determinism across 1 and 2 rayon threads at this head; medians of 3" | **open** |
| pf-router: deviation, `DpGateways::build_dp_continuation` missing `(delta.x + delta.y).abs() < EPSILON` branch, pair headings down-right/up-left refused | open, documented, not re-read |

### 4.2 New and still-present findings

### ROUTE-01 Layers with a pour and no tracks are dropped from the search layers
- Severity: S1
- Confidence: likely (whole path read, not run)
- Where: `E/pcb_route_auto.rs:264` `signal_layers` (called `Plan::read :461`), used by `E/pcb_route_connect.rs:66` `field_layers`, `E/pcb_route_auto.rs:315` `hop_variants`
- Trigger: a 2-layer board with a GND pour on B.Cu and no tracks yet (the normal state before first routing), or a 4-layer board with an unrouted pour on an outer layer. Press Autoroute on SMD-to-SMD or THT connections that need a layer change.
- What happens: `signal_layers` keeps a layer only if it already has a track or has no zone. A layer with a pour and zero tracks is never searched, never offered for vias, and cannot be a middle layer for hop variants; it enters only as the single layer of an SMD end, or in the second attempt as a layer both ends share. The same board gives different copper after the first track appears on that layer. Expected: every enabled copper layer is searchable; "plane" status is decided by the area test in `plane_layers`, not by a track count.
- Cause: `.filter(|&(tracks, layer)| tracks > 0 || !board.zones.iter().any(|zone| !zone.is_rule_area && zone.layers.contains(layer)))` (`:270`)
- Fix: in `signal_layers` return all enabled copper layers ordered by (track count, id); keep `plane_layers` (half-board test) as the only plane rule. Size S.
- Check: two-layer test board, GND zone on B.Cu with no track, two F.Cu pads blocked by a wall that only a via to B.Cu passes: today fails "the start pad is on no signal layer"/no path; after, routes with two vias. Also assert the same copper before and after adding one unrelated track on B.Cu.

### ROUTE-02 Open connections that end in a zone are neither routed nor reported
- Severity: S1
- Confidence: likely (code read; the zone-edge case not run)
- Where: `E/pcb_route_auto.rs:242` `connections`; `E/pcb_route_auto.rs:719` output; `A/route/autoroute.rs:153` text "Nothing to route for the selection."
- Trigger: a GND (or any pour) net with filled pour where a pad is not joined to the fill; select the pad or the board and press Autoroute.
- What happens: the ratsnest edge pad-to-zone is filtered out before planning, so it is not in `connections`, not in `failed`, not counted. The user sees "N connections routed" or "Nothing to route for the selection" while the pad remains open (an open connection remains in the DRC). There is no via-to-plane, no stitch, no message.
- Cause: `.filter(|edge| !matches!(edge.source, ItemRef::Zone(_) | ItemRef::Shape(_)) && !matches!(edge.target, ItemRef::Zone(_) | ItemRef::Shape(_)))`
- Fix: S for honesty: list each such edge in `failed` with reason "connects to a zone: add a via or track to the pour" and count it in `connections`. M for the feature: a via-to-zone connection (nearest free via site inside the zone's filled region on a layer both can reach). 
- Check: board with a filled GND pour and one GND pad outside the fill: before, `connections 0, failed []`; after, `failed` has one entry naming the zone.

### ROUTE-03 Autoroute does nothing, without a message, when nothing routable is selected
- Severity: S2
- Confidence: confirmed (whole path read)
- Where: `A/route/autoroute.rs:59` `start`; enable test `crates/app/src/shell/palette/enable.rs:79`
- Trigger: select only a drawing, text, zone or label and press Shift+F or choose Autoroute (the palette entry is enabled for any non-empty selection); or press it while an autoroute is already running or another tool is active.
- What happens: nothing visible. `routable_items` returns an empty list and `start` returns without a toast. A second press during a run is also swallowed. Expected: a toast naming what to select ("Select pads, footprints, tracks or vias").
- Cause: `let Some(items) = ... .filter(|items| !items.is_empty()) else { return };` (`:63`), `if !matches!(s.ui.view, ...Board) || s.tools.autoroute_run.is_some() { return; }` (`:60`), `if s.tools.active.is_some() { return; }` (`:34`)
- Fix: toast in each early return; make `enable.rs` test `routable_items` instead of non-empty. Size S.
- Check: app test: select a drawing only, call `autoroute_selected`, assert a toast is shown.

### ROUTE-04 Cancel can take as long as one whole connection, or the whole verify
- Severity: S2
- Confidence: confirmed (code read)
- Where: `E/pcb_route_field.rs:486` `search` / `:505` `search_at` (no `Job`); `E/pcb_route_connect.rs:127` `route_on` (pinch/strict loop); `E/pcb_route_verify.rs:333` `breaches`; checks exist only at `E/pcb_route_auto.rs:566,588,629,672`, `close.rs:37`, `tune.rs`
- Trigger: press Esc / Stop while a hard connection is searching (a failing jetson connection spends tens of seconds: 4 pinch rounds, strict search, a 30 M cell second effort, variants, rip-up, shove retry), or while the verify DRC and zone fills run.
- What happens: `Job::cancel` sets a flag that nothing reads until the current connection returns; the card still says "Stop (Esc)" and nothing moves. Expected: stop within about a second, with the routes laid so far kept or dropped as the card says.
- Cause: `fn search(tool, request, strict, closed, store)` has no cancel parameter; the expansion loop `while let Some(Entry { .. }) = open.pop()` never tests one.
- Fix: pass `&Job` into `field::search`, `route_on`, `try_connection`, `reroute_around`, `breaches`; test every 4,096 expansions and between bisection steps; return `Blocked` with a `cancelled` flag. Size M.
- Check: a bench board with a known 20 s failing connection (jetson `/CSI/CAM0.CSI2_D1-`): cancel after 1 s; measure return latency before (tens of seconds) and after (under 1 s).

### ROUTE-05 The progress bar sits at "N of N connections" while the checks run
- Severity: S2
- Confidence: confirmed (code read)
- Where: `E/pcb_route_auto.rs:688` (re-lay passes `lay(.., None, ..)`); `:665` `breaches`; `A/autoroute_card.rs:212` `progress_view`
- Trigger: any run that reaches the verify loop with zone fills or a re-lay (openair: 51 of 66 s are "rest", jetson 107 of 327 s, record).
- What happens: the card reads "Autoroute: 8 of 8 connections" with a full bar and a Stop button for the length of the DRC, zone refills, bisection and re-lays. It looks hung. Expected: a phase ("Checking the result", "Laying again: n of m").
- Cause: `job.step()` only in the first pass (`:537-541`); `progress` is `None` in the re-lay call; `breaches` does not touch `job`.
- Fix: add a phase string to `Job` (`begin`, `phase(&str)`), set it before `breaches`/re-lay/`close_lengths`; show it in `progress_view`. Size S-M.
- Check: scene snapshot of the card during the verify phase shows the phase text; engine test: `job.phase()` changes in order.

### ROUTE-06 Agent and CLI autorouting has no cancel, progress or time limit
- Severity: S2
- Confidence: confirmed (code read)
- Where: `E/pcb_route_auto.rs:486` `autoroute`; tool text `crates/ax/src/do_tool.rs:22`; `E/pcb_route_auto.rs:114` `AUTOROUTE` description
- Trigger: `board.autoroute {}` on a board like jetson (209 s for 8 connections, record) or openair.
- What happens: the engine worker is blocked for minutes with no progress and no way to stop it; an MCP client with a timeout gets an error while the work continues or is dropped with nothing kept. The command text does not warn about run time. Expected: a `max_seconds` argument and a returned `cancelled`/`partial` result, plus a note in the tool description.
- Cause: `let (routed, tool) = route(&plan, &base, &inputs, tool, &Job::default())?;`
- Fix: add `max_seconds` (checked with the ROUTE-04 cancel points; deterministic runs stay deterministic when 0); document duration in the description. Size M.
- Check: command test: `max_seconds: 1` on a slow board returns within 2 s with `cancelled: true` and a valid partial result.

### ROUTE-07 Any edit while the router runs discards the whole result
- Severity: S2
- Confidence: likely (code read; the user flow not run)
- Where: `E/pcb_route_auto_job.rs:48` `hand_over_autorouted`; `A/route/autoroute.rs:103` `take` (toast at `:120`)
- Trigger: start Autoroute on a board that takes 1-4 minutes and nudge any item, change a layer visibility that touches a document revision, accept an autosave-affecting edit, or start another tool (the result waits at `take :104` while a tool is active, then is stale).
- What happens: after minutes of routing, "The board changed while it routed, so the routes were not kept. Run it again." Nothing warns before; the board is editable during the run. Expected: lock board edits during a run, or merge routes that do not touch the edited items.
- Cause: `let current = done.of == self.stamp();` compares the engine revision, which advances on any edit.
- Fix: S: disable edit tools and show "Routing, editing is paused" while `autoroute_run` is set; M: replay the result against the new board when only unrelated items changed. 
- Check: app test: start a run on a scene board, apply any edit, assert today's toast; after the fix the edit is refused with an explanation.

### ROUTE-08 Track width, via size and clearance-by-area rules are not applied (dead specification code)
- Severity: S1
- Confidence: confirmed (callers searched)
- Where: `E/pcb_route_spec.rs:484` `sizes`, `:513` `allows_track`, `:535` `allows_via` (no caller outside tests); width read once at `E/pcb_route_connect.rs:134`
- Trigger: a rule that sets width/via size inside an area (the corpus board vme-wren `underFPGA`; fine-pitch parts) and a connection through it.
- What happens: the search uses one width and via for the whole connection, taken at the start pad; where the rule needs narrower copper the search or the lay fails ("too narrow for a via of 600 um"). record: vme-wren DQ0-DQ2 stripped 0 of 3 routed in 98 s (c-tune M2); ddr4 bench set 0 of 9 at every recorded head, 56-100 s (`perf-pf-router.md`, `perf-pf-route3.md`). Two hundred lines of reader code and 370 lines of tests exist that nothing uses; the release notes call it "not covered" but the table omits the 0 of 9 result.
- Cause: `Request` carries `width`, `diameter`, `drill` as single values (`E/pcb_route_field.rs:51-53`); `Spec::sizes` is never asked.
- Fix: per-tile widths in `field::Field::tile` from `Spec::sizes` (plan step 3 of `tmp-ar/plan2.md`) and lay each stretch with the width of its area. Size L.
- Check: `--set ddr4` 9 of 9 connected, no clearance marker added, same results elsewhere (`result_hash` equal on the other eight boards).

### ROUTE-09 The app exposes 2 of 12 arguments; differential pairs are routed as independent nets
- Severity: S2
- Confidence: confirmed (code read)
- Where: `A/route/autoroute.rs:51` `arguments`; `E/pcb_route_auto.rs:137` `pairs`
- Trigger: select both nets of a USB or CSI pair and press Autoroute.
- What happens: `pairs` is never sent, so each net is routed alone (ordered first by `Spec::rank`), uncoupled, with no skew matching unless a rule exists. Net, class, pairs, whole-board, via cost, vias off are unreachable from the UI. The only way to get coupled routing is an agent call with `pairs:true`, which the record calls unsolved on StickHub's U1 leg and slow (41-92 s).
- Cause: `let mut args = json!({ "items": ... }); if shove { args["shove"] = ... }`
- Fix: S: when a selected net has a partner net, say so in the card ("USB D+/D- routed as two single nets; use the pair router"). M: an "As pairs" tick that sends `pairs:true`, after the pair pass is robust.
- Check: app test: selection of a pair triggers the note; with the tick, the engine args contain `pairs: true`.

### ROUTE-10 A failure reason can name the wrong cause
- Severity: S3
- Confidence: confirmed (code read)
- Where: `E/pcb_route_connect.rs:108` `field_route` (returns `first` when `second` also fails), `:128`
- Trigger: any connection where the first (non-plane) layer set is empty or too small (ROUTE-01) and the second attempt also fails.
- What happens: the user reads "the start pad is on no signal layer" although the pad has copper layers and the real failure (neck, no path) is in the second attempt, whose reason is discarded.
- Cause: `stats.neck = neck; first` (`:123-124`) returns the first attempt's error unconditionally.
- Fix: return the second attempt's error when the first failed for "no signal layer". Size S.
- Check: unit test with an empty quiet layer set: the reason contains the second attempt's text.

### ROUTE-11 "DRC-clean" is only as wide as the code lists in the verify step
- Severity: S2
- Confidence: confirmed (code read; effects are record)
- Where: `E/pcb_route_verify.rs:30-45` (`PAIRED`, `PLACEMENT`, `SIZES`, `VIA_SIZES`, `MEASURED`)
- Trigger: any run on a board with pours and thermals.
- What happens: starved thermal, isolated copper, copper sliver, track angle, via-in-zone annular, silk and courtyard codes are never run against the new copper. record: openair +3 `isolated_copper` (release notes); starved thermal +1 (interf_u) and +2 (multichannel, 60 nets) and track-not-centered-on-via +2 (kit-dev) at c-router2 `2b916063c`. The command text lists exactly what it checks, so it is honest, but the release summary "found no new violation" reads as a guarantee.
- Cause: the code lists above; zones are hidden for the placement DRC (`violations :76-78`) and only soldermask bridge is run after the fill (`:371`).
- Fix: run the full DRC (all non-severity-ignore codes) once at the end on a refilled board and report each new violation of a code not in the lists as a warning in `output.warnings` (not a refusal). Size M.
- Check: board with a thermal-relief pad; route a net beside it; before: no warning, `starved_thermal` in KiCad's DRC; after: listed in `warnings`.

### ROUTE-12 Release notes misdescribe skew tuning and omit the scope of the table
- Severity: S3
- Confidence: confirmed (code read)
- Where: `docs/release/0.2.0-router.md` ("Skew rules are checked, not tuned", "A pair routed with the experimental pair option is checked but not tuned", "Not covered: Skew matching", the footnote), code `E/pcb_route_couple.rs:314` `match_lengths`
- What happens: see section 5 rows 13, 15, 16, 7: with `pairs: true` the shorter net of a pair is meandered to the skew limit; the measured scope (12 nets of CM5, 8 of Jetson) is only in an HTML comment that does not render.
- Fix: correct the text. Size S.
- Check: review.

### ROUTE-13 Connections that need a detour of more than 12 mm outside their bounding box cannot be found
- Severity: S2
- Confidence: likely (code read, not run)
- Where: `E/pcb_route_field.rs:33` `REACH`, `:517-518`, message `:628`
- Trigger: a connection that must go around a large keepout, a board slot, a connector or a cutout that extends more than 12 mm beyond the box spanned by the two pads.
- What happens: "no path within 12 mm of the connection" even though a way exists; the older fixed variants may still try, but they only try straight/via variants.
- Cause: `const REACH: i32 = 12_000_000;` window `0.min(goal.0) - reach .. 0.max(goal.0) + reach`.
- Fix: on that failure, widen the window (24, 48 mm) once before reporting, within the budget. Size S.
- Check: pads 20 mm apart with a 60 mm wall between them: fails today with the message, routes after.

### ROUTE-14 Unsaved custom rules are ignored by the router and the checks
- Severity: S3
- Confidence: suspected (path read to the router inputs, the rules editor's save timing not traced)
- Where: `E/pcb_route.rs:156` `RouterInputs::of` (`design.file(Board).with_extension("kicad_dru")` stat), `E/pcb_route_spec.rs:394`
- Trigger: edit rules in the app (`drc_rules.set`) without saving the file, then autoroute.
- What happens: clearances, widths and length windows come from the file on disk; the DRC the user sees may differ. Expected: the same rules the DRC panel uses.
- Fix: pass the in-memory rules text to `RouterTool::new` and `DrcEngine::new`. Size M.
- Check: set a rule that bans F.Cu tracks without saving; the autoroute must keep off F.Cu.

### ROUTE-15 A result that arrives while the user holds another tool waits indefinitely with a "done" card on screen
- Severity: S3
- Confidence: confirmed (code read)
- Where: `A/route/autoroute.rs:103` `take` (returns false while `s.tools.active.is_some()` or the select tool is not at rest)
- Trigger: start Autoroute, then pick the Route tool or draw; the worker finishes.
- What happens: `autoroute_run` stays `Some` so the card keeps showing "N of N" and the result is not merged until every tool is idle; then ROUTE-07 can discard it.
- Fix: show "Routing finished: press Esc to apply" or merge when idle; combine with ROUTE-07. Size S.
- Check: scene test with a tool active across completion.

---

## 5. Release notes against the code

`docs/release/0.2.0-router.md`, claim by claim. T = true, P = partly, F = false.

| # | Claim | T/P/F | Evidence |
| --- | --- | --- | --- |
| 1 | "Kelvin routes the open connections of the board, of the nets you name, or of the items you select." | P | Engine: yes (`Plan::read`). App: selection only (menu enabled on selection, `enable.rs:79`); the app never sends `nets`; whole board needs Select All. Connections that end in a zone are dropped (ROUTE-02). |
| 2 | "It runs beside the window, with progress and cancel" | P | App: yes (`kelvin-autoroute` thread, `progress_view`, Esc/close). Cancel is slow (ROUTE-04), progress stalls (ROUTE-05). Agent/CLI: no progress or cancel (ROUTE-06). |
| 3 | "the result is one undo step" | T | One `merge_autorouted` commit; zone refill appended; app test `the_connections_that_a_run_autoroutes_without_a_failure_are_one_undo_step`. |
| 4 | "Tracks and vias that were already there stay as they are, unless you allow the router to move them." | T | `build_world :518` locks all, `Worlds::keep` refuses changes; tests `a_default_autoroute_keeps_every_stub_the_same_item`, `a_default_autoroute_of_cm5_moves_no_track_or_via_that_was_there`; critic found 0 changes on 10 boards. Caveat: regenerated teardrop zones (c-router2). |
| 5 | "Each connection that it could not finish is listed with the reason." | P | True for planned connections; zone-ended ones are neither planned nor listed (ROUTE-02). |
| 6 | "The result is checked before it is kept: ... clearance, size, length, skew, via count or differential pair rule, or cut a copper zone off from its net, is tried another way or reported as failed." | T within the code lists | `verify.rs:333`; tests `a_track_that_would_cut_a_zone_in_two_is_refused`, `a_skew_violation_that_moves_to_the_partner_refuses_the_routed_net`. Other DRC codes are not checked (ROUTE-11). |
| 7 | Table: CM5 25 of 25, 3.54 s; Jetson 6 of 8, 209 s; Open Air Max 131 of 169, not timed. | P | Numbers equal the `18e6b18bd` record. But "CM5 Minima 25 of 25 connections" is 12 re-routed nets, "Jetson 6 of 8" is 8 re-routed nets; the scope sits in an HTML comment (invisible when rendered). The times are an optimised build on the Windows PC. Not re-run since the tuner and check fixes ("The tuner and check fixes came after"). The omitted rows: ddr4 0 of 9, StickHub pairs 3 of 4. |
| 8 | "KiCad 10's design rule check found no new violation on the CM5 and Jetson results. On the Open Air Max result it reports 3 more isolated copper warnings" | T for the record | `perf-pf-router.md` Head 2 and bench head: matches; not re-run at this commit. |
| 9 | "Nets with length rules are routed first." | P | `Spec::rank :333`: diff-pair nets without rules (class 1) come before single nets with a length rule (class 2), and that holds even when `pairs` is false. |
| 10 | "Once a net is completely connected and still too short, Kelvin adds KiCad's length tuning patterns to the tracks that it has just laid. Tracks that were already on the board are not changed." | T | `close_lengths :44-58` (only whole nets), `tune :395` (`Add` only), `Attempt::place` fails when a pattern would change a track that was there. |
| 11 | "A pattern is rejected if it breaks a clearance or differential pair rule, or touches other copper of its own net." | T | `tune.rs` `clean`: `open_edges`, `self_touches`, `Sheet::violations` with `PLACEMENT` including the two diff-pair codes. |
| 12 | "Every routed net is then measured by the design rule check. ... A net that is only partly routed is checked against the maximum length alone." | T | `verify.rs:outside_lengths :173` (`!open || " max length "`). |
| 13 | "Skew rules are checked, not tuned: ... every net of that rule that was just routed is listed as failed." | P | True for single nets (`added :191`, `in_skew_rule`). With `pairs: true` the shorter net is tuned (`match_lengths`). |
| 14 | "Rules given as a delay are checked but not tuned." | T/unverified | `windows :166` skips time-domain; the DRC measurement judges them. c-tune M3: min breach by delay "no test". |
| 15 | "A pair routed with the experimental pair option is checked but not tuned." | F for skew, T for length | Skew: tuned by `match_lengths` and reported (`skew_unmet` when it cannot). Length windows: pair entries are skipped by `close_lengths :42` and only measured. |
| 16 | Not covered: "Skew matching. Kelvin does not lengthen nets to match each other." | P | False for pair skew with `pairs: true`; true for groups and buses. |
| 17 | Not covered: "Sizes by rule area ... Connections there can fail." | T | ROUTE-08. |
| 18 | Not covered: "A net crossing itself ... D19-1, D20-1, D21-1 of the StickHub demo." | T | `perf-pf-router.md` "Tuner critic": StickHub D19-1, D20-1, D21-1 "cross their own copper before any tuning" (two router branches of one net, no DRC rule broken); no test pins a fix. |
| Omitted | No mention of: no zone/plane connection; no whole-board measurement; the app cannot start pairs; cancel latency; the route needs a selection in the app; no blind/buried/micro vias, arcs, teardrops, fanout; ddr4 0 of 9. | | sections 2-4 |

---

## 6. The user's and the agent's experience

### In the app

Before:
- There is no menu item or button text beyond the KiCad action name `pcbnew.InteractiveRouter.Autoroute` in the Route menu and the key Shift+F (`keymap.rs:859`); it is enabled when the selection is non-empty and the view is the board (`enable.rs:78-79`). Nothing explains what will be routed, with which rules, or how long it takes. No whole-board, net, class or area entry. No setting for via cost, pairs, vias on/off, layers allowed, or time limit. The Spec the router reads (`output.spec`: order, windows, partners) is never shown.
- Select All is the only way to route the whole board; a selection of only unroutable items does nothing and says nothing (ROUTE-03).

During:
- A card pinned at the top: "Autoroute: reading the board" until the plan is read, then "Autoroute: done of total connections", a progress bar, and a Stop button (Esc). The board stays editable; any edit discards the result later (ROUTE-07). No elapsed time, no estimate, no phase, no count of vias. The bar stays full during the check and re-lay phases (ROUTE-05). Stop takes effect only between connections (ROUTE-04). Frames stay under 16 ms during a run (record, `perf-pf-route2.md`: a frame-time test passed on the PC; the app test present in this tree is `esc_stops_while_an_autoroute_routes_beside_them`, `A/route/autoroute.rs:269`).
- The routes are not drawn until the run ends: no live display, no preview.

After:
- Success: a toast "N connections routed." or "Nothing to route for the selection." The board shows the new tracks and vias as one undo step; dirty pours are refilled when the "fills" setting is on.
- Failures: a card "Autoroute: N routed, M failed" with a scrollable list (max 8 rows): net name and a short reason such as "no room on F.Cu by GND (48 um)"; clicking a row flies the canvas to the neck (or the start) and starts the interactive Route tool at that connection; "May move existing tracks" tick and "Route again". Neck markers (ring and "48 um too narrow") are drawn on the board. The card follows undo (closes when history goes below its run) and updates when the user finishes a connection by hand.
- After a run with failures the app starts the interactive Route tool at the first failed connection and clears the user's selection (`hand_over`, `:170`). A cancelled run shows "Stopped: N connections routed" and keeps the partial result.

Missing for the user:
- No vias/length/time summary, no list of what was changed beyond the undo step, no per-net report, no "what did you understand" (`spec`) display, no warnings (isolated copper, starved thermal, skew unmet), no indication that a net is unfinished because a zone edge was dropped (ROUTE-02), no pair option, no net/class/area selection, no preview/accept step, no rerun with different cost.

### For an agent

- Tool text: `board.autoroute {nets:["GND"]}` or `{nets:["D+","D-"], pairs:true}` (`do_tool.rs:22`). The command's own description (`E/pcb_route_auto.rs:114`) is a long paragraph covering what is checked; it lists the arguments with defaults, includes `explain` and `timing` for diagnosis, and states the result is deterministic.
- One synchronous call; no progress, no cancel, no time budget (ROUTE-06). The output is rich: `routed`, `connections`, `vias`, `failed[]` with `net`, `at`, `to`, `reason` and `neck{at, layer, short_nm, proven, blocker_net, gap_nm, needed_nm}`, `passes`, `field` statistics, `floor`, `spec`, `pairs[]` rows with lengths, skew, coupled share.
- Attached to the app, a run that changes the design becomes a proposal the user accepts or rejects; `preview_batch` can show the diff, at the cost of one full run.
- Zones: the agent path refills every filled zone of the board after a run that routed something (a long operation on large boards); the app path refills only dirty zones.
- No cancel from the MCP side means a cancelled client call may leave the worker busy; no way to ask for "route only what is cheap".

---

## Counts by severity (section 4.2)

| Severity | Count | IDs |
| --- | ---: | --- |
| S0 | 0 | |
| S1 | 3 | ROUTE-01, ROUTE-02, ROUTE-08 |
| S2 | 8 | ROUTE-03, 04, 05, 06, 07, 09, 11, 13 |
| S3 | 4 | ROUTE-10, 12, 14, 15 |
| Total | 15 | |

## The ten findings to fix first

1. ROUTE-02 zone-ended connections silently dropped (honesty first, feature after).
2. ROUTE-01 poured layers without tracks excluded from the search.
3. ROUTE-04 cancel inside the search and the verify.
4. ROUTE-05 progress phases during verify/re-lay.
5. ROUTE-06 time budget and cancel for agent/CLI calls.
6. ROUTE-07 edits during a run (lock or merge).
7. ROUTE-08 per-area widths/via sizes (the 0 of 9 DDR4 result).
8. ROUTE-03 silent no-op on an unroutable selection.
9. ROUTE-11 report the DRC codes the check does not cover.
10. ROUTE-13 wider search window for long detours.

## Not covered

Files and flows of the task not read in full, or only skimmed:

- `E/route_steps.rs` (834 lines) and `E/route_loans.rs` beyond its first 56 lines: the interactive routing session and kept-world mechanics; read only through the progress files and critic reports.
- `E/pcb_route_field/` helpers (`grid.rs`, `levels.rs`, `open.rs`, `stamp.rs`, `store.rs`, `tests.rs`) and `E/pcb_route_spec/tests.rs`, `E/pcb_route_tune/tests.rs`: not read; behaviour taken from `pcb_route_field.rs` and the progress files.
- `E/pcb_route_why.rs`, `E/pcb_route_pair.rs` (manual `board.route`, `board.route_diff_pair`), `E/pcb_route_explain.rs` past its first 60 lines, `E/pcb_unroute.rs` past its header, `E/pcb_repair.rs` (not a router part): read headers only.
- `E/pcb_route_pairs.rs` fully read; `E/pcb_route_couple.rs` fully read; `Duet`/`route_group` not traced against the StickHub board.
- `A/route/loan.rs` (326 lines): not read (interactive route session loan); `A/route/scenes.rs` only the autoroute scene.
- `xtask/src/route_bench.rs`: read the set definitions, `pick_nets`, and `run_board`; not the counting allocator, DRC comparison or the steps bench.
- `crates/engine/src/router/` (the PNS port) beyond `router_tool.rs:314` and `router_tool/field.rs`: the exact port is outside this audit.
- Tests (`route_*tests.rs`, `pcb_autoroute_tests.rs`): only checked for existence of the named tests; none run.
- `docs/release/0.2.0-router.md` and the history files were read in full except `perf-pf-router.md` lines 1-466 (read) and the first ~300 lines of the neon brief (not part of this task).
- Not checked at all: behaviour on macOS specifically (the router has no platform code); the CLI's MCP `edit` tool path beyond `session.rs:349`; whether the app's rules editor saves before a run (ROUTE-14).
