# The router benchmark

`cargo xtask route-bench` runs Kelvin's autorouter on real boards from nothing, on chosen nets, on small fixture boards, and with a stop or a moved part. KiCad's own design rule check judges the result. Every run writes one JSON record.

## Running it

| Command | What it runs |
| --- | --- |
| `route-bench whole` | whole boards, the `small` set unless you name `--set small|medium|large|xl|stop|nudge` (repeatable) |
| `route-bench partial` | chosen nets on `vme-wren` and `jetson-agx-thor` |
| `route-bench synthetic` | the six fixture boards in `xtask/fixtures/router/` |
| `route-bench check --stage A|B --from RUN.jsonl` | marks every ledger row green, red or n/a |
| `route-bench record --stage A|B --from RUN.jsonl` | raises `last_green` for the rows that are green now |
| `route-bench compare A.jsonl B.jsonl` | per row: completion, vias, length ratio, seconds, errors added |

Options of the three run commands: `--row NAME` (one row of the table in `xtask/src/router_bench/rows.rs`), `--board SUBSTRING`, `--repeat N`, `--timeout SECONDS`, `--args JSON` (merged over the row's router arguments), `--cancel-after S`, `--discard-after S`, `--determinism` (at least two fresh runs, compared), `--threads N` (with `--determinism`, the second run uses N threads), `--keep DIR` (keeps the routed and the designer's board), `--out-dir DIR`, `--no-kicad-drc`, `--require-release`.

Records go to `run.jsonl` and `summary.tsv` in the output folder (default: `router-bench` in the temporary folder). The runs need `KELVIN_REF`, `KICAD_CLI` and `KELVIN_KICAD_CONFIG`, as every `xtask` run does. A published number comes from an optimised build:

```
cargo run -q --profile perf --bin xtask -- route-bench whole --set small --set medium --repeat 3 --require-release
```

Each row runs in a child process. A run that passes its time limit is cancelled, and 60 seconds later it is abandoned and recorded with `timeout: true`.

## A whole-board run

1. The designer's board is checked once with `kicad-cli pcb drc --refill-zones` and the report is kept.
2. Every track, arc and via is deleted, the zones are filled again, and KiCad counts the open connections: `open_before`.
3. The router runs on the app's own path: `Engine::autoroute_input`, then `AutorouteInput::run` on a worker thread with the app's stack size, then `board.merge_autorouted` and a zone fill.
4. KiCad checks the result: `open_after` and the new violations.

A partial run deletes only the tracks and vias of its nets. A nudge run moves one footprint by 2 mm first and then routes the whole board again; it records the "today" repair value until local repair exists.

## What a record holds

| Field | Meaning |
| --- | --- |
| `identity` | schema, row, board, set, commit, `dirty`, build (`optimised` or `debug`), machine (OS, architecture, CPUs, RAM; no names), `kicad-cli` version, router arguments, repeat |
| `input` | board counts; the designer's tracks, vias, length and KiCad DRC counts; `open_before` (KiCad); `connections` (Kelvin, with skipped ones) |
| `kelvin` | the router's own report, as it is |
| `failures_by_reason` | failure texts with numbers, pads and net names replaced, counted |
| `kicad` | `open_after`; errors and warnings by type; `added_vs_designer`; `errors_added` (error types over the stripped board); `drc_new` (all types over the stripped board) |
| `completion` | `1 - open_after / open_before`, KiCad's counts; 1 when nothing was open |
| `completion_kelvin` | `routed / connections`, the router's claim |
| `overclaim`, `underclaim` | the router's `routed` minus what KiCad saw close; a run with `overclaim` over 0 fails every ledger row |
| `vias`, `length` | placed and designer vias; routed length against the designer's and against the straight-line floor |
| `worst_net_ratio` | the longest net against the designer's, among nets that KiCad sees complete |
| `time` | seconds of the router call, search time (field stamp and search), check time (the rest of the call except laying), per connection, peak live bytes of the call, bytes allocated, laying time per laid connection |
| `first_copper_s` | time to the first connection that the router reports done |
| `repeat` | `result_hash` (geometry), `file_sha256` (the saved board), `deterministic`, `threads_equal` |
| `stop` | after `--cancel-after`: the latency until the router returned, whether copper was kept, KiCad's new violations in it; after `--discard-after`: the latency |
| `existing` | kept copper that changed during the run |
| `nudge` | repair seconds and the share of copper on unrelated nets that changed |
| `timeout`, `error` | why a run has no result |

## The ledger and the stages

`xtask/checks/router-targets.tsv` holds one line per row and metric: today's value, the stage A and stage B targets, the designer's value, the last green value with its machine, and `stage_c` targets that nothing checks. `check --stage B` uses the stage B value, or the stage A value where B has none. It fails when a row with a `last_green` is red, when any row is overclaimed, and, with `--close`, when any row of the stage is red or not measured. `record` only ratchets forward.

## Which numbers count

Numbers from a debug build, a dirty tree or a run with `overclaim` are not published. Times are only meaningful from a quiet machine. The kept records say their hardware in `identity.machine`.
