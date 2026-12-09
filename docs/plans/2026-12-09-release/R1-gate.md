# R1-gate Who runs the router suite, on which machine, how long it takes, and what blocks a merge

| | |
| --- | --- |
| Track | Autorouter, the new core. Stages A and B (stage C is named where it changes the rule) |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group R-2 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: The orchestrator wires the rule into the merge routine; Sonnet 5.5 for the one small check in step 6 (the ledger diff check). The rest is a procedure, not code. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group R-2 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Neon (the stage definitions and the sign-off conditions), then the owner |
| Size | S, about 250 changed lines (xtask 150, tests 100) and this page |
| Depends on | R1-S2a (the harness and ledger), R1-S2b, R1-S2c, R1-S2d, and every package whose rows it lists |
| Blocks | the stage A and stage B sign-offs; the release notes of R0d step 8 |
| Owns | `xtask/src/router_bench/gate.rs` (the ledger diff check, step 6), `docs/bench/router.md` (the "how to run" section, with R1-S2a) |
| Shares | `xtask/checks/router-targets.tsv` with R1-S2a (first): the gate only reads it, and checks every change to it |

## Efficiency ruling of 2026-12-09: three measurements, not one per merge

`EXECUTION.md` section 6 wins over the run schedule below. The whole suite runs once at the start (the baseline), then once at the sign-off of stage A and once at the sign-off of stage B. A lane runs only the rows its own package claims, on the boards those rows name. No suite run per merge; a regression found at a sign-off is traced with `compare` between the kept records.

## Outcome

- Every lane knows the three runs it must do, on which machine, with what command, how long each takes, and which result stops its merge.
- The orchestrator knows what a stage A and a stage B release require, and no number reaches the release notes that did not come from the named machine and a clean tree.
- The ledger cannot be loosened silently: a diff that moves a target, a stage, or a row from B to C needs the orchestrator's approval, and a check says so.
- Closes: the measurement half of challenge 1 and the process half of R30, R32.
- Rows that turn green: none (this package defines how rows are read).
- Risk experiment: none.

## Findings covered

None of the audit findings. It carries out the "benchmark gate" column of spec section 8 and the "Benchmark Rows Green" column of spec 10.3.

## How the code works today

The project builds and tests on the Mac through `~/kelvin-build/lane-cargo <lane> <cargo args>` (at most `LANE_SLOTS`, default 4, cargo runs at once, a disk floor of 12,000 MB, and builds wait while the file `~/kelvin-build/slots-paused` exists), and on the Windows PC through `pc-sh` with the per-stream build directories of `AGENTS.md`. The corpus is `$KELVIN_REF` (`$HOME/kelvin-ref`) on the Mac and `D:/kelvin/ref/kicad` on the PC; the oracle is `kicad-cli` (`~/kelvin-build/kicad-install/bin/kicad-cli` on the Mac, set `KICAD_CLI`; `crate::kicad_cli::command()` in `xtask` is the only starter). The merge gates today are the xtask checks of `AGENTS.md` (`test-bar`, `dead-pub`, `file-size`, `dup-fn`, `swallow`, `comments`, `theme-check`, `font-oracle`, `network-check`) and `cargo check --workspace --all-targets` for lane heads, with the test suite run by the orchestrator in its free slot ("Prototype mode"). The audit's router numbers were taken on a Mac release build of an earlier head with other lanes running (the spec's table) and, for `docs/progress/perf-pf-router.md`, on the PC; no document says which machine a published number must come from (R0d's owner question).

## The three runs

| Run | Who | When | Machine | Command (R1-S2a's) | Time (see the note) | What it covers |
| --- | --- | --- | --- | --- | --- | --- |
| **Lane run** | the lane agent | before it reports a package done, and again after each merge of a package it depends on | the Mac, through `lane-cargo`; debug build for tests, release build (`--release`) only for the timing rows named in its package, and those are "indicative" | `cargo test -p kelvin-engine <the package's tests>`; `cargo xtask route-bench whole --set small --repeat 1`; `cargo xtask route-bench synthetic`; `cargo xtask route-bench check --stage <A or B> --from RUN.jsonl` | about 5 to 10 minutes after the build (the small set is three boards that each take seconds; the synthetic boards seconds; the build is the long part) | no red row that was green; the rows its package names; determinism of `ecc83` and `sonde` (`--determinism`); the unit tests |
| **Merge run** | the orchestrator | when a lane head is merged into `v02` | the Mac, release build, `~/kelvin-build/slots-paused` set while it runs so that the machine is quiet | `cargo xtask route-bench whole --set small --set medium --repeat 3 --determinism --require-release`; `partial` rows; `stop` and `nudge` rows; `check --stage <current>`; `route-bench compare` against the last record of the same machine | about 25 to 40 minutes on today's code (timeouts of 900 s on large boards dominate), expected 15 to 20 minutes once S3a, S1d and S3b land. **Estimates, not measured**: R1-S2a's step 10 prints the first real total, and this table is corrected from it. | every ledger row of the current stage; no new KiCad DRC code; determinism; existing copper unchanged; overclaim 0; rows of earlier stages still green |
| **Sign-off run** | the orchestrator, with the owner for the human part | once per stage, on the stage's last merge | the authoritative machine (below), release or `perf` build, clean tree, quiet machine, `--require-release` | all sets including `large` and `xl` with their long timeouts, `--repeat 3`, cross-machine determinism, `router-vs-freerouting` (nightly job, needs Java and the jar outside the repository), `router-review-pack --stage <A-B or C>` and the human judgement | several hours (the `xl` boards alone take up to 3,600 s each); the human review about 20 minutes per judge for stage B | the whole ledger for the stage, the head to head table, the blind review |

**Note on the times.** None of these is measured. The only measured inputs are the spec's single-board times and the 900 s and 3,600 s timeouts of R1-S2a. Do not quote the table in a release note.

## Which machine

Three kinds of fact need three kinds of machine.

1. **Correctness** (completion by KiCad's count, new DRC codes, determinism, existing copper, intent scores, contract byte sizes, synthetic rows): the same on any machine, so the lane run on the Mac decides them.
2. **Speed rows** (`seconds`, `lay_ms_per_conn`, `first_copper_ms`, cancel latency, repair time): "loaded-machine timings are indicative only" (the owner's rule on benchmarks). A speed row blocks a merge only when it was measured on a quiet machine (`slots-paused` set, no other lane building, `--repeat 3` median) and the median is over the target by more than 15 %. A red speed row on a loaded machine is re-run once on a quiet one before anyone is blocked.
3. **Published numbers** (release notes, the stage table): from the one authoritative machine. **Recommendation (owner decision 1): the Windows PC with the `perf` build**, as R0d recommends and as the audit's `perf-pf-router.md` numbers were taken; the Mac numbers of the spec's table are the "today" column, re-measured on the PC in the first sign-off so that every column shares a machine. Cross-machine determinism: the sign-off run does the same row on both and compares `file_sha256`; they must be equal (the router is single-threaded and deterministic by design: a difference is a defect, probably in an unordered map).

## What blocks a merge

A merge into `v02` is refused when any of these holds in the merge run:

1. A ledger row that has a `last_green` at this stage or an earlier one is red. (A row that was never green does not block; it keeps its package open.)
2. `drc_new > 0` on any row: a KiCad DRC code that the stripped baseline did not have.
3. Two runs of `ecc83`, `sonde` or `pic_programmer` differ in `result_hash` or file bytes (`--determinism`).
4. `existing_copper_changed > 0` on a run with default arguments, or on a run with keeps (R1-S10a).
5. `overclaim > 0`: the router says complete, KiCad says some connection is open (R1-S2a).
6. `intent.false_hard > 0` on any labelled board (R1-S4a).
7. A contract byte cap is exceeded or a schema test fails (R1-S11a).
8. A speed row is red on a quiet machine by the rule above.
9. The ledger file changed in the diff without the orchestrator's approval (step 6).
10. The usual: `cargo check --workspace --all-targets`, the xtask checks, and a failing test (which becomes the first task of its lane, `AGENTS.md` "Prototype mode").

What does not block a merge: a row marked stage C; a row of a package that is not yet merged; a head-to-head result (nightly, report only); the review pack (a human gate, at sign-off).

## Sign-off conditions

**Stage A (correct, fast, measured).** The merge run is green for the stage A rows of the ledger (R1-S2a step 8): every existing row not worse than today; `ecc83` 100 % in 0.3 s or less; `sonde` 96 % or more in 1.0 s or less with a byte-identical rerun; `StickHub` partial walk at least 3 times faster (20 s or less); `vme.byte0` at least 6 of 9 in 10 s or less; `jetson` 12 nets in 2 s or less; `vme` and `thor` `lay_ms_per_conn` at most 5; cancel at most 200 ms on every row; 0 self-crossings; first copper at most 3 s. Release notes MAY claim: a deterministic native router, faster partial routing, `.kicad_dru` area rules honoured, instant cancel with a clean checkpoint. MUST NOT claim: whole-board 4-layer or larger, automatic circuit intent, BGA escape, matched pairs, or a keepable whole-board layout (spec 10.3).

**Stage B (intent, planes, trust, clean 2-layer).** Stage A holds; the stage B rows are green (R1-S2a step 8): T1 100 % in 5 s or less with 0 DRC and the quality rows of R1-S2b (`acute_junctions` 0, `bend_count` and `courtyard_diagonal_crossing_mm` within 1.25 times the designer, `dfm_margin_median` at least 1.35, `via_in_pad` 0, `tombstone_new` 0); `synth_hv_creepage` 0 errors; plane rows (`zone_pads_unconnected` 0 on `sonde` and `StickHub`); local repair 2 s or less with 95 % untouched on `pic_programmer` and `sonde`; intent labels at 0.95 precision and recall on the held-out split with `false_hard` 0 (or the report says "labels unreviewed", R1-S4a owner decision 2); the contract rows; partial rows on any board green with no new DRC code. The stage B review pack (R1-S2d, two T1 boards, at least three judges) passes by its rule. Release notes MAY claim: the schematic and board intent engine, zones staying filled, high-voltage spacing, non-destructive trust with keep and local repair, keepable small and medium 2-layer boards, partial routing on any board. MUST NOT claim: whole-board dense 2-layer (`StickHub`, `multichannel_mixer`), whole-board 4-layer to 12-layer, BGA escape, matched high-speed pairs or DDR4 (spec 10.3).

**Stage C (later version).** All rows; the eight-board blind gate of spec 10.1; the Freerouting head to head. Not part of this release.

## Who reviews what

Neon reviews each algorithmic step before the orchestrator merges it: R1-S1a to R1-S1d, S1c, S3a, S3b, S3c, S4a, S4b, S5a, S5b, S9a, S9b, S10a, S10b, S10c, S11a (the mapping table), the ledger columns of S2a, the metric definitions of S2b, and the numbers of R1-X1. The orchestrator alone reviews R1-S2c, R1-S2d's pack, R1-S11b (with the snapshots against `docs/design-bar.md`) and this package. The human gate (judges on the blind pack) is the owner's to arrange; a stage does not ship on proxies alone (challenge 1).

## Work, in order

1. **Write the page** `docs/bench/router.md` section "Running the suite" from the three runs above (R1-S2a writes the rest of the page at its end).
2. **Name the machine.** The owner answers decision 1; the first sign-off run records on that machine and writes the "today" column from it (R1-S2a step 10 ran on the Mac: both are kept, each row has its `machine`).
3. **The quiet-machine procedure**, as text on the page: `echo "benchmark" > ~/kelvin-build/slots-paused`, wait for running lane builds to finish (`ls ~/kelvin-build/slots`), run, `rm ~/kelvin-build/slots-paused`; on the PC, no other stream's cargo or `kicad-cli` running (the page says how to check). A record from a loaded machine has `quiet: false` in its `identity` (the harness reads the load average and the count of slots in use; add the two fields if R1-S2a did not), and `check` prints speed rows from such a record as "indicative", never red.
4. **Merge-time order of the router packages** (so that lanes do not collide in `pcb_route_auto.rs` and the harness): R1-S2a, then R0a, R0b (R0 lands before R1's engine packages), R1-S2b, R1-S2c, R1-S1d, R1-S1a, R1-S1b, R1-S1c, R1-S3a, R1-S3b, R1-S3c, R1-X1, R1-S2d; stage A sign-off; R0e, R0c, R1-S4a, R1-S4b, R1-S5a, R1-S5b, R1-S9a, R1-S9b, R1-S10a, R1-S10b, R1-S10c, R1-S11a, R1-S11b; stage B sign-off. Packages with no file in common may run in parallel lanes (R1-S1d with R1-S2b; R1-S4b with R1-S5a after R1-S4a; R1-S9a with R1-S10a).
5. **Wire the merge run** into the orchestrator's merge routine as one script (`~/kelvin-build/router-merge-run.sh`, outside the repository, like `lane-gate.sh`) that sets the pause file, runs the merge run, removes the file, and prints the blocking list of the previous section.
6. **The ledger diff check** (`xtask/src/router_bench/gate.rs`, `cargo xtask route-bench check-ledger --base REV`): compares `xtask/checks/router-targets.tsv` with its version at `REV` and prints every changed target, stage column, `op`, and removed row; exits non-zero on any change that loosens a target (a bound moved the easy way, a row moved from `stage_b` to `stage_c`, a row removed) and zero for a tightening, a new row, or a `last_green` raise by `record`. The test, kind "guards a contract" (the ledger is the promise): `loosening_a_target_fails_the_check`; mutation: treat all changes as tightening; fails.

## Proof

- The check of step 6 and its test.
- A dry run of the three runs on the untouched tree after R1-S2a: the printed total times replace the estimates above, written into this page with the date and the machine.
- The first merge of a stage A package after this page exists shows the blocking list in its report.

## Out of scope

- The harness itself (R1-S2a), the metrics (R1-S2b), the boards (R1-S2c), the head to head and the pack (R1-S2d).
- Continuous integration hosting: the owner decides when the sign-off run happens (R0d said the same: it needs the PC and hours).
- Stage C sign-off beyond naming it.

## Owner decisions

1. **Which machine publishes the numbers.** Recommendation: the Windows PC, `perf` build; the Mac for everything that does not depend on speed. Default without an answer: the PC, as stated.
2. **Who arranges the human judges** for the stage B pack (R1-S2d). Recommendation: the owner and two engineers of the owner's choosing; default without an answer: the stage B sign-off waits, and the release notes carry no keepability claim.
3. **Whether a stage ships when a stage row is red on the authoritative machine but green on the Mac.** Recommendation: it does not ship; the row is moved to the next stage only by the orchestrator with the owner's yes, and the release notes then do not claim it.

## Dropped

Nothing.
