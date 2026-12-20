# 021 diff-and-step

Lane `021-diff-and-step` of 0.2.1 (addendum lane 4): Review Changes loader failures on the corpus, and exact circles and cylinders in the STEP export.

Branch `021-diff-and-step`, PC seat `seat-eng2`. Evidence: `~/kelvin-build/021/diff-and-step/`.

## Done

### 1. Corpus self-diff (Review Changes)

The release test `vcs::diff::tests::every_corpus_file_equals_itself` now classifies every rejected file and fails on a real failure. Corpus: `D:/kelvin/ref/kicad/demos` and `qa/data`, 830 board and schematic files.

Before (sweep of 2026-12-19, `sweep-full.log`): 763 loaded, 67 rejected, and **3 boards that differ from themselves** (`ipc2581/edgecuts-circles-only`, `ipc2581/filled-silk-circle`, `issue23535_minimal`). The 0.2.0 notes said "764 files, 0 differences": that count was wrong for these three.

Cause of the 3: a footprint with no `Reference` or `Value` property gets generated fields with random ids (`Footprint::generated_field_ids`), and `anonymous_footprint` kept them, so two loads of one file never compared equal and every such footprint showed as one added and one removed. Fix: `identity.rs` clears them. Test: `a_footprint_without_reference_and_value_fields_equals_itself`, seen failing with the line removed (diff of two loads: one added, one removed).

The 67 rejected files (all of them classified, none a valid KiCad 4 to 10 file):

| class | files | what |
| --- | --- | --- |
| foreign format | 58 | Allegro `.brd` (15), Eagle `.brd` (4) and `.sch` (3), gEDA/Lepton `.sch` (36). Found by the importers' own detectors (`allegro::can_read_board`, `eagle::pcb_io_eagle::can_read_board`, `guess_schematic_file_type`). The diff layer says to run `kelvin pcb import` first. |
| newer than KiCad 10 | 4 | format 20260410 boards (2), 20260508 and 20260512 schematics (2), KiCad 10.99 development files; KiCad 10.0.8 refuses them too |
| negative fixture | 5 | `fakeboard.brd`, `fakeboard.kicad_pcb`, `random.sch`, `legacy_kicad.sch` (truncated, no `EELAYER END`), `v13_header.brd` (KiCad's own `test_allegro_import.cpp` expects an `IO_ERROR` for it) |

Gate result (`gate-selfdiff.log`): `corpus self-diff: loaded 763 / rejected {"foreign format": 58, "negative fixture": 5, "newer than KiCad 10": 4} / real failures 0`. Current boards 125 of 125 equal, older boards 179 of 179, current schematics 245 of 245, older 177 of 177, legacy `.brd` 10 of 10, legacy `.sch` 27 of 27; 0 with differences. `cargo te vcs::diff`: 24 passed, 1 ignored (the corpus test, run by hand above).

No loader gap in `vcs/diff` or `ax/diff.rs` exists for a valid KiCad file, so no loader code changed.

### 2. STEP export with analytic geometry

Audit: `crates/engine/src/pcb/export/step/` built every solid as a prism of polygons and `step_writer.rs` wrote one `PLANE` face per polygon edge, `LINE` edges only. The exact arcs that KiCad's `approximateLineChainWithArcs` finds were computed (`arc_approx.rs`) and thrown away after the wire check. `crates/api` has no STEP writer of its own (`UTILS_STEP_MODEL.SaveSTEP` is the Python wrapper over the same triangle writer, bounded by the user's no-OpenCascade decision, already in `docs/deviations.md`).

Change (`prism.rs`, `step_writer.rs`, `wire_check.rs`, `brep.rs`): `prism_faces(solid, origin, exact)`. With `exact` (STEP only), each closed contour goes through `approximate_line_chain_with_arcs`; if the arcs pass `arcs_valid` (the ported wire check), the contour keeps its arcs. The writer emits each arc as `EDGE_CURVE` on a `CIRCLE`, each wall over an arc as one `CYLINDRICAL_SURFACE` face (same sense by the arc's turn), caps as planes whose loops use the arc edges. BREP, XAO and the mesh formats call it with `exact` false and are unchanged. `docs/deviations.md` has the entry.

Evidence (OpenCascade `BRepCheck_Analyzer` and `TopExp` through `cadquery-ocp` in a venv, see "Environment"; script `occ_check.py`):

| board, export | file | planes | cylinders | circles | volume mm3 | valid |
| --- | --- | --- | --- | --- | --- | --- |
| pic_programmer, body, KiCad | `kicad-step.step` | 7 | 245 | 490 | 23542.838 | yes |
| pic_programmer, body, Kelvin before | | 4713 | 0 | 0 | 23548.369 | yes |
| pic_programmer, body, Kelvin after | | 7 | 245 | 490 | 23542.838 | yes |
| StickHub (arc outline), KiCad / before / after | | 16 / 114 / 32 | 10 / 0 / 10 | 20 / 0 / 20 | 905.656 / 905.665 / 905.679 | yes |
| RoyalBlue54L-NFC-Antenna (arc outline), KiCad / before / after | | 12 / 136 / 36 | 12 / 0 / 12 | 24 / 0 / 24 | 1291.243 / 1291.234 / 1291.274 | yes |
| interf_u, KiCad / before / after | | 11 / 5749 / 11 | 317 / 0 / 317 | 634 / 0 / 634 | 18124.196 / 18130.374 / 18124.196 | yes |
| ecc83-pp_v2, KiCad / before / after | | 24 / 988 / 26 | 43 / 0 / 43 | 86 / 0 / 86 | 2948.519 / 2949.093 / 2948.519 | yes |
| StickHub, layers (451 solids, copper, pads, mask, silk), KiCad / Kelvin | | 6156 / 6175 | 2192 / 2191 | 6714 / 6710 | 945.920 / 945.944 | yes (both) |
| ecc83-pp_v2, layers, KiCad / Kelvin | | 1079 / 1089 | 480 / 480 | 1289 / 1289 | 3009.786 / 3009.787 | yes (both) |

My own text check (`step_check.py`): every `EDGE_CURVE` of every closed shell is used once forward and once backward, every loop closes, and every circle vertex lies on its circle within 1e-6 mm: 0 problems on all 8 Kelvin files checked (5 body exports, 3 layer exports) (pic_programmer 980 circle vertices, StickHub layers 13,420).

Gates on this change (`oracle-step-after.log`): `cargo xtask model3d-compare` `step`, `step-layers`, `step-fixture`, `step-cuts`, `step-fuse`, `step-cut-vias`, `step-net-filter`, `step-origin`: 64 of 64 boards equal in area, volume and box to `kicad-cli` (10, 10, 1, 3, 10, 10, 10, 10). Kelvin's own triangle count of the re-read file now equals KiCad's on pic_programmer (5044 and 5044, before 19820).

Break-check: with `exact` forced to false in `step_writer::solid_faces` both new tests fail (`a_round_hole_...` and `an_outline_with_rounded_corners_...`); restored.

Cost (debug build, one run): `step-layers` of pic_programmer 23.5 s before, 39.6 s after; complex_hierarchy 40.0 s before, 70.7 s after. The default body export of pic_programmer stays 0.5 s. The contours of layered exports go through the arc search twice (wire check and write). Not optimised: the lane's target is exactness.

## Not proven / limits

- No FreeCAD on the PC. I used OpenCascade itself (`cadquery-ocp`, the same kernel family as KiCad's exporter) for the topology and surface-type check, plus my text check.
- Copper zone fills, silkscreen and text are exact where the arc heuristic finds arcs and faceted elsewhere (as in KiCad, which runs the same heuristic). The layered StickHub file has 2191 cylinders against KiCad's 2192.
- Planar face counts differ from KiCad's where OpenCascade fuses coplanar neighbours (ecc83-pp_v2 26 against 24, StickHub 32 against 16).
- The corpus self-diff gate is a `#[ignore = "release: ..."]` test; the manifest is in code (`rejection_class` in `vcs/diff/tests.rs`), by detector and a five-name list of negative fixtures, not by path.

## Environment

- Recorded install: `cadquery-ocp` (pip, user space) into the venv `C:/kelvin-build/021-occ-venv` on the PC (Python 3.10 of the machine's other user). About 2.3 GB on drive C (free space after: 35 GB). Remove the folder to undo. Checker scripts: `~/kelvin-build/021/diff-and-step/occ_check.py`, `step_check.py`. STEP files before and after: `C:/kelvin-build/021-step-before/`, `C:/kelvin-build/021-step-after/` on the PC.

## Gate numbers

Final checks on seat-eng2 (2026-12-19; `final-checks.log`): `cargo check --workspace --all-targets` exit 0 (the first run died on a rustc process crash with no compile error; the rerun finished in 2m13s); `cargo xtask comments`, `dead-pub`, `dup-fn`, `swallow`, `test-bar`, `file-size`: 0 problems each; `cargo te pcb::export` 18 passed; `cargo te vcs::diff` 24 passed, 1 ignored (the corpus test, run by hand: 0 real failures, 0 differences); `model3d-compare` `brep` 10/10, `brep-layers` 10/10, `xao` 10/10 (BREP and XAO unchanged by the STEP change); `step*` cases 64/64. `python3 ~/kelvin-build/021-size-check.py`: see the lane report.
