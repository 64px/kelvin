# 022-spice-polish

Branch `022-spice-polish`, seat `seat-app2`. Spec: row 7 of docs/plans/2026-12-20-0.2.2.md (kept outside the repo).

## Done
- `plot.rs`: `envelope` replaces the stride decimation. Per pixel column of the plot it keeps first, minimum, maximum and last point in path order (at most 4 vertices per column); the axes now fit on all points, not on the decimated ones.
- `plot.rs`, `view.rs`, `mod.rs`, `wheel.rs`: `Look::split` and the `Split panes` pill (shown when the run uses two or more units). `panes()` lays out one pane per unit with the shared x axis, one set of cursors drawn in every pane, x labels on the last pane only. The wheel acts on the pane under the pointer for y, on the shared x for x. `Drawing::well` became `wells`.
- `failure.rs`, `failure_fix.rs`: `classify` takes the netlist. New failures: a singular matrix in a netlist with no node 0 or `gnd` is "The circuit has no ground". Model failures name the owning element from the netlist. Card buttons: `Choose model` (selects the symbol, opens the Simulation Model dialog), `Show symbol` (docks the simulator, switches to the symbol's sheet, selects and zooms), `Add ground` (`symbol.place` of `power:GND` on pin 2 of the first `V` symbol, one undo step, then runs again).
- Scenes `simulator-split`, `simulator-failed-model`, `simulator-failed-ground` (+ scene-contract rows).
- docs/deviations.md entry.

## Evidence
- `cargo test -p kelvin-app -- simulator:: simulator_tests --include-ignored`: 50 passed, 0 failed (includes the 7 ignored ngspice cases).
- `cargo check --workspace --all-targets` finished; `comments`, `dead-pub`, `dup-fn`, `swallow`, `test-bar`, `theme-check` all 0 problems. `021-size-check.py`: 0 over.
- Break checks (all five new tests failed with the change, passed again after restore): stride code back in `envelope` fails the spike test; cursors drawn only in the first pane fails the split test; `has_ground` always false fails the ground test; `element_using` returning None fails the owner test; `set_selection` removed fails the fix test.
- Snapshots (judged against docs/design-bar.md): ~/kelvin-build/022/spice-polish/simulator-split.png, simulator-failed-model.png, simulator-failed-ground.png, simulator-failed.png (unchanged card with Run again, Show netlist, Copy error).

## Not proven / limits
- `Add ground` picks pin 2 of the first `V*` symbol; no cleverer net choice. A design without a `V` symbol gets no Add ground button.
- The failure scenes stage the error text on a real run; the real singular-matrix log from ngspice was checked by hand on the Mac (`ngspice -b`), not through the app.
- Split panes are off by default and per tab; not saved in the workbook.
- Jump to symbol follows `SymbolRef.sheet`; a symbol inside a hierarchical sheet instance is not tested.
- The envelope is a pixel-column envelope of the plot width at draw time; frame time was not measured.
