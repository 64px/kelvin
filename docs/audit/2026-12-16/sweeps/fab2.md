# R2-05: preflight proof for plain and house delivery

State: implemented, **not compiled or tested**. This delegate ran no builds. STEP was not touched.

## Reproduced

With `tmp-tokens16/first-checked` (sha256 `f05cb5ad…`), offline, on a small board and empty schematic in the session scratch folder:

| Case | Old result |
| --- | --- |
| Plain `deliver`, then `fab check` | `board_preflight: unchecked` |
| `jlcpcb` `deliver`, then `fab check` | `board_preflight: passed`, copied from the report |
| `fab check` on a loose `jlcpcb` export of a board with two overlapping nets | exit 0, `board_preflight: passed` (by code, the report field covers house board rules only) |
| Track added after a plain delivery | exit 0, `ok: true` |
| Gerber and `delivery.json` hashes rewritten, then `deliver` again | `delivered: true`, `status: reused`, `readiness: ready` |

## Contract now

- `fab check` never takes "passed" from `-report.json`. A report that says "failed" still fails.
- A folder with `delivery.json` is proven afresh: the saved design is exported again, into a temporary copy, with the recorded options; every fabrication file and ZIP member must match, ignoring only the timestamp on date lines; DRC, ERC, parity, outline and the house checks run on the saved design. The record supplies replay options only.
- `board_preflight` is `passed` only when files match and no row fails. Mismatch: `unchecked` plus `delivery_differs`. A real failed row: `failed` plus `board_preflight`. Only "not checked" rows, or an export that cannot run: `unchecked` plus `preflight_incomplete`. Bad record: `receipt_unreadable`. All four problems make `ok` false.
- `deliver` reuse needs the same proof, and returns the fresh preflight rows instead of the recorded ones. A first delivery is unchanged and runs DRC once.
- A folder without `delivery.json` (loose `kelvin.fab` or `pcb fab`), plain or house, reports `unchecked`. This is a behaviour change for loose house bundles.
- An unsaved design gets no proof.

## Changed

| File | Change |
| --- | --- |
| `crates/plugins/src/export/fab_check/receipt.rs` | new: proof, comparison, 6 tests; `unsaved_problem` and `matches_saved` moved here |
| `crates/plugins/src/export/fab_check.rs` | calls the proof, drops the report's "passed" (980 lines) |
| `crates/plugins/src/export/fab.rs` | `rebuild`, plus `house_of`, `house_preflight`, `plain_outputs` shared with `fab` |
| `crates/plugins/src/export/delivery.rs` | reads the record's options, proves before reuse |

`crates/cli/src/delivery.rs` needed no change.

## Evidence

- Observed with the pinned binary: the table above.
- Determinism, pinned binary: `pcb fab` three times on copies of `pic_programmer`, `stickhub`, `video`, `interf_u` for `jlcpcb` and `pcbway`, and plain gerber, drill, position and BOM exports of `pic_programmer` and `video`. After masking date lines, no file differed. `oshpark` was not run.
- The new code itself has no run.

## To verify

```sh
cargo test -p kelvin-plugins fab_check
cargo test -p kelvin-plugins export::fab
cargo test -p kelvin-cli delivery
cargo test -p kelvin-cli --test fab_check
```

Then `cargo xtask file-size`, `dup-fn`, `swallow`, `dead-pub`, `comments`, and rerun `docs/audit/2026-12-16/round2/neon/probe.py`: R2-05 should report `passed` for the default delivery.

## Mutations to run (none has been seen to fail)

| Mutation | Test that must fail |
| --- | --- |
| `prove` returns `None` | `plain_and_house_deliveries_report_the_same_proven_preflight` |
| Drop the `!differing.is_empty()` branch | `a_delivery_from_before_a_copper_edit_no_longer_passes` |
| Map the report's "passed" to `passed` again in `fab_check.rs` | `a_rewritten_report_cannot_claim_a_passed_preflight` |
| Remove the `proven(...)` call in `publish_package` | `a_rewritten_file_and_record_are_neither_passed_nor_reused` |
| Drop the `not_run` branch | `a_record_beside_a_failing_or_unverifiable_design_is_not_an_approval` |
| `undated` returns its input | `only_the_export_date_is_ignored_when_files_are_compared` |

## Limitations

- A proof costs one export and one DRC, on every check or reuse of a delivery. Not timed.
- Plotted text that depends on the current day (`${CURRENT_DATE}`) makes an older delivery read `delivery_differs`.
- A project too large for `copy_design`, or one that cannot export from the copy, reads `preflight_incomplete`. Sheets outside the project folder are read from their original path.
- Report and preview PNGs are not compared. They prove nothing now.
- A record rewritten with other options, beside files that really are that export of the current design, verifies. Preflight still runs on the design.
- A loose export written over a flat delivery leaves the old record, so the check can report `delivery_differs`.
- Determinism with zone refill was checked through CLI exports, not through `rebuild`.

## For the parent (outside the owned paths)

1. `crates/plugins/kelvin.d.ts:785` and the help in `crates/ax/src/cli/fab_check.rs` say no new DRC runs and that export DRC status comes from the report. Both are now wrong for deliveries.
2. `crates/ax/src/cli/fab_check.rs:86` requires `zip_check: passed` for a full PASS, so a proven plain delivery still prints "PASS, not fully verified". Accept an unchecked ZIP when the folder has none.
3. `crates/engine/src/fab/bundle.rs:270` writes `board_preflight: passed` when DRC failed. Rename it or include every check.
4. Exporting through the pinned CLI writes `.kicad_prl` beside the board (seen for `sch export bom` and gerbers). The proof exports from a copy; delivery itself still writes it.
