# 04 · Missing connections

At 27f9ec1ac an empty search extended the path vector by zero entries. The next item searched again. The StickHub audit timed two different rules at 0.86 and 0.07 seconds. Those numbers cannot establish a speedup.

The cache now keeps each ordered expression pair with its paths, including an empty vector. A rebuild replaces the pad index. A late search can populate only the same index and routing mode. The lock stays outside traversal. The index preserves footprint and pad order and visits the numbered name before the reference.

Local checks passed with `git diff --check` and `rustfmt --edition 2024 --emit stdout crates/engine/src/pcb/connectivity/from_to_cache.rs >/dev/null`. An offline Python model compared 81 pattern pairs over 12 pads with duplicate names. The ordered matches agreed. This checks iteration order only. The overlap scan found neither assigned path in 71 checkouts.

## PC proof pending

Run `blaze test -p kelvin-engine --lib from_to_cache` on the batch seat. For red, add `!paths.is_empty() &&` before `Arc::ptr_eq` in keep. The disconnected pad test must lose Some(0). Restore, replace the pointer check with true and rerun. The late miss must hide the restored connection. Restore and rerun all three tests.

On a disposable StickHub copy put this in StickHub.kicad_dru.

```text
(version 1)
(rule "test_one_connection"
 (condition "A.fromTo('U1-3','R8-2')")
 (constraint length (max 1000mm)))
```

Run `KELVIN_DRC_TRACE=1 "$KELVIN_BIN" pcb drc --format json -o "$OUT/$run.json" StickHub.kicad_pcb 2>"$OUT/$run.trace"` with 27f9ec1ac and the candidate on identical inputs. Alternate order for 30 warm pairs after cold starts. Keep raw length times, p50, p95, worst and peak memory. Compare complete ordered violations, unconnected and schematic parity lists. Repeat on a copy with R8-2 reassigned to /LED1 and routed to U1-3, then undo both edits and repeat. With max 0.001mm confirm the original R8 misses and R7-2 reports 1.422 mm on both builds. No Mac build or speed claim.
