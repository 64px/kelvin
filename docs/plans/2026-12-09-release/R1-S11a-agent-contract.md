# R1-S11a The agent's contract for a whole-board autoroute: intent as data, a job it can poll and stop, a result it can page

| | |
| --- | --- |
| Track | Autorouter, the new core. Stage B |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group R-1 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5: it fixes the argument names and the reply shape that every agent will depend on, on top of two other writers' mechanisms. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group R-1 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: Neon (the contract against spec 10.7), then the orchestrator (A4b and R0e owners must agree to the mapping) |
| Size | M, about 900 changed lines (engine 350, ax and cli 150, tests 400) |
| Depends on | A4b (the job table: `job`, `wait`, `stop`, `limit`), R0b (the report, phases, stop levels, `max_seconds`), R0e (the digest in the `do` reply, `kelvin pcb autoroute`), R1-S3b (checkpoint), R1-S4a (`board.autoroute_intent`, `intent_rev`, `intent_overrides`), R1-S10a (`board.autoroute_accept`, `run_id`, keeps), R1-S10b (`moved`), R1-S10c (failure fields), A5 (the always-on text lands last) |
| Blocks | R1-S11b (the app uses the same arguments), R1-gate (the contract rows) |
| Owns | new `docs/ax/autoroute.md`; `crates/engine/src/core/pcb_route_auto.rs` (`AUTOROUTE` args: `scope`, `region_mm`, `preset`, `dfm`; the argument descriptions); new query `board.autoroute_failed` and the report keeping in `core/pcb_route_auto_job.rs`; `crates/engine/src/core/pcb_route_report.rs` (`digest`: the job, run and intent lines, the paging fields) |
| Shares | `pcb_route_auto.rs` with the whole list of earlier packages; `pcb_route_report.rs` `digest` with R0e (first); `crates/cli/src/session.rs` and `crates/ax/src/do_tool.rs` with A4b, R0e (first): this package makes no edit there beyond a test unless a conflict below is settled the other way |

## Outcome

- An agent can, without the app: read what the router understood of the design (`board.autoroute_intent`), start a run with that intent patched (`board.autoroute` with `intent_rev` and `intent_overrides`), get a job it can poll, wait for and stop (A4b's `do {job}`), see the clean checkpoint while it runs, receive every open connection with the reason, blocker, gap and fix, page through them, and accept all, none or part of the result (`board.autoroute_accept`).
- Every reply stays under a byte cap and every list pages by a cursor.
- Closes: R2 (agent half), R22 (agent half: a zero-argument call works and says what it did), R32 (agent half of cancel and partial results), the surface half of R25. D12 agent side.
- Rows that turn green: `contract.intent_bytes <= 8192` (and 32768 with `full`) on `pic_programmer` and `vme-wren`; `contract.status_running_bytes <= 2048`, `contract.terminal_bytes <= 16384`, `contract.accept_bytes <= 2048`, `contract.cancel_bytes <= 4096`; `contract.cancel_ms <= 200` (R1-S3b measures the engine side; this row measures it through the MCP path); `contract.failed_pages_cover_all == 1` (the pages together hold every failure once).
- Risk experiment: none.

## Findings covered

| Id | Sev | One line | Current anchor |
| --- | --- | --- | --- |
| D12 (agent side), R2, R22, R32 | S2 | `board.autoroute` takes raw numbers, returns an unbounded JSON, cannot be stopped or paged by an agent, and says nothing of what it understood | `core/pcb_route_auto.rs:133` `AUTOROUTE` args; `pcb_route_auto.rs:652-727` the output; no agent-side job (A4b adds it) |

## How the code works today

An agent reaches the engine through `do` (code or plan) and `kelvin.apply('board.autoroute', args)`, or the CLI `kelvin pcb autoroute` (R0e). Commands are registered by two-part names (`board.autoroute`, `zone.fill_dirty`; `grep -rhoE 'name: "[a-z_]+\.[a-z_.]+"' crates/engine/src/core` finds no three-part name). A4b gives `do` the arguments `wait`, `limit`, `job`, `stop`, `discard`, and a job table in the MCP process; while a job runs the design is busy and only `do {job}` calls are answered. R0b gives `max_seconds` and the report; R0e puts a digest of the report into the `do` reply.

## The five verbs of spec 10.7 and what each is here

Neon's five verbs are `board.autoroute.{intent,start,status,cancel,accept}`. The decision of this package, which the orchestrator is asked to confirm: **do not add a second job mechanism**; map the five onto what A4b and R0b already give, and add only what they cannot.

| Spec verb | Is, in this release | Thin wrapper over A4b / R0b? | New code here |
| --- | --- | --- | --- |
| `intent` | the query `board.autoroute_intent` (R1-S4a) | no: it reads the engine; it works when no job runs | arguments `scope`, `only_non_signal`, `limit`, `cursor`, `full`; byte cap test |
| `start` | the command `board.autoroute` run through `do` (`kelvin.apply`) | **yes**: A4b detaches the call after `wait` seconds and returns `job: jN`; R0b's `max_seconds` bounds it; R0b's `Job` runs it | the arguments of the contract below; `intent_rev` check; `run_id` and `intent_rev` in the digest |
| `status` | `do {job: "jN"}` (A4b) | **yes**: A4b answers it from the MCP thread while the design is busy | the router lines of the reply: stage, routed of total, the checkpoint `{routed, drc_errors, vias}` from R1-S3b's `Job::latest()`, the open list on a terminal state |
| `cancel` | `do {job: "jN", stop: true}`; `{job, stop: true, discard: true}` drops what was routed (A4b, R0b's `Finish` and `Discard`) | **yes**: `keep_best: true` of the spec is `stop` (the default), `keep_best: false` is `discard` | none (the latency is R1-S3b); a test through the MCP path |
| `accept` | the command `board.autoroute_accept` (R1-S10a) | no: it writes the board, so it runs on the engine after the job has ended | none beyond R1-S10a's; reply cap test |

A sixth read is needed that the spec does not list: the terminal reply of A4b's record is cut at 16 KB (text), while a run can fail 1,800 connections. `board.autoroute_failed {run_id, cursor, limit}` (query, new here) returns the next page of the kept report's `failed[]` (60 per page by default, hard cap 16 KB). The engine keeps the last four reports by `run_id` (the report JSON, not the changes), dropped on the next edit of the board.

## The conflicts, for the orchestrator (not settled by me where they touch A4b or R0e)

1. **Names.** The spec's three-part names do not exist in the registry. Here: `board.autoroute_intent`, `board.autoroute`, `board.autoroute_accept`, `board.autoroute_failed`. If the orchestrator wants the spec's names, an alias table in the registry is a change in `core/commands.rs`, which is outside this track.
2. **Job ids.** Spec `ar_01jf8k2m`; A4b `j3`. Here: A4b's. The `run_id` (R1-S10a, 12 hex digits) is a separate id that names a result, not a job: the digest shows both (`job: j3`, `run: 9c41f02ab3e1`).
3. **Waiting.** Spec `wait_ms` up to 15,000 (default 2,000) in `start`; A4b `wait` seconds 1 to 300, default 45. Here: A4b's. A small board finishes inside the default wait in one call, as the spec wants.
4. **Time bound.** Three names exist: spec `time_budget_s`, R0b `max_seconds` (the router's own deadline, a stop level `Finish` when it passes), A4b `limit` (the sandbox's wall time and also `job.set_limit`). Here: `max_seconds` is the router argument and the only one the contract documents for the router; `limit` stays A4b's and ends the script. `time_budget_s` is not added.
5. **Status while running.** The spec lets `intent` and `status` be called while the job runs. A4b makes the design busy while a job runs, so `board.autoroute_intent` (an engine read) returns A4b's busy error until the job ends or is stopped; `status` (`do {job}`) works. The intent is therefore read **before** the run, and `start` takes its `intent_rev`. If the orchestrator needs intent reads during a run, A4b's design must change (reads of a snapshot): not proposed.
6. **Reply format.** Spec examples are JSON; A4b replies in TOON text (the reply format of `do`). The caps are bytes of the reply as sent. The structured data an agent script gets from `kelvin.apply` is JSON (R0e: `applied.output`); the text digest is what a model sees. The byte-cap tests measure the digest and the `output`'s JSON separately.
7. **Placement advice.** Spec `status` returns top-5 `placement_advice`: stage C. The field is absent in this release (documented as "none yet").
8. **`accept: keep_and_reroute`.** Spec's mode starts the second run; here it writes the kept part and returns the one call to make (R1-S10a, Open for Neon).
9. **Always-on text (A5).** Five names more in the tool text cost bytes against A5's 7 KB budget. Here: one sentence for `board.autoroute` (`scope`, `preset`, `intent_rev`) and one for `accept`; the rest lives in `docs/ax/autoroute.md` and in the argument descriptions.

**Orchestrator's ruling, 2026-12-09: all nine stand as written here.** One job mechanism (A4b's), two-part command names, A4b's job ids and `wait`, `max_seconds` as the router's only time argument, intent read before the run, TOON digest with JSON `output`, no placement advice in this release, `keep_and_reroute` returns the next call, two sentences of always-on text. A4b and R0e need no change for this package. Reason: an agent learns one way to start, poll and stop any long job; a second mechanism for the router alone would cost always-on text and a second set of failure cases.

## Work, in order

1. **Argument set** of `board.autoroute` (additions to `AUTOROUTE`; existing ones unchanged):
   - `scope: Text` = `board` (default) | `selection` | `nets` | `region`; `nets` (existing) and `items` (existing) imply their scope; `region_mm: Json` `[x1, y1, x2, y2]`: connections that have an end inside the box (a filter in `connections`, three lines). An argument error names the combination ("`scope: nets` needs `nets`").
   - `preset: Text` = `fast` | `balanced` (default) | `thorough`. Mapping (**Open for Neon**: calibrate on T1 and the partial rows, one table in the docs): `fast`: `check: fast`, `variants: false`, `dfm: false`, `max_seconds` 30 if none given; `balanced`: `check: fast` with a full check at the end, `dfm: true`, `max_seconds` 120 if none given; `thorough`: `check: full`, `variants: true`, `dfm: true`, `max_seconds` 600. An explicit argument always beats the preset. The preset and the effective values appear in the report (`preset: {name, effective: {...}}`).
   - `dfm: Bool` (default true; false skips R1-S9a and S9b).
   - `intent: Bool`, `intent_overrides: Json`, `intent_rev: Text` (R1-S4a): a stale `intent_rev` is a structured refusal (`kind: stale_intent`, with the current revision) so that an agent re-reads and retries.
   - `keep_nets`, `keep_regions_mm`, `unlock_nets`, `unlock_regions_mm`, `dry_run` (R1-S10a); `moved` (R1-S10b); `plan_only` (R0a); `max_seconds` (R0b).
   - `confirm_hv: Texts` (R1-S4b).
   Every JSON-typed argument rejects unknown keys. Each argument's description is the text the agent sees: write it, with its default, in plain words (the descriptions are a contract: the test of step 5 compares them to `docs/ax/autoroute.md`).
2. **Digest** (`pcb_route_report.rs`, R0e's function): add the lines `job`, `run`, `intent` (`rev`, counts per role, `relaxed`, `overridden`, `blocking`), `preset`, `dfm` (counters), `checkpoint` (while running), and on a terminal state: `status` (`complete | partial | time_budget | cancelled`), `summary` (`routed`, `total`, `drc_errors`, `vias`, `length_mm`, `plane_splits`), `failed_total`, `failed` (at most 60 entries of R1-S10c's fields, the rest as `failed_omitted` and `failed_cursor`), `next`: the one or two calls to make. A single entry of `failed` is at most 420 bytes (a test measures the longest on the corpus).
3. **Report keeping and `board.autoroute_failed`**: `Engine.autoroute_reports: VecDeque<(String run_id, Value)>` (4 entries), filled by `board.autoroute` and by a background run (R0c), cleared on any board edit (`stamp`). The query takes `run_id`, `cursor` (an opaque `f_` plus the index, deterministic), `limit` (1 to 200, default 60) and returns `{ run_id, failed, next_cursor }`, at most 16 KB.
4. **Docs**: `docs/ax/autoroute.md` (new, one page): the flow in six calls with the `pic_programmer` example worked through (the spec's 10.7 example with the real byte sizes measured by the test), the table of the five verbs above, the stop levels, the failure kinds, the argument table. Plain prose.
5. **Tests first** (they fail on the unchanged tree because the arguments do not exist; each fails again under its mutation):
   - `the_intent_reply_and_the_failed_pages_stay_inside_their_caps`: kind "guards a contract" (the MCP contract). On a hand-built board of 1,800 nets with 1,000 open connections: the intent reply is at most 8,192 bytes, `full` at most 32,768, every page of `failed` at most 16,384, the pages together contain each failure once. Mutation: drop the limit; fails.
   - `a_stale_intent_revision_is_refused_with_the_current_one`: kind "guards a contract". Edit an override between intent and start: refusal with `stale_intent` and the new `rev`. Mutation: ignore the check; the run proceeds with a different intent than the agent read; fails.
   - `the_status_of_a_running_job_carries_the_checkpoint_and_stays_under_2kb`, `a_stop_through_the_mcp_path_returns_a_clean_checkpoint_and_the_reply_says_what_was_kept`: kind "guards a contract". These run through the MCP test harness of A4a/A4b (`crates/cli` tests: use their driver, do not write a second one). Mutation: report the last attempted state instead of the last clean one; fails.
   - `the_descriptions_of_the_arguments_are_the_ones_in_the_docs_page`: kind "guards a contract" (the agent reads what the docs say). Mutation: rename an argument; fails.
6. **Ledger rows** (Ember, mechanical, from the Outcome list) and the harness step `contract` (R1-S2a) that runs the worked example on `pic_programmer` through the real MCP path and prints the byte sizes of each reply.

## Proof

- The tests of step 5; the printed sizes of the `pic_programmer` example next to the spec's (1,270 B intent; 697 B cancel; 1,749 B terminal); the sizes on `vme-wren` with `limit: 50`.
- `cancel_ms` through MCP on `One-Air-Max` (the row of R1-S3b measured at the engine).

Neon reviews: the mapping table and the preset table. The orchestrator confirms the conflicts list with the A4b and R0e owners.

## Out of scope

- A second job table, job ids of the spec's form, progress notifications (A4a).
- Intent reads while a job runs.
- `layer_bias`, steering guides, placement advice: stage C.
- The app's side of the same arguments: R1-S11b.

## Owner decisions

1. **Confirm the mapping** of the five verbs (above) or ask for the spec's names and job ids, which costs an alias layer and a second id scheme. Recommendation: keep the mapping. Default without an answer: the mapping.

## Dropped

The spec's `board.autoroute.status` as an engine command (it could not be answered while the design is busy), and `wait_ms`, `time_budget_s`, `keep_best` as argument names (they are A4b's `wait`, R0b's `max_seconds` and `stop` versus `discard`).
