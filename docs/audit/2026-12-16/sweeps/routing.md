# Router retry ladder

Sonnet 5.5, 16 December 2026. Closes the engine side of finding 5 in [the Opus journey audit](../opus-journeys/README.md). **Nothing here has been compiled or run.** There were no builds, tests or `route_ladder.py` runs.

## What `retry: true` does now

After the requested run, the engine searches the failed connections again. Each attempt starts from a private copy of the first result.

| Order | `options` | Skipped when |
| --- | --- | --- |
| 1 | `{"search_order":"alternate"}` | never (the old single retry) |
| 2 | `{"plane_cost":false}` | the caller gave `plane_cost`, or the board has no reference plane |
| 3 | `{"shove":true}` | the caller gave `shove`, or the first run laid no copper |
| 4 | `{"shove":true,"plane_cost":false}` | either 2 or 3 is skipped |

The ladder has at most four attempts and stops early once every retried connection is made.

## Guarantees

- **Caller settings.** An explicit `shove` or `plane_cost`, `true` or `false`, is never changed. Continuations and `open_by.next` keep it.
- **Protection.** A ladder shove moves only copper this run laid, plus what `unlock_*` already opened. Tracks that were on the board stay locked in the attempt's world, and the acceptance check refuses a change to them. `keep_nets`, `keep_regions_mm`, locked items and intent `protect`/`skip` still apply.
- **Plane bans.** A net whose override, `.kicad_dru` rule or net class forbids a plane split is left out of attempts 2 and 4.
- **Acceptance.** An attempt must connect more requested connections after a refill, lose none, and pass `check_retained` (full DRC with refill, against the first result).
- **Choice.** Most connections gained wins. A tie goes to the earlier, less invasive attempt.
- **Rollback.** A rejected attempt leaves no trace. Discard clears everything. Stop keeps the best attempt already checked.
- **Determinism.** Without a time limit, all eligible attempts run in a fixed order. With `max_seconds` or a job ceiling, how many run depends on the machine, and `not_run` says which did not.

## API

No new caller argument. `retry` in the output:

```json
{"tried":1,"kept":true,"connected":1,"options":{"shove":true,"plane_cost":false},"moved":2,
 "attempts":[{"options":{"search_order":"alternate"},"because":"..."},{"options":{"shove":true,"plane_cost":false},"connected":1}],
 "not_run":[]}
```

- `moved` and `not_run` are omitted when empty.
- With `kept: false` the object has `because` and `blocker` (net, kind, item, fix), as before.
- When a kept attempt moved copper, `vias` and `length_nm` are recounted from the final copper, and a preview can only be kept whole.
- `parse` adds a hidden `caller_set` argument. It is not in `AUTOROUTE.args`, so it is absent from the schema and docs, and a caller who sends it is refused.

Code: `crates/engine/src/core/pcb_route_auto_job/ladder.rs` (the old `retry`, `attempt` and `safer` moved there), `pcb_route_auto_job.rs`, `pcb_route_contract.rs`.

One edit outside the owned paths: `docs/ax/autoroute.md`, the `retry` paragraph and table row. A contract test compares that row with the argument description.

## Tests to run

```sh
blaze test -p kelvin-engine pcb_route_auto_job
blaze test -p kelvin-engine pcb_route_contract
blaze test -p kelvin-engine route_command
blaze test -p kelvin-engine route_report
```

| Test (in `ladder/tests.rs` unless noted) | Proves | One-line break to see it fail |
| --- | --- | --- |
| `a_shove_retry_opens_the_copper_this_run_laid_…` | pre-existing and kept copper stay shut; explicit `shove:false` wins | use `base.clone()` for the shove world |
| `a_plane_retry_keeps_the_callers_plane_settings_and_plane_split_bans` | explicit `plane_cost` and override bans | drop the `may_cross` retain |
| `the_best_attempt_wins_…` | selection, tie, early end | `gain >= *best` |
| `a_stop_keeps_the_best_checked_attempt_and_runs_no_more` | stop mid-ladder | remove the `job.stop()` check after an attempt |
| `an_attempt_that_cannot_fit_the_time_limit_is_not_started` | time budget | pass `None` as `limit` inside `climb` |
| `copper_that_a_retry_removes_is_not_counted_as_added` | recount | sum the `Add` changes instead |
| `a_retry_that_cannot_help_…` | end to end: attempts listed, board equals the run without retry | make `rung` ignore `caller_set` |
| `a_second_attempt_may_not_touch_locked_or_unopened_copper` | acceptance refuses protected copper | remove the `disturbs` return |
| `a_search_setting_the_caller_gave_…` (contract) | the explicit mark, and it cannot be forged | parse once with `ARGS` |

The mutation column is a proposal. None has been tried.

## Open limits

- **No routed win is tested.** No test shows a shove or plane attempt connecting something the first run missed. Run `route_ladder.py` on the stripped `pic_programmer` and check that one call completes the net the audit completed by hand.
- **Time estimate.** The first attempt is priced from the first run's non-search phases plus a share of its search time, doubled. Later ones use twice the slowest attempt. It can be wrong in either direction. An attempt that reaches `max_seconds` marks the job `time_limit` even if the kept result finished earlier, which the MCP job reports as `stopped`.
- **App and clients that send defaults.** A client that always sends `shove:false` or `plane_cost:true` gets only attempt 1. Check the app's autoroute panel.
- **Plane crossings are not counted.** `options.plane_cost:false` names the trade. The reply does not say how many gaps the new copper crosses.
- **Shove is not restricted by net.** It may reshape a length-tuned or coupled route from this run. DRC rules catch a length or skew violation; coupled share with no rule is not checked.
- **Not on the ladder:** `preset: thorough`, `via_cost` and intent overrides.
