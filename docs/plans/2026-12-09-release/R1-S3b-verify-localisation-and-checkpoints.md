# R1-S3b The gate is cheap to repeat, and a stopped run keeps its last clean part

| | |
| --- | --- |
| Track | Autorouter, the new core. Stage A (correct, fast, measured) |
| Executor | **Sonnet 5.5**: a Sonnet builder lane of group R-2 (staffing ruling of 2026-12-09: this is one of the packages that stay with Sonnet). Sonnet 5.5: it changes the verify loop and the shape of what a stop returns. |
| Reviewer | the orchestrator. Before the ruling: Neon (the checkpoint schedule, the cut localisation if it is built), then the orchestrator |
| Size | M, about 700 changed lines (engine 430, tests 270) |
| Depends on | R0b (Job stop levels, phases, `AutorouteReport`, `Routed.entries`), R1-S1a, R1-S3a |
| Blocks | R1-S7a, R1-S10b, R1-S11a, R1-S11b (they read the checkpoint) |
| Owns | `crates/engine/src/core/pcb_route_verify.rs` (`BaseFills`, `pours_of`, `breaches` keys and memo), `core/job.rs` (the checkpoint slot; R0b first), `pcb_route_auto.rs` (`route`: the checkpoint schedule), new `pcb_route_checkpoint.rs`, test file `route_checkpoint_tests.rs` |
| Shares | `core/job.rs`, `pcb_route_auto.rs`, `pcb_route_verify.rs` with R0a, R0b (first), R1-S1a (first). |

## Outcome

- The run publishes a checkpoint: the longest prefix of the routed connections that the gate has already passed, with its counts. A Stop (R0b's first Stop) returns that prefix at once, without a new check, in 200 ms or less. The app and agents can read the latest checkpoint while the run goes on (R1-S11).
- The first checkpoint arrives early: after 8 routed connections or 2 s of routing, whichever is first. The row `first_copper_s` is measured.
- `BaseFills` no longer keys a map by `format!("{own:?}")`, and the zone-cut bisection is measured; it is replaced only if it is a real share of the run (step 4).
- Closes: R32 (anytime checkpoints, cancel <= 200 ms with a clean result), R33 (part: the gate inside the run), R21 (part: interactive feel, time to first copper).
- Rows that turn green: `onair.cancel500.latency_ms <= 200` and `onair.cancel2000.latency_ms <= 200` with `drc_new == 0` in the kept part (spec step S3 and the "cancel responsiveness" row, section 3.2); `first_copper_s <= 3` on `pic_programmer` and `StickHub`, measured (stage B target for 2L).
- Risk experiment: the share of the verify time that the cut bisection takes (step 3). It decides step 4.

## Findings covered

| Id | Sev | One line | Current anchor |
| --- | --- | --- | --- |
| D9 | S2 | The gate runs whole-board refills inside a bisection and keys a map with a `Debug` string | `core/pcb_route_verify.rs:` `BaseFills::missing` (`self.fills.entry((zones.to_vec(), format!("{own:?}")))`, line 262), `first_prefix` (`:102`), its use in `breaches` (`:333`, the last `filter_map`) |
| (spec R32) | S2 | No anytime result: a stop either waits for the check or loses the run | `core/pcb_route_auto.rs:672` (`if job.cancelled() { laid.log.truncate(lowered(...)); continue; }`), R0b's `Finish` level |

## How the code works today

After R0b the run has stop levels: `Finish` means "stop searching, check what is laid, keep it"; `Discard` means "drop at once". `Finish` therefore costs one full gate on whatever the log holds: `breaches` runs a whole-board DRC (`violations`, `pcb_route_verify.rs:67`), then refills the zones near new copper (`pours_of :282`, `fill_board_zones_subset`), then compares the count of unconnected items per zone net with a base filled with the net's own new copper (`BaseFills::missing :262`). When a zone is cut, the culprit is found by bisection over the run log (`first_prefix :102` with `pours_of` as the probe, cached per length in `cut_at`). The audit's figures: `openair` 51 of 66 s outside the search; `jetson` 107 of 327 s. So a stop on a big board waits tens of seconds for the check, and the spec's 200 ms cannot be met by stopping the search alone.

The log is a `Vec<Entry>` in routing order; an entry is a connection or a pair trunk (S1a). New copper only adds obstacles: if a prefix of the log passes the gate, it still passes when taken alone after later entries are dropped, because dropping an entry removes copper and a clearance, hole, size, length or connectivity breach needs an item that exists. The one exception: a length or skew rule is measured on a whole net (`outside_lengths`, `added`); a prefix that ends in the middle of a net may hold a net that is open and measured by the rule's maximum only. The gate already handles an open net that way (`!self.open.contains(&net) || violation.message.contains(" max length ")`, `:180`). So a prefix verified clean stays clean as a prefix.

## Work, in order

1. **Write the tests first** (Proof). Then a baseline: run `One-Air-Max` whole with a `Job` stopped (`Finish`) at 2 s and record the time until `run` returns, the number of connections kept, and whether KiCad's DRC finds new errors in what is kept. Quote it. (Needs R0b; without it the number is the audit's.)

2. **The checkpoint type and slot.** New `core/pcb_route_checkpoint.rs`:
   ```
   pub struct Checkpoint { pub clean_len: usize, pub routed: usize, pub vias: usize, pub length_nm: i64, pub elapsed_ms: u64, pub changes: Arc<Vec<BoardChange>> }
   ```
   `clean_len` counts entries of the log; `changes` is the flat concatenation of the entries `[..clean_len]` (already remapped by `canonical`, S1a, so that the id seen by the app equals the id that will be committed). `Job` gets `checkpoint: Mutex<Option<Arc<Checkpoint>>>` with `publish(Arc<Checkpoint>)` and `latest() -> Option<Arc<Checkpoint>>`; R0b owns `Job`, so add exactly these two methods and the field. Reason: the app and the agent read a snapshot without blocking the router.

3. **The schedule and the gate in the loop.** Today `route()` lays everything and then loops on `breaches`. Add a hook inside `lay` (`pcb_route_auto.rs:531`), called after each kept connection with `(&log, &mut fills)`: when `log.len() >= next` or `now - last >= 10 s` (wall clock; the checkpoint schedule does not affect which copper is made, only when it is published, so determinism of the result is not touched), run `breaches(plan, base_board, inputs, &log, &mut fills)`; if it returns no breach, set `clean_len = log.len()` and publish. `next` starts at 8 and doubles (8, 16, 32, ...), and the first publication also happens at 2 s if no checkpoint exists yet and the log has at least one entry. If it returns breaches, do not repair here: leave `clean_len` as it was and double `next` anyway (the final loop repairs). Reason: the gate costs a whole-board DRC; doubling bounds the total to about twice the cost of the final gate.
   Decision: a verified prefix is published; the unverified tail is not. A Stop returns the last published prefix. Trap: `breaches` reads `fills` (`BaseFills`) and mutates it; share the one `BaseFills` between the hook and the final loop so the base fills are computed once. Trap 2: the hook runs on the router thread; a long gate delays the next connection; measure it and report the share of wall time (target under 20 %; if over, raise the first `next` to 16 and say so).
   What a Stop does (R0b's `Finish`): `route` returns `log[..clean_len]` with `stopped: "stopped"` and `verified.checked_prefix: true`, without running `breaches` again. A second run of the full gate on the tail is not done on `Finish`; the tail is reported as `not_tried` (R0b's list). If the owner wants "check the tail too", it is the `time_limit` path (R0b: it checks); keep that as R0b built it.

4. **D9, measure, then decide.** (a) Replace the key: `BaseFills.fills` is keyed `(Vec<u32>, String)`; make it `(Vec<u32>, Vec<Kiid>)` where the second part is the sorted ids of `own` (the base copper of the net's own new tracks). Same meaning, no allocation of a `Debug` string per call. (b) Add timers to `breaches`: seconds in `violations`, in `pours_of` (fills), and in the bisection loop (`first_prefix` calls); put them in `AutorouteReport.timing.verify` (R0b's `timing` object). (c) Run `One-Air-Max`, `StickHub`, `CM5_MINIMA_3`, `interf_u` (zone-heavy) with R1-S3a in. Report the three numbers per board. **Decision rule:** if the bisection takes under 15 % of the run's wall time on every board, stop at (a) and (b): the bisection stays. If it takes more on any board, do step 5.

5. **Only if step 4's rule says so: localise a cut without bisecting.** Idea to try, **Open for Neon**: for a cut zone net, the candidates are `Pours.cut[..].1` (the new items near the zone). A candidate cuts the zone when removing its entry heals the connectivity. Test each candidate entry by one subset refill of that zone on `base + log` minus that entry; the first healing entry (in log order) is the culprit. Cost: `k` refills where `k` is the number of candidates (often 1 to 5) instead of `log2(N)` refills over longer prefixes; each refill covers one zone (`fill_board_zones_subset(&mut board, file, &[zone])`) and the board clone is the dominant cost: clone once and apply/unapply the entry's changes. If `k` is large (more than 12) fall back to the bisection. Do not write this step without Neon's answer, the numbers of step 4 and a test that the new culprit equals the bisection's culprit on the zone-cut fixtures (`a_track_that_would_cut_a_zone_in_two_is_refused` in `route_safety_tests.rs`, the fixtures of `route_critic_tests.rs`).
   The spec's version ("from the DRC violation's item ids, instead of bisection") does not apply to cuts: the DRC violation list names placement breaches, which `breaches` already attributes by id (`names(entry, &violation.items)`, `:98`), while a zone cut is a connectivity count and has no violation item.

6. **The Stop latency.** With 1 to 3 in place, `Finish` returns `log[..clean_len]` as soon as the search loop yields (R0b: the loops poll every 4,096 expansions). Measure the time from `cancel()` to return on `One-Air-Max` at 500 ms, 2 s, 5 s (S2a `--cancel-after`). If a long PNS lay or DRC call holds the thread past 200 ms, report which call and its duration; R0b's out-of-scope note says the lay is not made interruptible. A single connection's lay is short (median `lay_ms` per connection from S2a's timing output); if the p95 exceeds 150 ms, say so, and R1-X1's legalisation numbers take it over.

## Proof

- **The prefix property**, kind "property over many inputs": `a_prefix_that_passes_the_gate_still_passes_when_taken_alone`: on the zone-cut and clearance fixtures of `route_safety_tests.rs`/`route_critic_tests.rs` with 8 to 20 connections, for every prefix length that `breaches` accepts, assert that `breaches` accepts it when the tail is removed (it is the same call; the property is that acceptance is monotone downward). Expectation from the definition, not from the code. Mutation: let `breaches` count an entry's net-open state from the whole log instead of the prefix; fails on a fixture with a length rule.
- **A stop returns the last clean prefix at once**, kind "guards a contract" (anytime result): `a_stop_returns_the_last_verified_prefix_without_checking_again`: a run on a board of 40 connections with the checkpoint schedule set to 8, 16, 32 (a `#[cfg(test)]` knob for the first `next`), a `Job` set to `Finish` after the third checkpoint; assert the output has `routed == 32` (hand-set by the schedule), `stopped == "stopped"`, and that the number of `breaches` calls is 3 (a counter), not 4. Mutation: run `breaches` on `Finish`; the counter is 4, the test fails.
- **The key**, kind "pins a bug"? No: it is a refactor without a behaviour change; no test. The `result_hash` equality of the small and medium bench sets is its proof (gate).
- **Gate (Mac, release, quiet)**: `onair.cancel500`, `cancel2000`, `cancel5000` latency and `drc_new` in the kept part with `kicad-cli`; `CM5_MINIMA_3` the same; `first_copper_s` on `pic_programmer`, `StickHub`. Before (R0b only) and after. The verify-time split of step 4 for the four boards.

Neon reviews: (1) the doubling schedule and the claim that a clean prefix is clean alone, especially with length and skew rules; (2) whether publishing a prefix that a later re-lay (`limits`) would have changed is harmful (a later breach truncates the log: the published prefix is unaffected because it was verified); (3) the cut-localisation idea in step 5.

## Out of scope

- The search loops polling the job, the `Finish` and `Discard` levels, phases, `max_seconds`: R0b.
- Dirty-region zone refill (single-zone, bbox) as a general facility: R1-S5a (it is Risk 3's experiment). This package only changes how the gate is repeated.
- Letting the app draw the checkpoint: R1-S11b.
- Making a PNS lay interruptible.

## Owner decisions

None.

## Dropped

Part of the spec's S3 text: "direct DRC-UUID localisation replacing full-refill prefix bisection" cannot apply to zone cuts (a cut is a connectivity count with no violation item). It applies to placement breaches, where it already exists. Kept as an open step 5 behind a measurement.
