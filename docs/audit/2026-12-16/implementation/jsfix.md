# K-JS-06 and K-JS-10 to 13

State: written on branch `v02`, not built and not run. Checked here: `node --check` on `prelude.js`, the point rewrite run once in node on a `gr_poly` with an arc and on a `gr_line`, `git diff --check`.

## What changed

| Item | Change | Where |
| --- | --- | --- |
| K-JS-06 | `kelvin.parts.specFromDatasheet`; `datasheet` is the same function. `reference::spec_fields` returns the part spec fields. | `prelude.js`, `reference.rs`, `parts.rs` |
| K-JS-10 | Each symbol pin has `x_mm`, `y_mm`, `length_mm`; scripts also read `pin.at_mm` (not enumerable). `SYMBOL_CARD_BYTES` 2500 to 3700, so a card holds no fewer pins than before. | `engine/src/ax/library.rs`, `prelude.js` |
| K-JS-11 | Pictures go to `<folder>-check/`; the reply has `picture_folder`. `<x>/gerbers` counts as `<x>`; the project root gives `fab-check/`. | `export/fab_check.rs` |
| K-JS-12 | `setPoints` rewrites the points in the item text and applies `item.replace`. Same uuid, one undo step. | `prelude.js` |
| K-JS-13 | `lib.pick` returns up to 3 `alternatives` of `{symbol, footprint, reason}`; the key is absent when there are none. | `engine/src/ax/library.rs`, `ax/mod.rs` |

`x_mm`/`y_mm` are flat fields because the TOON encoder drops its table form when a row holds an array; 60 pins with `at_mm` arrays would pass the 6000-byte script reply limit.

## Wiring for the parent

`host.rs`, in `help`, the `Some(doc)` branch after the `guide` insert:

```rust
if let Some(fields) = reference::spec_fields(&doc.name) {
    entry["spec"] = json!(fields);
}
```

`host.rs`, `"datasheet"` arm: change the permission label to `"kelvin.parts.specFromDatasheet"`.

Without the first patch `spec_fields` is dead code and the help test fails.

## `kelvin.d.ts` signatures

```ts
// interface KelvinParts
/** ...existing text... Needs files.read. */
specFromDatasheet(options: { file: string; package?: string; mpn?: string }): { spec: any; package: string; pin_table_page: number; land_pattern_page: number; body_page: number | null; notes: string[] };
/** The older name of specFromDatasheet. */
datasheet(options: { file: string; package?: string; mpn?: string }): /* same */;
/** Draws a part spec (kelvin.help("kelvin.parts.create").spec lists the fields). Needs files.write. */
create(options: { spec: any; replace?: boolean }): /* unchanged */;

// kelvin.lib.symbol, pins[]
/** x_mm, y_mm: the pin's connection end in symbol coordinates, mm, y up as in the library file. On a sheet, a symbol at (X, Y) with no rotation or mirror has that end at (X + x_mm, Y - y_mm). at_mm is [x_mm, y_mm]. */
pins: { n: string; name: string; kind: string; unit: number; side: string; x_mm: number; y_mm: number; length_mm: number; readonly at_mm: [number, number] }[];

// kelvin.lib.pick
function pick(need: string): { symbol: string; footprint: string; value: string; model: boolean; note: string; alternatives?: { symbol: string; footprint: string; reason: string }[] };

// kelvin.shape.setPoints: "keeping its id, layer, width, stroke and fill"
function setPoints(id: string, points: [number, number][]): { id: string; old_id: string; id_changed: false; layer: string; shape: string; width: number; filled: boolean };

// kelvin.fab.check: replace "<folder>/check/<file>.png" with "<folder>-check/<file>.png"; reply adds picture_folder?: string
// kelvin.help return: add spec?: string
```

`the_docs_name_every_member_of_the_prelude_and_no_other` fails until `specFromDatasheet` is declared.

## Tests and mutations

Set `KICAD_CLI`. Without stock libraries the engine library tests return early and prove nothing.

| Package, filter | Mutation that must make it fail |
| --- | --- |
| `kelvin-engine symbol_card_places_each_pin_end` | `library.rs`: `-pin.position.y` to `pin.position.y` |
| `kelvin-engine pick_names_the_runners_up` | `footprint_variants`: `.take(MAX_FOOTPRINT_VARIANTS)` to `.take(0)` |
| `kelvin-engine the_largest_stock_symbol_card` | `symbol_card`: delete the `while bytes_of` loop |
| `kelvin-plugins lib_ops_return_cards` | `prelude.js`: delete the `hide(pin, { at_mm: ... })` loop |
| `kelvin-plugins set_points_keeps` | `prelude.js`: delete the `apply("item.replace", ...)` line |
| `kelvin-plugins set_points_refuses` | `prelude.js`: `const distinct = nm.slice();` |
| `kelvin-plugins check_pictures_go_beside` | `picture_folder`: delete the `gerbers` strip |
| `kelvin-plugins a_package_that_matches_its_board` | `rel` back to `{folder_arg}/check/{file_name}.png` |
| `kelvin-plugins a_script_reads_the_part_spec_fields` | `spec_fields` returns `None` |
| `kelvin-plugins the_docs_name_every_member` | existing gate for the d.ts edit |

## Limits

- `setPoints` keeps collinear corners. `board.add_polygon`, used before, removed them. Repeated and closing corners are still dropped.
- `setPoints` now keeps the stroke style; before, the new shape was solid.
- A footprint's own graphics remain out of reach of `setPoints`.
- Code that reads `id_changed` or expects a new id sees `false` and the old id.
- Old `<folder>/check/` pictures from earlier runs stay where they are.
- `alternatives` come from a fixed table and name-prefix footprint variants. They are not a ranked search.
- A script that returns a 60-pin card whole now gets a larger reply.
- Not edited: `builtin/part-import/index.js` and `engine/src/ax/recipes.tsv` still say `kelvin.parts.datasheet`, which works through the alias.
