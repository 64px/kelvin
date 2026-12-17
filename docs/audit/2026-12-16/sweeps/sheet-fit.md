# `kelvin.build` left symbols and labels off the sheet

Two new design cases each spent 8 to 12 calls moving generated symbols and labels by hand.

## Causes

In `crates/plugins/src/build.js`:

1. Parts went in a fixed six-column grid. Every cell had the width of the widest part and the height of the tallest one.
2. Cells ignored label length, power symbols and fields.
3. The paper changed to A3 only above 40 parts, whatever their size.
4. The start position used pin rows from every sheet.
5. `symbol.place` named no document, so a build in a project with a child sheet failed.

## Change

- Each unit is measured from its real pin positions, placed once inside `kelvin.attempt` and rolled back. The box adds net labels, power symbols, `PWR_FLAG` and field text.
- Boxes are packed in rows, clear of the title block, on the first of A4, A3, A2, A1, A0 that holds them.
- Existing root-sheet content stays. New parts start below it.
- Every schematic call names the root document.
- Power symbols turn away from side pins. `PWR_FLAG` prefers a two-pin part.
- KiCad's field autoplace runs after labels and power symbols exist.

Board placement, holes, finish, pour and preflight are unchanged.

## Proof

Offline, the pinned binary `tmp-tokens16/first-checked` (sha256 starts `f05cb5ad1419f66f`), with the tree's `build.js` evaluated inside `do {code}`. No Rust was compiled. A 26-part design (MCU module, USB C, regulator, header, long net names):

| | before | after |
| --- | --- | --- |
| Lowest pin or label | y = 368 mm on A4 (210 mm high) | inside A4 |
| Labels and fields in the render | overlapping | no overlap seen |
| ERC errors | 0 | 0 |

The seven build specs in `tests_build.rs` give the same nets, label, power symbol and no-connect counts before and after, with 0 ERC errors. A 144-pin MCU with 51 other parts beside a child sheet chose A1 and no two part pin boxes overlapped.

## Tests and mutations

New in `tests_sheet_fit.rs`, registered as a child module of `tests_build.rs`. The Rust was not compiled or run. Their scripts and assertions were replayed in Python through the pinned binary (paper read from the saved file).

| Mutation | Observed | Test that fails |
| --- | --- | --- |
| Reserve no label length | 7 labels cross a part | crowded |
| Drop pins common to all units | 6 labels cross a part | crowded |
| `symbol.place` without `document` | `document: is required` | child sheet |
| Never set the paper | x = 400 mm on A4 | paper |
| Old `build.js` | 10 pins off the sheet; child sheet build fails | crowded, child sheet |

## Limits

- A script cannot read the paper size. When the new layout needs more than A4, the paper is set to the size it needs, even if the user had chosen a larger one.
- A script cannot read a sheet symbol's size. It is taken as 50 mm high.
- Existing content is treated as one block down to its lowest item. An existing horizontal label counts its length downward, which can waste space.
- Field and label widths are estimates of 1.1 mm per character.
- Adjacent power pins on the top or bottom of a symbol, 2.54 mm apart, can still overlap their rail names. No wires are drawn.
- A layout too large for A0 runs past the page.
- `adding_a_subcircuit_to_powered_rails_keeps_one_driver_per_net` expects 5 power symbols and 0 ERC errors. On the pinned binary both the old and the new `build.js` give 7 and 2. Check it in the Cargo run.
