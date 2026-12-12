# 02 · Verify the fabrication ZIP

The December 12 audit recorded `FAIL archive-rejected result: true -> result: true`. The checker read the loose files even after a README replaced every ZIP member.

The CLI and agent house exports now reopen the ZIP, check the copper stack and compare every member with the staged export. The existing JSON report records BLAKE3 hashes for the saved board, project, rules, individual files and complete ZIP. Manufacturer files are unchanged. The agent reports board preflight, folder and ZIP separately. Its `ok` covers package correspondence, not DRC clearance. Plain folder exports have no ZIP. Old or stale house reports leave the ZIP unchecked and cannot pass. The report is a local record, not a signed attestation against someone replacing both report and package.

Only the fabrication reader enforces Kelvin's flat ZIP layout, 128 MiB input, 256 entries, 64 MiB per file and 256 MiB expanded. It checks local and central headers, names, CRCs and inflated lengths without extracting paths. Upload UI belongs to card 20.

## Evidence and remaining work

The overlap register and a new scan of related checkout heads and working diffs showed no competing edits to the three Rust files. `git diff --check` passed. Each changed Rust file parsed with `rustfmt --edition 2024 --emit stdout FILE >/dev/null`. No Mac build or runtime test ran. Root owns PC verification.

Run in the assigned offline seat with its scratch paths and candidate binaries. Copy the untracked audit replay from the owner's checkout if absent.

```sh
blaze test -p kelvin-engine fab_check
blaze test -p kelvin-plugins fab_check
blaze test -p kelvin-engine fab::bundle::tests
python3 docs/audit/2026-12-12/replay.py --kelvin "$KELVIN_BIN" --xtask "$XTASK_BIN" --stickhub "$KELVIN_REF/kicad/demos/stickhub"
"$XTASK_BIN" fab-export-compare drill
"$XTASK_BIN" gerber-export-roundtrip
```

Require nonzero test and comparison counts. Inspect the CLI replay for `archive-rejected result: true -> result: false`. The script only asserts the second value. Record other failures separately. The agent test changes a drill coordinate without changing the hole count, drops copper, duplicates a name and substitutes front for back copper. It also checks missing identity, a changed loose drill and a reopened same-size board edit.

For red runs, change one condition at a time and restore it after each run. In `bundle::verify_zip` replace the per-entry digest condition with `false` and rerun the plugin filter. The changed drill must pass incorrectly. Replace the revision comparison in `fab_check` with `true` inside `is_ok_and` and rerun. The reopened board must pass incorrectly. Remove the CRC comparison in `gerber/archive.rs` and rerun the engine filter. The forged CRC must be accepted. Restore all three conditions and rerun both filters for green. All mutations and runtime results remain pending.
