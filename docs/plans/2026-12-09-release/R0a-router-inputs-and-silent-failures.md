# R0a The router sees every layer, pad and zone connection, or says what it skipped

| | |
| --- | --- |
| Track | Autorouter, the defects that do not wait |
| Executor | **Sonnet 5.5**: a Sonnet builder lane of group R-1 (staffing ruling of 2026-12-09: this is one of the packages that stay with Sonnet). Sonnet 5.5: it edits the shared planning and lay path of the router (`pcb_route_auto.rs`, `pcb_route_connect.rs`) and needs geometry judgement for the pad exit width. |
| Reviewer | the orchestrator. Before the ruling: Sonnet 5.5 (a fresh agent, not the executor); the orchestrator reads the proof |
| Size | M, about 750 changed lines (engine 480, app 60, tests 210) |
| Depends on | T1a (only step 8 touches the app files that T1a owns; steps 1 to 7 and 9 are engine only and can start at once) |
| Blocks | R0b, R0e, R0c |
| Owns | `crates/engine/src/core/pcb_route_auto.rs` (`signal_layers`, `connections`, `Plan`), `pcb_route_connect.rs` (`field_layers`, `field_route`, `route_on`), `pcb_route_field.rs` (`search` only), a new `pcb_route_check.rs`, `pcb_route_plan.rs` (new), new test file `route_inputs_tests.rs` |
| Shares | `pcb_route_auto.rs`, `pcb_route_connect.rs`, `pcb_route_field.rs` with R0b (R0b starts after this lands). `crates/app/src/shell/tools/route/autoroute.rs` and `crates/app/src/shell/palette/enable.rs` with T1a (T1a first), R0e and R0c (after this). |

## Outcome

- On a board with a pour on one layer and no tracks (the normal state before the first routing), the router searches that layer and places vias to it. A whole-board run of `pic_programmer` from nothing uses both copper layers and places vias; today it places none.
- A bottom-side SMD pad whose neighbour leaves no room for the net class width (JP1.2 of `pic_programmer`) is reached with the widest track that fits, never below the board minimum, and the result says the track is narrower than its class.
- A connection that ends in a copper zone is listed under `skipped` with the net, both ends and the reason. It is no longer dropped without a word.
- A run reads its own result back: a connection counts as routed only when the final board joins its two ends, and a track end that touches nothing of its net is removed or reported. The 0.18 mm VCC stub of the `pic_programmer` run cannot stay unreported.
- A connection that needs a detour of more than 12 mm outside the box of its two ends is found, or the reason says how far the search looked.
- The app says why nothing happened when the selection holds nothing routable or a run or tool is active.
- `board.autoroute {plan_only: true}` returns what the router understood (connections by net, layers searched or excluded with the reason, pairs, skipped) without searching.

## Findings covered

| Id | Sev | One line | Current anchor (live tree, branch `v02`) |
| --- | --- | --- | --- |
| ROUTE-01 | S1 | A layer with a pour and no tracks is not a search layer | `core/pcb_route_auto.rs:264` `signal_layers`, filter at `:270`; used by `Plan::read :461`, `pcb_route_connect.rs:66` `field_layers`, `pcb_route_auto.rs:315` `hop_variants` |
| ROUTE-02 | S1 | Open connections that end in a zone are neither routed nor reported | `core/pcb_route_auto.rs:242` `connections`, filter at `:245` |
| ROUTE-03 | S2 | Autoroute does nothing and says nothing for an unroutable selection, a running run, or an active tool | `app/src/shell/tools/route/autoroute.rs:33` `autoroute_selected` (`:34`), `:59` `start` (`:60`, `:63`); `app/src/shell/palette/enable.rs:79` |
| ROUTE-08 | S1 | Width and via size by rule are read once at the start pad; `Spec::sizes` has no caller | `core/pcb_route_connect.rs:127` `route_on` (`:134`); `core/pcb_route_spec.rs:484` `sizes`, `:513`, `:535` (callers: tests only, re-checked by grep). This package fixes the ends of a connection only; width along the path is out of scope (see Out of scope). |
| ROUTE-13 | S2 | A detour of more than 12 mm beyond the box of the two ends cannot be found | `core/pcb_route_field.rs:33` `REACH`, used in `search_at :505` (`let reach = REACH / pitch`), message at `:628` |
| ROUTE-16 | S1 (new) | A pad whose neighbour leaves less room than the class width needs cannot start a route, and the router has no narrower fallback (JP1.2) | `core/pcb_route_field.rs:548` ("the start point has no room"), floor at `:508`; width read at `core/pcb_route_connect.rs:134` |
| ROUTE-17 | S1 (new) | A run can end with a dangling 0.18 mm stub and no check reads connectivity back | `core/pcb_route_auto.rs:652` `route` (no connectivity read after `lay`); `core/pcb_route_verify.rs:30-45` (code lists have no `DanglingTrack`, `UnconnectedItems`) |

ROUTE-16 and ROUTE-17 are written in full below under "How the code works today" and in step 5 and step 6, because they are new. Their evidence is the run in `~/kelvin-build/audit/ax-runs/j2/` (transcript calls 1, 2, 5, 6, 15 to 17).

Not verified by me (no build, no run was allowed): that the pad geometry of JP1 gives exactly the shortfall computed in ROUTE-16; that ROUTE-01 alone explains the zero vias of the run; the origin of the stub (ROUTE-17 names candidates and the experiment that picks one). The executor verifies each by the reproduction under "Proof" before changing code.

## How the code works today

**Entry and plan.** `autoroute` (`pcb_route_auto.rs:474`) and the app's `AutorouteInput::run` (`pcb_route_auto_job.rs:58`) both call `Plan::read` (`:446`) then `route` (`:652`).

`Plan::read` takes the ratsnest from `ConnectivityData::build(&mut board.clone()).unconnected_edges()` and passes it to `connections` (`:242`):

```rust
.filter(|edge| !matches!(edge.source, ItemRef::Zone(_) | ItemRef::Shape(_)) && !matches!(edge.target, ItemRef::Zone(_) | ItemRef::Shape(_)))
```

An edge with a zone or shape end disappears here. It is not in `Plan.connections`, so not in `failed`, not in `connections`, not in `routed`.

Layers per connection: `Layers { source, target, middle, planes, vias, bias }` (`:173`). `source` and `target` are `layers_of(board, item)` (`:259`): the copper layers of the item's padstack layer set (`Board::item_layer_set`, `pcb/board_connected_item.rs:118`). A bottom-side SMD pad has `[B.Cu]`. `middle` is `signal_layers(board)` (`:264`):

```rust
.filter(|&(tracks, layer)| tracks > 0 || !board.zones.iter().any(|zone| !zone.is_rule_area && zone.layers.contains(layer)))
```

A layer is kept only if it already carries a track or has no zone. `planes` is `plane_layers` (`:276`): layers whose pour covers half the board, and only when at least two other signal layers exist (`signal.len() - planes.len() < 2` returns an empty list). On a two-layer board `planes` is therefore always empty.

`field_layers` (`pcb_route_connect.rs:66`) returns `middle` plus the single layer of an end that has only one. So a pad on a layer that `signal_layers` dropped is the only way that layer enters the search.

**Field search and its start gate.** `field_route` (`:108`) calls `route_on` (`:127`). `route_on` starts the PNS router at the source pad, reads `(width, diameter, drill) = tool.route_sizes()` once (`:134`), aborts, and builds a `field::Request` with that one width. `field::search` (`pcb_route_field.rs:486`) runs `search_at` (`:505`). In `search_at`:

```rust
let floor = if strict { margin } else { -(f64::from(pitch) * std::f64::consts::FRAC_1_SQRT_2) as i32 };   // :508, about -35 um
...
for &layer in &request.source {
    ...
    if cell.slack < floor { continue; }   // the start cell must have slack >= floor
    ...
}
if !started {
    return Err(Blocked { reason: "the start point has no room for a track of this width on its layers".to_string(), neck: None, ... });  // :548
}
```

`slack` of a cell is the distance to the nearest obstacle minus (clearance + width/2). A start cell more than about 35 um short fails at once, with no neck record. The goal cell is held to the same floor through the neighbour test (`next.slack < floor`), so a target pad with too little room ends in `widest(...)` and a neck report ("N um too narrow for a 500 um track at ... on B.Cu").

**JP1.2 (ROUTE-16), worked from the files.** `pic_programmer` has `net class Default: track 0.5 mm, clearance 0.25 mm`, `min_track_width 0.25 mm` (`pic_programmer.kicad_pro`). `JP1` is `SolderJumper-2_P1.3mm_Open_TrianglePad1.0x1.5mm` on `B.Cu` at (148.082, 97.79) with `(clearance 0.25)`. Its pads are custom polygons:

- pad 1 (VCC), anchor at x = 147.357, polygon with a point at x = 148.357;
- pad 2 (`/pic_sockets/VCC_PIC`), anchor at x = 148.807, polygon with a notch whose inner point is at x = 148.657.

The router's start and end point of a connection is the pad anchor (`Connection.from`/`to`, from `UnconnectedEdge.source_pos`). From the anchor of pad 2 to the point of pad 1 is 148.807 - 148.357 = 0.45 mm. A 0.5 mm track centred on the anchor leaves 0.45 - 0.25 = 0.20 mm to pad 1 and needs 0.25 mm: 50 um short. The start cell has slack -50 um, below the floor of -35 um, so `search_at` returns "the start point has no room for a track of this width". That is what the run's `board.route` calls showed when the agent tried by hand (transcript calls 5 and 6): "the route on top_layer stops at [148.807, 97.79] mm, blocked by pad JP1.1 (net VCC)". The same message on B.Cu (call 6) proves the layer was never the problem. The agent's own fix was a 0.3 mm stub (final summary: "0.5 mm broke clearance to JP1.1"). That fits the numbers: a 0.3 mm track has its edge 0.15 mm from the anchor and leaves 0.45 - 0.15 = 0.30 mm to pad 1, above the 0.25 mm needed. The widest track that fits is 0.40 mm (0.45 - 0.20 = 0.25 mm, zero slack).

So `AXT-08` is partly wrong as written: "approached on the top layer and never reached" came from the agent's manual `board.route`, whose default layer is the top layer. The autorouter's three failed JP1.2 connections (R21.2, Q3.1, a VCC_PIC track end) failed because no width of 0.5 mm fits at the pad, on any layer.

The audit's route-bench has no `JP1`-like case; the corpus board that shows it is `pic_programmer` with every track stripped.

**ROUTE-01 in the same run.** `pic_programmer` has one zone (GND, B.Cu). With every track stripped, B.Cu has zero tracks and a zone, so `signal_layers` returns `[F.Cu]`. Every connection between through-hole pads is searched on F.Cu only, and `field_layers` adds B.Cu only for a connection with a pad that exists on B.Cu alone (JP1). Consequence in the recorded run: `board.autoroute {}` added `segment: 284` and no via (transcript call 1), the final board has 203 `F.Cu` segments against 76 `B.Cu` (the B.Cu ones are mostly the agent's hand work), and the picture shows long single-layer detours. The second run (call 2, a list of nets) found a way with 2 vias because by then B.Cu carried a track and passed the filter: the same board gave other copper after one track appeared on that layer.

**ROUTE-17, what is known.** After run 1 the DRC listed 6 open connections (transcript call 1):

- 3 at JP1.2 (ROUTE-16);
- `U2.3` to `R8.1` and `J1.8` to `U2.11`: single-layer routes blocked by earlier copper (ROUTE-01);
- one VCC connection: `Track [VCC] on top_layer, length 0.1796 mm` from (115.443, 111.887) to (115.57, 111.76), 0.8 mm wide, against a VCC track elsewhere. (115.57, 111.76) is the centre of a pad of U2: U2 is rotated 90 degrees at (115.57, 119.38), pins 3 and 11 sit at (120.65, 119.38) and (123.19, 111.76), so by the 2.54 mm pitch this is pin 14 of a 14-pin part (I did not open the pad table; the net at that point is VCC in the DRC text).

A stub 0.18 mm long, 45 degrees, from a pad centre, joined to nothing else, is not what a failed attempt leaves: a failed attempt is discarded (`Worlds::clean` calls `RouterTool::discard_commits`, `router_tool.rs:213`, or rebuilds the world). It is also not what a finished route leaves. Run 2 (call 2, nets VCC, VCC_PIC, R8, DATA-IN) reduced the open count from 6 to 5 with "added segment 5, via 2": the VCC stub's cluster was joined by new copper, which fits a connection that was never completed in run 1. The code reads no connectivity after `lay`: `route` counts `routed` as `log.iter().map(|entry| entry.of.len()).sum()` (`:697`), and `pcb_route_verify.rs` uses `ConnectivityData` only for the zone-cut test (`missing_connections :115`, `After::of :161`). `DrcCode::DanglingTrack` exists (`pcb/drc/code.rs:17`, registry `pcb/drc/registry.rs:35`) and is in none of the verify code lists (`pcb_route_verify.rs:30-45`).

The cause of the stub is not proven by reading. Candidates, from most to least likely, each with the code that would do it:

1. A rip-up that removes a connection whose copper a later connection merged into its own (`reroute_around`, `pcb_route_auto.rs:208`). PNS may `Modify` or `Remove` same-net tracks laid earlier in the run when a later route joins them (the "Remove redundant tracks" and "Optimize pad connections" settings are on in `RouterTool::command_settings`). `reroute_around` drops the ripped `Entry` but keeps later entries whose `changes` replace the ripped entry's items, so part of the ripped route can survive inside the later entry.
2. The verify loop truncating the log (`route :664-691`, `lowered`, `refuse`) at a culprit and re-laying: entries are cut by position, and `refuse` follows `replaced` items in one direction only (a later entry that replaced a lost item is lost; an earlier entry whose item a lost later entry had merged is not rebuilt).
3. The end trim in `route_on` (`END_TRIM`, `pcb_route_connect.rs:18`, three attempts at `:186`): a lay that returns `Ok` for the trimmed list but whose final `route_to` joined to another item of the same net rather than to the target.

Step 6 below starts with an instrument that tells which of these it is.

**What the surface does with the result.** `board.autoroute` returns `output` to the script (`kelvin.apply -> {description, output}`), including `failed[]` with reasons. The agent in run j2 wrote `r.description` and never read `r.output`, and the reply of `do` does not print it. That is R0e's work; it is named here because AXT-07 is part of the same run.

## Work, in order

1. **Probe first, write nothing.** Rebuild the failing input and record today's behaviour. Copy `~/kelvin-build/audit/proj/pic_programmer` to a scratch folder, open it with `Engine::open`, delete every segment and via with `item.delete`, run `board.autoroute {}` with `timing: true`, and print: `routed`, `connections`, `vias`, `failed[]` (net, at, to, reason), segment counts per layer, the open connections from `ConnectivityData`, and every run-added track end that touches no other item of its net. Put this in an `#[ignore]` probe test in `core/route_inputs_tests.rs` named `probe_pic_programmer_from_nothing`. Keep its output in your progress file. Expected before the fix: 0 vias, F.Cu-only copper, 3 failures that name JP1.2, and the 0.18 mm stub at U2.14 (if the stub does not appear, say so; then ROUTE-17 is not reproducible on this commit and step 6 is reduced to the guard).
2. **ROUTE-01: every enabled copper layer is searchable.** In `signal_layers` (`pcb_route_auto.rs:264`) remove the `.filter(...)`. Keep the sort by `(track count, layer id)`; it fixes the layer order of the request. Do not touch `plane_layers`: it stays the only plane rule. Trap: `hop_variants` (`:315`) takes `layers.middle` as the layer for two-via hops, so it now also tries layers with a pour; that is wanted. Trap: more layers means more tiles in `FieldStats.tiles` and a larger memory footprint (the store is capped at 256 MB FIFO); measure on `pic_programmer` and `cm5_minima` and report the time and the peak in the progress file. Rename the function `search_layers` and fix its two callers; no behaviour option, no flag.
3. **ROUTE-02: list the zone-ended connections.** Split `connections` (`:242`) in two. Keep the existing function for routable edges. Add `skipped(edges, nets, items) -> Vec<Skipped>` for edges with a `Zone` or `Shape` end that pass the same `nets` and `items` filters. `Skipped { net: i32, from: V2, to: V2, from_name: String, to_name: String, reason: &'static str }` with the reason text "the connection ends in a copper zone: add a via or a track to the pour". Names: `U3.14` for a pad (reference and pad number), the zone's name or "zone <layer>" for a zone. Store `skipped: Vec<Skipped>` in `Plan` (`:425`). In `route` (`:719`) add `"skipped": [...]` to `output`; do not add it to `connections` or `routed`. Decision: a separate list, not entries in `failed`, because `failed` means "tried and could not"; R0b folds both lists into one report with a `status` per connection. What stays unchanged: no via-to-zone feature (see Out of scope).
4. **ROUTE-13: widen the window before giving up.** In `search` (`pcb_route_field.rs:486`) wrap the `search_at` call. `search_at` takes `reach: i32` (today the constant `REACH`). When the outcome is `Err(Blocked { neck: None, spent: false, .. })`, retry with `reach * 2`, then `reach * 4` (12, 24, 48 mm), return the first success, and on final failure return the last error with the reason "no path within {reach} mm of the connection". The expansion budget (`BUDGET`, 3 M, then 30 M) still caps the work of each try. Do not retry when `neck` is `Some` (a proven narrow place is not a window problem) or when the budget was spent. Sum `Work` over the tries. Trap: `Grid::new(window, layers)` is allocated per try; check that a 48 mm reach on a 4-layer board stays small (it is a grid of tile slots, not of cells).
5. **ROUTE-16 and the end part of ROUTE-08: a width that fits at both ends.** In `route_on` (`pcb_route_connect.rs:127`), after `tool.route_sizes()` for the source pad, read the sizes at the target pad too: start the router at `connection.to` on a layer of `layers.target` (the same sequence as `:132-135`), read `route_sizes()`, abort. Use the smaller width and the smaller via diameter of the two. This is the part of ROUTE-08 that is cheap: a rule that sets a width at the target end no longer goes unread.

   Then add the pad-exit probe. Decision: the whole connection takes the narrower width, in steps of 50 um, chosen before the search by a probe, not after a failure. Reasons: a neck only at the pad exit needs a width per cell in the search (ROUTE-08 proper), which belongs to the next search core; the whole-connection width is what any core can reuse, it is exact, and it always reports itself. A probe before the search beats a retry after a failure because the search tolerates a shortfall of about 35 um at its start cell (`floor`, `pcb_route_field.rs:508`), so a start that is 25 um short passes the search and then fails in the PNS lay with a different message; a retry keyed to the failure text would miss it.

   Mechanism, in `route_on` after the sizes of both ends are known: for each end point `p` of the connection (`connection.from` on a layer of `layers.source`, `connection.to` on a layer of `layers.target`; every layer that the pad has among the search layers, take the narrowest result), find the widest `w` in `{class width, class width - 50 um, ...}`, never below `floor_w = max(board_min_track_width, class width / 2)`, such that `tool.segment_free(p, p + 1 um toward the other end, layer, net, w + 10_000)` is true. The 10 um margin leaves 5 um of slack on each side. `segment_free` (`router_tool.rs:267`) asks the PNS world for a collision with the clearance rules, so it sees the pad geometry, the net classes and the custom rules exactly as the lay will. The connection width is the minimum over both ends. If even `floor_w` does not fit, keep the class width and let the search report the neck as today. `board_min_track_width` is `router.sizes().board_min_track_width` (`pns_sizes_settings.rs:15`); add `RouterTool::board_min_track_width()` next to `route_sizes` (`router_tool.rs:252`). Trap: `segment_free` takes the net handle of the connection (`net_handle(connection.net)`) so that the pad's own net is not an obstacle.

   Lay with the chosen width: `follow` (`:35`) starts the PNS router with the class sizes; before `tool.start` call `tool.change_sizes(|choice| { choice.use_custom_track_via = true; choice.custom_track_width = w; })` and read back `tool.route_sizes()` to assert that the width took effect (if it did not, the lay would silently use the class width and fail again). `reset_sizes()` already runs before each lay (`:187`). Read `SizeChoice` (`router/pns_kicad_iface/sizes.rs:296`) for how `custom_track_width` interacts with `use_connected_track_width`. A narrower width under a rule's `track_width` minimum is refused later by the verify step (`SIZES`, `pcb_route_verify.rs:35`) and shows as a failure, never as kept copper.

   Record each narrowing: `FieldStats` (`pcb_route_connect.rs:80`) gets `narrowed: Vec<Value>` with `{ "net", "from", "to", "width_nm", "class_width_nm", "because": "<pad name> has room for 0.35 mm" }`, the pad name from `board.item(connection.source)`; `route` adds `"narrowed": [...]` to `output`. The floor of half the class width is the owner decision below. No argument turns it off.

   Expected for JP1.2 (hand-computed, check by the probe): 0.50 mm needs 0.25 + 0.25 = 0.50 mm from the anchor and 0.45 mm exist; 0.40 mm plus the 10 um margin (0.41 mm) leaves 0.245 mm, short; 0.35 mm plus the margin (0.36 mm) leaves 0.27 mm, fits. The lay uses 0.35 mm and `narrowed` lists it.
6. **ROUTE-17: read the result back.** First the instrument, then the guard.

   a. Add `stage: &'static str` to `Entry` (`pcb_route_auto.rs:182`): "walkaround", "shove", "rip", "relay", "tuned". Set it where entries are pushed (`:601`, `:637`, `:228`, in `route_group`, in `close_lengths`). In the probe from step 1, after the run, find the entry that added the stub (end point within 1 um of the reported one) and print its stage, its `of`, and which later entries have a `Remove` or `Modify` of its items. This picks one of the three candidates. Write the finding into the progress file before step 6b.

   b. New file `pcb_route_check.rs` with `pub(super) fn read_back(plan: &Plan, base: &Board, log: &[Entry], failed: &BTreeMap<usize, String>) -> ReadBack`. Build the board with `board_with(base, log)` (`pcb_route_verify.rs:98`, make it `pub(super)`), `ConnectivityData::build(&mut board)`, and for each connection that sits in a log entry (`entry.of`): `connectivity.connected_items_clean(board, source, false, false).contains(&target)` (the same call `autoroute_card.rs:91` uses). Return `unjoined: Vec<usize>` (connections claimed routed whose ends are not joined) and `dangling: Vec<(slot, Kiid)>` (tracks and vias added by the run, `new_items(log)`, with an end that touches no other item of the same net: use `DanglingTrack` and `DanglingVia` from the DRC registry on the board with zones hidden, as `violations` does at `pcb_route_verify.rs:67`, with `codes = [DanglingTrack, DanglingVia]`, and keep the violations that name a new item, as `breaches` does).

   c. In `route` (`:652`), after the verify loop ends and before the output is built (`:692`): call `read_back`. For each dangling item: remove it from its entry's `changes` if it is an `Add` and no other change of the run depends on it; repeat until none is left (a stub chain shortens one segment per pass). For each `unjoined` connection: remove the connection from `entry.of`, insert it into `failed` with the reason "the laid copper does not join its two ends", and, when the entry has no other connection, drop the entry's changes (they connect nothing). Add `"read_back": { "unjoined": n, "dangling_removed": m }` to `output` (R0b folds it into `verified`).
   d. Cost: one `ConnectivityData::build` and one DRC pass over the whole board with only two codes. If it exceeds 5 % of the run on `cm5_minima`, restrict the DRC to a box around the new items (`FILL_REACH` style) and say so in the progress file.
   e. Trap: `routed` must be computed after this step (`:697`), and the `Plan::in_order` reordering means `entry.of` holds indices into the ordered plan; use the same plan that `lay` used.
7. **`plan_only`: what the router understood.** Add `ArgDef::new("plan_only", ArgKind::Bool, "Read the board and the rules and report what a run would route and how, without searching or changing anything.").default("false")` to `AUTOROUTE` (`:133`). In `autoroute` (`:474`), when set, return before `route`: `output = Plan::describe(board, &plan, &spec)` from a new `pcb_route_plan.rs`: `{ "connections": n, "nets": [{ "net", "connections", "class", "width_nm", "via_nm", "partner" }], "layers": [{ "layer", "searched": bool, "why_not": null | "reason", "plane": bool }], "pairs": [[netP, netN]], "skipped": [...], "length_rules": n, "unrouted_pads_without_copper_layer": n }`. `class`, widths and partners come from `read_spec(plan, board, inputs)` (`pcb_route_close.rs:15`, `Spec::json`) and `Spec::sizes` for the class widths (this is the first caller of `Spec::sizes` outside tests; that is fine). `layers[].why_not` is null for every enabled copper layer after step 2; keep the field so the next core can use it. No change on the board, no `Commit` effect: the command stays an edit command, so the output is returned with `applied: false`; check that `commit.output` with no changes works (`keep` calls `apply(commit, changes)` with an empty vector; if `apply` refuses empty changes, return from `autoroute` before `keep`). R0c shows this before a run.
8. **ROUTE-03: say why nothing happened (app).** After T1a has landed. In `autoroute.rs`: in `autoroute_selected` (`:33`) replace the silent `return` at `:34` with `s.toast("Autoroute", "Finish the current tool, then route.", false)` (the text `route_again` uses at `:46`). In `start` (`:59`): at `:60` toast "The board editor routes." when the view is not the board, and "An autoroute is already running." when `autoroute_run` is set; at `:63` toast "Select pads, footprints, tracks or vias to route." when `routable_items` is empty. In `palette/enable.rs:79` replace `s.shown_selection().is_empty()` by "the selection holds no routable item" using `engine.routable_items(&selected).is_empty()`, with the same message. Do not add whole-board routing here: R0c adds the scope choice and then the empty-selection message changes.
9. **Docs for the command text.** In the `AUTOROUTE` description (`:118-132`) add: the layers searched are every enabled copper layer; a track can be narrower than its class where a pad leaves no room, and `narrowed` lists it; `skipped` lists connections that end in a zone; `plan_only`. Keep the description under its present style (one paragraph). A5 owns the agent's `INSTRUCTIONS` text; do not edit `crates/ax/src/do_tool.rs` here.

## Proof

Run each reproduction first on the unchanged tree and keep the output.

- **ROUTE-01, ROUTE-16, ROUTE-17 together:** the probe of step 1 (`cargo test -p kelvin-engine probe_pic_programmer_from_nothing -- --ignored --nocapture`, per the repo's loop command in rule 6 of `docs/briefs/lanes.md`; on the PC with `CARGO_TARGET_DIR=C:/kelvin-build/target-<stream>` and `KICAD_CLI` set). Before: `vias 0`, F.Cu share above 90 %, three failures at JP1.2 with the neck or start-gate text, one dangling VCC stub. After: vias above 0, both layers used, JP1.2 connected with `narrowed` listing it at 0.35 mm, no dangling end, `read_back.unjoined == 0`, and `kicad-cli pcb drc` on the saved board (through `crate::kicad_cli::command()` in a throwaway xtask run or by the wrapper `C:/kelvin-build/kcli`) reports no `unconnected_items` for the nets that the run claims routed. Keep the whole before and after table in your progress file.
- **ROUTE-01** new test, kind "pins a bug that happened" (the zero-via run): `a_layer_with_a_pour_and_no_tracks_is_searched`. Synthetic two-layer board built with the text helpers of `route_run_tests.rs`: a GND zone on B.Cu, two F.Cu SMD pads of net A with a wall of F.Cu pads between them that only a via passes. Assert the run routes with 2 vias. Mutation to check: restore the `.filter(...)` in `signal_layers`; the test must fail.
- **ROUTE-16** new test, kind "pins a bug that happened": `a_pad_that_leaves_no_room_for_the_class_width_gets_a_narrower_track`. Synthetic: class width 0.5 mm, clearance 0.25 mm, an SMD pad whose neighbour of another net sits 0.45 mm from the anchor (copy the JP1 numbers), a target pad in free space. Assert the connection routes, `narrowed` has one entry with `width_nm` between 250000 and 400000, and a board with the board minimum set to 0.45 mm gives a failure with a neck text instead. Mutation: make the probe return the class width; the test must fail.
- **ROUTE-17** new test, kind "checks logic no gate reaches, against an expectation not from the code under test": `read_back_removes_a_dangling_stub_and_reports_an_unjoined_connection`. Build a board and an `Entry` log by hand (one entry whose changes are a 0.18 mm track from a pad and nothing else, `of` naming a two-pad connection); call `read_back` and the step-6c pruning; expect the connection in `failed` with the reason and no change left. Mutation: skip the `unjoined` branch.
- **ROUTE-02** new test, kind "guards a contract" (nothing may drop silently): `a_connection_that_ends_in_a_zone_is_listed_as_skipped`. A board with a filled GND zone and one GND pad outside the fill. Before: `connections 0, failed [], skipped absent`; after: `skipped` has one entry naming the zone. Mutation: restore the filter without the `skipped` list.
- **ROUTE-13** new test, kind "pins a bug" (the message of `:628`): `a_detour_longer_than_the_window_is_found`. Two pads 20 mm apart, a keepout rule area 60 mm wide between them on every layer except a gap at one end 40 mm away. Before: "no path within 12 mm"; after: routes. Mutation: set the retry list to the single 12 mm try.
- **ROUTE-08 (ends):** `the_width_that_a_rule_sets_at_the_target_end_is_read`. A rule area at the target with `track_width` 0.15 mm via the custom rules text; the source pad outside. Before: "too narrow" for 0.25; after: routes at 0.15. Kind: guards a contract (rules are read). Mutation: read the source end only. I did not check that this fixes the `ddr4` bench set (0 of 9 at every recorded head); the executor runs `cargo xtask route-bench --set ddr4 --router auto` before and after and reports the numbers without claiming a result.
- **ROUTE-03** app test in `autoroute.rs` tests, kind "guards a contract" (a command that does nothing says so): `a_selection_with_nothing_to_route_gets_a_toast`. Select a drawing only, call `autoroute_selected`, assert a toast with the text. Mutation: remove the toast; must fail.
- **plan_only:** `plan_only_reports_without_changing_the_board`: on a board with 3 open connections, `board.autoroute {plan_only:true}` returns `connections: 3`, leaves the board text byte-identical, and takes under 2 s. Kind: guards a contract (a read-only mode must not write).
- **Regression gates to run, results to quote with real numbers:** `cargo xtask route-bench --set small --router auto --kicad-drc` and `--set medium`: `existing_changed` stays 0, `other_nets_cut` stays 0, no added KiCad DRC type except `unconnected_items`; `result_hash` will change on boards with pours (expected, say which). Run the existing router tests of the engine package (`route_*tests.rs`, `pcb_autoroute_tests.rs`); the tests that pin exact copper need their expectation re-derived, not edited to pass.
- **App pictures:** none in this package (toasts only). If a toast is drawn, render `route-autoroute-failed` to see nothing else moved.

## Out of scope

- Width along the path and per-area width in the search (`Request` carries one width): the next search core owns it. Requirement to hand to Neon: a width per cell, a neck only at a pad exit, taken from `Spec::sizes`. The dead code `Spec::sizes/allows_track/allows_via` and its 370 lines of tests stay; the new core decides whether to use them.
- Routing to a zone: a via or track from a pad to a pour. Requirement for the new core. This package only reports it.
- Blind, buried and micro vias; escape and fanout; topology (Neon's specification).
- The report type, cancel, progress, warnings: R0b. The agent's reply and the CLI: R0e. The app's panel: R0c.
- ROUTE-14 (unsaved rules: writer S-b), ROUTE-15 (writer T, package T1a).
- `crates/ax/src/do_tool.rs` `INSTRUCTIONS`: package A5.

## Owner decisions

1. **May the router narrow a track below its net class width at a pad?** Recommendation: yes, to at most half of the class width and never below the board minimum, always listed in `narrowed`, shown in the app's result. The alternative is to leave the connection failed. If no answer comes, the executor ships the recommendation.
2. **Search the layer that carries a pour on a two-layer board?** Recommendation: yes (it is how a designer routes such a board; the verify step already refuses a track that cuts the pour off from its net). Without an answer: yes.

## Dropped

None dropped. One correction to the audit: AXT-08 says the bottom-side pad was "approached on the top layer"; the evidence in the run is the agent's manual `board.route` with its default layer, and the same failure on B.Cu. The cause is the pad exit width (ROUTE-16).
