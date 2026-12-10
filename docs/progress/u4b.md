# U4b canvas text and fit progress

Branch `t3/U4b`. Before pictures: the lead rendered the 51 scenes into
`~/kelvin-build/u3-before/u4b/<scene>.png`; the lane opened the S1 and
S2 pictures named below and checked its code against them. Lane
renders nothing (EXECUTION section 4).

## Shared mechanisms built

- Halo, schematic: `Painter::halo_stroke` in
  `crates/render/src/sch/text.rs` strokes the same glyphs about
  2 screen px wider on each side (4 x `world_per_pixel` of pen) in
  the sheet background colour before the text itself, so wires,
  pins and outlines under a field stay visible between glyph
  strokes. Gated on `!is_printing` and not on the selection-shadow
  layer. Applied in `draw_field`, in the symbol-child branch of
  `draw_sch_text`, and for plain `Text` items in `draw_sch_text`.
  Labels and sheet pins keep KiCad's drawing (no halo).
- Halo, board: only `bitmap_text` in
  `crates/render/src/pcb/paint/text.rs` (pad numbers, pad and track
  and via net names) draws its glyphs once wider (2 screen px a
  side from the painter's `world_per_pixel`) with paint layer
  `LAYER_PCB_BACKGROUND` before the glyphs. General board text
  (`stroke_text_fudged`: silkscreen, footprint fields) has no halo,
  as in KiCad. Gated on `!plotting && !printing` and on a nonzero
  screen scale. Outline-font glyphs ignore stroke width, so the
  halo is a no-op for them (the default KiCad stroke font is
  covered).
- Print, plot and file safety: the schematic halo is off when
  `SchRenderSettings.is_printing` is set (the plot path). The board
  halo is off when `DisplayOptions.plotting` or `.printing` is set.
  Gerber, drill, placement and fab output are written by the engine
  (`crates/engine/src/pcb/plot/`), not by the render painters, and
  board and schematic files are written by the engine serializers, so
  no file Kelvin writes changes. A PNG made from the canvas is a
  picture of the view and shows the halo, as a screenshot in KiCad
  would show its screen drawing.
- Fit margin: one function everywhere now.
  `kelvin_render::fit_margin_px` (`crates/render/src/camera.rs`:
  6 percent of the smaller side, minimum 12 px) is called by canvas
  framing in `crates/app/src/canvas/mod.rs` and by every preview
  camera in `crates/render/src/library.rs`, replacing the flat
  48 px and the 0.7 / 1.2 / 1.1 / 1.25 zoom fudges.
- Text-inclusive extents: Footprint previews
  (`crates/render/src/library.rs` `preview_of`) now fit
  `footprint_bbox(..., true)` always. The footprint editor stage fit
  (`crates/app/src/shell/stage.rs`) uses `footprint_box(0, true)` for
  the single-footprint holder board. The symbol editor fit box
  growth drops from 1.48 to 1.12 (6 percent a side) in
  `crates/app/src/symbol_editor/mod.rs` (`zoom_fit_box`); its bounds
  already came from all prims, text included. The Gerber stage fit
  intersects the artwork bounds with the page rectangle when the
  page sheet is shown (`gerber_fit_extent` in
  `crates/app/src/shell/stage.rs`).

## KiCad parity findings (read on the PC at D:/kelvin/ref/kicad)

- Layer order, schematic: Kelvin `SCH_LAYER_ORDER`
  (`crates/render/src/sch/build.rs`) is identical to KiCad
  `eeschema/sch_view.h`, and the reversed draw order already puts
  REFERENCEPART/VALUEPART/FIELDS above DEVICE. Fields were therefore
  already drawn above the symbol body on a sheet; the halo is the
  change that makes them read over body strokes. No position moved.
- Hidden fields, symbol editor: KiCad defaults
  `show_hidden_lib_fields` and `show_hidden_lib_pins` to true
  (`eeschema/symbol_editor/symbol_editor_settings.cpp`, PARAM bool
  default `true`); Kelvin's engine default is true as well and
  stays true (exact port). `draw_field` dims hidden fields with
  `LAYER_HIDDEN` when they are shown (now also with the glyph
  halo) and never draws them when the option is off. On a sheet
  the default is off (`appearance.show_hidden_fields`). Positions
  stay KiCad's everywhere in this package. Whether the symbol
  editor should default hidden fields off is asked under
  "For the orchestrator" below; until answered, the port stands.
- Track net names: KiCad `PCB_PAINTER::renderNetNameForSegment`
  (`pcbnew/pcb_painter.cpp:875`) draws the name on the segment
  centreline at 0.55 of the track width, repeated along the segment.
  Kelvin keeps that placement outside net-colour mode. Inside
  net-colour mode the name sits beside the track (perpendicular
  offset 0.95 of the width, above/left side; radially outward on
  arcs) inside a background pill, once per connected run of the
  same net on its longest segment (`net_label_tracks` in
  `crates/render/src/pcb/paint/track.rs`, computed once per board
  build). That is the package decision UI-b0-44 and a screen-only
  deviation from KiCad.
- Pad numbers: KiCad's `GAL_LAYER_ORDER`
  (`pcbnew/pcb_draw_panel_gal.cpp`) is ported by
  `crates/render/src/pcb/layers.rs`; the front netname layer already
  renders above the plated-hole layers. The punch-through seen in
  UI-b7-14 is contrast where glyphs cross the drill circle, fixed by
  the halo; the number position stays KiCad's (pad centre).
- Footprint preview fit: KiCad `FOOTPRINT_PREVIEW_PANEL::
  fitToCurrentFootprint` (`pcbnew/footprint_preview_panel.cpp`)
  fits `GetBoundingBox(TextOnly())` and scales by 0.7. Kelvin ported
  both (`footprint_is_text_only` as the include-text flag, `scale *
  0.7`), which is exactly why REF** and the value crop on footprints
  with pads. The package decision (include silkscreen, 16 px
  padding) overrides both on screen; no file output is involved.
- Symbol editor pin electrical types: the canvas already draws
  KiCad's names through `pin_type_text`
  (`crates/engine/src/sch/erc/describe.rs`, used in
  `crates/render/src/sch/pins.rs`). The pin table rows used the
  file-format tokens from `pin_type_token` with underscores turned
  into spaces ("power in", "tri state"). Rows now use
  `pin_type_text` ("Power input", "Tri-state", "Passive", ...).

## Findings

One line per finding: commit is the branch tip at handoff (squashed
history on merge); "seen:" is the expectation to verify at the batch.

- UI-b7-08 (S1) symbol-export-view: seen in the before picture -
  the hidden Description, Datasheet and Footprint fields pile at
  one height through the LM358 triangle. The engine default stays
  KiCad's true (exact port); the pile is denied by the glyph halo
  only insofar as strokes stay readable. Whether to default the
  symbol editor to not drawing hidden fields is asked under "For
  the orchestrator" below. The Description/Datasheet caption
  under the symbol is not built; the Fields panel at the right
  already lists shown and hidden fields.
- UI-b0-32 symbol-point-editor: seen in the before picture - pin
  rows read "passive" in the table's corner and the hidden
  Description crosses the selected rectangle. Pin table now shows
  KiCad type names
  (`pin_type_text`); the ghost text and stray glyphs are drawn by
  `shell/tools/` (U4a owns the point-editor painter), helped by the
  render halo. Expected: type cell reads "Passive" with no prefix;
  to verify at the batch.
- UI-b0-44 net-colors-shape: in net-colour mode a connected run
  of one net on one layer gets one label, on its longest segment,
  beside the track inside a background pill (`net_label_tracks`,
  `netname_pill` in `crates/render/src/pcb/paint/track.rs`); pad
  fill and net colour painting unchanged. Outside net-colour mode
  the KiCad centreline placement is kept (parity above).
- UI-b2-21 footprint-dimensions: stage fit now frames the edited
  footprint including its texts (`footprint_box(0, true)`). The
  floating toolbar over the canvas is drawn by the tool strip
  (U4a/W1A files, not owned here). Expected: REF** inside the
  viewport; to verify at the batch.
- UI-b2-31 board-page-fit: seen in the before picture - the board
  has visible edges yet the fit is the page (81 percent, title
  block shown). `zoom_to_fit_extent` is reverted to KiCad's
  `document_extents` (Zoom to Fit keeps the page; "Zoom to Objects"
  is Kelvin's own command). The rail label and the Fit board
  segment belong to the status rail in
  `crates/app/src/shell/hud.rs` (W3D), not in this package's owned
  files; the finding waits for W3D.
- UI-b2-79 place-footprint-chooser: chooser previews go through
  `footprint_preview`, now fitted including silkscreen text with the
  shared margin. Expected: REF** and value inside the pane; to
  verify at the batch.
- UI-b3-57 sheet-hidden: hidden fields keep KiCad positions, drawn
  dimmed (`LAYER_HIDDEN`) with the halo when shown. Expected:
  readable dim stack, no longer competing with the drawing; to
  verify at the batch.
- UI-b4-18 symbol-text-follows: the dragging text and guides are
  drawn by `shell/tools/` (U4a owns them); the halo under field text
  is built in render. Expected: dragged text reads over the symbol;
  to verify at the batch with U4a.
- UI-b4-24 3d-front: the 3D camera fit lives in
  `crates/render/src/model3d/camera.rs` and `crates/app/src/viewer3d/`,
  neither in this package's owned files. Not built; needs a lead
  assignment to the 3D owner. Layer-eye side defaults likewise.
- UI-b5-05 gerber-sketch-lines: Gerber layer colours kept. The halo
  for Gerber silk text over copper fills would be built in
  `crates/render/src/gerber/`, not in the owned files (U4g owns
  Gerber colour work). Not built.
- UI-b5-10 gerber-page-zoom: stage fit now intersects artwork with
  the page when the page sheet is shown, so the artwork is centred
  in the page view instead of tiny in a corner. The two labelled
  commands already exist as actions (Zoom to Page in
  `crates/app/src/gerbview/display.rs`, fit via the stage fit); menu
  wording is the words track's. Expected at the batch.
- UI-b6-14 footprint-viewer: preview fits the whole footprint
  including silkscreen with the shared margin; dimension lines are
  drawn on the preview (`fpv_overlay_dimensions` in
  `crates/app/src/footprint_viewer/mod.rs`): body W x L from the
  F.Fab outline (omitted when a footprint has none) and pitch from
  the closest consecutive-numbered pad pair (omitted when none),
  in mm with ticks. Fit and 100% buttons sit beside the tabs and
  drive the preview canvas (`fpv_set_preview_zoom`). Expected:
  footprint fully in frame at real text size; to verify at the
  batch.
- UI-b6-16 footprint-viewer-3d: the preview already resets its
  camera on every candidate change (`crates/app/src/viewer3d/
  preview.rs` `take_preview_result`, framing 0.45). The stray
  navigator gizmo is drawn by `crates/app/src/viewer3d/gpu.rs`,
  not in the owned files. Not built; needs the 3D owner.
- UI-b7-14 footprint-edit-library: seen in the before picture -
  white pad numbers vanish where they cross the drill holes, whose
  porcelain fill is the ground colour. Two fixes: the bitmap-text
  halo, and netname label colour now follows copper brightness in
  every palette (`crates/render/src/pcb/color.rs`), so porcelain
  labels are dark on mid copper and on light holes alike. Numbers
  keep KiCad's centre position.
- UI-b7-30 symbol-open: seen in the before picture - the hidden
  Description "Resistor" crosses the body (gone now by the
  UI-b7-08 default), and Reference/Value sit over the body centre.
  KiCad positions verified in Device.kicad_sym: Reference at
  (2.032, 0, 90 deg), Value at (0, 0, 90 deg), so the overlap is
  the library data, not a transform bug; neither text is moved.
  Fields already draw above the body (layer order parity above)
  and now carry the halo.

## Screens this package must lift

All nine (`symbol-open`, `footprint-text-table`, `symbol-de-morgan`,
`symbol-export-view`, `symbol-selected-field`, `gerber-page-zoom`,
`net-colors-shape`, `symbol-hidden-shown`, `symbol-units`) get the
halo and fit changes that touch them. Grades are the lead's to judge
on the batch pictures; nothing here is claimed grade A from code
reading alone. `docs/progress/u4b/below-a.md` is not written because
no screen was rendered in this lane (EXECUTION section 4); the lead
writes it from the batch pictures for the screens that stay below A,
with the causes recorded per finding above.

## For the orchestrator

Question (docs/deviations.md rule 5: the exact port stands until
you answer): KiCad's symbol editor defaults `show_hidden_lib_fields`
to true (`eeschema/symbol_editor/symbol_editor_settings.cpp:87`),
and Kelvin's engine default is the same true. With it on, stock
symbols such as LM358 draw their hidden Description, Datasheet and
Footprint fields piled at one height through the body
(symbol-export-view before picture), and Device:R draws the hidden
Description across the body (symbol-open). The package decision
UI-b7-08 says "never draw hidden fields" in the symbol editor.
May Kelvin deviate on screen only - default `show_hidden_lib_fields`
to false in the symbol editor (the menu toggle still shows them
dimmed, positions unchanged) - and should a deviation entry be
written in docs/deviations.md in the same commit? Until you
answer, the default stays true.
