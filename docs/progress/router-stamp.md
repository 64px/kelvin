# Router clearance measurements

## 13 December 2026, Windows

Keep the same-net cache correction in 83e853b76. Leave the exact-stamp experiment in 22ec7d70c off the release branch. The two boards matched, and these shared-machine timings give no reason to ship the extra geometry paths.

The control was 8697a6f0a. Both binaries used the perf profile and KiCad 10.0.8. The driver checked the stripped project hash before each trial. The copper hash, saved file SHA-256, completion, existing copper, stamped cells, cache hits and misses matched within each pair. No trial added a DRC violation or claimed a connection that KiCad left open.

| Row | Open after | Control stamp | Trial stamp | Control total | Trial total |
| --- | ---: | ---: | ---: | ---: | ---: |
| VME Byte0 | 8 of 9 | 13.670 s | 13.477 s | 130.167 s | 126.539 s |
| StickHub | 23 of 128 | 223.193 s | 222.831 s | 398.890 s | 404.540 s |

One paired observation per board, with other seats busy. No release or speed verdict. The StickHub target is 3 seconds of stamping. Its 178,804 tile hits and 128,440 misses leave substantial work on each miss.

The exact-boundary mutation changed a strict comparison to allow equality and counted 13 cells instead of 9 at a 50,000 nm pitch. The restored stamp and arc tests passed. The paired diagnostic and full JSONL records are under `~/kelvin-build/release-exec/studio/route/` in `pc-stamp.log`, `pc-parity.log`, `vme.byte0.ab.jsonl` and `stickhub.ab.jsonl`. The independent pitch instrumentation is on `experiment/route-pitch-1213` and still needs its own mutation, parity and timing runs.
