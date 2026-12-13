# Group U-1: Screens, the reference, scenes, dialogs

Lead: Sonnet 5.5 on the MacBook Pro, branch `int/U-1`, symlink `~/Honey/kelvin-wt/int-U-1`. Seat `seat-app2`. Orchestrator thread `7251b570-c231-4f37-b982-72f0ccc27bd5`.
Resume from: this file, `docs/plans/2026-12-09-release/LEAD-BRIEF.md`, `EXECUTION.md`, the packages.

## Packages

| Package | Builder | State | Lane | Branch | Batch |
| --- | --- | --- | --- | --- | --- |
| U0f | lead | merged into `v02` | | `int/U-1` | 1 |
| U0a | Ember | merged into `v02` (batch 2) | task `U0a scene contract and sweep gate` | `t3/U0a` | 2 |
| U0b | Ember | merged into `v02` | `U0b seeds git compare manager` (`...993956e8`) | `t3/U0b` | 3 |
| U0c | Ember | merged into `v02` | `U0c seeds simulator 3D machine` (`...62dff9fb`) | `t3/U0c` | 3 |
| U0d | Ember | merged into `v02` | `U0d seeds sheet symbol footprint` (`...66d30df5`) | `t3/U0d` | 3 |
| U0e | Ember | merged into `v02` | `U0e seeds board Gerber rules plugins` (`...1d6dabdd`) | `t3/U0e` | 3 |
| U1a | lead | done, handed over |  | `t3/U1a` | 4 |
| U1b | Ember | accepted with lead fixes, handed over | `...622e643f` | `t3/U1b` | 5 |
| U1e | Ember | accepted with lead fixes, handed over | `...59146314` | `t3/u1e-one-editor-per-object` | 6 |
| U1f | Ember | accepted with lead fixes, handed over | `...a137b94f` | `t3/U1f` | 7 |
| U1c | Ember | accepted with lead fixes, handed over | `...c397fdef` | `t3/U1c` | 7 |
| U1d | Ember, then Astra 6.3 High | integrated, awaiting seat-app2 proof | [U1d no dialog over a dialog](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A553534f6-309b-454e-adcc-f0b56ee5eca6%3Adelegate-task%3Au1-u1d-lane-1) | `t3/U1d` | 8 |

## Decisions

- U0f adds only the tokens that something uses today (`radius::ROW` 6, `space::STATUS_H` 26, `radius::BUTTON` 7, `space::ICON_BUTTON` 28, the last two in `chrome::button_face`). A `pub const` with no use fails `cargo xtask dead-pub`, and the others would be hidden by name clashes. Section 8.10 fixes their names and values; the first package that uses each one adds it (U1a most of them, U2b or U2h the segmented radii).
- `~/kelvin-build/audit/ui/` is gone (the orchestrator said so). U0a's lane takes its numbers from its own first sweep and from `docs/audit/2026-12-09/ui-findings/`.

## For other groups, before a lane touches a dialog

- A local `fn dialog` or `let dialog` hides the shell's function: import `dialog_shell` and call `dialog_shell::dialog`. A form with a report passes `Body::Pinned(fields, report)` so the report stays above the footer.
- Draw a dialog with `shell::dialog_shell::dialog(s, window, Spec, Body, Footer)`; do not build a scrim, sheet, header or footer by hand. `done/U1a.md` has the decisions. `cargo xtask theme-check` fails on a new hand-built frame (`HAND_BUILT_DIALOG_FRAMES`, which only shrinks).
- `Primary::Blocked` with a sentence replaces a live button that cannot act; `Primary::Risky` relabels one that needs a warning. No "Esc" or "Enter" chip.
- Rows: `parts::field_row`; section headings: `parts::section_heading`. Padding is `space::DIALOG_PAD`.
- A toast raised while a dialog is open shows in the shell's footer; add nothing for it.
- No second modal over a modal: `cargo xtask scenes` fails on it (`xtask/checks/scene-two-dialogs.txt` only shrinks).
- A form dialog's footer words, primary and subject line are in `shell/palette/form_footer.rs` and the dialog's `load` function (`form.subject`).

## Open

- 12-12: work resumed after the owner's pause of 12-10. Batch 5 is in v02 (7374df6b6). Finished U-1 lane worktrees (U0a to U0e, U1b) are removed; their branches stay.
- 12-10: U0a to U0f and U1a are done. U0b to U0e went to the orchestrator as batch 3; U1a is batch 4. U-2, U-3 and the U1 followers build on `shell::dialog_shell` (see `done/U1a.md` for the API).
- 12-12: a seat run of U-1 was replaced mid-run by another lane's checkout (pc-sh lock). pc-sh now exits 77 "CONTAMINATED"; rerun on it.
- The one-dialog rule (`xtask/src/scenes.rs`, `named_dialogs`) reads the accessibility tree and misses a dialog that is inert under a modal. U1d fixes it first.
- Not U-1's, seen on plain v02: `state_stays_small...` fails (29,008 B against 28,864 on 83e81a60a), `canvas::physics_tests::a_fit_made_for_a_stale_size...` fails (83e81a60a), and `cargo xtask theme-check` counted 37 values in ink_muted against 34 (4fe61fb5f).
- The PC's KiCad install has no `demos` folder: no scene shows the demo cards of the first-run welcome. Batch 3 said it did; that was wrong.
- For the owners: `produce-pcb` shows "from %s" and "Details: %s"; `workspace-circuit` fails the determinism probe on some runs; the studio 3D renderer draws speckles on the PC's Intel GPU.
- Build only on `seat-app1` or `seat-app2`. Muse lanes end their turn when a seat run is in the background: say foreground only in every brief.

## U1d, batch 8

- 12-12. Astra 6.3 High resumed from 23cf52916. Engineers occasionally need a reference, picker or import step while editing. Keep the draft on screen, let Esc return to it, and commit once from the host.
- Integrated landed v02 58487a06a into the lane at e9b4d5c12. U2h is still pending in int/U-2. Seat-app2 reported busy on int-U-2. Next are draft integrity, keyboard handling, the scene gate and visual checks.

- 19:31. Integrated through 9be99f78f on int/U-1 at bae4c147d, based on v02 66f3b8afe. The gate now reads all labelled dialog elements, including inert parents. Added coverage for cancelled updates, an invalid symbol name with a pending model edit, pane sizing and two Esc presses. Kept simulator key handling and separate standalone model and syntax views.
- The PC seat has been occupied by U-2, U-3 and R-1 since the first attempt around 19:10. Run the before scenes on 66f3b8afe, then mutation checks, focused tests, filtered scenes and scripted keys on the integrated code. Judge the images before acceptance.
- A dry merge check against the pending U-2 batch flagged options, PCM, Preferences, Setup, the chooser, the form, Analysis and Syntax Help. No U-2 commits merged. U2h uses edges for the anchor while Rune supplies origin and size.
- 23:34. Recovered U-1 on Astra 6.3 Low. R-1 handed over seat-app2 in the inbox. The old baseline command had stopped before rendering because direct xtask invocation lacked KELVIN_KICAD_CONFIG. Repeated with the private configuration on the 66f3b8afe sources. All ten filters ran, 14 renders, 0 skips, 13 deterministic probes and 0 gate failures. Inspected all 14 PNGs in C:/kelvin-build/tmp-v02-seat-app2/u1d-before. Seven requested scenes had two named dialogs. Chooser Columns, Preferences and Analysis instead had duplicate controls inside one named dialog.
- At 9aa3e2608 the chooser is 1,000 lines and no longer needs its file-size exception. The scene table is 2,191 lines after moving settings fixtures into scene_table/stage.rs. The PC mutation run is on 7cec15bab and the final render build must include the fixture move. Local ignored target/u1d holds the seat scripts, including peek, start, baseline, mut, tests, build, checks, gate, keyrun and readtrees. Do not repeat the completed baseline.
- 12-13 00:00. The PC run on 46db645f8 caught four mutations, then passed 14 app tests and 1 xtask test. File size passed. The theme gate caught spacing and stale allowances, fixed in 00dbd6d87. Inspected the 120 PNGs from 40 scenes. One probe differed in the imported schematic on import-non-kicad-done. The 35 scripted replays caught focused Escape closing the entire table and import, a nonexistent Board Setup scene path and Enter intercepted by the simulation command and parameter fields.
- Integrated the small layout and keyboard fixes through 82812344b, currently on PC seat-app2 running tests, build, checks, regate and rekeys. The final parameter field fix is on 23251d7d2, to verify with modelgate and modelkeys. Keep the standalone model editor’s parameter evaluation. U-2 and U-3 follow U-1 on this seat.
- 00:12. Batch 8, U1d accepted. Lane 3ef39dc2d integrated at 0aeaa8485. See docs/plans/2026-12-09-release/done/U1d.md for judged files and grades. On 3685be781 the 14 app tests and one xtask test passed again. On 0aeaa8485 the final table layout built, file-size and theme-check reported 0 problems, and table-properties gave 15 renders, 0 skips, 5 probes and 0 failures. The small grids measured 424 px and kept every fixture column visible.
- Inspected 129 final PNGs from 43 scenes and audited 37 scripted trees on the PC. No double dialogs. Escape retained both tables, the imported file and the simulator. Enter returned from Board Setup and Analysis, accepted the symbol model and filled the footprint field. Posted replay JSON in the inbox. Seat-app2 released to U-2 then U-3.
- Extra import-non-kicad-done failed two determinism probes in the schematic artwork. IMPORT confirmed 4,910 different RGB pixels and eight changing sheet paths, with separate fix 54b9a86bd awaiting proof. Preserved the PC evidence. No unlanded changes merged. A dry merge with v02 6010dd311 was clean. Pending U-2 ea371b506 includes U2h and conflicts in 11 files. Retain the anchor conversion, simulator shortcuts and the U1d step and focus behavior there.
