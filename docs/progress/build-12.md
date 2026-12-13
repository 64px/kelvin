# 12 · Connection guide baseline

Keep the KiCad sort. The audit found no timings for this path. The original examines three slots, skips a shared zone without replacing its slot and keeps the last successful segment pair. A different order can move a guide.

The test build records each sort on its owning net. Run 0 records the complete ordered guides and pair counts for each sort. The tie flag includes a tie across slots three and four. The shared flag covers the first three slots. Runs 1 through 30 rebuild from the same file and compare every guide to run 0. Each run reports elapsed connectivity time and the sum of sort times across workers. Those workers overlap. Dividing those times does not give a wall time fraction.

## PC proof pending

On the assigned offline seat set BOARD to a disposable filled board and OUT to scratch. Repeat for several island-heavy demo and QA boards, with a distinct NAME per board.

```sh
blaze test -p kelvin-engine --lib ratsnest
KELVIN_GUIDE_REPORT="$OUT/$NAME.log" KELVIN_GUIDE_BOARD="$BOARD" blaze test -p kelvin-engine --lib ratsnest_zone_sort_baseline -- --ignored
grep '^run ' "$OUT/$NAME.log"
grep '^guide ' "$OUT/$NAME.log" >"$OUT/$NAME.guides"
grep '^net ' "$OUT/$NAME.log" | sort | uniq -c
```

Require one ignored probe actually run, 31 rows and nonzero calls. Include equal distances, shared zones and 0 to 2 pairs. Report missing coverage. For red, make edges mutable and reverse edges on run 1 on a board with distinct guides. Restore and rerun. Save raw samples, cold start, warm p50, p95, worst and peak memory. If sorting costs little, stop. Otherwise test an isolated candidate against identical inputs, alternate runs and compare with `cmp "$OUT/base.guides" "$OUT/candidate.guides"`. Require exact endpoint order and repeatable elapsed savings before any production change.

Local checks passed with `git diff --check` and `rustfmt --edition 2024 --emit stdout crates/engine/src/pcb/connectivity/ratsnest.rs >/dev/null`. Removing test blocks and normalizing whitespace and trailing commas reproduced 4170e7634's production source. No PC measurements yet.
