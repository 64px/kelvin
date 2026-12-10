# U4j screens that stay below A, with the cause

Written by the lane without rendering (EXECUTION section 4: the batch renders).
Each entry is a cause the lead should confirm or clear from the batch pictures;
nothing here was judged by eye in this lane.

- compare-symbol (Both, symbols differ): the schematic and library symbols still
  draw in the same colours when they differ, as KiCad's slider overlay does.
  Cause: KiCad parity. The verdict line and the Summary list carry the trust
  the overlay alone did not. Fixture for the orchestrator: colour the two
  symbols apart in the render crate (per-item colour override), which the
  symbol preview does not have today.
- compare-footprint and compare-footprint-blend (Both at blend 50): neither
  footprint is drawn at full opacity at the centre of the slider ([20, 20]
  forced transparency). Cause: UI-b2-93's decision ("never both at full
  opacity in the same spot") overrides KiCad's mapping, where both are opaque
  at 50 (docs/parity/02-actions-pcb.md, Compare Footprint with Library row).
  The endpoints 0 and 100 keep KiCad's values.
- compare-symbol, compare-footprint, compare-footprint-blend at 960 by 640:
  the compare panel is now a second card under the checks card in the right
  column and is the tallest thing in that column; the lane could not judge
  whether the column squeezes the checks list or clips the panel's controls
  at the small size. Cause: no rendering in this lane (batch-built). If the
  small picture clips, the fix is a height budget for the compare panel in
  checks::view, not a smaller drawing.
