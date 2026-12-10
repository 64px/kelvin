# U4f footprint editor progress

Branch `t3/U4f`. Before pictures: `~/kelvin-build/u3-before/u4f/` did not exist
when the lane started (the lead renders it later today). The lane opened the
same scenes from the shared sweep in `~/kelvin-build/u3-before/all/` where
present (footprint-text-box-point-editor, footprint-dimension-point-editor,
footprint-assignment-3d, place-footprint-chooser-3d, footprint-viewer-3d) and
worked from code for the rest (footprint-associations, footprint-wizard,
footprint-wizard-page-2, footprint-text-table, footprint-assignment,
footprint-assignment-loading, footprint-assignment-equ,
footprint-assignment-filtered, footprint-assignment-assigned,
footprint-assignment-pins, footprint-fields-layers,
footprint-fields-orientation): no picture was guessed. The lane builds
nothing (EXECUTION section 4); the batch renders the after pictures.

## Findings

- UI-b2-25 (S1), 703685105: inspector title is one line for the reference
  (`max_lines(1)` + truncate + help) with the kind as a fixed right-aligned
  text after the spacer; value stays the muted second line.
  seen (before): `footprint-text-box-point-editor.png` wraps the title over
  three lines over "Text Properties"; the dimension editor title truncates.
- UI-b2-28 (S1), 703685105: Kind::Table commit frames the new table
  (`zoom_to_selection` after selection in draw.rs commit_then; footprint view
  gained a `selection_bounds_in` arm); draw previews mark the first point
  "Table origin" and the cursor "Cursor start" (board tables: first click is
  "Cursor start", the point the table origin follows is "Table origin").
  Scene staging frames the table area. No before picture existed.
- UI-b7-11 (S1), 703685105: field Layer pick lists the board's enabled layers
  (`board.enabled_layers.ui_order()`, the inspector's own source), current
  value pinned first and checked; orientation cells show the degree sign
  ("90°") and commit strips it, so free angles still parse and store the
  same raw values. No before picture existed.
- UI-b1-05 (S2), d3f46b207: associations keeps its single Close primary; the
  generic form footer no longer adds Cancel beside a lone Close default
  button (form_footer.rs). No before picture existed.
- UI-b1-19 (S2), d3f46b207: wizard labels are the KiCad parameter names only
  ("Width", "Exposed pad on/off"); the unit moves inside the field as the
  trailing unit text (Field.unit_text, new); footer is Back, Next, Cancel,
  Export Footprint to Editor (Reset Parameters removed per the decision's
  footer list; reopening the wizard resets parameters through layout());
  the dry-run "Will add N" summary is suppressed for footprint.wizard.
  unverified: Kelvin draws no live wizard preview (checked
  dialogs/pcb/footprint_wizard.rs and the footprint-wizard scene: the dialog
  stands over the editor canvas showing the open footprint). KiCad draws
  one; building it is a feature outside this release.
- UI-b2-26 (S2), d3f46b207: inspector shows a read-only Measured row after
  Units ("0.2000 in · 5.0800 mm" for the staged dimension). The Units and
  Units Format rows already carry KiCad's exact property and enum terms
  (engine port: properties/tables/pcb_dimension.rs,
  properties/enums.rs DIM_UNITS_MODE/DIM_UNITS_FORMAT); KiCad source is not
  on this Mac, so no rename was made on a guess and engine names are
  untouched. The dimension scene staging moves the crossbar to 6 mm so the
  dimension text clears the footprint value text in the picture; the
  engine text placement (crates/engine/src/pcb/dimension.rs
  update_aligned_text) is an exact KiCad port and its position is saved in
  the file, so it is unchanged (see Deviations in the done record).
  seen (before): `footprint-dimension-point-editor.png` Units=Inches beside
  mm numbers, "0.2 in" over "BC237".
- UI-b6-18 (S2), d3f46b207: assignment footer has one primary, "Save to
  Schematic" (Submit, default button), which saves and writes the file
  (fp_save(true), previously the second save button); OK and "Save to
  Schematic and File" are gone; the footer line states the file write.
  Cmd+S does the same. The header danger action is "Remove all N
  assignments" with the assigned count, confirmed by the existing ask
  (line and button repeat the count).
- UI-b6-22 (S2), d3f46b207: changed symbol rows carry an accent dot in a
  reserved slot; assigning a different footprint toasts
  "{reference} → {footprint}…" with the Undo caps. The assigned scene now
  assigns a footprint different from C1's current one, so the footer reads
  "1 changed" as the scene name promises.
  seen (before): `footprint-assignment-3d.png` footer "63 symbols, 0 changed"
  beside Undo/Redo/two saves/Cancel/OK; changed-state row marking absent.
- UI-b2-81 (S3), 5e7c83783: the shared 3D preview slot fits the model faces'
  bounds (sphere fit into the 45-degree frustum at 80% fill, pane aspect
  when known) and centres on the model, not the host board; the pane title
  help reads "Drag to rotate" on hover.
  seen (before): `place-footprint-chooser-3d.png` and
  `footprint-assignment-3d.png` show the model small on a cropped board
  fragment with an unexplained gizmo at the corner.

## KiCad parity

No engine file changed; the diff is crates/app only. File writers and
command arguments are unchanged: wizard args() sends the same raw parameter
strings (unit_text is display-only trailing text, never in the edit value);
the Measured row is read-only and never sent; assignment save sends the
same `symbol.assign_footprints` list as before and then the pre-existing
Action::Save file write; field cells store the same raw layer names and
the same f64 angle text (the degree sign is shown and stripped, never
stored); dimension text placement stays the engine's KiCad port, so saved
dimension text positions match KiCad. Camera framing, overlays, dots and
toasts write no files.

## Remaining

- Batch build, scene renders (16 scenes) and the lead's grading; the
  `unverified:` wizard preview above stays for the polish phase.
- Nothing else in the package is open.
