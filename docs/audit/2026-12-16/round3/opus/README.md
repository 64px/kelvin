# Round 3: where the large tasks still spend their calls

Opus 5.5, 17 December 2026. Binary: the Mac perf build `~/kelvin-build/target-tokens16/perf/kelvin`, built 04:15, sha256 `0e1340e0a59f0346bf5b0a36c58302a41119c8506b7122b94bb179c40396d50d`, run from a pinned copy. Source anchors refer to the shared v02 tree as read at about 07:45 GMT, including other sessions' uncommitted work. Every workload here is new and written from principles. I read no task prompt, transcript, sealed case or benchmark code.

**Verdict.** The engine's shortest valid path is well under a quarter of KiCad in design, review and routing. A 23-part MCU board saves and delivers in two calls and passes KiCad with 0/0. A five-fault repair on a 63-part board takes five calls, and a stripped 87-connection board routes in one. The metered gap in [isolated-confirm.json](../../sweeps/isolated-confirm.json) (design 0.64, review 0.52) comes from responses the model spends before it reaches that path. Five mechanisms force those responses, and each is reproducible offline:

1. Spec misses that do not name the answer: pin names written from memory, a wrong part suffix, footprint candidates left empty.
2. Holds caused by Kelvin's own build (mounting holes, its own pour), with no `next` call that clears them.
3. A review snapshot that needs two more reads before a repair script can name an item.
4. Batched exact search that returns one contract per reply.
5. A router ladder that never retries the refused nets first, although that completes one board here.

## Baseline

[isolated-confirm.json](../../sweeps/isolated-confirm.json), Sonnet 5.5, eight pairs, all strict passes:

| Family | Kelvin calls | Kelvin tokens | KiCad tokens | Ratio | Quarter of KiCad |
|---|---:|---:|---:|---:|---:|
| design 01 | 11 | 168,300 | 2,460,309 | 0.068 | met |
| design 05 | 36 (4 errors) | 1,146,716 | 1,784,958 | 0.642 | 446K |
| review 04 | 29 (3 errors) | 1,010,687 | 1,937,501 | 0.522 | 484K |
| route 06 | 6 | 59,878 | 286,181 | 0.209 | met |
| setup 07 | 5 | 58,485 | 81,839 | 0.715 | 20.5K |
| library 02 | 2 | 25,051 | 32,376 | 0.774 | 8.1K |
| fab check 03 | 4 | 64,965 | 30,375 | 2.139 | 7.6K |
| sim 08 | 1 | 14,270 | 9,861 | 1.447 | 2.5K |

Design 05 and review 04 peak at 63K and 68K input tokens. Each of their responses rereads about 32K to 35K tokens on average, so a removed response is worth more there than anywhere else. Setup, library, fab check and simulation cannot reach a quarter on this harness. Round 2's floor argument still holds: the 11,346-token base ([startup.json](evidence/startup.json): 881 B of instructions and 3,793 B of tools, unchanged since round 2) is larger than KiCad's whole simulation session.

## Retained gaps from round 2, re-run on 0e1340e0

| Round 2 fix | Now | Evidence |
|---|---|---|
| 1. Build output passes its own gate | Partly. The pour holds on 0 of 8 small designs. Holes still hold 3 of 4 small designs and the mid-size design as `rules_changed`. The mid-size design without holes holds on 3 `starved_thermal` from finish's own pour, although finish ran with `bridge: true` | [r2_design_rerun.json](evidence/r2_design_rerun.json), [design_mid.json](evidence/design_mid.json) |
| 2. First hint clears the hold | Partly. A `rules_changed` hold now offers no render and says in prose to save with `expected_rules`, but it offers no call. A starved-thermal hold offers nothing. An `unconnected_items` hold still leads with `render {violation: 1}` | [r2_hints_rerun.json](evidence/r2_hints_rerun.json), [review_fix.json](evidence/review_fix.json) |
| 3. `persisted` tells the truth | Fixed: `no: build_failed`, `persisted: false`, delivery `skipped` on both counterexamples | [r2_design_rerun.json](evidence/r2_design_rerun.json) |
| PWR_FLAG on an incremental build | Fixed: `#FLG01`, `#FLG02` only, saved on the first call | [r2_change_rerun.json](evidence/r2_change_rerun.json) |
| 4. One tool, smaller base | Unchanged | [startup.json](evidence/startup.json) |
| 5. Mid-size routing | Faster, not complete: `interf_u` 142 of 162 in 128 s (was 134 in 284 s), held, 13 plane splits | [families.json](evidence/families.json) |

KiCad 10.0.7 passes all eight small designs at 0 errors, 0 warnings, 0 unconnected, parity 0 and ERC 0/0 ([r2_design_oracle.jsonl](evidence/r2_design_oracle.jsonl)).

## Case 1: a mid-size design that a model writes from memory

[design_mid.py](design_mid.py) builds an ATmega328P board on USB-C power with 23 parts, 4 holes, 16 nets, a two-layer GND pour and delivery, all in one `do` call. It has four variants:

| Variant | Calls | Outcome | KiCad |
|---|---:|---|---|
| `guide`: pin numbers, 4 holes | 2 | held `rules_changed` (H1 to H4 `board_only`), approved, saved, 15 fab files | 0/0, unconnected 0, parity 0, ERC 0/0 |
| `names`: `U2.XTAL1`, `U2.XTAL2`, `U2.~{RESET}` | 1, failed | `build_failed`: "U2 has no pin XTAL1. use a pin of … such as U2.1 (pins: 1, 2, 3, 4, 5, 6, 7, 8, ...)" | not built |
| `noholes` | 2 | held `starved_thermal` ×3 (U2.5 and J2.6 have one spoke where two are required; J3.2 is on an island), no `next`; zone `pad_connection: "full"` saved | 0/0 |
| `solid`: no holes, zone full connection | 1 | saved and delivered | 0 errors, 1 `silk_over_copper` warning |

The symbol's pins are named `XTAL1/PB6`, `XTAL2/PB7` and `~{RESET}/PC6`. The error lists eight pin numbers and no names, so the model needs a lookup call before it can rebuild. Lookups miss in the same way ([resolve.txt](evidence/resolve.txt)):

- `MCU_Microchip_ATmega:ATmega328P-AU` reports "has no item" with no candidates. The library holds `ATmega328P-A`, which `kelvin.lib.find` finds in another call.
- `Connector:USB_C_Receptacle_PowerOnly_6P` and `Connector_Generic:Conn_02x03_Odd_Even` return `needs_footprint` with `candidates: []`. With a `footprint_query` they return 4 and 2. The default search uses the symbol's name as the footprint query text (`build.js:122-126`), and no footprint name contains that text.
- `kelvin.lib.pick` refuses all four non-passive queries (MCU, USB-C, crystal, LDO).

**What stops one call.** A model that knows the board but not the library's exact strings spends five responses: resolve, a failed build, a rebuild, the hole approval, and the final answer. Modelled, that is 82.3K tokens against 26.9K for the one-call path ([tokens.json](evidence/tokens.json)). Each miss above costs a whole response because the reply does not carry the answer.

## Case 2: review and repair on a damaged board

[faults.py](faults.py) damages pic_programmer by editing the file text, so the damage does not depend on Kelvin. It deletes one DATA-RB7 segment, moves R2 onto R1, narrows one track to 0.15 mm (the board minimum is 0.25 mm), changes C2's board value and adds an overlapping segment on another net. Before repair, KiCad reports 25 errors, 7 warnings, 2 unconnected and parity 1 ([kicad_damaged_rules.json](evidence/kicad_damaged_rules.json)). Kelvin agrees rule by rule except for one extra `hole_clearance` error that KiCad does not report. Neither tool reports the overlapping segment.

[review_fix.py](review_fix.py) takes the shortest path the guide allows, with an expert repair script:

| Call | Bytes | Result |
|---|---:|---|
| `inspect({refill:true})` | 4,152 | 13 rules; sample rows give text and position, no item ids |
| `select` of six detail paths, as the hint says | 6,890 | an escaped JSON string cut at 6,000 B, `next_from: 6000` |
| the same select, `from: 6000` | 2,426 | the rest |
| repair script with save: `autoplace_selected` R2, `autoroute {moved:["R2"]}`, width 0.5 mm, autoroute DATA-RB7, `update_from_schematic` | 2,853 | errors from 29 to 1, held: R2.1 is left open. The moved-part repair reported `of: 0, routed: 0`. First hint: `render {violation: 1}` |
| `autoroute` the opens, with save | 5,110 | `persisted: true` |

KiCad after the repair reports 0 errors, 1 `track_dangling` warning (R2's old copper), unconnected 0, parity 0 and ERC 0/0. Five calls and six responses model at 104K tokens, a fifth of the 484K quarter target for review 04.

**What stops two calls.** The two detail reads exist only to obtain item ids, and 10.4% of their bytes are backslashes. The selected rows are serialized to a string and byte-paged at `REPLY_RESULT_BYTES` (`crates/ax/src/do_keys.rs:412-422`, 6,000 B from `crates/engine/src/ax/budget.rs:4`). The fifth call exists because the moved-part repair builds its region around the part's new position (`crates/engine/src/core/pcb_route_repair.rs:79-116`). After a long move the open edge to the old track did not count, and the old copper stayed. I inferred that cause from the code and the `of: 0` result, without stepping through it. A real model also has to look up each repair operation, which case 5 below makes cost one response per name.

## Case 3: a mid-size route that stops one connection short

[route_mid.py](route_mid.py) strips every track and via, then sends the guide's call (`autoroute {max_seconds:240, retry:true}` with save):

| Board | Connections | Result | KiCad |
|---|---:|---|---|
| complex_hierarchy | 87 | 87/87 in 8.4 s, saved in 1 call | same as the original demo: 1 error and 4 silk warnings, unconnected 0, parity 0 |
| pic_programmer | 86 | 85/86 in 30.6 s, held, `plane_split` on `/VPP{slash}MCLR`, 4 retry attempts, 0 vias, no continuation offered | not saved |

Round 2 suspected that the `plane_split` refusals were over-cautious. [plane_probe.py](plane_probe.py) tests that suspicion on this board. It routes with the shell, takes the GND zone out, routes only the refused net, puts the zone back and lets KiCad refill. KiCad then finds GND pads 1 and 4 of U2 cut off ([plane_probe.json](evidence/plane_probe.json)). The refusal was correct, so the suspicion fails on this board.

Order is what matters here. [order_probe.py](order_probe.py) routes the refused net `Net-(R8-Pad1)` first and then the rest. Result: 86/86, and KiCad reports 0 errors, 0 warnings, 0 unconnected and parity 0 ([order_failed_first.json](evidence/order_failed_first.json)). The control routes two nets first and loses `/DATA-RB7` instead ([order_two_first.json](evidence/order_two_first.json)), so a reorder must be kept only when it gains connections.

**What stops one call.** Every retry rung routes only the failed connections on top of the first pass's copper (`world = base + first.changes`, `crates/engine/src/core/pcb_route_auto_job/ladder.rs:41-77`). No rung starts again from the base board with the refused nets first (`ladder.rs:12-17`). Without that rung the model has to finish the last connection by hand. KiCad's route arm does that kind of work for its whole 286K session.

## Two more mechanisms

**Batched exact search pages per contract** ([search.txt](evidence/search.txt)). The guide says to batch names in one `search`. `board_item.set_track_via_properties; board.autoplace_selected; board.update_from_schematic` returns 1 of 3 contracts in 6,071 B. `kelvin.build; kelvin.lib.resolve` returns 1 of 2 in 4,528 B. `board.autoroute` alone is 8,758 B. Each further name costs a response (`crates/ax/src/ax/search_names.rs:73-80`).

**A returned build failure keeps the rest of the script** ([rollback.json](evidence/rollback.json)). A script that throws leaves memory and disk unchanged. A script that moves R1 by 5 mm and then returns a failed `kelvin.build` keeps the move in the draft: R1 goes from 87.63 to 92.63 mm, with `persisted: false`. The hints address the move (render violation 7, `drc.local` around R1) and not the build. A model that corrects the spec and resends the script moves R1 a second time. I inferred that last step and did not run it.

## Changes, ranked by responses removed on the large families

Each change lists its acceptance test in this folder and a negative control that must not change.

1. **Make a spec written from memory build on the first call** (design).
   - `resolvePin` (`crates/plugins/src/build.js:362-371`): match a whole `/`-separated segment of a pin name when exactly one pin has it (`XTAL1` → `XTAL1/PB6`). On a miss (`build.js:444-447`), name the three closest pins with their numbers.
   - On an item miss inside a known library (`crates/engine/src/ax/library.rs:229`, error from `crates/engine/src/library/mod.rs:76`), return up to five ids from the same library's find.
   - Without `footprint_query`, search footprints by the symbol's footprint filters and pin count, not by its name (`build.js:122-126`).
   - Accept: the `names` variant saves on its first call with KiCad 0/0, and [resolve.txt](evidence/resolve.txt) shows candidates on all three misses. Control: `U2.GND` still needs `[*]` (three pins), `U2.XTAL3` still fails, and the `guide` variant's reply is unchanged.
2. **Clear the build's own holds in the same call** (design).
   - Holes: place them as `Mechanical:MountingHole` symbols, or count the `board_only` rows the call's own `holes:` request declared as approved (`build.js:1194`).
   - Pour: when `bridge` leaves starved thermals (`crates/plugins/src/prelude.js:599-606`, called from `build.js:1336`), fall back to a zone-level solid connection on the affected zones and report it under `done.pour`. Whether solid connections suit THT headers is a product decision. The alternative is a hold whose `next` is that exact zone call.
   - In `next_hints` (`crates/ax/src/do_tool/feedback.rs:183-200`), let a known remedy go before the render: for `rules_changed`, the save with the offered `rule_id`; for `unconnected_items`, `kelvin.board.opens()`.
   - Accept: the `guide` and `noholes` variants save on their first call with KiCad 0/0. Control: a rule change made by hand still holds, and a thermal the user broke by hand still holds.
3. **Make the review snapshot actionable in one read** (review). This complements the focused inspect rules the parent is adding.
   - Put the item ids of each sample row into `example` (`crates/plugins/src/inspect.js:4-8`).
   - Return a multi-path `select` as structured rows paged by row, not as an escaped string paged by bytes (`do_keys.rs:412-422`).
   - Make `autoroute {moved}` include the moved part's old copper and the open edges it left (`pcb_route_repair.rs:79-116`).
   - Accept: [review_fix.py](review_fix.py) reaches `persisted: true` in three calls (inspect, repair with save, answer), and KiCad shows no `track_dangling`. Control: the clean demo in [baseline.json](evidence/baseline.json) gives the same counts, and the repaired board keeps 63 parts with parity 0.
4. **Add a refused-nets-first rung to the route ladder** (route). Re-route from the base board with the refused connections first, and keep the result only when more connections route and DRC gets no worse (`ladder.rs:12-17`, `41-77`, `203-210`).
   - Accept: pic_programmer saves 86/86 in one call with KiCad 0/0/0/0.
   - Control: complex_hierarchy keeps 87/87 and runs no extra rung. `interf_u` never routes fewer than 142. [order_two_first.json](evidence/order_two_first.json) shows why the gain check is mandatory.
5. **Return every name in a batched exact search** (all families). For two or more exact names, send each contract's call line and argument names in one reply, and the full contract only for a single name (`search_names.rs:73-80`). Accept: the three-name query in [search.txt](evidence/search.txt) lists three contracts in under 6 KB. Control: a single-name reply is unchanged.
6. **Roll back the whole script when a returned build fails**, as a throw does (`crates/ax/src/codemode.rs:218-220`, hold at `crates/ax/src/do_tool.rs:470`). Accept: in [rollback.py](rollback.py), call `e` reads 87.63 mm. Control: a successful build beside another edit keeps both.

Lower priority, correctness: Kelvin's extra `hole_clearance` error on the damaged board, which KiCad does not report; a `silk_over_copper` warning on the `solid` variant that the save gate passes and KiCad reports; and the overlapping other-net segment that neither tool reports, which needs a separate probe.

## Other families on 0e1340e0

From [families.json](evidence/families.json): review names 3 of 3 injected faults on `interf_u` in one call (4,524 B); fab check passes the clean set (exit 0) and names both damaged files (exit 5); the RC cut-off is 1,025.97 Hz against 1,026.14 computed; library makes 14 pins and 14 pads in one call, but rendering the part by its symbol name still fails; setup saves a four-copper JLC stack, a Power class and the title block in one call (`approval: exact_setup`), KiCad 0/0. On the engine side these are at their floor. Their ratios move only with the base size and with guide reads, as round 2 measured.

## Proof limits

- No model ran. The token figures in [tokens.json](evidence/tokens.json) apply round 2's model (3 B per token, 600 output tokens per response, base 11,346) to measured reply sizes. They price the shortest valid path, not what Sonnet will do.
- I did not read the confirm transcripts, so I cannot say which mechanism the 36 and 29 metered calls actually hit. The cases show the mechanisms exist and how many calls each forces.
- None of the changes is built or tested. The acceptance tests are the scripts above, run against a future binary.
- The oracle is KiCad 10.0.7 on this Mac through `xtask journey-oracle` with private settings, not 10.0.8.
- Only pic_programmer tested the plane-split question (one refusal). Other sessions were building on this Mac while I measured, so absolute times are indicative.
- The moved-part cause and the double-move after a failed build are inferences from code and replies, labelled where stated.

## Reproduce

```sh
cd docs/audit/2026-12-16/round3/opus
cp ~/kelvin-build/target-tokens16/perf/kelvin "$SCRATCH/kelvin-0e13"   # sha256 0e1340e0…
sh run.sh "$SCRATCH/kelvin-0e13" "$SCRATCH/r3-run"
python3 -I -B compact3.py "$SCRATCH/r3-run"                           # refreshes evidence/
```

[run.sh](run.sh) takes about ten minutes plus the `interf_u` route. It needs `~/kelvin-ref/kicad/demos`, KiCad.app's stock data, an `xtask` binary (`JOURNEY_XTASK`) and `KICAD_CLI` for the oracle. Each script also runs alone as `python3 -I -B <script> KELVIN OUT_DIR`. [r3.py](r3.py) reuses round 2's harness and adds `kicad_detail`, which lists KiCad's unconnected items by name.

| Script | Shows |
|---|---|
| [design_mid.py](design_mid.py) | case 1, four variants, KiCad check |
| [resolve_peek.py](resolve_peek.py), [search_peek.py](search_peek.py) | lookup misses; contracts per search reply |
| [faults.py](faults.py), [review_fix.py](review_fix.py) | case 2 damage and repair path |
| [route_mid.py](route_mid.py), [plane_probe.py](plane_probe.py), [order_probe.py](order_probe.py) | case 3 route, refusal check, refused net first |
| [rollback.py](rollback.py) | throw against returned build failure |
| [baseline.py](baseline.py), [oracle_dirs.py](oracle_dirs.py), [tokens3.py](tokens3.py), [compact3.py](compact3.py) | controls, oracle on saved folders, token model, evidence copy |
| [peek.py](peek.py), [peek2.py](peek2.py) | the first inspect and detail replies on the damaged board |
