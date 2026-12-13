# 01 Restore safety

The 12 December replay recorded a passing control and two failures. Recovery deleted notes in _restore_temp and overwrote the A3 edit. The CLI now keeps the offered head and Git blob IDs, including absent paths. It checks the offer under the history lock before the backup commit and checks disk again after extraction. The app keeps its existing entry point for card 14.

Restore reserves staging and backup directories with create_dir. Its Git index lives inside staging. Atomic copies and a reverse list of attempted replacements replace the shared discard directory. Rollback keeps the originals and reports their folder. A process killed mid-batch can leave a partial set, with originals in _restore_backup_* and the draft in history. The history lock cannot exclude an outside editor racing the final copy.

The overlap scan covered 33 paths in 68 checkouts with no conflicts. git diff --check and rustfmt --edition 2024 --emit stdout on the four Rust files passed. No local build per seat rules. PC proof pending with the private offline settings and disposable fixtures.

```sh
blaze test -p kelvin-engine --lib restore
blaze test -p kelvin-cli --bin kelvin recovery
python3 docs/audit/2026-12-12/replay.py --kelvin "$KELVIN_BIN" --xtask "$XTASK_BIN" --stickhub "$KELVIN_REF/kicad/demos/stickhub"
```

Require nonzero test counts and PASS for restore-control, restore-collision and restore-stale. On a disposable seat run the parent for the two replay failures. Mutate restore_offer to call restore_commit_leaving directly, omit rollback of absent originals, then separately change the rollback failure message to success. Run the restore filter after each mutation and require its corresponding stale, interrupted or failed rollback regression to fail. Restore the code and repeat. Card 14 should carry the same checked offer through app state.
