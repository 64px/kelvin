# fab deadlock on two or fewer Rayon threads

Scope: the fix and its proof. No version bump, no release packaging.

## Bug

`kelvin pcb fab ... --preset jlcpcb` hangs at 0 % CPU when Rayon has 2 or fewer threads
(`RAYON_NUM_THREADS=1` and `=2` hang, `=4` finishes in about 1 s on `pic_programmer`).
Every hosted GitHub runner has 2 CPUs.

Cause: `fab::bundle::export` runs on a global Rayon worker and calls `fill_all_zones`. `run_dag`
parks that worker in `std::thread::scope` until its `kelvin-zone-fill` std threads finish. A zone
thread calls `cache_fill_triangulation`, which runs a `par_iter` on the global pool
(`Threads::Pool` in `geom/shape_poly_set/triangulate.rs`). Every global worker is blocked in the
scope, so nobody runs the job.

## Fix

`first_pass` (`crates/engine/src/pcb/zone_fill/mod.rs`) runs `cache_fill_triangulation` inside
`inner_pool().install(..)`, like every other nested parallel step of a zone job.

Rejected: installing the whole zone job in the inner pool (in `run_dag` or in `work`). A worker
blocked in a join on the inner pool steals other install jobs, so whole zone fills would nest on
one stack again, which 96b6926ce removed, and it breaks the test
`a_zone_waiting_on_the_inner_pool_never_runs_another_zone_on_its_stack`.

Audit of every other `par_*` / `join` reachable from a zone job (`fill_single_zone`):

| Site | On a zone thread? |
| --- | --- |
| `copper.rs:462` knockouts | inside `inner_pool().install` |
| `copper.rs:575` different-net zone clearances | inside the `install` of `copper.rs:659` |
| `copper.rs:660` `rayon::join` | inside that `install` |
| `connect.rs:107` | inside `install` |
| `hatch.rs:308` | only `refill_zone_from_cache`, called on the caller thread by `mod.rs:944` |
| `flashing.rs` | `fill_traced`, before and after the DAG, on the caller |
| `mod.rs:485,489,513` | `BoardIndex::new` and the successor graph, before `run_dag`, on the caller |
| `cache_fill_triangulation` (`mod.rs:~535`) | was on the global pool: the bug, fixed |

The refill path (`mod.rs:944`) calls `cache_fill_triangulation` from a `par_iter` on the caller,
not from a zone thread, and is unchanged.

## Proof

Test: `pcb::zone_fill::tests::a_fill_that_runs_on_the_only_global_rayon_worker_finishes_instead_of_hanging`.
It starts its own binary with `RAYON_NUM_THREADS=1`, which fills `demos/pic_programmer`
inside `rayon::join` (so on the only global worker, as `fab::bundle::export` does), and kills
the child after 120 s.

Fail on the old code, pass on the new (PC, seat `seat-eng`, debug profile, 2026-12-18):

| Code | Result |
| --- | --- |
| `mod.rs` without the `install` (HEAD~1) | FAILED: `the fill hung for 120 s on one rayon thread`, finished in 120.04 s |
| with the `install` | ok, 1.0 s (0.9 s for the child fill) |

A first version of the test used `qa/data/pcbnew/zone_filler`. It passed on the old code too: the
hang needs a zone fill with at least two polygons (the `par_iter` of `triangulate.rs:82` splits
once on a 1-thread pool), so the test fills `demos/pic_programmer`.

The other four tests of `zone_fill::dag` (`a_zone_waiting_on_the_inner_pool_never_runs_another_zone_on_its_stack`,
`an_inner_pool_thread_has_room_for_the_fills_of_every_zone_thread_nested_on_it`, panic and order tests) pass on the fixed tree.

### Runs of the built CLI

Debug build of `kelvin` on the Windows PC, copies of the KiCad demos, every run under `timeout`.
Seconds are indicative: other lanes built on the PC while these ran, and the 1-thread jetson `fab`
overlapped a cargo build of this seat.

| Board | Command | Threads | Fixed | Old (without the fix) |
| --- | --- | --- | --- | --- |
| pic_programmer | fab jlcpcb | default | exit 0, 13.2 s | exit 0, 12.7 s |
| pic_programmer | fab jlcpcb | 2 | exit 0, 12.7 s | HANG, killed at 90 s (exit 124) |
| pic_programmer | fab jlcpcb | 1 | exit 0, 14.6 s | HANG, killed at 90 s (exit 124) |
| pic_programmer | drc --refill-zones | default / 2 / 1 | exit 0, 1.1 / 1.4 / 1.8 s | exit 0 at 2 and 1: 1.6 / 1.7 s |
| video | fab jlcpcb | default / 2 / 1 | exit 5, 21.8 / 30.4 / 46.6 s | default: exit 5, 20.7 s |
| video | drc --refill-zones | default / 2 / 1 | exit 0, 6.8 / 8.3 / 15.6 s | not run |
| jetson-agx-thor-baseboard | fab jlcpcb | default / 2 / 1 | exit 5, 74.1 / 160.1 / 352.8 s | default: exit 5, 71.2 s |
| jetson-agx-thor-baseboard | drc --refill-zones | default / 2 / 1 | exit 0, 22.9 / 70.4 / 137.7 s | not run |

Exit 5 of `fab` is a failed preflight row with all files written (documented in `kelvin pcb fab --help`);
the old build gives the same exit code on the same boards.

`pcb drc --refill-zones` does not hang on the old build: the DRC job fills on the calling thread, not
on a global worker. Only the fab bundle (`fab::bundle::build` -> `rayon::join` -> `export`) puts the
fill on a global worker.

### Output identity

`fab` output directory of the fixed build at default threads against the old build at default
threads, and against the fixed build at 2 and 1 threads, every file except the zips and
`*-report.json` (their hashes follow the Gerber dates), with the creation timestamps replaced by
`DATE` (every Gerber, drill and job file carries one; two runs of the same binary differ by it):
identical for all three boards (18, 20, 26 files). The `drc.rpt` files of the fixed build are
identical across 1, 2 and default threads on all three boards (timestamps replaced), and the old
build's 1-thread `pic_programmer` report equals them.

### Oracle gate

`cargo xtask zones-compare <board>` (refill with the port against KiCad's refilled copy, polygon by
polygon), on the build with the fix: `demos/pic_programmer` 1 of 1 zones equal; `demos/video` 2 of 2;
`demos/jetson-agx-thor-baseboard` 125 of 125; `qa/data/pcbnew/zone_filler` 1 of 1;
`qa/data/pcbnew/notched_zones` 5 of 5; 0 different, 0 open.

### Not proven

- Linux (WSL) and macOS runs: only the Windows PC build ran. The cause (a global worker blocked in
  `thread::scope`) is platform independent, and the macOS reproduction of the report was not
  repeated against the fixed build.
- The whole-corpus `zones-compare`, `roundtrip` and the full test suite did not run (not needed for
  a scheduling change that leaves the output as is; the fab identity above covers three boards).
- Timings above come from a debug build under load, not from a release build.
