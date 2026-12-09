# U0c Seeds: a working simulator, the 3D models, the machine

| | |
| --- | --- |
| Track | Screens |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group U-1 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Ember 1.1. The end state per scene is spelled out; the choices (the runner sets the library path, a small RC fixture project) are made here. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group U-1 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 (opens every picture of the tables) |
| Size | M, about 500 changed lines (xtask environment 120, scene edits 200, fixture project 60, contract lines 120) |
| Depends on | U0a |
| Blocks | U4i (simulator), U4h (3D viewer), U5 (dark 3D) |
| Owns | `xtask/src/scenes/env.rs` (new), `xtask/fixtures/sim-rc/` (new project), `crates/app/src/simulator/scenes.rs`, the `3d-*` entries and `turned_3d`, `close_up_3d` in `crates/app/src/shell/scene_table.rs`, `crates/app/src/viewer3d/` scene helpers (scene functions only), its lines in `xtask/checks/scene-contract.tsv` and `scene-identical.txt` |
| Shares | `shell/scene_table.rs` and the two check files with U0a, U0b, U0d, U0e (add and delete only your own lines). `simulator/scenes.rs` with U4i (U4i edits scenes only after this package). |

## Outcome

- The 33 simulator scenes run a simulation and show it: `simulator-tran`, `-power`, `-ac`, `-zoom`, `-cursors`, `-cursor-format`, `-wheel`, `-user-signal*`, `-signal-menu`, `-fixed-scale`, `-op*`, `-focus`, `-measure` are different pictures with a plot or a result, `simulator-failed` shows a failed run, `simulator-missing` shows the missing-library state on purpose, `simulator-dark` is drawn in the dark theme.
- `3d-raytraced`, `3d-classic` and `3d-raytraced-top` show the board with its models and no "54 3D models not found" pill, because the sweep machine gives Kelvin KiCad's stock model folder. `3d-aa-off`, `3d-aa-on`, `3d-aa-2x`, `3d-aa-8x`, `3d-while-moving`, `3d-diffuse`, `3d-grid`, `3d-turned` and `3d-appearance` are different pictures.
- The runner sets the machine's environment from the installed KiCad and ngspice, and reports which variables it set. A scene that needs a library the machine lacks is reported as skipped, never rendered as if it had run.

## Findings covered

| Id | Sev | Finding | Scene anchor | Theme |
| --- | --- | --- | --- | --- |
| UI-b4-25 | S1 | Classic/Raytraced 3D loses all models behind a passive pill | `scene_table.rs:1611` `3d-raytraced` | UIT-10 |
| UI-b6-24 | S1 | Simulator is unusable everywhere: missing ngspice library blocks every staged state | `scene_table.rs:1998` `simulator` | UIT-10 |
| UI-b6-27 | S1 | Cursors/wheel/zoom/focus scenes are byte-identical empty states; focus is invisible | `scene_table.rs:2005` `simulator-cursors` | UIT-10 |
| UI-b6-29 | S1 | Tran/power/AC/failed/fixed-scale/signal-menu/zoom scenes collapse to the same missing-library picture; ".bogus" not reported as an error | `scene_table.rs:2010` `simulator-tran` | UIT-10 |
| UI-b6-30 | S2 | simulator-dark is not dark: byte-identical to simulator-ac in light theme | `scene_table.rs:2014` `simulator-dark` | UIT-10 |
| UI-b6-35 | S2 | User signals: edit and plain states are identical; "complete" shows a broken partial expression "V(/c" | `scene_table.rs:2027` `simulator-user-signal` | UIT-10 |

## How the code works today

- Cause of the 25 to 33 identical simulator pictures (UI-b6-24). The scene helper `crates/app/src/simulator/scenes.rs:5` `KNOWN_NGSPICE = "D:/KiCad/bin/ngspice.dll"` and `opened` (line 8-16) copy that path into `sim(s).path` only when the file exists; on a Mac it does not, so `s.simulator_run()` finds no library and every scene shows "The simulator library is missing" (`snaps/light/simulator-tran.png`, opened by this plan's writer). `simulator::missing` (line 71) sets `C:/Spice64/bin/ngspice.dll` on purpose.
- The library finder. `crates/engine/src/sim/simulator/ngspice.rs:432` `Ngspice::locate_with(named)`: the given path; then the `KELVIN_NGSPICE` variable (a file whose extension is not `exe`); then `library_folders` (line 206): the folder of the given path, the folders `ngspice/bin`, `ngspice` and the folder of the executable, the folder of `KICAD_CLI`, then `PATH`. This machine has `libngspice.dylib` in `/opt/homebrew/lib` and in `/Applications/KiCad/KiCad.app/Contents/PlugIns/sim/` and `Contents/Frameworks/`; none of those folders is searched, so a Mac user with either install gets "missing" in the product too (U4i fixes that; this package only sets the variable).
- The 3D scenes. `scene_table.rs:1561-1690`: `("3d", |s| s.run(Action::View3d))` and `("3d-appearance", |s| s.run(Action::View3d))` are the same function, which is why their pictures are identical. The aa scenes (`3d-aa-off` to `3d-aa-8x`, line 1634-1649) set `cfg.render_opengl_aa_mode` to 0, 2, 1, 3 and call `close_up_3d(s)`. They render identically in the audit. Whether the headless offscreen path ignores the anti-aliasing mode or the close-up shows no diagonal edge is not verified: the executor checks by looking at a diagonal copper edge at 4x zoom in `3d-aa-off` and `3d-aa-8x`; if the render path ignores the option, write that in the report and make the scenes show it through a screenshot of the option's effect (a pixel region difference is not available): then the aa scenes are marked `alias` with the reason, as the honest record.
- "N 3D models not found". `crates/app/src/viewer3d/stand_ins.rs:43` builds the pill from the parts whose model file is missing. Model search uses the environment (`crates/engine/src/project/env_vars.rs` `Environment::from_process`, `stock_data_dir`, `install_bin_dir`) with `KICAD_CLI` and stock-path rules of `crates/engine/src/project/paths.rs:152` `installed_stock_data_path`. The audit's consolidation names a partial KiCad install as the cause, which cannot hold for the Mac of the audit: `/Applications/KiCad/KiCad.app/Contents/SharedSupport/3dmodels` holds 105 model folders (counted in this plan). The more likely cause is that Kelvin outside `KiCad.app` does not find `SharedSupport` (not verified). First step of the executor: run `3d-raytraced`, read stderr, run again with `KICAD10_3DMODEL_DIR=/Applications/KiCad/KiCad.app/Contents/SharedSupport/3dmodels`.

## Work, in order

1. **Environment in the runner** (`env.rs`). On macOS: `KELVIN_NGSPICE=/opt/homebrew/lib/libngspice.dylib` if that file exists, else `/Applications/KiCad/KiCad.app/Contents/PlugIns/sim/libngspice.dylib`; `KICAD_CLI=/Applications/KiCad/KiCad.app/Contents/MacOS/kicad-cli` if it exists; `KICAD10_3DMODEL_DIR`, `KICAD10_SYMBOL_DIR`, `KICAD10_FOOTPRINT_DIR` to the `SharedSupport` folders. On the PC: `D:/KiCad/bin/ngspice.dll` for the simulator where it exists (AGENTS.md says it does not on the PC: then the scenes are skipped), the existing KiCad variables for the rest. Print each variable that was set and each that could not be. Reason: no scene changes the product's lookup; the sweep gives the machine's facts.
2. **Simulator scenes.** Delete `KNOWN_NGSPICE` and the `std::path::Path::new(KNOWN_NGSPICE).is_file()` branch of `opened`: the library comes from `KELVIN_NGSPICE`. `simulator::missing` keeps its nonexistent path (`env KELVIN_NGSPICE=` is not needed: it sets `sim(s).path`; change `C:/Spice64/bin/ngspice.dll` to a path under the scene's folder that does not exist, so that it reads the same on every machine). In the contract mark every simulator scene except `simulator-missing` with `needs ngspice` (a tag of the check: skipped loudly when the library is absent).
3. **The circuit.** The scenes name probes `V(Net-_C1-Pad2_)` and `I(R1)` (`simulator/scenes.rs:44-55`): the pic_programmer schematic has no C1 and R1 chain with a source. Run `simulator-tran` after step 2 and open it. If it shows a plot, keep the design. If it fails or plots nothing useful, add `xtask/fixtures/sim-rc/` (a project with a sine source V1, R1 and C1 in series, simulation models set, built with the product's own CLI or copied from `crates/engine/src/sim/tests` data) and set `design sim-rc` for the simulator scenes. Choose by looking, and say which in the report.
4. **Table.** Make each simulator scene produce its own picture: `simulator` (the dialog before a run: analysis line, Run button), `simulator-run` (a finished default run with the signals list), `simulator-tran`, `-power` (power probes), `-ac` (an AC plot), `-zoom` (a zoom box drawn), `-cursors` (two cursors with readout), `-cursor-format` (the format popover open), `-wheel` (the wheel-zoom state), `-signal-menu` (the menu open on a signal), `-user-signal*` (the four user-signal states), `-fixed-scale`, `-op`, `-op-zoom`, `-op-pins` (operating-point views), `-failed` (the `.bogus` run: a failed run must show its reason), `-focus` (one plot focused), `-measure`, `-dock` (docked layout), `-dark` (give it `extra dark`; keep the plot's own dark panel flip, and let the contract require that it differs from `simulator-ac`). Contract: `differs simulator-ac 0.05,0.15,0.7,0.5 5` for each plot scene; `shows` the analysis name where a word is known.
5. **3D.** After step 1, `3d-raytraced`, `-classic`, `-raytraced-top` must show no "not found" pill; add `shows`? no: add a negative rule `absent 3D models not found` to the contract (new rule type of U0a's check: add it there if U0a did not; the text must not appear in the tree). Fix `3d-appearance` to do what its name says (open the appearance panel with its presets expanded: read `viewer3d/appearance.rs` and the `3d-appearance-presets` scene), and give `3d-turned`, `3d-grid` (the 10 mm grid on), `3d-diffuse` their own `differs 3d` rules. For the aa scenes follow the verification of "How the code works today".
6. **The rest of UIT-10 that is not this machine's.** `manager` and `welcome` recents and the writable output folder are U0b. `3d-capture` hits "Permission denied" writing next to the project: the runner's private design copy is writable, so the scene no longer fails: verify by opening `3d-capture`.

## Proof

- Reproduction before: `simulator-tran.png`, `simulator-power.png`, `simulator-signal-menu.png`, `simulator-ac.png` and 29 more are the same "library is missing" card (md5 groups in `ui-themes.md`, staging list A). After: `cargo xtask scenes --only simulator` on a machine with libngspice renders 33 pictures of which only `simulator-missing` shows the missing card.
- Mutation check: unset `KELVIN_NGSPICE` in the runner; the simulator scenes must be reported as skipped (not passed), and the check must exit non-zero without `--allow-skip`. Restore it.
- Pictures to open: all 33 simulator scenes, `3d-raytraced`, `3d-classic`, `3d-aa-off`, `3d-aa-8x`, `3d-appearance`, `3d-turned`, `3d-grid`, `3d-diffuse`, `3d-capture`. The reviewer must see: a drawn plot in `simulator-tran` and `-ac`; two cursors with values in `-cursors`; a different picture in each user-signal state; a reason in `-failed`; the dark theme in `simulator-dark` (`extra dark`); no "not found" pill in the 3D scenes; and for the aa scenes a decision written down.

## Out of scope

- The macOS library search in the product (`/opt/homebrew/lib`, `/Applications/KiCad/KiCad.app/Contents/PlugIns/sim`): U4i.
- Finding an installed KiCad's stock data on macOS in the product: O1 (it is the "find the user's KiCad" package); this package only sets the variables for the sweep.
- Faults that the working simulator pictures reveal (clipped panels, unlabeled letters): U4i.

## Owner decisions

1. Is the sweep machine the Mac? Recommendation: yes for the simulator and 3D scenes (the audit's Mac has both libraries). Default: the check skips them loudly on a machine without the libraries.

## Dropped

_None._
