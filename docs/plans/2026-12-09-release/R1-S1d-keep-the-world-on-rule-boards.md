# R1-S1d A board with a `.kicad_dru` rule no longer rebuilds the world after every connection

| | |
| --- | --- |
| Track | Autorouter, the new core. Stage A (correct, fast, measured) |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group R-2 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5: the rule is "what may a rule read that a patch does not update"; a wrong answer is a silent wrong clearance. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group R-2 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: Neon (the audit of what the rule engine caches), then the orchestrator |
| Size | S to M, about 350 changed lines (engine 120, tests 230) |
| Depends on | R1-S2a (the row `vme.lay_ms_per_conn` and the counter of rebuilds; the test below can be written before it) |
| Blocks | R1-S1c (it measures size areas on `vme` and needs the speed), R1-S3a (cache numbers on rule boards), R1-X1 (acceptance numbers on rule boards), every run on `jetson-agx-thor` and `vme-wren` |
| Owns | `crates/engine/src/router/pns_kicad_iface/commit.rs` (`committed`, `follows`), `crates/engine/src/router/pns_kicad_iface/rules.rs` (`follow`, new `invalidate`), `crates/engine/src/pcb/drc/engine.rs` (the cache entry point `own_clearance_cache` only) |
| Shares | `core/pcb_route_auto.rs` (`Worlds`, no edit expected, the counter `rebuilt` is read) |

## Outcome

- On a board with at least one explicit `.kicad_dru` rule, an accepted connection costs the same as on a board without one: the world is patched, not rebuilt. `vme-wren` 15-net walk goes from 190.9 ms to under 5 ms per accepted connection, `jetson-agx-thor` from 168.5 ms to under 5 ms (spec 10.5). Whole-board extrapolation on those boards falls from 470 to 668 s of legalisation to about 15 s.
- The patched world gives the same answers as a rebuilt one, for every rule the board has. A rule that cannot be followed incrementally still forces the rebuild, and the run says which rule did.
- Closes: D13, Risk 4 first half (spec section 8). Part of R32 (no hang on rule boards).
- Rows that turn green: `vme.lay_ms_per_conn <= 5`, `thor.lay_ms_per_conn <= 5` (stage A), and no change in any completion, DRC or file row (a patch must change nothing but time).
- Risk experiment: this is the first half of Risk 4; the second half is R1-X1 step 3.

## Findings covered

| Id | Sev | One line | Current anchor |
| --- | --- | --- | --- |
| D13 | S1 | `KicadIface::committed` returns `false` whenever the rule set has an explicit rule, so `Worlds::keep` rebuilds the board clone, `DrcEngine`, `BoardRules`, `PnsNode` and `PnsIndex` after every accepted connection: 168 to 201 ms each | `crates/engine/src/router/pns_kicad_iface/commit.rs:103-109` (`if self.rules.engine().rules.iter().any(\|rule\| !rule.is_implicit()) { return false; }`); the caller `core/pcb_route_auto.rs:62-66` (`Worlds::keep`) then `rebuild` `:98` |

## How the code works today

`Worlds::keep(changes)` (`pcb_route_auto.rs:55`) appends the changes to `kept` and asks `tool.committed(changes)`: true means that the router's own world (the overlay of added and removed tracks in `commit.rs:27` `Overlay`, the `PnsNode` and the `BoardRules` board) has been patched and may be used as it is; false means rebuild from `base + kept` (`rebuild :98`, `inputs.build`).

`committed` (`commit.rs:103`) already patches the world on a board without explicit rules: it fills the `Overlay`, calls `self.rules.follow(changes, ..)` when the rules have connectivity (`rules.rs:160`: replaces or appends the track in `BoardRules`'s own `Board` copy, updates `ConnectivityData`) and returns true. Nothing in that path depends on the rule set, except one thing: the first test of the function returns `false` when any rule in `self.rules.engine().rules` is not implicit (`DrcRule::is_implicit`, `libeval/drc_rule.rs:344`). Today's explicit rules come from the `.kicad_dru` file. The guard was added in `e42ab546e` ("wip: critic fixes, not yet verified") and its reason is pinned by one test, `a_rule_that_reads_a_committed_track_holds_for_the_next_route` (`core/route_safety_tests.rs:272`): a rule `(condition "A.Type == 'Track' && A.Width > 0.5mm") (constraint clearance (min 3mm))` must apply to a track committed earlier in the same session; with the "Fat" net class the first track is 1.0 mm wide, so the second route must keep 3 mm from it.

What the explicit rules can read that the patch might not update (to be checked, step 1, not assumed):
- the state of the committed item itself (type, width, layer, net, net class): `follow` writes the item into `BoardRules.board`, so a condition sees it;
- `DrcEngine.own_clearance_cache: ShardedMap<(Kiid, PcbLayerId), i32>` (`pcb/drc/engine.rs:109`): the clearance an item imposes on others, cached per item and layer. A new item has a new `Kiid`, so no stale entry; a `Modify` of an existing item keeps its `Kiid` and its cached value is stale;
- `board_max_clearances: Option<MaxClearances>` (`engine.rs:117`) and `NodeData.max_clearance` (`pns_node/mod.rs:217`, set by `set_max_clearance :422`): the largest clearance anywhere on the board, which sets how far an obstacle query reaches. A rule like the one above can make a new fat track impose 3 mm; if the bound was computed from the board before the commit, an obstacle query around the new track can stop short of 3 mm;
- rules about areas (`A.insideArea('x')`), footprints, layers, and `ExprState` (`rules.rs:62`), which are not changed by a track commit.

## Work, in order

1. **Audit, then write the proving test (reads only the code and runs one test).** List, in the commit message, everything that `DrcEngine::new` and `ExprBoard::new` compute at construction from the board (read `pcb/drc/engine.rs:125`, `pcb/drc/cache.rs` `RunCaches`/`MaxClearances`, `ExprBoard::new`), and for each: whether a track add, modify or remove can change it. Expected from the code read above: two items, `own_clearance_cache` entries of modified or removed items, and the `max_clearance` bound. **Open for Neon** if the list holds anything else: the plan changes if a rule can read connectivity of the committed copper in a way `ConnectivityData::add` does not update (it is updated by `follow`).
   The test (first, it must fail on the unchanged tree, as a measurement): `a_patched_world_gives_the_answers_of_a_rebuilt_world_on_a_board_with_rules`. Kind: "checks logic no gate reaches against an independent expectation" (the rebuilt world is the oracle: it is the behaviour today and the definition of correct). Build a small board with four explicit rules: the fat rule of `route_safety_tests.rs` above; a rule by area (`A.insideArea('keep')`, clearance 1 mm); a net class rule (`A.NetClass == 'Fat'`, track width min 0.5 mm); a via rule (`A.Type == 'Via'`, via diameter min 0.7 mm). Replay a fixed sequence of 12 `BoardChange`s (adds of tracks and vias of two nets, a `Modify` that widens a track, a `Remove`) one at a time into two worlds: world P (`Worlds::keep`, patching allowed) and world R (rebuild after every change, by calling `rebuild` through a test hook). After each change compare the two worlds on 200 probe queries generated from a seeded generator: `World::get_clearance(item, head, false)` for random item pairs, and `check_colliding` for random heads (`RouterTool::segment_free`, `via_free`). Equal results are required. Today P and R are identical because P is always R, so the test passes on the unchanged tree: therefore its first proof is its mutation, not a baseline failure: with the guard removed and nothing else changed it must fail (stale `max_clearance` or stale cache), and with the work of step 2 it must pass. Write both in the commit.
   Second test (the number, a pin of the bug): `an_accepted_connection_on_a_rule_board_does_not_rebuild_the_world`: run `board.autoroute` for 3 nets on a board with one explicit rule and assert `Worlds::rebuilt == false` at the end (expose the flag through `Laid` or the report's `timing` when set; R0b's report has the counters). Today it is `true`: this fails first.
2. **Make the patch follow the rules.** In `committed`:
   a. Remove the `any(|rule| !rule.is_implicit())` return.
   b. Static clearance bound: at construction, `BoardRules` computes `rule_clearance_bound = max over explicit rules of every clearance constraint's min and max values` (a plain read of `DrcRule.constraints`; rules that name `A.Width`-like conditions are bounded by the constraint value alone, not evaluated). `NodeData.max_clearance` is `max(board_max_clearance, rule_clearance_bound)` for the whole run. The bound is a conservative over-estimate: a larger query reach costs a little time and never a wrong answer. Where the node's `max_clearance` is set today, take the max and keep today's value when no explicit rule exists (no change on boards without rules).
   c. Cache: `BoardRules::follow` calls the new `engine.invalidate_item(uuid)` for every `Modify` and `Remove` (drop `own_clearance_cache` entries for the uuid on all layers); new uuids need nothing.
   d. Anything the step 1 audit found that a patch cannot follow: keep the old guard for that case only, as a function `fn needs_rebuild(&self, rules) -> Option<&DrcRule>` returning the first rule that cannot be followed, and record its name in the report's `warnings` once ("rule 'name' is read from the whole board; the router rebuilds after each connection"). Expected: none for the rules of the corpus, to be confirmed by running the four corpus rule files (`vme-wren`, `jetson-agx-thor` and the two others that have a `.kicad_dru`: `grep -l kicad_dru` under `$KELVIN_REF/kicad/demos` and `qa/data`) through the test of step 1 with their own rule text.
3. **Prove equal output on real boards.** `cargo xtask route-bench --row vme.byte0 --compare-rebuild` (a flag of R1-S2a's runner, `KELVIN_ROUTER_REBUILD=1` in the engine: forces `committed` to return false) on the same 15 nets: the two runs must produce byte-identical `.kicad_pcb` (file sha256), and the new run's `lay_ms_per_conn` must be under 5. Run on `jetson` 12 nets and on `fat` of the safety tests. If the two files differ, the patch is wrong: do not tune it; the diff names the first connection whose route differs, and the rule that applied there is the finding.
4. **The ledger rows.** `vme.lay_ms_per_conn <= 5` and `thor.lay_ms_per_conn <= 5` (stage A), `rebuilds == 0` on rule boards. If R1-S2a has not landed, the numbers are recorded by hand in the commit with the command used.

## Proof

- Step 1 test one (equivalence of the patched and rebuilt worlds): kind "checks logic no gate reaches" with an independent expectation. Mutation 1: delete the `max(.., rule_clearance_bound)` of step 2b; the fat rule probes fail. Mutation 2: skip `invalidate_item`; the widened-track probes fail.
- Step 1 test two (no rebuild): kind "pins a bug" (D13); fails on the unchanged tree.
- The existing safety test `a_rule_that_reads_a_committed_track_holds_for_the_next_route` stays green (contract guard, unchanged).
- The gate of step 3: file sha256 equal between forced-rebuild and patched runs on `vme` Byte0 15 nets and `jetson` 12 nets, and `route-bench check --stage A` shows no row red. Quote: ms per accepted connection before and after, and the file hashes.
- Machine: Mac, release; the speed numbers are indicative (R1-gate: authoritative numbers on the named machine).

Neon reviews: the list of step 1 and whether any rule input remains that the patch cannot follow.

## Out of scope

- Rewriting what `LinePlacer` costs per connection (5 to 15 ms after this fix): that is stage C (S7a, direct emission).
- Incremental DRC of the whole-board verify loop: R1-S3b.
- Rules that read the connectivity of the whole board that cannot be followed: reported, not solved here.

## Owner decisions

None.

## Dropped

Nothing from the spec. The spec's wording ("re-evaluating only rules whose region, net or layer scope intersects the new item's bbox") is not used: the bound of step 2b is simpler and conservative, and the same answers are proved by the equivalence test. If the bound costs measurable time (query reach on a board with a 3 mm rule), the scoped version is the next step; measure `vme` first.
