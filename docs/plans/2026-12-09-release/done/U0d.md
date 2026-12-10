# U0d seeds sheet symbol footprint
Lane: thread:delegated-task:command%3Amcp%3A366a3a01-6a28-4273-9ad9-4b7f85ed380a%3Adelegate-task%3A66d30df5-f30e-4154-9af7-bde839fd949d   Model: Ember 1.1   Branch: t3/U0d   Commits: dc73e11e1..093f0b977
Files changed: 19, 543 insertions, 79 deletions; largest: scene-contract.tsv 108, sheets.rs 77, sch_highlight.rs 72, groups.rs 59, scene_table.rs 43
Steps done: 1, 2, 4, 5, 6 (partly, see unsure)   Steps not done: 3 image-staged and symbol/footprint imports (batch), 7 design blocks after save-selection fix (batch), 8 fields probe/export-name and fp pins (batch), 9 item-colors-own (batch), Proof full-prefix renders, mutation proof, xtask gates file-size/dead-pub/dup-fn/comments/theme-check (seat queue; lead batch)
Anchors that had moved or were gone: none gone; all functions found by name. Helpers first added to shell/mod.rs, moved to sheets.rs, checks/run.rs, tools/sheet_draw.rs on review.
Ran:
cargo build --bin kelvin-app (seat, last commit 093f0b977): "Finished `dev` profile … in 33.26s" and in the pe4 call build succeeded again
cargo xtask scenes --only ds- (pre-contract-fix code): "scenes: 43 rendered, 0 skipped, 20 probed, 3 failures, 0 identical groups" (3 stale identical lines, since deleted)
cargo xtask scenes --only sheet- (sheet1): "scenes: 86 rendered, 0 skipped, 20 probed, 4 failures, 0 identical groups" (stale lines since deleted; preferences-sheet-colors crash is not U0d; sheet-line-point-editor probe flake since fixed)
cargo xtask scenes --only sheet-tool-wire (wire3): "FAIL sheet-tool-wire-45: differs from sheet-tool-wire by 0.3% in the region, needs 0.5%" (region retightened after; not re-rendered)
cargo xtask scenes --only point-editor (pe2): "scenes: 21 rendered, 0 skipped, 20 probed, 0 failures, 0 identical groups"
cargo xtask scenes --only table-cell-point-editor (pe4, last commit built in this call): "scenes: 1 rendered, 0 skipped, 1 probed, 0 failures, 0 identical groups"
Tests added: none; the proof is the sweep differs rules in scene-contract.tsv (batch)
Scenes rendered and judged:
ds-empty, ds-line, ds-bitmap, ds-all, ds-choice, ds-append, ds-options, ds-grid, ds-crosshair, ds-keywords, ds-error: meets section 8 (judged by eye, fixture items visible and selected)
ds-rect, ds-polygon, ds-item, ds-page, ds-light, ds-user-theme: batch (lead) (distinct digests in ds1 run, not individually viewed)
sheet-tool-wire-45: meets section 8 (judged by eye: zoomed, horizontal then 45 degree segment)
sheet-tool-wire, sheet-tool-wire-free: batch (lead) (differ by digest and diff box; contract regions retightened after last render)
sheet-image-point-editor: meets section 8 (60.9600 mm wide gradient, corner handles, point editor hint)
sheet-line-point-editor: batch (lead) (probe-clean in pe2; begin-only since)
table-cell-point-editor: meets section 8 (point editor hint and handle at the cell, inspector B2)
sheet-markers, sheet-markers-errors, sheet-errors-hidden, sheet-exclusions: meets section 8 (seeded red error at GND pin; panel closed/open/ignored as named; judged by eye in sheet1)
sheet-net-highlight-members: meets section 8 (seeded bus D[0..3] with D0-D2 members highlighted, judged by eye)
sheet-net-highlight: batch (lead) (zoom added; not viewed)
sheet-group-selected, sheet-group-entered: meets section 8 (frame plus name; banner and members selected, judged by eye)
sheet-group-inner: batch (lead) (not viewed)
sheet-directive: meets section 8 (Power directive label at the junction, judged by eye); sheet-directive-hidden, sheet-alt-icons-off: batch (lead)
sheet-alt-icons: meets section 8 (AD7380-4 placed, alternate icons at pins, judged by eye)
sheet-import-graphics-follow: meets section 8 (ghost graphics at the pointer, zoomed, judged by eye); sheet-import-graphics, sheet-import-graphics-placed: batch (lead)
image-staged, symbol-import-graphics, symbol-import-graphics-follow, footprint-import-graphics, footprint-import-graphics-placed: batch (lead)
sheet-design-blocks: batch (lead) (one block judged in sheet1; two-block save-selection fix unrendered); sheet-design-blocks-recent, design-block-properties, board-design-blocks, board-design-block-ghost: batch (lead)
symbol-fields-table-probe, symbol-fields-table-export-name, symbol-fields-table-variants, footprint-assignment-pins: batch (lead) (baselines judged; post-edit states unrendered)
item-colors-own: batch (lead) (preferences colours page staging unrendered)
Deviations from the package: ds item scenes pass the fixture path as the contract arg instead of --new-drawing-sheet (the flag opens a blank sheet and ignores a file argument; ds-empty keeps the flag)
Deviations: item-colors-own opens Preferences, Schematic Editor colours page (no Item Colors dialog exists; the toggle only toasts)
Deviations: markers scenes seed one power:GND symbol (pic_programmer has no ERC error to show); wire scenes jump-zoom and pin the rigged cursor; point-editor scenes begin without a drag (the drag collapsed the bitmap to its 1.27 mm minimum by snapping across its origin)
Unsure about: footprint-assignment-pins (pic_programmer netlist may carry no pin function; the scene then prints set-up and the sweep fails until the batch reads .err); symbol/footprint import forms with absolute temp paths (form check behaviour unrendered); design-block second block by save-selection (group side effect on canvas unrendered); fields probe sheet switch behind the modal table (visibility judged only from the baseline); item-colors-own page state; every batch (lead) scene above
Lead's verdict: accepted. Lead fix: `footprint-assignment-pins` switches the symbol filter off so that the list holds the footprint and its pin functions show; `ds-crosshair` and `sheet-alt-icons` difference rules.
