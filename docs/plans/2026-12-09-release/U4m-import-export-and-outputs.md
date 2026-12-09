# U4m Import, export, plot, print, BOM and jobs

| | |
| --- | --- |
| Track | Screens |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group U-3 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Ember 1.1. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group U-3 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 (opens the before and after picture of every finding) |
| Size | M, about 600 changed lines |
| Depends on | U0e, U1b, U1c, U2a, U3c, U0f |
| Blocks | none |
| Owns | `crates/app/src/shell/import.rs`, `shell/import_board.rs`, `shell/import_sheet.rs`, `shell/export.rs`, `shell/export_3d.rs`, `shell/plot_board.rs`, `shell/print_board.rs`, `shell/print_sch.rs`, `bom_dialog/`, `destination_dialog/`, `project_manager/jobset*.rs`, `shell/palette/form_export.rs` |
| Shares | `shell/palette/form_export.rs` with U2a and U1a; `project_manager/jobset.rs` with U3c. |

## Outcome

- Every finding in the table below is fixed in the picture, not in the code alone: 10 findings (1 of severity S0 or S1) in every dialog that writes or reads files: import wizards, export, plot, print, BOM, job destinations. The target is grade A (U0a's scale, which now includes the measured bar of U0f) on every screen of this package, not B: the screen sits next to the approved mockup (`docs/design-bar/window-checks.png`) without apology.
- Screens that cannot reach A, and why: none known. The executor writes every screen that stays under A, with the cause (KiCad parity, a machine limit, a missing feature, an owner choice), into `docs/progress/u4m/below-a.md`; the orchestrator decides each.
- Shared parts: the screens use the dock header, the inspector's label and field rows and the list row with one gliding hover (U0f, section 8); where a screen of this package draws its own version, the decision column says to replace it.
- The decisions of the table are the design; where the examiners offered two ways, one is chosen here (the Decision column). Shared causes are not fixed here: the dialog frame is U1a, controls U2, words U3, dark and small U5.

## Findings covered

| Id | Sev | Finding | Scene anchor | Theme |
| --- | --- | --- | --- | --- |
| UI-b0-11 | S1 | Produce PCB dialog shows literal "%s" placeholders | `scene_table.rs:91` `produce-pcb` | single |
| UI-b5-52 | S2 | BOM dialog: command line truncates the real path, and run failure says almost nothing | `scene_table.rs:1922` `bom-dialog` | UIT-29 |
| UI-b5-58 | S3 | Image Converter: empty state enables size fields, footprint scene clips its left pane, greyscale tab shows the negative | `scene_table.rs:1942` `image-converter` | single |
| UI-b5-60 | S3 | Jobset destination dialogs: error-on-open, static Format, blind relative-path prompt, differing job defaults | `scene_table.rs:1953` `destination-folder` | single |
| UI-b5-61 | S3 | Job-settings dialogs duplicate the behind-panel under different names and disagree on variables/units | `scene_table.rs:1956` `job-copy-files` | single |
| UI-b5-62 | S2 | Render job settings: axis order unstated, bare intensity/zoom numbers, empty output file unflagged | `scene_table.rs:1963` `render-job` | single |
| UI-b6-46 | S2 | Plot Board layer grid: Edge.Cuts unchecked by default, divider "required" wording, unexplained ^v on auxiliary layers | `scene_table.rs:2048` `plot-board` | single |
| UI-b6-47 | S3 | Print Custom scale field appears at the clipped bottom edge with no unit | `scene_table.rs:2050` `print-board-scale` | single |
| UI-b6-56 | S2 | Drill/placement/export dialogs share one template with format-specific leftovers | `scene_table.rs:2070` `drill-files` | single |
| UI-b6-57 | S3 | Export format details: type names leak ("IJPEG", "AP214IS", "GenCAD 1.5"), units default silently to mm | `scene_table.rs:2082` `export-idf` | single |

### Decision per finding

| Id | Sev | Decision (the one design to build) | Size |
| --- | --- | --- | --- |
| UI-b0-11 | S1 | Substitute the manufacturer lines or remove them (no `%s` on screen); the title and text say Kelvin; the OK button becomes "Generate production files…" with a Cancel (U1b). | S |
| UI-b5-52 | S2 | Wrap the command line and explain %I and %O inline; on failure the message is "Could not create <file>.csv: <cause>. Check the command line or choose another generator." in Messages in the danger colour through U3c's presenter; the footer stays clean. | M |
| UI-b5-58 | S3 | Disable size/format controls until an image loads (with the empty-state sentence covering them), put threshold value beside the slider thumb, scroll/clip left pane at row boundaries with Layer visible for Footprint format, rename tab state shows Negative as a badge on the tab. | M |
| UI-b5-60 | S3 | No error until the user presses OK or leaves the field; Format as a real dropdown, or the row removed when Zip is the only choice; preview of the converted relative path next to "Yes"; one default for "Include jobs". | M |
| UI-b5-61 | S3 | One editor per job kind (dialog OR panel, not both), one name per setting everywhere, one canonical variable list shared by chips/table/paths with a one-line ${KIPRJMOD} hint at first use, and identical segmented styling for selected/unselected. | L |
| UI-b5-62 | S2 | Label the triples X/Y/Z (small axis letters in/above fields), state intensity range "0–1" and zoom meaning ("1 = fit board"), seed Output file with the sibling pattern ${KIPRJMOD}/out/render.png and flag emptiness like the archive dialog should (UI-b5-60). | M |
| UI-b6-46 | S2 | Default preset "Fab layers" ticking copper+mask+paste+silk+Edge.Cuts; warn inline when Edge.Cuts unticked ("No outline: fab cannot cut the board."); label auxiliary chevrons "also plot on each:"; Run DRC/Drill as footer links that close Plot first. | M |
| UI-b6-47 | S3 | Field labelled "Scale (0.5 = half size)" with % suffix inside; dialog scrolls so field never sits on the footer. | S |
| UI-b6-56 | S2 | Hide format-inapplicable options; shrink dialog to content; one verb "Export" with format in the summary line ("Writes pic_programmer-pos.csv"). | M |
| UI-b6-57 | S3 | Format rows as labelled selects ("IDF — mechanical outline (IJPEG)") ; footer summary names units+ext. | S |

### Screens this package must lift

| Scene | Grade | Rank in the fifty worst | What the screen is for | Other packages that lift it |
| --- | --- | --- | --- | --- |
| `produce-pcb` | D | 2 | Send board to manufacturer | - |

## How the code works today

- Export, plot and print dialogs are palette forms (`form_export.rs`) with `output_field` (`:580`, U2a adds Browse); the BOM dialog (`bom_dialog/`) and the jobset destination dialogs (`destination_dialog/`) are hand-built (U1b and U1c migrate their frames); the produce-PCB dialog is a port of KiCad's.
- The scenes of this package are registered in `shell/scene_table.rs` between lines 91 and 2084 (40 entries).

## Work, in order

1. **Before pictures.** With the scene gate of U0a merged, render the 40 scenes of this package (list under Proof) into `docs/progress/u4m/before/` and keep them; the reviewer compares against these.
2. **Shared parts first.** Check that U1a, and the U2 and U3 packages named under "Depends on", are merged. Findings in the table whose cause is one of them are marked "by U1/U2/U3" in the progress file and are verified, not re-fixed.
3. **Apply the decision table**, severity S0 and S1 first, then S2, then S3. One commit per five findings. For each finding the executor: opens its scene, finds the drawing or view code from the scene function (`scene_table.rs` line in the findings table, then the function it calls), makes the change the Decision column states, re-renders the scene, opens the picture and writes one line in the progress file: finding, commit, "seen: <what the picture shows>".
4. **KiCad first.** Where a decision says to read KiCad (`D:/kelvin/ref/kicad`), the executor reads that source before editing and writes the file and line in the progress file. Where KiCad's behaviour is the reason for the fault, the fault is kept and the finding is written down as "KiCad parity" in the progress file for the owner (no silent skip).

## Proof

- For each finding the reviewer opens the before and the after picture and ticks the decision in the table. Scenes to re-render and open: `produce-pcb`, `bom-dialog`, `bom-dialog-run`, `bom-dialog-missing`, `image-converter`, `image-converter-loaded`, `image-converter-footprint`, `image-converter-greyscale`, `destination-folder`, `destination-archive`, `destination-relative`, `job-copy-files`, `job-execute`, `job-execute-complete`, `check-job-drc`, `check-job-erc`, `check-job-stats`, `check-job-nothing`, `render-job`, `render-job-invalid`, `plot-board`, `print-board`, `plot-board-pdf`, `plot-board-dxf`, `plot-board-none`, `plot-board-drc`, `plot-board-mask`, `print-board-scale`, `drill-files`, `drill-files-gerber`, `placement-files`, `export-ipc2581`, `export-odb`, `export-gencad`, `export-idf`, `export-vrml`, `export-3d-model`, `export-netlist`, `export-netlist-spice`, `export-netlist-plugin`.
- Snapshots that the orchestrator judges against the bar (`docs/design-bar.md` section 8): `produce-pcb`, `bom-dialog`, `bom-dialog-run`, `bom-dialog-missing`, `image-converter`, `image-converter-loaded`, `image-converter-footprint`, `image-converter-greyscale`, `destination-folder`, `destination-archive`, `destination-relative`, `job-copy-files`; each at 1440 by 900 light, at 960 by 640, and dark; target A; the screens that stay below A are listed in `below-a.md` with the cause.
- The screens of the next section are the ones the reviewer judges first; each must reach the grade it names in the progress file (U0a's scale), with the grade of the other packages' work in the same picture counted.
- `cargo check --workspace --all-targets`, `cargo xtask theme-check` and `cargo xtask scenes` (U0a) pass; the numbers go in the report. No new unit test unless a finding is a logic fault (the decision column says so).

## Out of scope

- Paths and Browse (U2a); frames (U1b, U1c); errors (U3c); copy (U3a).

## Owner decisions

_None._

## Dropped

_None._
