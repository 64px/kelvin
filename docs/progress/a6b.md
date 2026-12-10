# A6b simulation for agents

Branch t3/a6b. Package docs/plans/2026-12-09-release/A6b-simulation-for-agents.md.

## Step 1: the ngspice loader (crates/engine/src/sim/simulator/ngspice.rs)

- Found: Ngspice::locate_with(named) (ngspice.rs:431). Named path first (must be a file), then KELVIN_NGSPICE env (ignored when the name ends in .exe), then library_folders(None): the named path's parent, beside the exe (ngspice/bin, ngspice, exe dir), the KiCad install bin dir, then every PATH folder. Names: ngspice.dll (Windows), libngspice.dylib / libngspice.0.dylib (macOS), libngspice.so / .so.0 (Linux). The library is loaded once with libloading and ngSpice_Init runs with KiCad's callbacks; code models (spice2poly.cm folders) and spiceinit load at first use.
- A second run while one runs: no. run_with (ngspice.rs:452) holds the global INSTANCE mutex for the whole run, and OUTPUT/STARTED/FINISHED/EXITED are process globals. A second caller blocks on the mutex until the first run ends; concurrent runs do not happen. bg_run runs the analysis on ngspice's own thread, so a second KiCad-style run cannot share the library either.
- Missing: locate fails with NOT_FOUND "The simulator library, ngspice, was not found." (ngspice.rs:113); a present but unloadable library fails with "Unable to load ngspice shared library. Please check your install." Both surface through run_simulation_of (queries.rs:123) as CommandError::Refused. The sim verb maps them to a normal error naming the fix, never a panic.
- Cancel: Loaded::wait polls the cancel AtomicBool every 5 ms (ngspice.rs:405), then halt() sends bg_halt until ngspice stops (10 ms loop, 30 s cap) plus a 500 ms settle. Stop latency is about 0.5 s plus ngspice's own halt time; measured on the stopped-run test below.
- On this Mac ngspice is /opt/homebrew/lib/libngspice.dylib (not on the locate path); the tests pass it through the new ngspice argument of kelvin.sim.run. .cargo/config.toml sets KELVIN_NGSPICE to a Windows .exe, which locate_with ignores off Windows.

## Decisions taken while building

- Permission: kelvin.sim.run requires schematic.read, and programs.open without a session level; with a level it requires level project (policy_gate.txt already lists every sim.* op at project, A7c). A plain programs.open requirement would make the verb level all, against the package sentence.
- Unknown signals: three nearest by case-insensitive edit distance, computed in sim.rs. names.rs similar (ax/names.rs:289, private) is substring-based and does not match V(ouT) to V(/out); it also truncates to five.
- Parts without a model: on a run error, refs whose exporter model type is None (SpiceExporter items, the sim_tuner pattern in queries.rs:200) are named in problems. sim.model_editor is a per-symbol editor (id required) and lists no parts.
- Cancelled runs return ok:false with cancelled:true and the last live partial reply bounded the same way, not a thrown error, so partial points survive. If halting ngspice took over 2 s the reply says so.
- SimRun gains an ngspice path field (step 1's fix names it) and detail (step 3 names it).

## Fixtures

- crates/plugins/tests/fixtures/sim-divider: V1 DC 4 V, R1 1k, R2 3k, label out. Hand value V(out) = 3 V.
- crates/plugins/tests/fixtures/sim-lowpass: V1 SIN 5 V 1 kHz, R1 1k, C1 159.155n, label out, .tran 1u 10m directive. Library symbols copied verbatim from xtask/fixtures/sim-rc.

## Stop timing (step 4 trap)

- a_stopped_run_ends_and_the_design_is_untouched on seat-eng: "stop took 617.5184ms" and again "stop took 627.6792ms" for a .tran 1n 100m run cancelled 400 ms in. Under 2 s, so the reply carries no ngspice-took note; the code adds one only over 2 s.

## Runs

- seat-mac check -p kelvin-plugins --all-targets: "Finished `dev` profile [unoptimized] target(s) in 44.41s" (seat-mac was then queued behind other lanes for ~25 min; the test runs went to PC seat-eng, case 2 there too, after a df peek showed 41 GB free on C).
- seat-eng test -p kelvin-plugins --lib (3 named tests): "test result: ok. 3 passed; 0 failed"
- seat-eng test -p kelvin-plugins --lib -- a_stopped... --ignored: "test result: ok. 1 passed" (twice; stop 618 ms and 628 ms)
- seat-eng test -p kelvin-cli --bin kelvin -- a_sim_run_plan_step...: "test result: ok. 1 passed"
- Breaks, each seen FAILED then restored: divider value forced to 0 (panicked at value assert), downsample first-64 (panicked at last-point assert), nearest returns nothing (panicked: problems lacked V(/out)), cancel flag not passed to ngspice (failed after 30.70 s at the 30 s timeout).
- Independent fixture probe with the seat's older kelvin binary: `kelvin sch sim --command .op` on sim-divider printed "V(/out): 3V"; lowpass .tran CSV starts at 0 and rises.
- node --check crates/plugins/src/prelude.js: ok. No comment lines in sim.rs; 544 lines.

## Remaining

- done/A6b.md and commits. Batch to run: full kelvin-plugins suite (this lane ran only the named tests per EXECUTION section 4), kelvin-app check (untouched), recipes/engine ax tests for the two new rows.
