# 13 · Offline claim validation

The recorded replay accepted all five bad sets. I generated the audit fixtures locally up to the subprocess call and counted 72 control records for 36 designs, 72 repeats for three designs, two models, 36 missing costs, one extra unpaired record and 36 duplicates. Rustfmt parsed both files and git diff --check passed. No binary ran here.

The claim now checks the two selected arms before computing statistics. It refuses duplicate keys, repeated designs, incomplete pairs, invalid spend or counts, and inconsistent models or tool versions. Baseline setup and grading exclusions stay out of the seed label. The runner and record format are unchanged. Optional build and client metadata can be absent across the whole control. This check cannot detect a pair missing from both arms without a manifest.

PC proof remains pending. Use the offline batch seat with the audit files staged from the owner checkout and both binaries from the candidate.

```sh
export KELVIN_OFFLINE=1
blaze test -p xtask bench_agent::claim
python3 docs/audit/2026-12-12/replay.py --kelvin "$KELVIN_BIN" --xtask "$XTASK_BIN" --stickhub "$KELVIN_REF/kicad/demos/stickhub"
```

Require PASS for claim-control, claim-repeats, claim-model, claim-cost, claim-missing and claim-duplicate. Record unrelated replay failures separately. For red, change the duplicate guard in claim_pairs to `.replace(record).is_some() && false`. Run `blaze test -p xtask a_complete_control_cannot_hide` and expect the duplicate assertion to fail. Restore and rerun. Separately remove model from the check_versions field list and expect the mismatched model assertion to fail. Restore before the green run.
