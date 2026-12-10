# U4c1 screens that stay under A

Filled by the lane from code reading; the lead grades the batch pictures and
moves items that reach A out of this list.

- `draw-polygon-commit` (UI-b2-67): committed graphic polygon fill is solid
  layer colour in the render painter, as KiCad fills it (except Edge.Cuts
  and courtyards). Cause: KiCad parity for the written fill; preview alpha
  now matches KiCad's preview. Owner decision pending (see progress file).
- `draw-dim-aligned-commit` (UI-b2-65): committed dimension colour and
  weight follow the dimension layer (F.Silkscreen in scene staging, so
  near-black in the light theme). Cause: active-layer staging, not the
  dimension geometry (extension lines, arrowheads and value already come
  from the engine shapes). Confirm on the batch picture.
- `draw-table-commit` (UI-b2-42): inspector duplication of Position and
  Start, and the colour dropdown ordering, live in the inspector (U4c3).
  Cause: other package. Verified here only for the preview side.
- `reference-image-point-editor` (UI-b2-14): inspector scale numbers live
  in the inspector (U4c3 and U4a lift this screen too). Cause: other
  packages; dialog-side inline error and recovery button are in this batch.
- `rehatch` (UI-b2-07): the filled zones' drawn opacity is the render
  painter's zone fill (solid in ShowFilled mode from the layer opacity),
  not app code. Cause: render package; toast and history naming are fixed
  in this batch. Confirm legibility on the batch picture.
