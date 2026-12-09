# A3f Results that say what was left undone, and `next` calls in `do`

| | |
| --- | --- |
| Track | Agents |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group A-2 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5: one convention across verbs and a change of the shared `do` reply; the digest table needs judgement about what each verb must report. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group A-2 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: orchestrator |
| Size | M, about 800 changed lines (about 400 code, 400 tests) |
| Depends on | A2a (the `saved` reply shape, numbered violations, `Do` hint syntax) |
| Blocks | A5 |
| Owns | `crates/plugins/src/host.rs` (`apply`: record reports), `crates/plugins/src/reads.rs`/`changed.rs` (`reply`), `crates/plugins/src/digest.rs` (new), `crates/ax/src/do_tool.rs` (`next` only), `crates/engine/src/core/pcb_place*.rs`/`pcb_exchange*.rs` (failure reasons of the named verbs only) |
| Shares | `crates/ax/src/do_tool.rs` with A2a (A2a first), A2b step 5 (`script_of`) and A5 (text); `crates/engine/src/core/pcb_route_auto.rs` is read only: the router writer owns its output |

## Outcome

- After `kelvin.apply("board.autoroute", {})` the `do` reply says how many connections were routed, how many were not, and for each failure its net, place and reason, even when the script returned only `r.description`. j2's first call reported `applied: true, added: segment 284` and the six open connections showed only because the script ran DRC itself.
- Every verb that can do less than it was asked puts the shortfall in a field the reply lifts to the top: `left_undone`.
- After a change that made something worse, `do` ends with up to three `next` calls that run on the default surface: look at the first new violation, check around the part, take it back.

## Findings covered

| Id | Sev | One line | Anchor in the live tree (commit `fbc72a129`) |
| --- | --- | --- | --- |
| AXT-07 | S1 | `board.autoroute` says `applied` and does not say what it left open; `board.route`'s failure text is the model | engine output is rich: `crates/engine/src/core/pcb_route_auto.rs:719` (`{routed, connections, vias, failed, passes, field, floor, cancelled, spec}`; each `failed` entry has `net, at, to, reason`, `:705`); the `do` reply shows only `changes` and what the script returns: `crates/ax/src/codemode.rs:~183` `answer`, `kelvin_plugins::reply(ran)`; `crates/plugins/src/host.rs:376` `apply` drops `applied.output` unless the script returns it |
| RES-05 | S1 | Structured failure reasons for verbs that can do nothing, and `next` in `do` (checklist J3, E1; research change 5) | `crates/ax/src/do_tool.rs:285` `run` builds no `next`; hints exist for `summary`, `find`, `check` only (`crates/ax/src/ax/reply.rs:52-80`) |

## How the code works today

`host.rs:376` `apply` runs `engine.extend_draft(&mut draft, &calls)` and gets `Applied { revision, description, diff, output }` where `output` is the command's JSON (the autoroute report above). It returns `{revision, description, diff, output?, warnings?, touched}` to the script (`d.ts`: "kelvin.apply(command, args) -> {description, output}"). The script may ignore it. The outer reply is built by `kelvin_plugins::reply(&Outcome)`, which adds `changes` (diff counts by kind), `changed` (property names), `logs`, `result`, `ms` (only when slow), `revision`; `codemode::answer` adds `applied: true` and `revision` when the diff is not empty. So a script that does not return the output never shows it. j2 call 1: `const r = kelvin.apply("board.autoroute", {}); const d = kelvin.drc(); return {r: r.description, e: d.errors, ...}` shows `applied: true, added segment 284, modified zone 1` and nothing about six failed connections until the agent's own `drc()`.

`board.route` already fails well: "stops at [148.807, 97.79] mm, blocked by pad JP1.1 (net VCC)". `board.stitch_vias` returns `removed_for` (rule and count). `board.place_footprint {near}` and `board.exchange_footprints` return what they did; the failure texts are the engine's.

## Work, in order

1. **Record command reports in `apply`.** In `host.rs:376`, after `extend_draft`, for each applied call whose command is in a table `REPORTING` (`crates/plugins/src/digest.rs`, new), push `(command, digest(output))` to `self.state.reports` (a `Vec<Report>`). `digest(command, &Value) -> Value` is a pure function per command, each at most 400 bytes serialized:
   - `board.autoroute`: `{routed, of: connections, vias, left: [{net, at: [x,y] mm, reason}] (at most 5, then left_more: n), cancelled}`; `at` in mm (the engine output has nm: convert), `reason` shortened to 120 characters (keep the first sentence).
   - `board.route`: on success `{length_mm, vias}` when the output has them, else nothing (a success needs no report).
   - `board.stitch_vias`: `{placed, removed_for: [{rule, n}] (at most 3)}`.
   - `board.route_diff_pair`: `{length_mm, skew_mm, vias}` when present.
   - `zone.fill`: `{zones: n, refused: n}` and the refused zone names (at most 3) when any.
   - `board.place_footprint`: `{ref, at: [x,y] mm, side}` and `note` when the spot was moved from the asked one.
   - `board.exchange_footprints`: `{changed: n, kept: n}` and the references not found (at most 5).
   Any command not in the table is not recorded. The table is a `const` slice of `(&str, fn(&Value) -> Option<Value>)`; every `digest` returns `None` when the output lacks the fields (a command whose output shape changes drops out silently instead of lying; a test below catches that).
2. **Lift them into the reply.** `kelvin_plugins::reply(&Outcome)` adds `reports` as a list of `{command, ...digest}` (empty list omitted), and, when any digest has a non-empty `left`, a top-level `left_undone: n` and the first five `left` entries with their command (`left_undone` is the sum of `left` lengths plus `left_more`). In `do_tool.rs` leave the key as it comes. Order in the reply: `applied`, `changes`, `reports`, `left_undone`, `result`, then verify (A2a's order).
   - Decision: report even when the script returns the output too (it costs at most 400 bytes and keeps the rule simple). Duplicates are removed only when `result` is exactly the output.
   - The word `applied` stays: it says the change is in the design; `left_undone` says what is missing. Do not rename `applied`.
3. **The convention for verbs, with four implemented.** A command that can do less than asked puts `left: [{what, why, at?, fix?}]` into its output JSON (mm for places). Implement it in: `board.place_footprint` (when `near` found no free spot within the search radius: today it places at the best spot or fails; return `left: [{what: "free spot beside U7.3", why: "nearest free spot is 4.2 mm away, blocked by C12 and the courtyard of U7", at: [x,y], fix: "pass at: [x,y] or a larger radius"}]` when it falls back), `board.exchange_footprints` (references that matched nothing), `board.stitch_vias` (`removed_for` already: add a `left` entry when `placed` is 0), `board.add_via` and `board.add_track` need none. The engine files are `crates/engine/src/core/pcb_place*.rs` and `pcb_exchange*.rs` (`rg -n 'name: "board.place_footprint"' crates/engine/src/core`). Do not touch `board.autoroute`'s output (the router writer's); its `failed` array is converted by `digest` only. These commands' outputs are Kelvin-side JSON the port does not specify; adding a field changes no file and no KiCad-visible number, so no deviation entry. Check `docs/deviations.md` once to be sure none mentions these outputs.
4. **`next` in `do`.** After a change whose `verify` has a non-empty `worse` (A2a numbering), add `next` with at most three calls, in this order and only those that apply: `render {violation: <n of the first worse spot>}` (add `view: "schematic"` when the first worse list is the ERC block), `do {code: "return kelvin.drc.local({parts: [<first item ref>]})"}` when the spot has an item that is a part, `do {undo: "undo"}` always last when `applied`. After a successful save: none. After an autoroute with `left_undone > 0`: `render {box: <box around the first left place, 10 mm>, annotate: ["ratsnest"]}`. Render hints through A2a's `Syntax::Do` machinery so the text reads as calls of the default surface. TOON shape as the other replies: `next[3]{call,why}`. The research estimates 9 to 5 calls for fix tasks (`v02-ax-eff.md`); measure it on the A1 `repair` jobs (A1b weekly plan), not by claim.
5. **Unknown keys inside nested objects (found while reading j1).** Not in this package: noted for the owner. j1 call 58 passed `patterns` inside `net_classes.merge {classes: [...]}`; the net did not take the class (`find {kind:"net", net:"+*"}` matched 0 because the net is `/+5V`, see A2b step 11). Whether `patterns` is honoured is not verified; do not change `net_classes.merge` here.

## Proof

- AXT-07, before: j2 call 1 (`~/kelvin-build/audit/ax-runs/j2`, `analyze.py j2 --full 1`): the reply has no mention of failed connections without the script's own `drc()`. After: the same script on the stripped `pic_programmer` copy returns `reports[1]{command: board.autoroute, routed, of, vias, left[...]}` and `left_undone: 6` (or the number the engine finds); paste the reply and its byte count (target: the report part under 700 bytes).
- Tests under the bar of AGENTS.md "Verification", each broken once:
  1. `an_autoroute_that_fails_some_connections_says_which_even_if_the_script_returns_nothing` (guards a contract: no silent shortfall; fixture: a board with one connection that cannot route, existing router tests have such boards: `rg -n 'failed' crates/engine/src/core/route_*tests.rs`). Break: drop the lift.
  2. `a_digest_that_does_not_find_its_fields_is_dropped_and_not_invented` (property over the commands in the table with outputs of an older shape). Break: return `{}` instead of `None`.
  3. `place_footprint_near_a_crowded_pin_says_where_it_went_and_why` (hand-built board). Break: remove the `left` entry.
  4. `next_after_a_worse_check_names_only_calls_of_the_default_surface` (extends A2a's crawl test to `do` replies). Break: emit `check {...}`.
- Regression: `cargo test -p kelvin-plugins -p kelvin-ax`; `crates/cli/src/replay.rs` `attack*` tests stay green.

## Out of scope

- The router's own output and its failure reasons: router track (ROUTE-03, ROUTE-06, ROUTE-11 own the fields; this package only reads them).
- Progress, cancel and partial results of long commands: A4 (its `partial` shape reuses `left`).
- The words of the instructions: A5.

## Owner decisions

None.

## Dropped

None.
