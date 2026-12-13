# U4h · 3D viewer

Board designers switch layer presets and views repeatedly while inspecting a board. Keep Display Options in reach and show the active lighting and material next to the view. For an occasional image export, show the file and format before Enter.

Before pictures in ~/kelvin-build/u3-before/u4h/ are archived Windows snapshots, older than the audit. The current batch owns after pictures and all grades.

## de6bcd25e

- UI-b4-26. Seen in s10-3d-appearance-presets.png, s68-3d-viewports.png and 3d-switcher.png: the list meets the panel edge, and the headings disagree. models-pic-3d-cad.png and models-pic-3d-diffuse.png have no style label. The dock header and Display Options now flank the scrolling body. The switcher and dock share preset names. The look bar shows the material and active studio lighting.
- UI-b4-29. Seen in c-3d-export-dialog.png: OK, 300.000, no destination. c-3d-export.png still shows the build screen. The path starts at the project or board, the extension selects PNG or JPEG, and the format buttons update it. The checkbox shows the lock. The warning compares output pixels with the opening canvas, allowing half a pixel of rounding. Replacement requires confirmation.
- UI-b4-35. Seen in models-pic-3d-menu.png and s94-gerber-menu.png: On/Off state and three periods. pic-3d-palette.png predates the duplicate. The base keymap has two viewport rows. One binding now carries both chords. The active grid has a check independent of the keyboard cursor. Both Gerber display paths already use chrome::ellipsis.
- No archived 3d-dark-lab or 3d-warm-desk found. Use the batch pictures for both.

## Batch handoff

Integrate int/U-2 e49dc4b53 or later. Where edits overlap, keep U4h’s pinned list with chrome::scrolled and the RadioItem in appearance.rs, the dynamic Export action in export_dialog.rs and the conditional chrome::cut metadata in palette.rs. Keep the other U-2 changes.
Rustfmt parsed eight files. The source checks found one row with both shortcuts and 12 scene registrations. No build or scene grade in this lane. Tests and scene names are in done/U4h.md.
Check Browse, typed paths, PNG/JPEG switching, cancel and accept on replacement, and the warning after unlocking and editing one dimension. Check the full expanded dock at 960 × 640 and both shortcuts in the palette.
