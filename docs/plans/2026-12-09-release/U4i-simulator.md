# U4i Simulator, probe, tuner, measurements (and finding ngspice on a Mac)

| | |
| --- | --- |
| Track | Screens |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group U-3 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Ember 1.1. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group U-3 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 (opens the before and after picture of every finding) |
| Size | M, about 550 changed lines (screens 350, library search 60, tests 60) |
| Depends on | U0c, U1a, U2d, U0f |
| Blocks | none |
| Owns | `crates/app/src/simulator/` (`view.rs`, `tabs.rs`, `tuner.rs`, `menu.rs`, `plot.rs`, `analysis_view.rs`, `format.rs`), `crates/engine/src/sim/simulator/ngspice.rs` (`library_folders`, 206) |
| Shares | `simulator/scenes.rs` with U0c (U0c goes first); the probe card with U4a. |

## Outcome

- Every finding in the table below is fixed in the picture, not in the code alone: 5 findings (0 of severity S0 or S1) in the simulator panel (docked and expanded), the probe and tune hints, and the measurements editor. The target is grade A (U0a's scale, which now includes the measured bar of U0f) on every screen of this package, not B: the screen sits next to the approved mockup (`docs/design-bar/window-checks.png`) without apology.
- Screens that cannot reach A, and why: every simulator screen on a machine without ngspice (the picture is the missing-library card, which is a correct state and is graded A as such)
- Shared parts: the screens use the dock header, the inspector's label and field rows and the list row with one gliding hover (U0f, section 8); where a screen of this package draws its own version, the decision column says to replace it.
- The decisions of the table are the design; where the examiners offered two ways, one is chosen here (the Decision column). Shared causes are not fixed here: the dialog frame is U1a, controls U2, words U3, dark and small U5.

## Findings covered

| Id | Sev | Finding | Scene anchor | Theme |
| --- | --- | --- | --- | --- |
| UI-b3-01 | S2 | Probe shows a pin but never the answer | `scene_table.rs:1081` `probe-pin` | single |
| UI-b5-54 | S3 | Simulation Model Editor: cryptic model codes, searchless long lists, and empty-means-default fields | `scene_table.rs:1928` `sim-model-editor-button` | UIT-09 |
| UI-b6-25 | S2 | Docked vs expanded simulator are two different layouts with the same controls in different places; "Expand"/"Dock" + Esc chip | `scene_table.rs:1998` `simulator` | single |
| UI-b6-28 | S2 | Probe/tune hint pills are clipped by the docked panel; tune rows use three different control idioms | `scene_table.rs:2006` `simulator-probe` | single |
| UI-b6-32 | S3 | Measurements: "not run yet" rows and a Format editor with unlabeled range letters | `scene_table.rs:2017` `simulator-measure` | single |

### Decision per finding

| Id | Sev | Decision (the one design to build) | Size |
| --- | --- | --- | --- |
| UI-b3-01 | S2 | On probe, pin a compact card at the probed pin: net name, the other endpoint component and pin, wire count, and a "Highlight net" toggle. | S |
| UI-b5-54 | S3 | Add one-line descriptions under model codes ("DFAST — fast diode"), search/filter for device list, "leave empty for default (27 °C)" hints, and size code-preview boxes to content. | M |
| UI-b6-25 | S2 | One responsive layout: Signals column collapses under a toggle, tabs stay in the same relative order; ×/Expand icon buttons in title row; fix placeholder inset (8px). | M |
| UI-b6-28 | S2 | Constrain the hint pill to the canvas width left of the panel; label tune fields Min, Max and Value above each; E-series as a labelled segmented control with the tooltip "Snap slider to E24 values". | M |
| UI-b6-32 | S3 | Label Range pills "femto…pico…" via tooltips and show selected letter filled; move Cancel/OK to panel bottom-right; explain "0 = full precision". | S |

### Screens this package must lift

_No D-graded screen and no screen of the fifty worst depends on this package alone._

## How the code works today

- The simulator panel is `simulator/view.rs` with `tabs.rs`; docked and expanded are two layouts of the same state (UI-b6-25). The probe and tune hint pills are drawn by the board and schematic tools over the canvas and the panel clips them.
- The engine finds the library in `Ngspice::locate_with` (`crates/engine/src/sim/simulator/ngspice.rs:431`): the given path, `KELVIN_NGSPICE`, then `library_folders` (206): the folder of the given path, the folders next to the executable (`ngspice/bin`, `ngspice`, the executable's own folder), the folder of KiCad's CLI (`install_bin_dir`), then `PATH`. No macOS folder is in the list, so a Mac with Homebrew ngspice or KiCad.app shows "The simulator library is missing" in the product. U0c sets `KELVIN_NGSPICE` for the sweep only.
- The scenes of this package are registered in `shell/scene_table.rs` between lines 1081 and 2026 (20 entries).

## Work, in order

1. **Before pictures.** With the scene gate of U0a merged, render the 20 scenes of this package (list under Proof) into `docs/progress/u4i/before/` and keep them; the reviewer compares against these.
2. **Shared parts first.** Check that U1a, and the U2 and U3 packages named under "Depends on", are merged. Findings in the table whose cause is one of them are marked "by U1/U2/U3" in the progress file and are verified, not re-fixed.
3. **Apply the decision table**, severity S0 and S1 first, then S2, then S3. One commit per five findings. For each finding the executor: opens its scene, finds the drawing or view code from the scene function (`scene_table.rs` line in the findings table, then the function it calls), makes the change the Decision column states, re-renders the scene, opens the picture and writes one line in the progress file: finding, commit, "seen: <what the picture shows>".
4. **KiCad first.** Where a decision says to read KiCad (`D:/kelvin/ref/kicad`), the executor reads that source before editing and writes the file and line in the progress file. Where KiCad's behaviour is the reason for the fault, the fault is kept and the finding is written down as "KiCad parity" in the progress file for the owner (no silent skip).

5. **Find ngspice on macOS (product fix).** Add to `library_folders` on macOS: `/opt/homebrew/lib`, `/usr/local/lib`, `/Applications/KiCad/KiCad.app/Contents/PlugIns/sim`, `/Applications/KiCad/KiCad.app/Contents/Frameworks`; on Linux `/usr/lib`, `/usr/lib/x86_64-linux-gnu`, `/usr/local/lib`; behind `cfg(target_os)`. `LIBRARY_NAMES` already lists the names; check that it includes `libngspice.dylib`, `libngspice.0.dylib` and `libngspice.so.0`. Test (a contract): a temp folder with a file named `libngspice.dylib` passed through `KELVIN_NGSPICE` is found; a path in the macOS list is found by a unit test that stubs the folder list (the function takes the list as an argument in the test seam: split `library_folders` into `candidate_folders(env) -> Vec<PathBuf>` and the lookup).

## Proof

- For each finding the reviewer opens the before and the after picture and ticks the decision in the table. Scenes to re-render and open: `probe-pin`, `sim-model-editor-button`, `sim-model-editor`, `sim-model-editor-bjt`, `sim-model-editor-library`, `sim-model-editor-ibis`, `sim-model-editor-embedded`, `simulator`, `simulator-run`, `simulator-dock`, `simulator-op`, `simulator-tabs`, `simulator-probe`, `simulator-tune`, `simulator-cursors`, `simulator-tran`, `simulator-tune-multi`, `simulator-tune-wide`, `simulator-measure`, `simulator-format`.
- Snapshots that the orchestrator judges against the bar (`docs/design-bar.md` section 8): `probe-pin`, `sim-model-editor-button`, `sim-model-editor`, `sim-model-editor-bjt`, `sim-model-editor-library`, `sim-model-editor-ibis`, `sim-model-editor-embedded`, `simulator`, `simulator-run`, `simulator-dock`, `simulator-op`, `simulator-tabs`; each at 1440 by 900 light, at 960 by 640, and dark; target A; the screens that stay below A are listed in `below-a.md` with the cause.
- The screens of the next section are the ones the reviewer judges first; each must reach the grade it names in the progress file (U0a's scale), with the grade of the other packages' work in the same picture counted.
- `cargo check --workspace --all-targets`, `cargo xtask theme-check` and `cargo xtask scenes` (U0a) pass; the numbers go in the report. No new unit test unless a finding is a logic fault (the decision column says so).

## Out of scope

- Seeds and the 33 scenes (U0c); the dark panel flip (U5); numbers and units (U2f).

## Owner decisions

_None._

## Dropped

_None._
