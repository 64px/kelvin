# Speed scoreboard

## 17 December 2026 measurements

The [scoreboard](scoreboard.md) and [raw timings](scoreboard.json) cover the Windows performance build at `94b3c4699`. This was a development snapshot. The website commit publishes the measurements separately from the code that produced them. Use the [binary hashes, CPU samples, idle memory runs and MCP page counts](../audit/2026-12-16/round4/timing-r4-1217.json) to identify that build. The [Mac mini frame traces](../audit/2026-12-16/sweeps/frame_cpu.json) measure CPU time on a separate build.

The [website inputs](../../site/measured.json) record the commands for [idle memory](../../tools/ax/idle_memory.py) and [frame statistics](../../tools/ax/frame_cpu.py). The [agent token comparison](../ax/agent-tokens.md) came from a separate eight-task run on macOS. Run `node site/scripts/measured.mjs --check` from the repository root to check the website against those inputs and the scoreboard.

### How to interpret this run

The CPU samples in the 30 seconds before the run averaged 4.45% and peaked at 9.41%. They describe the start of the benchmark. We did not record background load continuously.

KiCad ran first in every timed whole-process pair. Both programs had a warm-up. We cannot separate any effect of run order, such as filesystem caching, from the measured difference. The machine had a partial KiCad 3D model installation. Rendering and 3D export timings apply to the models available on that machine.

We calculated the median speedup from 106 whole-process comparisons. We kept 15 in-process measurements and 17 estimates separate. For example, the peak ERC ratio uses the difference between two KiCad timings. Subtracting nearly equal measurements can amplify small timing variations. Use the whole-process rows to estimate how long a command will take.

The Jetson IPC-2581 export timed out in KiCad and the Video STEP export exited with an error in KiCad. Neither row contributes a speedup.

Of the 138 timed comparisons, 121 rows reported at least one count in common, such as files or zones. All 217 shared counts agreed when excluding byte sizes. Of the 106 rows reporting byte sizes on both sides, 31 differed. Timing and counts alone cannot establish that the outputs are equivalent.

## Repeating the comparison

- Command (one line, from the repository root): `TMP=C:/kelvin-build/tmp-bench TEMP=C:/kelvin-build/tmp-bench CARGO_TARGET_DIR=C:/kelvin-build/target-bench sh -c 'cargo build --profile perf -p kelvin-cli -p xtask && cargo xtask bench --runs 3 --timeout 600 --quiet-check'`. It writes `scoreboard.md` and `scoreboard.json` in this folder. The bench refuses to run when `target-bench/perf/kelvin.exe` or `perf/xtask.exe` is absent or older than the newest file of its sources (modification times, so an uncommitted edit counts).
- For a website run, check 30 seconds of idle CPU before starting. Keep other jobs off the host until timing and memory measurements finish. Preserve the samples, the revision and the hashes of both programs. The process scan at startup alone cannot establish that the host stayed quiet.
- Both programs receive the same private settings and cache directories for this run. Kelvin copies the stock symbol and footprint tables from the KiCad installation. Check the output counts, including violations, before comparing times. An empty table can turn library lookup failures into extra work on one side. Check the complete JSON with `node site/scripts/measured.mjs --check` after regeneration.
- Boards: `C:/kelvin-build/bench/boards/<name>`, copied once from `D:/kelvin/ref/kicad/demos` (a folder with `.bench-copy-complete` is not copied again). Program: `xtask/src/bench.rs`; KiCad's phase timers: `xtask/fixtures/bench/pcbnew_phases.py`.
- Small cut: `cargo xtask bench --board pic_programmer --job "pcb drc" --runs 1`. `--job` and `--board` match a part of the name; `--job phase` runs only the phase rows; `--timeout SECONDS` (default 600); `--quiet-check` refuses to start while another `rustc`, `cargo` or `kelvin*.exe` process runs. A cut writes to `$TMP/scoreboard.md`, not to this folder.
- A whole run takes longer than 600 s. Run it outside cargo when a time limit applies: `sh xtask/fixtures/bench/run-bench.sh` sets the environment of `.cargo/config.toml` and starts `target-bench/debug/xtask.exe bench`. `--reuse <scoreboard.json>` keeps the `process` rows of an earlier run and measures the rest.
- Each job and side runs once as a warm-up before the timed runs; the warm-up is not counted. A side whose warm-up times out has no timed runs and is marked as a timeout. A `derived` row whose difference is zero or less has no KiCad time and prints n/a, with the reason in the notes.
