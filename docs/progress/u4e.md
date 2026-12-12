# U4e progress

Base `5e208c74d` on `t3/U4e`. U1a, U1b, U2e verified merged (ancestors of HEAD); their fixes were kept, not redone.

Done (code; lead renders the batch — nothing built here):

- UI-b3-11 colours: symbol fragment preview on the Symbol Editor colours page, scene staging.
- UI-b6-34 empty stage button + first tree row; UI-b3-34 pin names "(no name)".
- UI-b3-15 rescue/remap report in the schematic; UI-b3-13 new-symbol hint.
- UI-b6-36/37/42 fields filter, hint, counts, Clear filter, Footprint slack; UI-b6-38 group headers + grouped scene; UI-b6-41 export suffix + delimiter names.
- UI-b7-25 checker title/severity/counts/click-pin. UI-b7-27 alignment labels, unit defaults, scroll-x, pin grouped summary.
- UI-b3-03 and UI-b3-10: verified in code, no edit (reasons and open questions in the findings below).

## Initial lane evidence before the batch build

## Commits

- `167c84099` release U4e: symbol colour preview stages a symbol, swatch rows keep item kinds (UI-b3-11 S1)
- `c394d7158` release U4e: empty symbol editor offers Open a symbol, first tree row selected; pin rows name unnamed pins (UI-b6-34, UI-b3-34)
- `db039a0e0` release U4e: rescue reports counts in the schematic, remap opens there, new-symbol name hint (UI-b3-15, UI-b3-13)
- `8d3169c4f` release U4e: fields filter placeholder and hint, shown-of-total count, Clear filter button, Footprint absorbs slack (UI-b6-37, UI-b6-42, UI-b6-36)
- `080b979d5` release U4e: fields group headers, grouped scene applies its preset, export suffix follows format, delimiter names (UI-b6-38, UI-b6-41)
- `0a01c7e5c` release U4e: symbol checker with one title, severity counts, click pin to select (UI-b7-25)
- `dbe00a5b6` release U4e: spelled-out field alignment, unit-name defaults, fields scroll-x; pin table grouped rows summarise pins (UI-b7-27)

## Findings

| Finding | Scene (proof) | Changed |
| --- | --- | --- |
| UI-b3-11 (S1) | symbol-editor-colors, preferences-symbol-colors, item-colors-own, item-colors-theme | Symbol Editor colours page now has a Preview block staging Device:R with the pending theme choice (`draw_color_preview` symbol branch, `symbol_preview`), refreshed on theme-chip and toggle edits. The `preferences-symbol-colors` scene stages Device:R in the symbol editor behind the dialog. Verified already present: the schematic colours page preview (embedded sheet), swatch rows with item-kind names, and the `symbol-editor-colors` scene opening Device:R. |
| UI-b3-03 | edit-symbol-copy | No code change; verified in code. Opening a library or copied symbol runs `rebuild_symbol(true)`, which fits `zoom_fit_box` of the drawn bounds (text-inclusive since U4b) with panel insets. The floating History pill is W4A's per the package ruling and is not touched. |
| UI-b3-10 | lib-shape-properties | No code change; verified in code. The scene's Properties opens the Shape Properties dialog (Width, Style, Color, Fill; KiCad's dialog has no geometry rows, geometry is edited on the canvas), so there are no bare "Start"/"End" rows to rename in this surface. Width uses `field_length` (zero-trimmed). Repeated Reference/Value rows do not occur: the side fields list shows each field once and the schematic inspector's `field_rows` de-duplicates by name. Decimal places are the engine's KiCad EDA_TEXT formatting (schematic 3 places short form, board 4) — see Unsure. |
| UI-b3-13 | new-symbol, new-symbol-derived | The footer blocked reason for this dialog is now the inline hint "Enter a name to enable Create symbol." (the button's full label; the decision text says "Create"). Verified already present: Derived-from is a searchable picker listing the target library's symbols (`Picker::LibrarySymbols`). |
| UI-b3-15 | rescue-symbols, remap-symbols | Rescue with no candidates now opens in the Schematic view a report dialog "N symbols checked, 0 missing." (N = distinct placed library ids, mirroring the engine's candidate scan). With candidates, the existing tick-list dialog opens in the Schematic view as the details. Remap Symbols now opens in the Schematic view (`open_remap`). |
| UI-b3-34 | inspect-symbol, inspect-symbol-edit, inspect-symbol-field | Schematic inspector pin rows show "(no name)" for an unnamed (`~` or empty) pin instead of a blank/dash; the number stays in the row label. Symbol-editor side pin rows do the same, and the electrical-type word is shrink-wrapped with its own tooltip instead of crowding the name. The inspector keeps type and graphic style in the row tooltip (existing `reason`), so no trailing tag is added. |
| UI-b6-34 | kiway-lib-edit | The empty stage centre message gains an "Open a symbol…" primary button that focuses the tree filter, and `show_symbol_editor` leaves the first tree row selected (cursor 0, keyed). |
| UI-b6-36 | symbol-fields-table | Footprint column now grows at weight 2.0 (absorbs slack); field panel rows have whole-row hover. Verified already present: Show/Group-by header row aligned to the checkbox columns, variant-strip disabled reasons as help texts, selected preset fill, left-aligned ink headers. Column order stays the preset's (KiCad fields order); see Unsure. |
| UI-b6-37 | symbol-fields-table | Filter placeholder is "Filter by reference…" with a separate 11 pt hint under the field: "↓ to edit first row". Footer shows the shown-of-total count when filtered. |
| UI-b6-38 | symbol-fields-table-grouped | Grouped rows now get a group header row before the first row of each multi-symbol group: "{group value} — {n} symbols" (Qty column already shows the collapsed count). The grouped scene now applies the "Grouped By Value" preset instead of toggling grouping off. Verified already present: applying a preset sets the Group symbols checkbox and the Show/Group-by columns from the preset, and the selected preset row is filled. |
| UI-b6-41 | symbol-fields-table-export | The output filename suffix now follows the format preset: a tab field delimiter gives `.tsv`, anything else `.csv`; only the suffix is replaced (the field stays editable). Delimiter rows show the delimiter's name ("comma", "semicolon", "tab", "space", "double quote", "single quote", "none") before the glyph input. |
| UI-b6-42 | symbol-fields-table-edited, symbol-fields-table-filter | The empty-filter state gains a "Clear filter" button. Footer counts read "{shown} of {total} rows" while filtered; the total comes from an unfiltered query in `fields_table_fill`. Verified already present: committing a cell refocuses the grid cell (`focus_when_shown` in `fields_table_commit`); the filter's autofocus mounts only once, so it cannot steal focus back. |
| UI-b7-25 | symbol-checker-warnings, symbol-checker-clean | One title ("Symbol Checker") for both states; the `WARNINGS` title constant is removed. HTML lines are grouped into entries (blank-line separated) with severity marks (error dot, warning diamond, the shared `severity_mark`; info gets a muted dot) and a counts row ("2 errors", "1 warning", …). A row naming a pin in the visible unit is a button: it selects that pin and closes the checker. The clean state keeps "No symbol issues found." |
| UI-b7-27 | symbol-properties, symbol-properties-fields, symbol-properties-units, symbol-properties-derived, symbol-pin-table-grouped, symbol-pin-table-selected | Fields tab: L/C/R and T/C/B are now Left/Centre/Right and Top/Centre/Bottom segmented text buttons with tooltips; column widths rebalanced (Align columns widened, Name/flag/size columns narrowed) and the heads-plus-rows area scrolls sideways at narrow widths so Up/Down/Delete stay reachable. Unit-name fields show their current default as placeholder ("Unit A", …) with a per-unit label. Pin table grouped rows: differing columns render blank (tooltip and a11y label say "Mixed values in N pins") and the summary column reads "N pins" under a "Pins" header. |

## Deviations and wording choices

- UI-b6-37 and UI-b6-42 both govern the fields footer count with different
  formats ("56 rows · 4 shown" vs "11 of 56 rows"). One footer shows
  "{shown} of {total} rows" while filtered (UI-b6-42's format).
- UI-b3-13's hint ends "enable Create symbol." (the actual button label)
  where the decision text says "Create".
- UI-b6-36's "Footprint last" is implemented as Footprint absorbing slack
  (grow weight 2.0); column order remains the preset's fields order.
- UI-b6-41's glyph stays in the input at 12 pt in the kit's ink colour; the
  name-first layout is as decided, the muted glyph colour is not (no
  TextInput text-colour builder in rune_kit).
- UI-b3-15's "checked" count is distinct placed library ids (the engine
  scans distinct ids), not placed instances.
- No KiCad file-format or output behaviour changes. The export suffix change
  alters only the suggested filename text in the dialog. No new entry for
  `docs/deviations.md` is proposed by this lane; the orchestrator rules on
  the export-suffix default if it wants one recorded.

## Below the bar

See `docs/progress/u4e/below-a.md`. The lane rendered nothing, so no screen
is graded here; the file lists the screens whose grade is at risk and why, for
the lead's batch judgement.

## Unsure

- UI-b3-03: fit-on-open already exists in code; if the lead's after picture
  still shows the copied symbol at the edge, this needs the picture back
  (suspects: fit applied with a stale viewport size in the harness, or
  bounds including far field texts).
- UI-b3-10: the decision's "3 places in mm everywhere" is not implemented.
  Length text comes from the engine's KiCad EDA_TEXT port (board distances
  4 places, schematic 3 short form). Changing the board policy is outside
  this package's owned files and breaks KiCad parity; the shape dialog's
  own fields already avoid the audit's 4-place trailing-zero values. Point
  fields in shared palette forms still read as one "x, y" field labelled
  "Start"/"End" — splitting those is the palette form's owner, not this
  package's.
- UI-b3-11: the symbol-colours preview reads pending preference values;
  a custom theme file chosen in the same session resolves through
  `theme_file` by its pending name. Unverified without a render.
- UI-b7-25: severity is inferred from message text ("Warning:" → warning,
  "Info:" → info, otherwise error) because the engine returns HTML strings
  only. Messages about graphics or pins outside the visible unit are plain
  rows (no pin to select). The duplicate-pin row selects the pin whose
  quoted name matches; with several quoted matches it stays plain.
- UI-b7-27: the 186 pt Align columns are estimated from the segmented
  control's padding (12 pt, widest label "Centre"); if they clip, the
  constant is in `fields_w`. The pin table's Pins column still appears when
  grouping starts (UI-b7-26/U2e boundary, unchanged here).
- UI-b6-38: group headers appear before the first row of each contiguous
  run of equal group-by values; if the engine's sort interleaves groups,
  headers repeat per run.
- Tests: none added and none run (batch rule). Existing tests that pin the
  old surfaces were checked by reading: the symbol checker test asserts on
  `lines`/`plain()` (unchanged), the remap test asserts the form opens
  (still true via `open_remap`). The lead's batch build is the first compile.
