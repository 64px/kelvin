# Schematic argument findings

All 79 operations in `~/kelvin-build/release-exec/access-1216/schematic.jsonl` are addressed. The rows held 57 `SIG-OMIT-UNSAID`, 33 `SIG-UI-WORDING` and 2 `SIG-JSON-SHAPELESS` findings. A re-run of `opus/extract_ops.py` and `opus/op_signals.py` on the current tree reports none of these three for any of the 79. Changes are description strings only, in `crates/engine/src/core/`. No handler, kind, default, choice list or check changed.

## Proof state

| Check | Result |
| --- | --- |
| Signal re-run, repo extractor and a copy that reads constants containing `;` | 0 of the three signals on the 79 |
| `rustfmt --edition 2024 --emit stdout` on each edited file (parse only) | all parse |
| `ax/units.rs` `measure`, reimplemented in Python, before and after on the changed numeric arguments | same result for each |
| Palette length flag (`app/src/shell/palette/form.rs`, `contains("nanometre")`), before and after | same result for each |
| Build, tests, app | not run |

The "before" text for the last two rows comes from the pre-edit extractor output, with `git show HEAD:` for arguments the extractor skips.

## Description text drives behaviour

A wording pass on arguments must keep these phrases, or behaviour changes with no compile error:

- `in millimetres` on a `Number` or `Json` argument makes `"210mm"` convert to millimetres. My first draft dropped it from `schematic.set_page_settings` `width` and `height`; restored.
- `nanometre` makes the app palette show an integer as a length in user units.
- `schematic unit` makes the agent surface divide nanometres by 100. My first draft of `schematic.connection_at` `at` and `slop` also told agents to pass 100 nm units, which was wrong there; restored to the repo convention.
- Two or more "number word" clauses make `enumerated` treat an integer as a choice code, not a length.

## Exceptions for the parent

| ID | Evidence | State |
| --- | --- | --- |
| `OP:table.edit` | `stroke_of` in `core/sch_table_edit.rs` stores `border_width` and `separators_width` as schematic units (100 nm) with no `to_iu`. The old text said nanometres, so `"0.1mm"` from an agent or the palette stores 10 mm. | Description now states what is stored and warns. Unit rule left as it was. Needs a handler or unit fix. |
| `OP:table.edit` | `app/src/dialogs/sch/table_properties.rs` fills the same widths through `fill_length`, as if they were nanometres (read, not run). | Outside my paths. |
| `OP:annotation.clear` `SIG-OMIT-UNSAID` | The quoted `page` text belongs to another constant named `PAGE`. The extractor resolves constants by name across files. | False evidence. |
| `OP:graphics.import`, `OP:lib_graphics.import` | DXF `units` is matched in any case, so `.values()` would refuse input accepted today. | No enum added. |
| `OP:symbol.set_library_links` | A `links` value that is not an array changes nothing and returns no error. | Described; handler unchanged. |
| `OP:item.align` | `grid_current`, `grid_wires`, `grid_text` and `grid_graphics` are not read; only `grid_connectable` is. | Described as such. |
| `OP:schematic.edit_text_and_graphics` | `orientation` `right` and `left` are the inverse of `label.add`. | Described; semantics unchanged. |

Extractor limits, for whoever owns `opus/extract_ops.py`: it skips a multi-line `ArgDef::new(..)` with a trailing comma, skips a constant whose text holds `;` (for example `design_block` `DESCRIPTION`), and resolves same-named constants globally. Arguments it skips were checked with a separate file-local scan.

## False statements corrected

- `field.set`: a path-like text is converted to a `file://` link, not refused. The sheet file field is refused.
- `item.repeat`: a selected group is repeated as a new group; the text said groups are refused.
- `sch_item.edit_points` and `move_point`: the item kinds now include lines, images, text boxes, table cells and sheets.
- `symbol.fields_table` `format`: `name` is required and was not listed.

## Shared constants

Edits to shared constants also change the text of operations outside the 79: `symbol_library.fields_table` (`RELATED_TO`) and the symbol point-editor operations (`POINT`, `LINE`). `symbol.set_fields` `variant` does not say what omission does; it is not in the list and is unchanged.

## Windows proof and mutations

1. `cargo check --workspace --all-targets`, then `cargo te`. Watch `ax/tests.rs`, `ax/units.rs`, the `ax/reference.rs` search tests (ranking reads description words), `crates/cli/tests/help.rs` and the app palette tests.
2. `every_argument_measured_in_schematic_units_takes_nanometres` must pass with `schematic.connection_at` `at` and `slop`. Mutation: change `schematic units` to `internal steps` in `at`; the test must fail on its `known` list.
3. Nothing pins the millimetre rule by name: an argument that loses the phrase only leaves the loop at `ax/tests.rs:783`. Add a test that resolves `schematic.set_page_settings` `{"paper":"User","width":"210mm","height":"148mm"}` to 210 and 148, then remove `in millimetres` from `width` and watch it fail.
4. `table.edit` `{"border_width":1524}` must store 1524. `{"border_width":"0.1524mm"}` through the agent surface shows the open defect above.
5. `a_repeated_group_copies_its_members_into_a_new_group` covers the corrected `item.repeat` text.

## Addressed arguments

| Operation | Signals in the row (`SIG-`) | Arguments reworded |
| --- | --- | --- |
| `OP:symbol.place` | UI-WORDING | value, footprint |
| `OP:label.add` | OMIT-UNSAID, UI-WORDING | orientation, shape, component_class, auto_rotate, show_intersheet_refs |
| `OP:sheet.add_from_file` | OMIT-UNSAID | page, border_color, background_color |
| `OP:sheet.import` | OMIT-UNSAID | page |
| `OP:sheet_pin.add` | OMIT-UNSAID | offset |
| `OP:sheet_pin.set` | OMIT-UNSAID | name, shape, size, font, bold, italic, color |
| `OP:text.add` | OMIT-UNSAID | size |
| `OP:text_box.add` | OMIT-UNSAID | size |
| `OP:graphics.import` | OMIT-UNSAID | units, at, origin |
| `OP:table.edit` | OMIT-UNSAID | external_border, header_border, border_width, border_style, border_color, row_lines, column_lines, separators_width, separators_style, separators_color, cells |
| `OP:schematic.annotate` | OMIT-UNSAID | document, ids, order, method, start_number |
| `OP:annotation.clear` | OMIT-UNSAID | document, ids |
| `OP:item.rotate` | OMIT-UNSAID, UI-WORDING | autoplace_fields, center |
| `OP:item.autoplace_fields` | UI-WORDING | allow_rejustify, align_to_grid |
| `OP:field.set` | OMIT-UNSAID, UI-WORDING | text, at, visible, show_name, can_autoplace, autoplace_fields, private, h_align, v_align, italic, bold, size, orientation, font, color, unit, page |
| `OP:schematic.set_page_settings` | OMIT-UNSAID | paper, width, height, portrait, title, date, revision, company, comment1, comment2, comment3, comment4, comment5, comment6, comment7, comment8, comment9, drawing_sheet, drawing_sheet_embed, export |
| `OP:text.justify` | OMIT-UNSAID, UI-WORDING | ids, field |
| `OP:schematic.edit_text_and_graphics` | OMIT-UNSAID, UI-WORDING | filter_field_name, filter_reference, filter_symbol, filter_net, filter_symbol_type, selection, text_size, text_color, h_align, v_align, italic, bold, font, orientation, visible, show_field_names, line_width, line_style, line_color, fill_color, junction_size, junction_color |
| `OP:clipboard.paste` | OMIT-UNSAID, UI-WORDING | page, mode, auto_annotate, at, ids, image |
| `OP:item.duplicate` | OMIT-UNSAID | page, auto_annotate, at |
| `OP:item.align` | OMIT-UNSAID | target, grid_current, grid_connectable, grid_wires, grid_text, grid_graphics |
| `OP:item.repeat` | OMIT-UNSAID | document |
| `OP:symbol.set_unit` | UI-WORDING | autoplace_fields |
| `OP:schematic.replace_all` | OMIT-UNSAID | document |
| `OP:schematic.replace` | OMIT-UNSAID, UI-WORDING | item, field |
| `OP:symbol.import_footprint_assignments` | UI-WORDING | visibility |
| `OP:item.drag` | OMIT-UNSAID | end_only |
| `OP:annotation.increment` | OMIT-UNSAID | document |
| `OP:sch_item.move_point` | UI-WORDING | id, point, line |
| `OP:symbol.rename_field` | UI-WORDING | from, to, keep_empty |
| `OP:symbol.field_add` | UI-WORDING | name |
| `OP:symbol.update` | OMIT-UNSAID, UI-WORDING | new_lib_id, ids, reference, value, lib_id, fields, remove_extra, reset_empty, reset_text |
| `OP:schematic.update_from_board` | UI-WORDING | other_fields |
| `OP:lib_symbol.create` | OMIT-UNSAID | parent |
| `OP:symbol.set_library_links` | OMIT-UNSAID | links |
| `OP:symbol_library.apply_fields_table` | OMIT-UNSAID, UI-WORDING | related_to, derive, remove_fields, rename_fields, add_fields, values |
| `OP:lib_symbol.set_properties` | OMIT-UNSAID | keywords, parent, unit_count, units_interchangeable, unit_names, body_styles, body_style_names, power, exclude_from_sim, exclude_from_bom, exclude_from_board, exclude_from_pos_files, show_pin_numbers, show_pin_names, pin_names_inside, pin_name_offset, footprint_filters, duplicate_pins_are_jumpers, jumper_pin_groups |
| `OP:lib_field.set` | OMIT-UNSAID | text, name, visible, show_name, at, h_align, v_align, italic, bold, size, orientation |
| `OP:lib_field.move` | UI-WORDING | field |
| `OP:lib_field.remove` | UI-WORDING | field |
| `OP:lib_symbol.save_as` | OMIT-UNSAID | conflicts |
| `OP:lib_symbol.export_svg` | OMIT-UNSAID, UI-WORDING | directory, file, include_hidden_fields |
| `OP:lib_pin.add` | UI-WORDING | at, length, alternates |
| `OP:lib_pin.set` | OMIT-UNSAID | id, at, number, name, type, shape, orientation, length, name_size, number_size, unit, body_style, visible, alternates |
| `OP:lib_pin.import_table` | OMIT-UNSAID | text, path |
| `OP:lib_shape.set` | OMIT-UNSAID | id, stroke_width, line_style, line_color, fill, fill_color, private, unit, body_style |
| `OP:lib_graphics.import` | OMIT-UNSAID | units, at, origin |
| `OP:lib_text_box.add` | UI-WORDING | id |
| `OP:design_block.set_properties` | UI-WORDING | name, fields, overwrite |
| `OP:design_block.save_sheet` | UI-WORDING | name, fields, overwrite |
| `OP:design_block.update_from_sheet` | UI-WORDING | fields, overwrite |
| `OP:design_block.save_board` | UI-WORDING | name, fields, overwrite |
| `OP:design_block.update_from_board` | UI-WORDING | overwrite |
| `OP:design_block.save_selection` | UI-WORDING | name, fields, overwrite |
| `OP:design_block.update_from_selection` | UI-WORDING | overwrite |
| `OP:design_block.save_to_linked` | UI-WORDING | overwrite |
| `OP:design_block.place` | OMIT-UNSAID | page |
| `OP:design_block.place_linked` | OMIT-UNSAID | page, at |
| `OP:design_block.place_as_sheet` | OMIT-UNSAID | page, border_color, background_color |
| `OP:grid.snap` | OMIT-UNSAID | skip |
| `OP:bus.members` | OMIT-UNSAID | page |
| `OP:symbol.fields_table` | JSON-SHAPELESS, OMIT-UNSAID, UI-WORDING | document, page, preset, format |
| `OP:schematic.find` | OMIT-UNSAID | document |
| `OP:schematic.search` | OMIT-UNSAID, UI-WORDING | tab, query, search_hidden_fields, search_metadata |
| `OP:sch.bom_generator` | OMIT-UNSAID | name, command |
| `OP:footprint.candidates` | OMIT-UNSAID | reference, library, text |
| `OP:footprint.auto_associate` | OMIT-UNSAID | equivalence_files |
| `OP:schematic.expand_connection` | OMIT-UNSAID | page |
| `OP:schematic.netclass_assignment` | OMIT-UNSAID | ids, page, pattern |
| `OP:schematic.net_navigator` | OMIT-UNSAID | net, filter, regex, ids, page, units |
| `OP:schematic.update_symbol_fields` | OMIT-UNSAID | ids, reference, value, lib_id, new_lib_id |
| `OP:schematic.connection_at` | OMIT-UNSAID | sheet, at, slop |
| `OP:schematic.drag_net_collision` | OMIT-UNSAID | page |
| `OP:clipboard.copy` | OMIT-UNSAID | page, reference |
| `OP:clipboard.copy_as_text` | OMIT-UNSAID | library, symbol |
| `OP:sch_item.edit_points` | UI-WORDING | id |
| `OP:lib_symbol.pin_table_text` | JSON-SHAPELESS | rows |
| `OP:lib_pin.parse_table` | OMIT-UNSAID | text, path |
| `OP:design_block.list` | OMIT-UNSAID | library |
