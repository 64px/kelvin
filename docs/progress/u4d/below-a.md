# Screens below A, with the cause

- `sheet-sim-marked`: KiCad parity. sch_painter.cpp:2843 draws the same grey
  outline and circled cross in rgb(194,194,194); the decision table keeps it
  and adds panel and hover state instead.
- `table-cells-selected`: the opaque selected-cell fill is an app overlay
  above the scene canvas, so it covers cell text. A painter-level fill under
  the text would need render/sch or render/pcb work beyond this package.
- `page-settings-schematic`, `page-settings-board`: preview legibility is
  improved by size only (540x300); on A0 the title block text stays small.
  The lane had no picture of the red scribble to diagnose further.
- All other Proof scenes: not graded by this lane because no before or after
  picture was available to it (batch renders them). Cause: missing picture,
  not a known design cap.
