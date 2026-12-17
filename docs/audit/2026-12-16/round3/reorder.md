# Refused-nets-first rung (round 3, item 4)

Status: written, **not built, not run**. Root builds and runs the proof below.

## What changed

`retry:true` now has a last stage. After the existing rungs (alternate order, plane alternatives, shove) it routes the whole request again from the original board with the refused nets ahead of the rest, and keeps that result only when it beats what the earlier rungs left.

| Where | Change |
|---|---|
| `pcb_route_auto/promote.rs` (new) | `promote()` moves the connections of `Plan.first_nets` to the front of the route order, inside their intent tier. Nets with a pair partner, a length window or a skew rule keep their place. Empty set: order untouched. |
| `pcb_route_auto.rs` | `Plan.first_nets`; `route()` applies `promote` after `Spec::order`. 976 lines. |
| `pcb_route_auto_job/ladder.rs` | `judge()` (the old `safer` body, now shared) returns a typed `Refusal`; `safer` keeps its three messages. `retry()` runs the reorder climb after the rungs and merges the report. Two new strategies (`Refused::All`, `Refused::Head`). |
| `pcb_route_auto_job/ladder/reorder.rs` (new) | `rungs` (what to promote), `attempt` (route from base, then verify), `adopt`, `evidence`. |
| `pcb_route_auto_job.rs` | One line: the reusable route tool is dropped whenever `retry.kept` is true, because a replaced result can have the same change count as the first. |
| `pcb_route_contract.rs`, `docs/ax/autoroute.md` | `retry` argument text (kept identical, a test compares them) and a paragraph on the new stage. |

## Rules the attempt follows

- **Which refusals.** A refused connection counts only when its kind is `plane_split`, `starved_thermal`, `blocked_channel`, `via_too_large` or `unknown`, and its blocker (`neck.blocker_uuid`) is not an item that was on the board before the run. `no_pad_layer`, `rule_forbids`, zone, length and time refusals never trigger it, and neither does a blocker that was already there.
- **Two attempts at most.** `refused_first`: all such nets first. `first_refused_net`: only the earliest refused net, tried when two or more nets were refused (the `order_two_first` control shows a larger set can lose a net that one net does not). `refused_first` does not run when the promoted nets are every net of the request (the order would not change); `first_refused_net` still can.
- **Same router, same refusals.** The attempt is an ordinary `route()` of the original plan (`second_pass`, so it neither clears nor overwrites the first pass's checkpoint). Plane-split, clearance, high-voltage and starved-thermal handling are untouched; no `plane_cost`, `shove` or caller option is changed. Explicit `keep_nets`, `unlock_nets`, locks and the caller's `shove` apply as in the first pass.
- **Verification before it replaces anything**, in this order, cheapest first:
  1. the candidate must route strictly more connections than the result it replaces (no refill spent otherwise);
  2. `disturbs`: no `Remove`, `Modify` or footprint move of protected copper;
  3. `severed`: when the candidate removes or moves existing copper, every pad pair that was joined on those nets must still be joined;
  4. `judge`: zones refilled on both boards, every requested connection made before is still made, at least one more is made, and `check_retained` (no net with more unconnected edges, no new DRC violation).
- **Budget.** Needs twice the first pass's elapsed time inside `max_seconds` (and the job's ceiling), otherwise the attempt goes to `retry.not_run`. A stop or discard during it returns the earlier result, as the other rungs do. With `max_seconds` 0 it can cost up to two more passes. The result stays independent of machine speed.
- **Recovery.** The first pass's checkpoint is not touched. On adoption `job.keep_draft` rewrites the recovery copy with the kept result.

## Evidence in the reply

`retry.options.order` is `refused_first` or `first_refused_net`; `retry.reordered` is `{first: [up to 8 net names], nets: n, from: "the original board"}`; `retry.connected` adds the gains of both stages; `attempts` and `not_run` list the new rows. A rejected attempt shows its reason (`routes no more connections`, `loses a connection the earlier result made`, `connects no more of the requested connections`, `changes protected copper`, `cuts a connection of NET`, or the DRC refusal).

## Tests added (`ladder/tests.rs`, `pcb_route_auto/promote/tests.rs`)

| Test | Pins | Mutation that must fail it |
|---|---|---|
| `promoted_nets_move_ahead_and_every_other_connection_keeps_its_place` | stable front-promotion | in `promote.rs` drop the `!` before `first.contains` |
| `the_nets_that_were_refused_are_routed_ahead_of_the_rest_and_the_order_of_the_others_is_kept` | `route()` honours `first_nets` end to end (`timing.route_order`) | delete the `promote::promote(...)` call in `route()` |
| `a_replacement_from_the_original_board_is_taken_only_when_it_keeps_every_connection_and_gains_one` | `judge` verdicts | remove the `Refusal::Lost` return in `judge` |
| `only_refusals_that_this_runs_own_copper_could_have_caused_are_searched_again_with_those_nets_first` | kind filter, pre-existing blocker, all-nets guard, `Head` variant | drop `"plane_split"` from `ORDER_BOUND`, or remove the `fixed` test in `refused` |
| `a_reordered_attempt_that_connects_what_the_first_pass_refused_replaces_it_and_one_that_cannot_is_left_out` | real `route()` from base, gain 2, `adopt`, no-gain prefilter | change `<=` to `<` in `attempt` |
| `a_reordered_attempt_may_not_change_copper_the_caller_did_not_open` | `disturbs` | make `disturbs` return false for `Remove` |
| `a_time_limit_that_cannot_hold_a_second_whole_pass_leaves_the_reorder_unrun` | `not_run` rows and option names | rename an option in `Strategy::options` |

`a_retry_that_cannot_help_reports_each_strategy_and_leaves_the_first_result` now ignores rows that carry `options.order`, so it holds whether or not the boxed net reaches the reorder stage.

## Re-run the exact proof (root)

```sh
cd /Users/hridyaagrawal/Honey/kelvin
KELVIN_OFFLINE=1 KICAD_CLI=<kicad-cli> blaze test -p kelvin-engine -- \
  core::pcb_route_auto_job::ladder core::pcb_route_auto::promote core::pcb_route_contract core::route_
```

Then, outside the unit tests, the acceptance of item 4 with `KELVIN_OFFLINE=1` and isolated settings: `board.autoroute {retry:true}` on pic_programmer must save 86/86 in one call with KiCad 0/0/0/0 through `xtask journey-oracle`; complex_hierarchy must stay 87/87 with no `reordered` key; `interf_u` must not route fewer than 142.

## Not proven, and risks

- Nothing was compiled or run. Written against the current `v02` working tree (the router files are modified by concurrent work; I edited only the files above).
- Whether a single-run promotion reproduces the 86/86 of `order_failed_first.json` is unknown: that probe routed the refused net in its own call first, which a promotion in one run only approximates. If the refusal there is not classified as `plane_split` with no pre-existing blocker the stage will not run.
- Cost: up to two extra whole passes plus two refill-and-check judgments when `max_seconds` is 0 and the refusals are order-bound (`interf_u` would pay about 128 s per pass). The cheap prefilter skips the judgment when the candidate routes no more.
- Untested: the `free` guard that keeps paired and length-tuned nets in place (needs a rules fixture, not a plain board); the `severed` check (needs a shove run that removes copper); the tool-reuse line in `pcb_route_auto_job.rs`; the discard path in the new stage.
- A stop during the reorder returns the earlier, fully checked result. The job checkpoint is the first pass's, so a "finish now" taken later offers that, not the reordered result.
- `kelvin.apply` replies that print `retry` now carry up to eight more rows and one more object; the plugin report key list already includes `retry`.
