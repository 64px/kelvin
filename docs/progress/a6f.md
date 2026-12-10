# A6f Read the settings you can set

Package: docs/plans/2026-12-09-release/A6f-read-the-settings-you-can-set.md
Branch: t3/a6f. Commits: 05734b61d (code and tests), records on top.

## Done

- Step 1 plot_settings: `read_plot_settings(board)` in setup/plot_settings.rs returns the plot_settings.set object (format, layers by name, layers_to_include_on_all_layers in sequence order, output_directory, drill_shape, scale_selection, dnp, black_and_white, gerber_precision, svg_precision, dxf_units and the 19 FLAGS booleans from the setter's own table). Values live on board.plot_params; the project file holds none of them.
- Step 2 layer_presets: `read_layer_presets(file)` returns {presets} sorted by name, first of a name wins, fields as layer_presets.set writes them.
- Step 3 viewports: page viewports returns {viewports_2d, viewports_3d}, each list in its setter's form, sorted by name.
- Step 4 title_block: `read_title_block(board)` in pcb_origin.rs returns title, date, revision, company, comment1-9 as board.set_title_block takes them.
- Step 5 recipe: one row in crates/engine/src/ax/recipes.tsv ("plot settings project read" -> read the project settings -> setup {page: "plot_settings"}).

Pages registered in PAGES and read_page in core/setup.rs. Proof tests in core/setup/tests.rs: setup_page_round_trips_what_the_setter_wrote, plot_settings_read_names_layers_not_numbers, plot_and_title_block_pages_say_board_only_without_a_board. Ran: nothing, batch-built (rustfmt parse check only).

## Listed, per step 4 of the package

- The schematic title block has no page reader. The root sheet title block is reachable internally (Design::screen_settings(0), written by schematic.set_page_settings in core/sch_page.rs) but no read_* page returns it, and read_page has no schematic. The title_block page answers {"board_only": true} when the design has no board. A schematic title block page would need its own package (its setter keeps absent fields, unlike board.set_title_block which empties them).
- HPGL plot format: plot_format() can be Hpgl from a file; the setter's parser has no hpgl spelling, so the reader omits format in that state (setting the read object back keeps the value).
- The setup page argument's enum in the generated docs gains four values; the agent-text pin (xtask/checks/agent-text-hash.txt) may need a repin in the batch.
