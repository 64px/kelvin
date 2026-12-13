# U4g Gerber viewer

Lane: [Kelvin U4g · Gerber viewer](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3A3d522d1b-7c5f-4c57-a4e2-e53348759976)   Model: gpt-6.3-astra   Branch: `t3/u4g-gerber-viewer`   Code: `5cbd25b8e` through `14b201ba7`
Files changed: 14 Rust files, +518/−159. Largest by churn are gerbview/reload.rs (148), measure.rs (109), display.rs (107), mod.rs (95) and shell/rail.rs (46). Three records.
Steps done: 2, 3 (all nine code changes), 4 (no upstream read specified), 5, 6. [Finding log](../../../progress/u4g.md).
Steps pending: 1 and the picture checks in 3. U-3 owns the combined build, mutations, renders and grades.
Anchors moved: shell/scene_table.rs now has the 12 scenes at 1588, 1613, 1633, 1671, 1683, 1688, 1706, 1712, 1728, 1735, 1741 and 1742.
Base: `0fbda8bb9` matched v02 at checkout. No overlapping Rust changes through v02 `07a1ee8b4`. U0e, U0f and U1a records present.
Ran: `git diff --check 0fbda8bb9 HEAD` exited 0. `rustfmt --edition 2024 --config skip_children=true --emit stdout` parsed 14/14 files. No builds or runtime checks.
Ran: `git show` on U2c/U2g `47e0434d3` including print.rs, U3c `5bf2becb1` including load.rs and U4h `de6bcd25e` including palette.rs.
Static `git merge-file -p` on overlaps found 5, 4 and 2 shared Rust files respectively. Only shell/palette.rs item metadata conflicts, with U2c and U4h. No branches merged.
Integration: use U2c's chrome::scrolled and U3c's Report::Failure(Explained). This branch requires both. Print controls, mode names and KiCad color values stay with their owners.
In U4h's `(grid.is_none() || off).then(...)` keep its keys and grid glyph. Use `if off && hit.target == Target::Command(Action::PageSettings) { meta.wrap() } else { super::chrome::cut(meta, &hit.meta, super::chrome::Cut::Tail) }` and keep U4g's page check in glyph_for.
Shared gates for U-3: lower theme/grid_budget.txt gerbview/panel.rs 6→5 after removing gap(10.0). Replace scene-contract.tsv:371's identical Undo alias with `gerber-cleared-all-undo` shows `Gerber files restored`. The two Undo scenes now intentionally differ.
Tests added: `missing_layer_keeps_the_whole_plot_until_its_replacement_loads` pins atomic failure, replacement data, slot order and visibility. Seen failing and passing on restoration.
U-3: run `blaze test -p kelvin-app --bin kelvin-app missing_layer_keeps_the_whole_plot_until_its_replacement_loads` with `g.files = files;` inserted inside the nonempty issues branch of finish_gerbers. Require failure, restore and rerun green.
Run `blaze test -p kelvin-app --bin kelvin-app every_command_and_handled_action_is_reachable` with the board.inject_marker filter removed from runnables, then restored. Expect failure then pass.
Run `blaze check --workspace --all-targets`, `blaze run --bin xtask -- theme-check` and the batch scene gate `blaze run --bin xtask -- scenes` per EXECUTION §4. Record counts.
Scenes rendered and judged: 0. U-3 compares 36 before and 36 after under docs/progress/u4g/{before,after}/. Use a scratch copy of pic_programmer.kicad_pro.
Run `kelvin-app --scene NAME --size WxH --theme THEME --scale 1 --at 1 --scroll-bars always --snap OUT.png PROJECT` for 1440×900 light, 960×640 light and 1440×900 dark.
First: gerber-measure, gerber-reload, gerber-sketch-all. Then gerber-grid-cursor, gerber-cleared-undo, gerber-cleared-all-undo, gerber-page-a4, gerber-page-a3, gerber-kicad, gerber-page-kicad, gerber-palette, gerber-page-palette.
Judge each against design-bar §8. Record the worst grade and any miss in docs/progress/u4g/below-a.md. Verify Undo feedback expires at 1.2 s for one row and 3 s for all.
Exercise mm, mil, inch, mirror, pan, zoom and Esc. Cancel a Locate picker, then locate two missing files in turn. Verify the drawing changes only after both succeed. Switch active and hidden layers and click the color chip.
Deviations: approved shell and renderer hooks. PageInfo::standard gives ANSI A 8.5×11 in and B 11×17 in, correcting the brief's A example.
Unsure about: rail fit with KiCad and paper at 960 px, clipped crosshairs at dock edges and the active outline across zoom levels. Check empty legacy plots without D-codes or X2 metadata, which reload treats as unreadable.
Lead's verdict: pending renders and final gates. Partial Gerber reload and marker exposure both failed under mutation and passed on restoration. [Proof](../../../progress/release-U-3.md).
