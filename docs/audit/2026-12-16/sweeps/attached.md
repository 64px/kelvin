# Attached MCP: fewer requests per task

The attached client now sends the checks of one `do`, and the reads of one `open`, as a single `observe` request. The same checks still run. Nothing here has been compiled or run.

## Request counts

Counted from the source of `do_tool` and the attached client, not from a live app. The "before" count for a saving `do` also matches the seven names that `do_tests.rs` already asserts.

| Attached call, project with a board and a schematic | Before | After |
| --- | ---: | ---: |
| `do {code, save: true}`, any `verify` | 7 | 4 |
| `do {code}`, default `verify` | 6 | 3 |
| `do {code, verify: "drc"}` or `"erc"` | 4 | 3 |
| `open {focus, check: true}` | 3 | 1 |
| `open {focus}` or `open {check: true}` | 2 | 1 |
| `do {save: true}` with nothing unsaved | 2 | 2 |

A saving `do` is now `execute`, `summary`, `observe`, `save`. The audit (N-15) proposed three. Folding `summary` in would need `do_tool` to ask for the checks before it knows whether anything is unsaved.

What this does not change:

- Engine work. Saved and live DRC and ERC all still run, so the time a large board spends in checks is the same.
- Model tokens. The reply to the agent is built from the same reports.
- Approvals. The proposal card for `execute` and the card for `save` are unchanged.

No latency was measured. Each removed request was one loopback round trip and one UI wake.

## How it works

- App (`attach/observe.rs`): `observe {calls: [{tool, args}]}` takes 1 to 8 calls of `summary` or `check`. It takes all snapshots on the UI thread in one pass, so every report carries one revision, then runs them in order on one worker.
- Client (`crates/cli/src/session/remote.rs`): on the first `check` with `saved: true`, it derives the live twin from that call's own arguments, adds the ERC pair when `do` will ask for it, and hands the answers out by exact argument match.

## Safety

| Property | What holds it |
| --- | --- |
| Only reads can be batched | Any other tool refuses the whole batch before a call runs. This matters: `kelvin_ax::ax::start("edit")` applies at once, without review. |
| Session level | Each call passes `barred` and `admit_agent` on its own. |
| No stale answer | Held answers are dropped at the start of every `do` and `open`, on recover, and on the first call that does not match one. |
| Stale save | Unchanged. `save` still sends `checked {revision, project}` and the app compares both. |
| Cancel | The worker checks for a cancel or a project switch before each job. The client hands out no held answer after a cancel. |
| Errors | A failed batch fails that check, so the save is held. It is not retried call by call, which would check a different project after a switch. |
| Older app | Only `unknown tool: observe` falls back to single calls. |
| UI | The agent bar still records one step per check, with the same words. |

## Risks to check on a real build

- The UI thread now builds up to four check snapshots in one tick. Before, they were spread over four events. On a large board this may show as one longer frame. Measure it with the app attached.
- The two live snapshots are held in memory at once until each job runs.
- The app benchmark host (`attach/benchmark.rs`) counts TCP requests, so its `calls` number drops for the same work. Do not compare it with older runs.

## Root wiring

- `docs/ax/mcp.md` is outside the paths this task owned. It has one new table row and one paragraph for `observe`. The test `contract_the_documented_wire_names_are_the_names_the_dispatcher_answers` needs the row.
- No change to `Cargo.toml`, `lib.rs` or `crates/ax`.
- `crates/cli/src/surface.rs` and `session.rs` are shared files with other uncommitted work. The edits are limited to the attached `do` and `open` path, plus `open_calls`, which the local `open` now also uses.

## Proof to run

Static only so far: `rustfmt` parses the six Rust files touched. Types and borrows are unchecked.

```sh
cargo test -p kelvin-cli --bin kelvin session::remote
cargo test -p kelvin-cli --bin kelvin surface
KELVIN_REF=~/kelvin-ref cargo test -p kelvin-app shell::attach
cargo clippy -p kelvin-cli -p kelvin-app --all-targets
cargo xtask comments && cargo xtask test-bar && cargo xtask dup-fn && cargo xtask dead-pub && cargo xtask file-size && cargo xtask swallow
```

Run the app tests headless, through the usual wrapper.

## Mutations

None has been run. Each new test is unproven until its mutation makes it fail.

| Break this | Test that must fail |
| --- | --- |
| `observed`: remove the `observe` branch | `contract_a_saving_do_reads_all_its_checks_in_one_request_every_time` |
| `Observations::checks`: add the ERC pair always | `contract_a_do_asks_for_no_check_it_did_not_ask_for` |
| `observe`: fall back to single calls on `Err(_)` | `contract_a_batch_that_fails_saves_nothing_and_is_not_asked_again_call_by_call` |
| `observe`: return the unknown-tool error instead of `Ok` | `contract_an_app_without_observe_still_gets_every_check` |
| `take`: remove the cancel test | `contract_after_a_cancel_no_answer_read_earlier_is_handed_out` |
| `open_remote`: remove `prefetch` | `contract_an_attached_open_with_focus_and_check_is_one_request` |
| `agent_observe`: remove the `OBSERVED` test | `contract_a_batch_with_any_other_tool_runs_nothing` |
| `agent_observe`: remove the `ends` break | `contract_a_focus_that_fails_ends_the_batch_before_the_check` |
| `run`: remove `!stopped()` | `contract_a_cancel_between_checks_runs_no_further_check` |
| `observation`: remove the `digest_seen` branch | `contract_a_batch_answers_what_the_single_calls_answer_at_one_revision` |

## Seen and left alone

- `ATTACHED_DO_ARGS` in `crates/ax/src/ax/surface.rs` still lists `discard` and `stop` (N-15). Outside the owned paths.
- The app still answers every command and query by its own name (S-ATT-01). It is a documented part of the wire and passes the same level and review gates.
- `do {setup}` and `deliver` stay unavailable when attached.
