# Idle working set and MCP counts

`tools/ax/idle_memory.py` is ready for the PC. No memory number has been measured yet. The reference is `docs/progress/v02-bench.md`, "App at rest": `kelvin mcp` 240 MB, `pcbnew` 594 MB, median of 3, board loaded, no view.

## Run on the PC

Git Bash, from the repository root. Set `S` to your stream and `KELVIN` to a `perf` build of the revision you want to report. The script builds nothing.

```sh
S=<stream>
KELVIN=C:/kelvin-build/target-$S/perf/kelvin.exe
export TMP=C:/kelvin-build/tmp-$S TEMP=C:/kelvin-build/tmp-$S
export KICAD_CLI=D:/KiCad/bin/kicad-cli.exe
C:/Python314/python.exe tools/ax/idle_memory.py --kelvin $KELVIN --out $TEMP/idle.json 2>&1 | tee $TEMP/idle.log
sh C:/kelvin-build/user-files-check
```

`KICAD_CLI` only tells Kelvin where the stock libraries are. The script never runs that program.

Expect about 7 minutes (6 samples at 60 s each, plus board copies). Detach it if your shell has a shorter limit. `--out` must not exist. Exit code 0 means both MCP counts and 3 pairs are complete.

The defaults are `D:/KiCad/bin/python.exe`, `C:/kelvin-build/bench/boards/jetson-agx-thor-baseboard`, `C:/kelvin-build/kicad-config` and `C:/kelvin-build/kicad-cache`. The last two are set only for the two memory processes.

## What it does

- Each process gets a fresh copy of the board under `TEMP`, deleted afterwards.
- Kelvin: `kelvin mcp`, then the `open` tool. A reply with `isError` or `load_errors`, or without positive part and track counts, fails the run.
- KiCad: `pcbnew.LoadBoard`, then positive footprint and track counts.
- The sample is taken 60 s after process start. A load that takes more than 45 s fails the run.
- A pair counts only if both sides loaded and agree: parts = footprints, tracks + vias = `GetTracks()`. Up to 5 attempts for 3 pairs.
- A failed run has an error and no memory field. With fewer than 3 pairs the medians are `null`.
- The JSON holds every attempt (working set, peak, private bytes, load and sample times, versions), the SHA-256 of the binary and board files, the paths and each `tools/list` page.

## Checked on the Mac (2026-12-16)

MCP counts, following `nextCursor` to the end:

| Mode | Tools | Unique | Pages | Reply bytes | `v02-bench.md` |
| --- | ---: | ---: | ---: | ---: | --- |
| default | 4 | 4 | 1 | 3,823 | 4 tools, 3,179 B |
| `--full-tools` | 686 | 686 | 22 | 783,724 | 670 tools, 660,141 B |

These come from a pinned copy of `~/kelvin-build/target-tokens16/debug/kelvin`, SHA-256 `60ec6a0b5a4cd7a306a68163c8da77432fa689061b49a597e7ed969e421f91bb`, server version 0.2.0. Its source revision is unknown, and it was rebuilt while this work ran. Take publishable counts from the PC run.

The memory path ran with the sampler replaced by a stub, KiCad 10.0.7 and a scratch copy of the demo board:

| Case | Result |
| --- | --- |
| good board | both loaded: 1,125 parts and footprints; 22,151 tracks + 3,235 vias = 25,386 |
| 0.2 s load timeout | no number, medians `null`, exit 1 |
| corrupt board | no number on either side, exit 1 |
| interpreter that exits at once | no KiCad number, exit 1 |

The user's KiCad preferences on the Mac did not change. No process was left running.

## Limits

- The Windows sampler (`GetProcessMemoryInfo`) has not run. The first PC run is its first test.
- The original `mem.sh` is not in `~/kelvin-build/tmp-bench` on this Mac. The method here follows the text of `v02-bench.md`, so the open sequence or sample instant may differ from the first measurement.
- MB in the script's summary is MiB (2^20). The JSON also has bytes.
- The script cannot tell a `perf` binary from another profile. Check the path you pass.
- Only the headless rows are covered. The app row (1,523 MB) needs a view and is not measured.
