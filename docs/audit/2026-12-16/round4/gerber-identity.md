# Gerber file name versus file function (kelvin.fab.check)

Status: source and tests written, nothing compiled or run. Root builds and runs the gates.

## Failure reproduced (reference binary, run only)

Synthetic two-layer project made for this task (`t.kicad_pcb`, one resistor, F/B mask, F silk), exported with `kelvin do ... kelvin.fab(...)`, job file removed, then `kelvin fab check`:

| Package edit | Reference result |
| --- | --- |
| `t-B_Mask.gbs` declares `Soldermask,Top`, front mask file present | `layer_duplicate` and `layer_missing: no Gerber holds layer B.Mask ... (expected t-B_Mask.gbs ...)`. It never says the `.gbs` file declares the wrong side |
| `.gts`/`.gbs` declare each other's side, `.gtl`/`.gbl` declare each other's side | `PASS`, `ok`, no problem, 6 gerbers "not flagged" |

The check only compared the set of headers with the board, so a fully swapped package could not fail.

## What changed

- `crates/plugins/src/export/fab_check/anomalies/identity.rs` (new): `identity_mismatches(reads, flags, copper_layers)`.
- `anomalies.rs`: `mod identity;` and one re-export.
- `fab_check.rs`: one loop after the per-layer loop (inside `if any_gerber`) that pushes each mismatch with `problem(..)` and `flag(..)`; `tests/identity.rs` module line; one import.
- `tests/identity.rs` (new).

Name evidence, per gerber file:
1. Protel extension: `gtl gbl gts gbs gto gbo gtp gbp`.
2. KiCad tail of the stem after the last `-`: `F_Cu B_Cu In<N>_Cu F_Mask B_Mask F_Silkscreen B_Silkscreen F_Silks B_Silks F_Paste B_Paste Edge_Cuts`. `In<N>_Cu` means copper position `L<N+1>`, `B_Cu` means `L<copper layers of the board>`.
3. Word tokens (split on non-alphanumerics, `solder mask`, `silk screen`, `paste mask`, `edge cuts` merged): a side word `top front bottom bot back` directly next to a kind word `copper cu mask soldermask silk silkscreen legend paste solderpaste edgecuts boardoutline`, or one compound word (`bottommask`, `TopSolderMaskLayer`, `toplayer` as copper).

Function evidence: `FileFunction` kind `Copper Soldermask Legend Paste Profile`, side `Top Bot Inr` (`F.`/`B.` prefixes too), copper `L<n>`.

Problems added (one problem per check, up to 4 entries, then `and N more`; every file is flagged and so named in `files`):
- `layer_side_differs`: same kind, front/back/inner differ. A pair that declares each other's side is one entry: `swapped: <a> is named for the front solder mask (.gts, F_Mask), its file function says Soldermask,Bot; <b> ...`.
- `file_function_differs`: kinds differ (name says mask, header says copper, and so on).
- `copper_position_differs`: same side, different `L<n>` (swapped inner layers). Pairs are merged the same way.

## False-positive guards

- No evidence unless side and kind are both present and adjacent (or one compound word). A side word alone (`bottom.gbr`), a kind alone (`silkscreen.gbr`), a single letter outside the KiCad tail (`rev_b_mask.gbr`), or words only near each other (`front_view_mask`) give nothing.
- More than one distinct side word or kind word in the name (`top_bottom_mask`, `mask_top_copper`) gives nothing.
- Extension and name that disagree with each other (`t-F_Mask.gbs`) give nothing: the name is itself ambiguous.
- Prefixes only count as whole compound words (`topography-mask`, `backplane_top` give nothing).
- Functions other than the five kinds (Glue, Other, Plated, ...) and drill files are never compared; `gm1`/`gko` are not read as outline.
- Files already named `copper_side_differs` or `copper_layer_unexpected` are not repeated for side/position, so existing replies and the existing test `the_copper_side_must_match_the_stack_position_even_without_a_job_file` stay as before.

## Proof filters

```
cargo test -p kelvin-plugins fab_check::tests::identity
```
Smallest single ones:
```
cargo test -p kelvin-plugins a_loose_package_whose_mask_files_declare_each_others_side_is_not_clean
cargo test -p kelvin-plugins a_name_that_contradicts_its_file_function_is_named_by_the_class_of_the_contradiction
cargo test -p kelvin-plugins unrelated_vendor_names_and_ambiguous_names_are_never_read_as_a_layer
cargo test -p kelvin-plugins fab_check::tests::review::the_copper_side_must_match
```
(Root builds; I did not run cargo.) Affirmative tests: the 10-row class table, swapped masks, swapped inner layers, copper and mask/silk swapped in a real exported package. Negative tests: 13 agreeing names, 17 unrelated or ambiguous names, already-flagged copper, drills, and a real package renamed to vendor names that stays `ok`.

## Limits and not done

- Not compiled. I checked only that the three Rust files parse with `rustfmt --emit stdout`. Expect possible compile or test-expectation fixes.
- The "break one line, see the test fail" step of the test bar was not done, for the same reason.
- Exact problem lists in the three engine tests (`["layer_side_differs"]` and so on) rest on the reference run above (a swapped package gave no other problem). If the exported package adds a check I did not see, the exact lists need loosening.
- Only gerber files are read. Excellon names (`PTH`/`NPTH`) are not compared.
- Eagle names (`.cmp .sol .stc .sts`), Protel `.g1..gN` inner layers and `gm1`/`gko` are not read. Not covered, no false claim made for them.
- The KiCad `B_Cu` position uses the board's copper count; a package from a different stack is left to `copper_layer_unexpected`.
- Root's option/paste work and docs listing the new check names (`layer_side_differs`, `file_function_differs`, `copper_position_differs`) were not touched.
- I listed the parent folder of the reference binary once by mistake (`ls` of `r4-bin/`, which showed `frozen-source` and `kelvin`). Nothing there was read or changed.
- Scratch: `$HOME/kelvin-build/tmp-tokens16/gerber-identity` (about 120 KB: board, packages, `run.sh` wrapper with isolated HOME, TMPDIR, KiCad config, `KELVIN_OFFLINE=1`).
