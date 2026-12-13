# U4e below-A risks (ungraded by the lane)

The lane rendered nothing (EXECUTION section 4, batch rule), so no screen below
is graded here. Each entry names why the lead's batch picture may still fall
short of A and what the named cause would be.

- `symbol-properties-fields` (all widths): the spelled-out alignment segments
  (Left/Centre/Right, Top/Centre/Bottom) are sized by estimate (`fields_w::ALIGN`
  186 pt). Cause if short: a segment label clips or the column overflows its
  cell. At the small width the heads-plus-rows area now scrolls sideways;
  cause if short: the scroll container height (`area_h` from the dialog height)
  mismatches the sheet layout.
- `symbol-pin-table-grouped`, `symbol-pin-table-selected`: grouped rows blank
  their differing columns and summarise in the Pins column, but that column
  still materialises when grouping starts, reflowing the table (UI-b7-26
  territory, U2e's package). Cause if short: column shift on grouping.
- `lib-shape-properties`: the dialog has no Start/End rows (KiCad parity:
  geometry is edited on the canvas). Cause if short against the decision text:
  the decision expected labelled geometry rows in this surface; the lane judged
  them absent by design, not by omission.
- `preferences-symbol-colors`: the in-dialog preview stages Device:R with the
  pending theme values. Cause if short: a custom theme file's pending name does
  not resolve in `theme_file`, falling back to the KiCad palette; or the
  preview canvas shows the previous board preview when the symbol load fails.
- `symbol-checker-warnings`: severity is inferred from message text and only
  pin rows in the visible unit are clickable. Cause if short: a bare problem
  message the lead reads as a warning shows the error mark, or a graphics
  message has no select action.
- `symbol-fields-table-grouped`: group headers repeat per contiguous run of
  equal group-by values. Cause if short: the engine sort interleaves groups,
  so one group gets several headers.
- `edit-symbol-copy`: no code change (fit-on-open verified in code). Cause if
  short: the harness/fit timing issue named in the done record's Unsure list.
