# U4a progress (Ember lane, branch t3/U4a)

Before pictures: lead renders the 51 scenes into ~/kelvin-build/u3-before/u4a/ (step 1 is the lead's; this lane never builds the app). Every "seen" below is an expectation from the code, to verify at the batch.

- UI-b0-15 (f1482fb2f): seen: to verify at the batch — point-editor overlay strokes the arc through start/mid/end at 2px (arc_screen_points + test); construction dashed at 35 percent.
- UI-b0-29 (f1482fb2f): seen: to verify at the batch — construction geometry thinner/fainter (1px at 35 percent alpha, reach clipped to the view diagonal); angle labels in backed pills offset from the vertex.
- UI-b0-30 (f1482fb2f): seen: to verify at the batch — snap-anchor counts only behind the setting or KELVIN_DEBUG_HANDLES=1 (default off), total in a titled panel "Show snap anchors (debug)".
- UI-b1-33 (c16c0e47e + staging commit): seen: to verify at the batch — added ghost fill 50 percent, 2px floor; agent-ghost-added ticks until the ghost exists and centres the view on its bounds.
- UI-b1-42 (c16c0e47e): seen: to verify at the batch — schematic proposal ghost transparent fill (none) with dashed outline and accent squares at the new bounds corners.
- UI-b1-56 (ae8ad32b6): seen: to verify at the batch — rectangle/circle/text-box previews from the first point at the 2px floor with 50 percent fill, endpoint markers and the measure readout on the shape.
- UI-b2-02 (c16c0e47e): seen: to verify at the batch — carried item gets dashed bounding box, anchor cross at the cursor and a live X/Y pill at the cursor. Inspector Position half: by U4c3 (inspector content is out of this package's scope; only the canvas readout ships here).
- UI-b2-04 (c16c0e47e): seen: to verify at the batch — offset anchor-to-cursor dimension with end ticks and midpoint distance pill (no board-crossing line added by the carry overlay); snap/construction reach clipped to the view diagonal (f1482fb2f).
- UI-b2-13 (f1482fb2f): seen: to verify at the batch — handles 10pt drawn (14pt hovered/pressed), 24pt hit (distance 12); reference image outline stroked with a "Drag a corner" pill.
- UI-b2-18 (f1482fb2f): seen: to verify at the batch — group selection with no handles shows dashed member bounds and "Editing group · N members · Esc to exit". Inspector member list half: by U4c3.
- UI-b2-19 (f1482fb2f): seen: to verify at the batch — Edit Corners footer gains Insert corner / Delete corner / Done; the active or focused row rings its vertex on the canvas. Docking into the inspector waits for U1a parts (not merged); the pane already pins beside the open inspector.
- UI-b2-23 (staging commit): seen: to verify at the batch — footprint-point-editor stages the 4mm arc and jumps the view to it (14mm window); the centre handle remains, stroked arc through mid.
- UI-b2-41 (ae8ad32b6): seen: to verify at the batch — table rubber band at the 2px floor with cell fills; pill at the cursor reads width × height · layer name.
- UI-b2-58 (ae8ad32b6): seen: to verify at the batch — dimension scenes already span ≥10mm; preview now floors at 2px with endpoint markers and a pill value, with a marked-segment fallback; steps read "click the second point" / "click to place the dimension line".
- UI-b4-03 (c16c0e47e): seen: to verify at the batch — sheet ghosts keep the real scene style (engine preview with Highlight); placing/staged hint pill beside the pointer and no status-bar duplicate while a ghost runs. Scene zoom for sheet tools: chooser/stage fit is U4b's file.
- UI-b4-17 (c16c0e47e): seen: to verify at the batch — import dims the existing sheet (Emphasis::Dim), highlights the import, dashed bounds outline with a size pill at its top-left. The 40 percent opacity in the target layer colour needs the render emphasis alpha (U4b owns crates/render); Dim + Highlight is the app-side half.
- UI-b4-19 (c16c0e47e + ae8ad32b6): seen: to verify at the batch — sheet rectangle/Sheet/TextBox outlines from the first corner with end markers, Text placeholder pill, table inner grid; buses in the bus colour at ≥3px; junction/no-connect enlarged (≥5pt radius / ≥14pt box) with centre markers.

KiCad reads (step 4): no decision in this package required new KiCad source reads; the painters follow the package decision table over the KiCad-ported tools already in shell/tools. No KiCad-parity faults kept: none of the 17 findings is engine behaviour (the keep-radius logic itself is already engine-tested in pcb_corner_tests.rs).
