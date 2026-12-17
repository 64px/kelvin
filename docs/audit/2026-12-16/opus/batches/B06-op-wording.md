# B06: Engine operation wording: omitted arguments, dialog words

Files: the def files listed per operation below

Text-only; any worker, any order.

## Rules for the worker

- Read AGENTS.md first. Porting rules: a change may not alter any file Kelvin writes or any number or order in a KiCad-compatible output. Kelvin-only commands (pcb update, plugin, lib, ax, mcp) are not under that rule.
- Tests: add one only if it pins a bug, checks logic no gate reaches, or guards a contract (MCP/CLI/plugin API, the user's files). Break the behaviour once and watch it fail before committing.
- Builds go to the PC seats per AGENTS.md (CARGO_TARGET_DIR per lane, KICAD_CLI set, disk floor). Merge condition: cargo check --workspace --all-targets.
- The working tree was being edited while this audit ran. Before changing a file, re-read the cited lines; if the problem is gone, record that and move on.
- Report each recommendation as fixed, already fixed, or skipped with the reason, and rerun `python3 -I docs/audit/2026-12-16/opus/build_entries.py .` so status probes update.

## Recommendations, highest value first

### K-OP-OMIT (value 2, 165 entries): Say what happens when an optional argument is left out

Status: open (read in source on 2026-12-16; no automatic probe)

Problem. Optional arguments with no default and no omission rule leave the agent to guess (all items? none? the selection?).

Evidence:
- docs/audit/2026-12-16/opus/ops_signals.json (per-op evidence)
- crates/engine/src/core/args.rs:728-768 (schema)

Fix. Add a default or a 'leave out for ...' clause to the ArgDef.

Verify. op_signals.py reports no SIG-OMIT-UNSAID for the op.

Risk. Text-only for most; K-OP-ENUM changes validation, so add only values the run function accepts.

Operations (entry, source, evidence):

- `kelvin ax query` crates/ax/src/ax/shell.rs: optional query args without omission rule
- `item.set` crates/engine/src/core/commands.rs:182: optional arg `field` has no default and its description does not say what happens when it is left out: "The name of a field of the item (a symbol, sheet, or label) when the property is the field"
- `label.add` crates/engine/src/core/sch_create.rs:131: optional arg `orientation` has no default and its description does not say what happens when it is left out: "The side the text extends to from the anchor."
- `sheet.add_from_file` crates/engine/src/core/sch_import.rs:76: optional arg `page` has no default and its description does not say what happens when it is left out: "The page number of the sheet when several sheets use the document's file."
- `sheet.import` crates/engine/src/core/sch_import.rs:51: optional arg `page` has no default and its description does not say what happens when it is left out: "The page number of the sheet when several sheets use the document's file."
- `sheet_pin.add` crates/engine/src/core/sch_create.rs:209: optional arg `offset` has no default and its description does not say what happens when it is left out: "The distance along the side in nanometres, a multiple of 100."
- `sheet_pin.set` crates/engine/src/core/sch_create.rs:228: optional arg `name` has no default and its description does not say what happens when it is left out: "The new pin name; the sheet must not have another pin of this name."
- `text.add` crates/engine/src/core/sch_draw.rs:47: optional arg `size` has no default and its description does not say what happens when it is left out: "The text height and width in nanometres, from 0.01 mm to 1000 mm."
- `text_box.add` crates/engine/src/core/sch_draw.rs:70: optional arg `size` has no default and its description does not say what happens when it is left out: "The text height and width in nanometres, from 0.01 mm to 1000 mm."
- `graphics.import` crates/engine/src/core/sch_import_graphics.rs:27: optional arg `origin` has no default and its description does not say what happens when it is left out: "The place at point in nanometres: it sets the import offset."
- `table.edit` crates/engine/src/core/sch_table_edit.rs:18: optional arg `border_width` has no default and its description does not say what happens when it is left out: "The width of the border lines in nanometres."
- `schematic.annotate` crates/engine/src/core/sch_annotate.rs:50: optional arg `order` has no default and its description does not say what happens when it is left out: "Number by X position (left to right) or by Y position (top to bottom)."
- `annotation.clear` crates/engine/src/core/sch_annotate.rs:81: optional arg `page` has no default and its description does not say what happens when it is left out: "The page number of the sheet when several sheets use the document's file."
- `item.rotate` crates/engine/src/core/sch_edit.rs:35: optional arg `center` has no default and its description does not say what happens when it is left out: "The reference point of a move in progress, [x, y] in nanometres: symbols, junctions, shape"
- `field.set` crates/engine/src/core/sch_properties.rs:54: optional arg `text` has no default and its description does not say what happens when it is left out: "The new text."
- `schematic.set_page_settings` crates/engine/src/core/sch_page.rs:20: optional arg `paper` has no default and its description does not say what happens when it is left out: "The paper size."
- `text.justify` crates/engine/src/core/sch_justify.rs:14: optional arg `field` has no default and its description does not say what happens when it is left out: "The name of the field to justify on each owner."
- `schematic.edit_text_and_graphics` crates/engine/src/core/sch_global_edit.rs:28: optional arg `filter_field_name` has no default and its description does not say what happens when it is left out: "Only fields whose name matches this wildcard pattern."
- `clipboard.paste` crates/engine/src/core/sch_clipboard.rs:64: optional arg `ids` has no default and its description does not say what happens when it is left out: "Board only: the selected cells of one table. When the clipboard holds a table, its cells g"
- `circuit.paste` crates/engine/src/core/circuit.rs:44: optional arg `page` has no default and its description does not say what happens when it is left out: "The page number of the sheet, when several sheets show the document."
- `item.duplicate` crates/engine/src/core/sch_clipboard.rs:92: optional arg `at` has no default and its description does not say what happens when it is left out: "The pointer position, where the anchor lands, in nanometres."
- `item.align` crates/engine/src/core/sch_align.rs:18: optional arg `target` has no default and its description does not say what happens when it is left out: "The item that keeps its place, as the item under KiCad's cursor."
- `item.repeat` crates/engine/src/core/sch_repeat.rs:21: optional arg `document` has no default and its description does not say what happens when it is left out: "The schematic document, as summary names it; required without ids."
- `schematic.replace_all` crates/engine/src/core/sch_find.rs:71: optional arg `document` has no default and its description does not say what happens when it is left out: "Replace only on the first sheet path of this schematic document."
- `schematic.replace` crates/engine/src/core/sch_find.rs:94: optional arg `field` has no default and its description does not say what happens when it is left out: "The field name, for a match in a field."
- `drc.exclude` crates/engine/src/core/checks.rs:193: optional arg `comment` has no default and its description does not say what happens when it is left out: "The comment of the exclusion."
- `erc.exclude` crates/engine/src/core/checks.rs:225: optional arg `comment` has no default and its description does not say what happens when it is left out: "The comment of the exclusion."
- `ds_item.add` crates/engine/src/core/drawing_sheet/mod.rs:30: optional arg `end_x` has no default and its description does not say what happens when it is left out: "The end x of a line or rectangle, in millimetres."
- `ds_preview.set` crates/engine/src/core/drawing_sheet/mod.rs:150: optional arg `page` has no default and its description does not say what happens when it is left out: "The page type: A5 to A0, A to E, USLetter, USLegal, USLedger, GERBER, or User."
- `board.route` crates/engine/src/core/pcb_route.rs:30: optional arg `net` has no default and its description does not say what happens when it is left out: "A net name: only an item of this net starts the route."
- `board.route_diff_pair` crates/engine/src/core/pcb_route_pair.rs:20: optional arg `waypoints` has no default and its description does not say what happens when it is left out: "Points the pair passes on the way, in order."
- `item.drag` crates/engine/src/core/sch_drag.rs:44: optional arg `end_only` has no default and its description does not say what happens when it is left out: "Wires of `ids` whose end point only is selected, as the wires of Pin Wire are: the start p"
- `annotation.increment` crates/engine/src/core/sch_annotate.rs:95: optional arg `document` has no default and its description does not say what happens when it is left out: "The schematic document of the sheet; needed without all_sheets."
- `symbol.update` crates/engine/src/core/sch_change_symbols.rs:31: optional arg `ids` has no default and its description does not say what happens when it is left out: "Match these symbols."
- `board_item.rotate` crates/engine/src/core/pcb_edit.rs:33: optional arg `center` has no default and its description does not say what happens when it is left out: "The center of the rotation, [x, y] in nanometres."
- `board_item.flip` crates/engine/src/core/pcb_edit.rs:50: optional arg `center` has no default and its description does not say what happens when it is left out: "The point that stays, [x, y] in nanometres."
- `board_item.mirror` crates/engine/src/core/pcb_edit.rs:66: optional arg `center` has no default and its description does not say what happens when it is left out: "A point on the mirror axis, [x, y] in nanometres."
- `board_item.move_exact` crates/engine/src/core/pcb_edit.rs:405: optional arg `anchor` has no default and its description does not say what happens when it is left out: "What each item turns about: item, selection_center, aux_origin or point (anchor_x and anch"
- `board_group.set` crates/engine/src/core/pcb_group.rs:191: optional arg `name` has no default and its description does not say what happens when it is left out: "The group name."
- `board_item.align` crates/engine/src/core/pcb_align.rs:28: optional arg `cursor` has no default and its description does not say what happens when it is left out: "KiCad's cursor, [x, y] in nanometres: the item whose box holds it gives the line."
- `board_item.move_point` crates/engine/src/core/pcb_corner.rs:92: optional arg `point` has no default and its description does not say what happens when it is left out: "The index of the edit point; give point or line."
- `board_item.delete` crates/engine/src/core/pcb_delete.rs:22: optional arg `cursor` has no default and its description does not say what happens when it is left out: "The cursor, [x, y] in nanometres; it matters for one zone only."
- `board_item.outset` crates/engine/src/core/pcb_outset.rs:37: optional arg `grid_rounding` has no default and its description does not say what happens when it is left out: "Round rectangles outwards to this grid, in nanometres."
- `board_item.create_array` crates/engine/src/core/pcb_array.rs:27: optional arg `centre` has no default and its description does not say what happens when it is left out: "Circular: the centre, [x, y] in nanometres; required for a circular array."
- `board.place_footprint` crates/engine/src/core/pcb_create.rs:27: optional arg `at` has no default and its description does not say what happens when it is left out: "The position of the footprint's anchor, [x, y] in nanometres; give `at` or `near`."
- `board.add_via` crates/engine/src/core/pcb_via.rs:36: optional arg `diameter` has no default and its description does not say what happens when it is left out: "A custom via diameter in nanometres, given with drill."
- `board.stitch_vias` crates/engine/src/core/stitch_vias.rs:17: optional arg `net` has no default and its description does not say what happens when it is left out: "The net of the vias. Required along the edge; along a zone it picks the zone when no zone "
- `board.fanout` crates/engine/src/core/pcb_fanout.rs:33: optional arg `pads` has no default and its description does not say what happens when it is left out: "Only these pads of the nets, as REF.NUMBER such as U1.3, or as pad ids."
- `board_stackup.impedance_targets` crates/engine/src/core/impedance_targets.rs:23: optional arg `planes` has no default and its description does not say what happens when it is left out: "The reference plane layers, such as In1.Cu, instead of the ones found on the board."
- `board.inject_marker` crates/engine/src/core/pcb_marker.rs:14: optional arg `message` has no default and its description does not say what happens when it is left out: "The message of the marker."
- `board.set_title_block` crates/engine/src/core/pcb_origin.rs:14: optional arg `title` has no default and its description does not say what happens when it is left out: "The title."
- `board.set_page_settings` crates/engine/src/core/pcb_page.rs:19: optional arg `paper` has no default and its description does not say what happens when it is left out: "The paper size."
- `board.edit_text_and_graphics` crates/engine/src/core/pcb_global_edit.rs:30: optional arg `document` has no default and its description does not say what happens when it is left out: "A library footprint document, as Nickname:Name: edit its text and graphics in place of the"
- `board.edit_tracks_and_vias` crates/engine/src/core/pcb_global_tracks.rs:25: optional arg `filter_net` has no default and its description does not say what happens when it is left out: "Only items of this net."
- `board_item.set_track_via_properties` crates/engine/src/core/pcb_track_via_properties.rs:36: optional arg `shorting_nets` has no default and its description does not say what happens when it is left out: "What to do when the net change shorts the tracks with another net: ask refuses and names t"
- `board.remove_unused_pad_layers` crates/engine/src/core/pcb_unused_pad_layers.rs:17: optional arg `selection` has no default and its description does not say what happens when it is left out: "Only these vias, pads and footprints."
- `board.edit_zone` crates/engine/src/core/pcb_zone_edit.rs:27: optional arg `layers` has no default and its description does not say what happens when it is left out: "The layers of the zone: layer names of the board."
- `board.edit_teardrops` crates/engine/src/core/pcb_global_teardrops.rs:22: optional arg `action` has no default and its description does not say what happens when it is left out: "What to do with the teardrops of the items that pass the filters."
- `board.set_footprint_properties` crates/engine/src/core/pcb_footprint_properties.rs:18: optional arg `x` has no default and its description does not say what happens when it is left out: "The X position in nanometres."
- `board.import_graphics` crates/engine/src/core/pcb_import_graphics.rs:31: optional arg `at` has no default and its description does not say what happens when it is left out: "The point of the cursor in nanometres: the top left item lands on it."
- `board.edit_table` crates/engine/src/core/pcb_table_edit.rs:23: optional arg `layer` has no default and its description does not say what happens when it is left out: "The layer of the table: a layer name of the board."
- `board.add_microwave_gap` crates/engine/src/core/pcb_microwave.rs:30: optional arg `size` has no default and its description does not say what happens when it is left out: "The size of the gap in nm."
- `board.add_microwave_stub` crates/engine/src/core/pcb_microwave.rs:45: optional arg `size` has no default and its description does not say what happens when it is left out: "The size of the stub in nm."
- `board.add_microwave_stub_arc` crates/engine/src/core/pcb_microwave.rs:60: optional arg `radius` has no default and its description does not say what happens when it is left out: "The radius of the arc stub in nm."
- `board.add_microwave_inductor` crates/engine/src/core/pcb_microwave.rs:93: optional arg `length` has no default and its description does not say what happens when it is left out: "The length of the track in nm."
- `constraints.set` crates/engine/src/core/setup.rs:261: optional arg `min_clearance` has no default and its description does not say what happens when it is left out: "Minimum clearance."
- `teardrops.set` crates/engine/src/core/setup/board_rules.rs:141: optional arg `round` has no default and its description does not say what happens when it is left out: "Round shapes: max_length, max_width, length_ratio, width_ratio, width_to_size_filter_ratio"
- `tuning_patterns.set` crates/engine/src/core/setup/board_rules.rs:354: optional arg `single_track` has no default and its description does not say what happens when it is left out: "Single track: min_amplitude, max_amplitude, spacing, corner_style, corner_radius_percentag"
- `mask_paste.set` crates/engine/src/core/setup/board_rules.rs:500: optional arg `solder_mask_expansion` has no default and its description does not say what happens when it is left out: "Solder mask expansion."
- `board_formatting.set` crates/engine/src/core/setup/board_rules.rs:436: optional arg `dash_ratio` has no default and its description does not say what happens when it is left out: "Dash length as a ratio of the line width."
- `plot_settings.set` crates/engine/src/core/setup/plot_settings.rs:39: optional arg `format` has no default and its description does not say what happens when it is left out: "Plot format."
- `board_defaults.set` crates/engine/src/core/setup/defaults.rs:158: optional arg `silk_line_width` has no default and its description does not say what happens when it is left out: "Silk layers: line thickness."
- `board_stackup.set` crates/engine/src/core/setup/stackup.rs:166: optional arg `copper_layers` has no default and its description does not say what happens when it is left out: "The number of copper layers: an even number from 2 to 32."
- `board_finish.set` crates/engine/src/core/setup/stackup.rs:400: optional arg `finish` has no default and its description does not say what happens when it is left out: "The copper finish."
- `schematic_formatting.set` crates/engine/src/core/setup/sch_formatting.rs:118: optional arg `pin_symbol_size` has no default and its description does not say what happens when it is left out: "Pin symbol size."
- `schematic_annotation.set` crates/engine/src/core/setup/sch_annotation.rs:67: optional arg `unit_notation` has no default and its description does not say what happens when it is left out: "Symbol unit notation, 0 to 6."
- `bom_presets.set` crates/engine/src/core/setup/bom_presets.rs:34: optional arg `bom_presets` has no default and its description does not say what happens when it is left out: "The Bill of Materials presets."
- `board.autoroute` crates/engine/src/core/pcb_route_contract.rs:7: optional arg `scope` has no default and its description does not say what happens when it is left out: "Route the board or restrict connections to items, nets or a region."
- `board.autoroute_accept` crates/engine/src/core/pcb_route_auto_job.rs:253: optional arg `mode` has no default and its description does not say what happens when it is left out: "Keep all, discard, or keep selected nets and whole routes inside a box."
- `board.repeat_layout` crates/engine/src/core/pcb_multichannel.rs:45: optional arg `anchor` has no default and its description does not say what happens when it is left out: "The reference designator of the reference footprint that anchors each copy."
- `board.generate_rule_areas` crates/engine/src/core/pcb_multichannel_generate.rs:54: optional arg `sheets` has no default and its description does not say what happens when it is left out: "The sheet paths to generate areas for."
- `board.cleanup_tracks_and_vias` crates/engine/src/core/pcb_cleanup_tracks.rs:33: optional arg `net` has no default and its description does not say what happens when it is left out: "Filter: only the items of this net."
- `board.reannotate` crates/engine/src/core/pcb_reannotate.rs:31: optional arg `selection` has no default and its description does not say what happens when it is left out: "The selected footprints for the scope selection."
- `board_item.position_relative` crates/engine/src/core/pcb_position_relative.rs:15: optional arg `reference_item` has no default and its description does not say what happens when it is left out: "The reference item, for reference item."
- `board.swap_gate_nets` crates/engine/src/core/pcb_swap_nets.rs:43: optional arg `unit` has no default and its description does not say what happens when it is left out: "The name of the gate to swap with, when the pads are of one gate."
- `board.place_tuning_pattern` crates/engine/src/core/pcb_generators.rs:64: optional arg `min_amplitude` has no default and its description does not say what happens when it is left out: "Length Tuning Settings: the least amplitude of a meander in nanometres."
- `board.exchange_footprints` crates/engine/src/core/sync/exchange_footprints.rs:20: optional arg `selection` has no default and its description does not say what happens when it is left out: "The footprints of the match selected."
- `footprint.new` crates/engine/src/core/footprint_edit/library.rs:28: optional arg `pads` has no default and its description does not say what happens when it is left out: "Explicit layout: [{number, at_mm:[x,y], size_mm:[w,h], drill_mm?, shape?}]. Refuses existi"
- `footprint.set_properties` crates/engine/src/core/footprint_edit/properties.rs:27: optional arg `name` has no default and its description does not say what happens when it is left out: "The footprint name; a save writes the footprint under it. The value does not follow the na"
- `footprint_item.rotate` crates/engine/src/core/footprint_edit/items.rs:109: optional arg `center` has no default and its description does not say what happens when it is left out: "The center of the rotation, [x, y] in nanometres."
- `footprint_item.flip` crates/engine/src/core/footprint_edit/items.rs:125: optional arg `center` has no default and its description does not say what happens when it is left out: "The point that stays, [x, y] in nanometres."
- `footprint_item.mirror` crates/engine/src/core/footprint_edit/items.rs:140: optional arg `center` has no default and its description does not say what happens when it is left out: "A point on the mirror axis, [x, y] in nanometres."
- `lib_symbol.create` crates/engine/src/core/symbol_edit.rs:128: optional arg `parent` has no default and its description does not say what happens when it is left out: "A symbol of the same library to derive from."
- `symbol.set_library_links` crates/engine/src/core/symbol_edit/links.rs:29: optional arg `links` has no default and its description does not say what happens when it is left out: "A list of objects { "from": "LIBRARY:NAME", "to": "LIBRARY:NAME" }; the from values are th"
- `symbol_library.apply_fields_table` crates/engine/src/core/symbol_edit/fields_table.rs:49: optional arg `remove_fields` has no default and its description does not say what happens when it is left out: "Column names to remove."
- `lib_symbol.set_properties` crates/engine/src/core/symbol_edit/props.rs:25: optional arg `keywords` has no default and its description does not say what happens when it is left out: "The keywords."
- `lib_field.set` crates/engine/src/core/symbol_edit/props.rs:68: optional arg `text` has no default and its description does not say what happens when it is left out: "The field text."
- `lib_symbol.save_as` crates/engine/src/core/symbol_edit/save_as.rs:16: optional arg `conflicts` has no default and its description does not say what happens when it is left out: "The answer when a name is in use."
- `lib_symbol.export_svg` crates/engine/src/core/symbol_edit/files.rs:68: optional arg `file` has no default and its description does not say what happens when it is left out: "One SVG file, absolute or relative to the project directory, for the unit and body style b"
- `lib_pin.set` crates/engine/src/core/symbol_edit/draw.rs:130: optional arg `at` has no default and its description does not say what happens when it is left out: "The connection point in nanometres, before a new length moves it."
- `lib_pin.import_table` crates/engine/src/core/symbol_edit/pin_table.rs:41: optional arg `text` has no default and its description does not say what happens when it is left out: "The CSV or TSV text, as the clipboard holds it."
- `lib_shape.set` crates/engine/src/core/symbol_edit/draw.rs:221: optional arg `line_style` has no default and its description does not say what happens when it is left out: "The line style."
- `lib_graphics.import` crates/engine/src/core/symbol_edit/import_graphics.rs:14: optional arg `origin` has no default and its description does not say what happens when it is left out: "The place at point in nanometres: it sets the import offset."
- `design_block.place` crates/engine/src/core/design_block.rs:141: optional arg `page` has no default and its description does not say what happens when it is left out: "The page number of the sheet when several sheets use the document's file."
- `design_block.place_linked` crates/engine/src/core/design_block.rs:162: optional arg `page` has no default and its description does not say what happens when it is left out: "The page number of the sheet when several sheets use the document's file."
- `design_block.place_as_sheet` crates/engine/src/core/design_block/sch.rs:54: optional arg `page` has no default and its description does not say what happens when it is left out: "The page number of the sheet when several sheets use the document's file."
- `items` crates/engine/src/core/queries.rs:92: optional arg `kind` has no default and its description does not say what happens when it is left out: "Only items of this kind."
- `library.search` crates/engine/src/core/queries.rs:185: optional arg `library` has no default and its description does not say what happens when it is left out: "Search only this exact visible library nickname."
- `item.properties` crates/engine/src/core/queries.rs:197: optional arg `field` has no default and its description does not say what happens when it is left out: "The name of a field of the item (a symbol, sheet, or label) when the properties are the fi"
- `sim.run` crates/engine/src/core/queries.rs:211: optional arg `signals` has no default and its description does not say what happens when it is left out: "Signals as sim.signals names them; each comes back in `traces` from the same run."
- `sim.command_build` crates/engine/src/core/queries.rs:308: optional arg `previous` has no default and its description does not say what happens when it is left out: "The command of the tab before the edit. A command that differs from it loses its leading a"
- `sim.workbook_text` crates/engine/src/core/queries.rs:317: optional arg `user_signals` has no default and its description does not say what happens when it is left out: "The user-defined signals of the workbook, as expressions."
- `grid.snap` crates/engine/src/core/sch_grid.rs:30: optional arg `skip` has no default and its description does not say what happens when it is left out: "Items that the cursor moves: their anchors are skipped, and the grid is the largest grid o"
- `bus.members` crates/engine/src/core/sch_bus.rs:29: optional arg `page` has no default and its description does not say what happens when it is left out: "The page number of the sheet, for a file that several sheets use."
- `symbol.fields_table` crates/engine/src/core/sch_fields_table.rs:22: optional arg `document` has no default and its description does not say what happens when it is left out: "The sheet of the sheet scopes: its document."
- `schematic.find` crates/engine/src/core/sch_find.rs:48: optional arg `document` has no default and its description does not say what happens when it is left out: "Search only the first sheet path of this schematic document."
- `schematic.search` crates/engine/src/core/sch_search.rs:27: optional arg `query` has no default and its description does not say what happens when it is left out: "The text to search."
- `drc.markers` crates/engine/src/core/checks.rs:142: optional arg `severities` has no default and its description does not say what happens when it is left out: "The severity filter of the dialog: any of error, warning and exclusion."
- `board.autoroute_intent` crates/engine/src/core/pcb_autoroute.rs:167: optional arg `nets` has no default and its description does not say what happens when it is left out: "Restrict the table to these net names."
- `board.autoroute_failed` crates/engine/src/core/pcb_route_contract.rs:132: optional arg `cursor` has no default and its description does not say what happens when it is left out: "Continue from next_cursor or failed_cursor."
- `board.multichannel_areas` crates/engine/src/core/pcb_multichannel.rs:26: optional arg `reference` has no default and its description does not say what happens when it is left out: "The reference rule area: the uuid of its zone."
- `drc.report` crates/engine/src/core/checks.rs:157: optional arg `format` has no default and its description does not say what happens when it is left out: "The report file format."
- `erc.markers` crates/engine/src/core/checks.rs:168: optional arg `severities` has no default and its description does not say what happens when it is left out: "The severity filter of the dialog: any of error, warning and exclusion."
- `erc.report` crates/engine/src/core/checks.rs:182: optional arg `format` has no default and its description does not say what happens when it is left out: "The report file format."
- `sch.bom_generator` crates/engine/src/core/sch_bom.rs:17: optional arg `name` has no default and its description does not say what happens when it is left out: "The nickname that the list shows."
- `footprint.candidates` crates/engine/src/core/sch_cvpcb.rs:148: optional arg `reference` has no default and its description does not say what happens when it is left out: "The component whose filters and pin count apply."
- `footprint.auto_associate` crates/engine/src/core/sch_cvpcb.rs:169: optional arg `equivalence_files` has no default and its description does not say what happens when it is left out: "A list of .equ file names to use in place of the project's list."
- `schematic.expand_connection` crates/engine/src/core/sch_connection.rs:26: optional arg `page` has no default and its description does not say what happens when it is left out: "The page number of the sheet, for a file that several sheets use."
- `schematic.netclass_assignment` crates/engine/src/core/sch_netclass_assign.rs:22: optional arg `ids` has no default and its description does not say what happens when it is left out: "The selection of one sheet."
- `board.netclass_assignment` crates/engine/src/core/pcb_netclass_assign.rs:18: optional arg `ids` has no default and its description does not say what happens when it is left out: "The selection."
- `schematic.net_navigator` crates/engine/src/core/sch_net_navigator.rs:30: optional arg `net` has no default and its description does not say what happens when it is left out: "The highlighted connection; the tree shows this net alone."
- `schematic.update_symbol_fields` crates/engine/src/core/sch_change_symbols.rs:85: optional arg `ids` has no default and its description does not say what happens when it is left out: "Match these symbols."
- `schematic.connection_at` crates/engine/src/core/sch_net_navigator.rs:272: optional arg `slop` has no default and its description does not say what happens when it is left out: "The reach of a hit in schematic units."
- `schematic.drag_net_collision` crates/engine/src/core/sch_drag/net_collision.rs:32: optional arg `page` has no default and its description does not say what happens when it is left out: "The page number of the sheet, for a file that several sheets use."
- `clipboard.copy` crates/engine/src/core/sch_clipboard.rs:47: optional arg `reference` has no default and its description does not say what happens when it is left out: "Board only: the reference point of the selection, in nanometres."
- `circuit.copy` crates/engine/src/core/circuit.rs:27: optional arg `page` has no default and its description does not say what happens when it is left out: "The page number of the sheet, when several sheets show the document."
- `clipboard.copy_as_text` crates/engine/src/core/sch_copy_text.rs:28: optional arg `library` has no default and its description does not say what happens when it is left out: "The library nickname, for draw items of a library symbol."
- `design.audit` crates/engine/src/core/sync/audit.rs:9: optional arg `net` has no default and its description does not say what happens when it is left out: "The rail for rail_mismatch, such as VCC."
- `board.select_point` crates/engine/src/core/pcb_select_point.rs:54: optional arg `hidden_layers` has no default and its description does not say what happens when it is left out: "Layers that the view hides: their items are not selectable."
- `board.select_sheet` crates/engine/src/core/pcb_select.rs:101: optional arg `sheet` has no default and its description does not say what happens when it is left out: "The sheet path of the footprints, such as / or /<sheet uuid>."
- `board.snap` crates/engine/src/core/pcb_snap.rs:56: optional arg `skip` has no default and its description does not say what happens when it is left out: "Items that do not attract, with their children and members, such as the items that move."
- `board.search` crates/engine/src/core/pcb_search.rs:28: optional arg `query` has no default and its description does not say what happens when it is left out: "The text to search."
- `board.ratsnest` crates/engine/src/core/pcb_net_query.rs:40: optional arg `net` has no default and its description does not say what happens when it is left out: "Only this net."
- `board.net_inspector` crates/engine/src/core/pcb_net_inspector.rs:21: optional arg `filter` has no default and its description does not say what happens when it is left out: "Only the nets whose name or net class contains this text."
- `board_stackup.report` crates/engine/src/core/setup/stackup.rs:371: optional arg `copper_layers` has no default and its description does not say what happens when it is left out: "The number of copper layers: an even number from 2 to 32."
- `tuning_profile.calculate` crates/engine/src/core/setup/tuning.rs:247: optional arg `top_reference_layer` has no default and its description does not say what happens when it is left out: "The top reference layer."
- `lib_pin.parse_table` crates/engine/src/core/symbol_edit/pin_table.rs:83: optional arg `text` has no default and its description does not say what happens when it is left out: "The CSV or TSV text, as the clipboard holds it."
- `design_block.list` crates/engine/src/core/design_block.rs:191: optional arg `library` has no default and its description does not say what happens when it is left out: "Only this library."
- `vcs.diff` crates/engine/src/core/vcs.rs:81: optional arg `from` has no default and its description does not say what happens when it is left out: "The older revision."
- `vcs.commit` crates/engine/src/core/vcs.rs:200: optional arg `paths` has no default and its description does not say what happens when it is left out: "Paths from the root of the repository, with `/` as the separator."
- `vcs.amend` crates/engine/src/core/vcs.rs:208: optional arg `paths` has no default and its description does not say what happens when it is left out: "Paths from the root of the repository, with `/` as the separator."
- `vcs.revert` crates/engine/src/core/vcs.rs:231: optional arg `paths` has no default and its description does not say what happens when it is left out: "Paths from the root of the repository, with `/` as the separator."
- `vcs.remote` crates/engine/src/core/vcs.rs:238: optional arg `username` has no default and its description does not say what happens when it is left out: "The user name to put in the address."
- `vcs.clone` crates/engine/src/core/vcs.rs:296: optional arg `username` has no default and its description does not say what happens when it is left out: "The user name to put in the address."
- `project.templates` crates/engine/src/core/project.rs:33: optional arg `browsed` has no default and its description does not say what happens when it is left out: "Another folder of templates to scan."
- `project.import` crates/engine/src/core/project.rs:68: optional arg `sch_id` has no default and its description does not say what happens when it is left out: "Format easyedapro: the id of the schematic to import when the project holds several."
- `project.import_schematic` crates/engine/src/core/project.rs:81: optional arg `sch_id` has no default and its description does not say what happens when it is left out: "Format easyedapro: the id of the schematic to import when the project holds several."
- `project.tree` crates/engine/src/core/project.rs:112: optional arg `dir` has no default and its description does not say what happens when it is left out: "A folder inside the project to list."
- `pcm.packages` crates/engine/src/core/project.rs:187: optional arg `search` has no default and its description does not say what happens when it is left out: "Words to search for."
- `pcm.install` crates/engine/src/core/project.rs:204: optional arg `version` has no default and its description does not say what happens when it is left out: "The version to install."
- `route.start` crates/engine/src/core/route_steps.rs:310: optional arg `net` has no default and its description does not say what happens when it is left out: "A net name: only an item of this net starts the route."
- `route.switch_layer` crates/engine/src/core/route_steps.rs:499: optional arg `layer` has no default and its description does not say what happens when it is left out: "The copper layer, such as B.Cu."
- `route.place_via` crates/engine/src/core/route_steps.rs:522: optional arg `layer` has no default and its description does not say what happens when it is left out: "The layer the via goes to."
- `route.set_settings` crates/engine/src/core/route_steps.rs:541: optional arg `mode` has no default and its description does not say what happens when it is left out: "The router mode."
- `route.set_sizes` crates/engine/src/core/route_steps.rs:596: optional arg `diff_pair_width` has no default and its description does not say what happens when it is left out: "With diff_pair_custom: the track width of each track of the pair in nanometres."

### K-OP-UIWORDS (value 2, 61 entries): Describe dialog-derived arguments by meaning, not by widget

Status: open (read in source on 2026-12-16; no automatic probe)

Problem. Arguments ported from dialogs are described as 'the Locked box', 'Size X' or a tab name; an agent cannot map a widget to intent.

Evidence:
- docs/audit/2026-12-16/opus/ops_signals.json (per-op evidence)
- crates/engine/src/core/args.rs:728-768 (schema)

Fix. Rewrite the description by meaning and unit; keep the KiCad widget name in parentheses.

Verify. op_signals.py reports no SIG-UI-WORDING for the op.

Risk. Text-only for most; K-OP-ENUM changes validation, so add only values the run function accepts.

Operations (entry, source, evidence):

- `item.set` crates/engine/src/core/commands.rs:182: arg `field` is described by KiCad dialog widgets ("The name of a field of the item (a symbol, sheet, or label) when the property is"), not by what the value means
- `symbol.place` crates/engine/src/core/sch_create.rs:39: arg `value` is described by KiCad dialog widgets ("The value field; left out, the library's value."), not by what the value means
- `label.add` crates/engine/src/core/sch_create.rs:131: arg `component_class` is described by KiCad dialog widgets ("The value of the Component Class field of a netclass flag."), not by what the value means
- `item.rotate` crates/engine/src/core/sch_edit.rs:35: arg `autoplace_fields` is described by KiCad dialog widgets ("Place the fields of the turned symbols again: the editing option Automatically p"), not by what the value means
- `item.autoplace_fields` crates/engine/src/core/sch_edit.rs:74: arg `allow_rejustify` is described by KiCad dialog widgets ("Let the placement change the justification of a symbol's fields: the editing opt"), not by what the value means
- `field.set` crates/engine/src/core/sch_properties.rs:54: arg `at` is described by KiCad dialog widgets ("The new position of the field's text as drawn, in nanometres."), not by what the value means
- `text.justify` crates/engine/src/core/sch_justify.rs:14: arg `ids` is described by KiCad dialog widgets ("The texts, text boxes, and labels, or the owners of the fields."), not by what the value means
- `schematic.edit_text_and_graphics` crates/engine/src/core/sch_global_edit.rs:28: arg `show_field_names` is described by KiCad dialog widgets ("Show or hide the names of fields."), not by what the value means
- `clipboard.paste` crates/engine/src/core/sch_clipboard.rs:64: arg `mode` is described by KiCad dialog widgets ("The choice of the Paste Special dialog; left out, a plain paste."), not by what the value means
- `symbol.set_unit` crates/engine/src/core/sch_symbol.rs:24: arg `autoplace_fields` is described by KiCad dialog widgets ("Place the fields of the symbol again: the editing option Automatically place sym"), not by what the value means
- `schematic.replace` crates/engine/src/core/sch_find.rs:94: arg `item` is described by KiCad dialog widgets ("The item of the match: a label, text, text box or sheet pin, or the owner of the"), not by what the value means
- `symbol.import_footprint_assignments` crates/engine/src/core/sch_cvpcb.rs:74: arg `visibility` is described by KiCad dialog widgets ("What to do with the visibility of the footprint fields."), not by what the value means
- `sch_item.move_point` crates/engine/src/core/sch_point_editor.rs:43: arg `id` is described by KiCad dialog widgets ("The graphic shape, the rule area, the text box or the hierarchical sheet."), not by what the value means
- `symbol.rename_field` crates/engine/src/core/sch_fields.rs:66: arg `to` is described by KiCad dialog widgets ("The new field name."), not by what the value means
- `symbol.field_add` crates/engine/src/core/sch_symbol_field_rows.rs:17: arg `name` is described by KiCad dialog widgets ("The field name; the default name of the dialog when absent."), not by what the value means
- `symbol.update` crates/engine/src/core/sch_change_symbols.rs:31: arg `remove_extra` is described by KiCad dialog widgets ("Remove the user fields that the library symbol does not have."), not by what the value means
- `board_item.align` crates/engine/src/core/pcb_align.rs:28: arg `cursor` is described by KiCad dialog widgets ("KiCad's cursor, [x, y] in nanometres: the item whose box holds it gives the line"), not by what the value means
- `board.add_footprint_field` crates/engine/src/core/pcb_properties.rs:38: arg `field` is described by KiCad dialog widgets ("The identifier of the new field."), not by what the value means
- `board.add_text_box` crates/engine/src/core/pcb_text.rs:62: arg `layer` is described by KiCad dialog widgets ("The layer of the text box: a layer name of the board, such as F.SilkS."), not by what the value means
- `board.edit_text_and_graphics` crates/engine/src/core/pcb_global_edit.rs:30: arg `document` is described by KiCad dialog widgets ("A library footprint document, as Nickname:Name: edit its text and graphics in pl"), not by what the value means
- `board.edit_zone` crates/engine/src/core/pcb_zone_edit.rs:27: arg `hatch_orientation` is described by KiCad dialog widgets ("The hatch angle in degrees, normalized to more than -180 and at most 180 as the "), not by what the value means
- `schematic.update_from_board` crates/engine/src/core/sch_back_annotate.rs:32: arg `other_fields` is described by KiCad dialog widgets ("Update, add and delete the other fields."), not by what the value means
- `board_layers.set` crates/engine/src/core/setup/layers.rs:71: arg `delete_items` is described by KiCad dialog widgets ("Delete the items on the layers that this call disables, as the Items list dialog"), not by what the value means
- `bom_presets.set` crates/engine/src/core/setup/bom_presets.rs:34: arg `bom_settings` is described by KiCad dialog widgets ("The current Bill of Materials settings: the view that the Symbol Fields Table op"), not by what the value means
- `board.autoroute` crates/engine/src/core/pcb_route_contract.rs:7: arg `field` is described by KiCad dialog widgets ("Search each connection over the clearance field of the board (all layers, vias a"), not by what the value means
- `board.cleanup_tracks_and_vias` crates/engine/src/core/pcb_cleanup_tracks.rs:33: arg `refill_zones` is described by KiCad dialog widgets ("Fill all zones before and after the cleanup, as the dialog option Refill zones b"), not by what the value means
- `symbol_library.apply_fields_table` crates/engine/src/core/symbol_edit/fields_table.rs:49: arg `add_fields` is described by KiCad dialog widgets ("Names of user field columns to add; every symbol of the scope gets the field."), not by what the value means
- `lib_field.move` crates/engine/src/core/symbol_edit/props.rs:121: arg `field` is described by KiCad dialog widgets ("The user field name."), not by what the value means
- `lib_field.remove` crates/engine/src/core/symbol_edit/props.rs:136: arg `field` is described by KiCad dialog widgets ("The user field name."), not by what the value means
- `lib_symbol.export_svg` crates/engine/src/core/symbol_edit/files.rs:68: arg `include_hidden_fields` is described by KiCad dialog widgets ("Plots the hidden fields."), not by what the value means
- `lib_pin.add` crates/engine/src/core/symbol_edit/draw.rs:100: arg `at` is described by KiCad dialog widgets ("The connection point in nanometres of a pin of 100 mils; another length moves it"), not by what the value means
- `lib_text_box.add` crates/engine/src/core/symbol_edit/draw.rs:270: arg `id` is described by KiCad dialog widgets ("The identifier of the new text box; without it, a new one."), not by what the value means
- `design_block.set_properties` crates/engine/src/core/design_block.rs:75: arg `name` is described by KiCad dialog widgets ("The block name. Left out, the name that KiCad's properties dialog proposes."), not by what the value means
- `design_block.save_sheet` crates/engine/src/core/design_block/sch.rs:31: arg `name` is described by KiCad dialog widgets ("The block name. Left out, the name that KiCad's properties dialog proposes."), not by what the value means
- `design_block.update_from_sheet` crates/engine/src/core/design_block/sch.rs:43: arg `overwrite` is described by KiCad dialog widgets ("Replace a block or a part of a block that exists, as the Overwrite button does."), not by what the value means
- `design_block.save_board` crates/engine/src/core/design_block/pcb.rs:28: arg `name` is described by KiCad dialog widgets ("The block name. Left out, the name that KiCad's properties dialog proposes."), not by what the value means
- `design_block.update_from_board` crates/engine/src/core/design_block/pcb.rs:39: arg `overwrite` is described by KiCad dialog widgets ("Replace a block or a part of a block that exists, as the Overwrite button does."), not by what the value means
- `design_block.save_selection` crates/engine/src/core/design_block.rs:96: arg `name` is described by KiCad dialog widgets ("The block name. Left out, the name that KiCad's properties dialog proposes."), not by what the value means
- `design_block.update_from_selection` crates/engine/src/core/design_block.rs:116: arg `overwrite` is described by KiCad dialog widgets ("Replace a block or a part of a block that exists, as the Overwrite button does."), not by what the value means
- `design_block.save_to_linked` crates/engine/src/core/design_block.rs:131: arg `overwrite` is described by KiCad dialog widgets ("Replace a block or a part of a block that exists, as the Overwrite button does."), not by what the value means
- `item.properties` crates/engine/src/core/queries.rs:197: arg `field` is described by KiCad dialog widgets ("The name of a field of the item (a symbol, sheet, or label) when the properties "), not by what the value means
- `sim.run` crates/engine/src/core/queries.rs:211: arg `measurement_formats` is described by KiCad dialog widgets ("The value format of each measurement, as the Format value dialog writes it: the "), not by what the value means
- `sim.workbook` crates/engine/src/core/queries.rs:287: arg `file` is described by KiCad dialog widgets ("A workbook (.wbk) file. Without it, the simulator's start: the workbook that the"), not by what the value means
- `sim.command_form` crates/engine/src/core/queries.rs:299: arg `command` is described by KiCad dialog widgets ("The simulation command of the analysis tab, or * for a new tab."), not by what the value means
- `sim.command_build` crates/engine/src/core/queries.rs:308: arg `page` is described by KiCad dialog widgets ("The page of the dialog: ac, sp, dc, tran, fft, pz, noise, op or custom."), not by what the value means
- `sim.workbook_text` crates/engine/src/core/queries.rs:317: arg `cursor_formats` is described by KiCad dialog widgets ("A list of {x, y} value formats, one for each cursor slot of the workbook: cursor"), not by what the value means
- `symbol.fields_table` crates/engine/src/core/sch_fields_table.rs:22: arg `format` is described by KiCad dialog widgets ("A BOM format preset in the project file's shape (field_delimiter, string_delimit"), not by what the value means
- `schematic.search` crates/engine/src/core/sch_search.rs:27: arg `tab` is described by KiCad dialog widgets ("The tab of the pane."), not by what the value means
- `drc.markers` crates/engine/src/core/checks.rs:142: arg `severities` is described by KiCad dialog widgets ("The severity filter of the dialog: any of error, warning and exclusion."), not by what the value means
- `drc.report` crates/engine/src/core/checks.rs:157: arg `severities` is described by KiCad dialog widgets ("The severity filter of the dialog: any of error, warning and exclusion."), not by what the value means
- `erc.markers` crates/engine/src/core/checks.rs:168: arg `severities` is described by KiCad dialog widgets ("The severity filter of the dialog: any of error, warning and exclusion."), not by what the value means
- `erc.report` crates/engine/src/core/checks.rs:182: arg `severities` is described by KiCad dialog widgets ("The severity filter of the dialog: any of error, warning and exclusion."), not by what the value means
- `sch_item.edit_points` crates/engine/src/core/sch_point_editor.rs:33: arg `id` is described by KiCad dialog widgets ("The graphic shape, the rule area, the text box or the hierarchical sheet."), not by what the value means
- `board.statistics` crates/engine/src/core/pcb_inspect.rs:32: arg `format` is described by KiCad dialog widgets ("json answers the values; text answers `text`, the report file of the dialog."), not by what the value means
- `board.export_vrml` crates/engine/src/core/pcb_inspect.rs:146: arg `copy_models` is described by KiCad dialog widgets ("Copy the model files into models_dir. Off embeds the models in the file and igno"), not by what the value means
- `board.search` crates/engine/src/core/pcb_search.rs:28: arg `tab` is described by KiCad dialog widgets ("The tab of the pane."), not by what the value means
- `vcs.changes` crates/engine/src/core/vcs.rs:109: arg `amend` is described by KiCad dialog widgets ("true for the amend dialog."), not by what the value means
- `project.new` crates/engine/src/core/project.rs:42: arg `path` is described by KiCad dialog widgets ("The project file or the path the new-project dialog gives; .kicad_pro is added."), not by what the value means
- `project.from_template` crates/engine/src/core/project.rs:53: arg `path` is described by KiCad dialog widgets ("The project file or the path the new-project dialog gives; .kicad_pro is added."), not by what the value means
- `project.import` crates/engine/src/core/project.rs:68: arg `path` is described by KiCad dialog widgets ("The project file or the path the new-project dialog gives; .kicad_pro is added."), not by what the value means
- `project.import_board` crates/engine/src/core/project.rs:93: arg `layer_mapping` is described by KiCad dialog widgets ("The layer mapping of the layer dialog: an object from the name of each imported "), not by what the value means

### K-OP-LONG (value 1, 0 entries): Shorten descriptions over 700 characters

Status: open (read in source on 2026-12-16; no automatic probe)

Problem. Long descriptions repeat in search detail and cost context on every lookup.

Evidence:
- docs/audit/2026-12-16/opus/ops_signals.json (per-op evidence)
- crates/engine/src/core/args.rs:728-768 (schema)

Fix. Move edge cases to the operation guide; keep the first sentence and the refusals.

Verify. op_signals.py reports no SIG-LONG-DESC.

Risk. Text-only for most; K-OP-ENUM changes validation, so add only values the run function accepts.

Operations (entry, source, evidence):

