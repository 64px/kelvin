# 023 autoroute-limit

Branch `023-autoroute-limit`, seat `seat-eng2`. Evidence: `~/kelvin-build/023/autoroute-limit/` (strip.py, repro.sh, time.sh).

## Reproduced (0.2.2 release binary, PC, `--max-seconds 60 --dry-run`, 25 nets with the most tracks stripped, GND names excluded)

- kit-dev-coldfire: 547 s, no `stopped`.
- StickHub: 147.7 s, no `stopped`.

Cause, from the code: the command line and the app run `AutorouteInput::run`, which never calls `Job::restart`, so `max_seconds` was ignored there (not only unbounded checks). The `board.autoroute` command (MCP `do`, scripts, plugins) set only a search deadline.

## Done

- `Job::restart(limit)` sets a per-call ceiling that the existing check-bounding code uses; `AutorouteInput::run_experiment` restarts with `max_seconds`.
- CLI bounds the job before the board is opened; a run that timed out is saved (if the save checks pass), exit 2; `--require-complete` still writes nothing. This changes the old help text ("nothing is written when the run stopped before its end"): for the orchestrator.
- Zone preparation that runs out of time refuses with a plain message.
- Help, argument text, manual. Three tests (not yet built or run).

## Remaining

- Build and test (blocked: drive C under the floor, 2026-12-22 about 23:30, 5.4 GB free).
- Break-check the new tests.
- Time the work after routing (refill, save checks) and set `keep_after_route`; the temporary `trace` lines in `crates/ax/src/autoroute.rs` must be removed.
- Limit accuracy runs (small and large boards), no-limit identity against main on several boards, agent-text / slop checks.
- Profile why 25 nets take this long, if time is left.
