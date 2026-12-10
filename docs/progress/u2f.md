# U2f Numbers, units and net names

Lane t3/U2f (branch t3/u2f-numbers-units-names). Package:
docs/plans/2026-12-09-release/U2f-numbers-units-names.md.

Anchors re-found by name (line numbers moved): model::length/field_length/
length_text at model.rs:490/501/512; exact_length at palette/form.rs:369
(already a call to field_length; callers 677, 751, 771); Units::short_name
at model.rs:254; hud::cursor_sizing at hud.rs:122 (package said hud.rs:150).

Anchor corrections (package text is wrong here, code wins):
- shell/checks/inspect.rs:127 `unescape` undoes HTML entities for report
  text. It is not a net-name unescaper and stays.
- shell/palette/form_table.rs:28 `unescape` undoes table-cell \n and \\.
  It is not a net-name unescaper and stays.
- Net display instead calls the engine KiCad function directly at many
  sites (sch::common::unescape_string / font::strings::unescape_string,
  the same algorithm) or shows the raw name. display_net (new
  shell/net_name.rs) wraps font::strings::unescape_string once; sites
  below move to it. Stored names never change.

Left to U-1 (U1b/U1c own these files; not edited here):
- COPY-0262, COPY-0263 preferences/view.rs X (mm) / Y (mm) grid labels.
- COPY-0268, COPY-0269 render_job/view.rs Pivot/Pan mm suffixes.
- Preferences field unit beside the field (preferences/view.rs field())
  becoming a trailing unit inside the field: U1c/U4l rebuild that page.

## Decimal-format sites (grep \{..:\.N\} in crates/app/src, tests out)

LENGTH (migrate to field_length / length_text / engine string_from_value):
project_manager/welcome.rs:260 millimetres() (COPY-0267);
shell/sheet_pin.rs:57 side_phrase mm;
shell/ghost_diff.rs:417,459 moved mm (COPY-0271/0272);
gerbview/draw_params.rs:25 in_units (Gerber scale);
gerbview/inspect.rs:72 coords, :122 aperture V/H (Gerber scale);
drawing_sheet_editor/panel.rs:107, :506 page size mm (COPY-0270);
dialogs/pcb/pad_primitives.rs:15 mm float display;
dialogs/pcb/outset.rs:110 width fill nm/1e6;
dialogs/pcb/zone_properties.rs:385 offsets_text nm/1e6 (COPY-0264);
shell/tools/measure.rs:180-184 dimension_label digit table;
shell/palette/form_zone.rs:41 area/centre mm (COPY-0273);
shell/palette/form.rs:776 fill_number {:.6} generic fill -> shortest
exact text (Display), angle callers -> fill_angle/field_angle;
preferences/grid_list.rs:66 and preferences/mod.rs:161 shown()
generic-settings fill keep {:.6} trimmed: see KEEP.

ANGLE (migrate to angle_text / field_angle, KiCad Degrees):
gerbview/measure.rs:82 {:.1}deg; gerbview/inspect.rs:86 rotation {:.6};
gerbview/draw_params.rs:30 degrees {:.3};
shell/tools/angle_item.rs:92 {:.1}deg;
shell/mod.rs:2749 theta {:.3};
shell/palette/form.rs:442 decidegrees {:.1};
dialogs/pcb/move_exact.rs:96, position_relative.rs:132,
offset_item.rs:88,108 theta via fill_number;
dialogs/pcb/pad_properties.rs:408,456,504 angle fills via fill_number.

KEEP (not a length: counts, percents, times, frequencies, zoom, money,
logs): interactive_bench.rs:80,83; main.rs:99; viewer3d/stock_models.rs:44
(seconds); viewer3d/mod.rs:628 (ms log), :684 (zoom %);
remote_panel/interactive.rs:301; shell/engine_away.rs:628,630;
shell/saving.rs:301; shell/palette.rs:929 (bench ms);
shell/project_menu.rs:27 (MB); shell/mod.rs:1057,1331,1785,2761 (zoom %),
2832 (all ms logs); shell/zone_fill.rs:114 (seconds);
shell/export_3d.rs:186 (STEP tolerance, mm-denominated by the sweep
decision); setup/fields.rs:80 (checked at edit: whole-number field);
pcm_dialog/view.rs:39 (MB); canvas/compositor.rs:78 (ms stats);
gerbview/print.rs:62,63,67 (dimensionless scale);
drawing_sheet_editor/mod.rs:498 (zoom %);
simulator/tuner.rs:68 (normalized sim value);
render_job/mod.rs:102 (checked at edit);
vcs/compare/mod.rs:272 (ms log);
shell/tools/select.rs:499, shell/pcb/tables.rs:45, shell/pcb/jobs.rs:31,
shell/tools/route/loan.rs:275,285, shell/inspector/edit.rs:172 (ms logs);
shell/tools/route_hud.rs:264 (ohms, unit present);
shell/plugins/panel.rs:443 (seconds); shell/checks/panel.rs:75 (seconds);
shell/workspace/mod.rs:478,497 (MB/GB);
shell/workspace/bom.rs:169,171 (money);
shell/palette/menu/view_rows.rs:38 (percent);
shell/palette/form_import.rs:175 (dimensionless scale, trimmed);
preferences/mod.rs:161,399 shown()/dimming (generic settings numbers);
preferences/grid_list.rs:66 (generic settings numbers);
calculator/format.rs:6 (engineering values);
shell/props.rs:546 (checked at edit; generic property text).

## nm conversions (grep 1e6 / 1_000_000.0 in crates/app/src)

Display sites migrate with the decimal list above. Internal or parse
sites stay: dialogs/page_settings.rs:147,271 (engine mm API);
dialogs/sch/import_graphics.rs:85, dialogs/pcb/import_graphics.rs:105
(engine mm API); shell/mod.rs:693 grid_nm (parse); preferences/mod.rs:752,
grid_list.rs:48,156 (settings parse/format pair); shell/palette/form.rs:388
length_nm scale table (parse). All other hits are test fixtures,
constants, or scene setups.

## Net-name display sites (move to display_net)

generators_dialog/view.rs:43,44; shell/net_inspector.rs:280,324;
shell/inspector.rs title (sel.reference, UI-b2-73);
shell/props.rs:512,524; shell/model.rs NetEntry::label;
shell/tools/via_net_card.rs:68; shell/tools/autoroute_card.rs:143,153,172;
viewer3d/mod.rs net_text; gerbview/inspect.rs:92;
gerbview/panel.rs:188; shell/mode_chip.rs:44,60;
dialogs/pcb/zone_manager.rs pick label; shell/palette/form_zone.rs net
text; dialogs/pcb/pad_properties.rs subject net;
gerbview/mod.rs:727 (already unescapes; move to display_net);
shell/plugins/params.rs:192,202 (same engine function);
crates/render canvas painters: pcb/paint/track.rs:60,82,123,
shape.rs:344, track.rs via netname, text.rs SHORT_NET_NAME/NET_NAME
(display_netname in pad.rs already shortens+unescapes; track/shape/via
painters bypass it; display_netname override branch also unescapes).
Check details: shell/checks/inspect.rs blocks() text lines carry net
names from engine reports; unescape there with display_net.
Internal matching (sync_selection, sch_highlight, find_bar) stays:
it compares stored names, it does not display them.

## COPY unit rows

0261 board_statistics/mod.rs:67 pass short_name (engine statistics
Units gains Mil, KiCad MessageTextFromValue digits).
0262/0263 left to U1c (above). 0264 zone_properties help+offsets in user
unit. 0265/0266 plot labels: engine arg is mm-denominated f64; convert
at form load/args in shell/plot.rs and shell/plot_board.rs.
0267 welcome size in user unit. 0268/0269 left to U1b (above).
0270 drawing sheet page in user unit. 0271/0272 ghost move in user
unit. 0273 zone area/centre in user unit.

## Particular findings

UI-b2-32 page settings: width/height defaults 0 show "0" placeholder;
fill_page already fills current size through fill_length in user unit.
Default becomes A4 nm so the placeholder reads as a size in the user
unit. Board/Schematic difference (sheet exports) is dialog structure,
left as is and recorded.
UI-b5-28 mouse speeds: Zoom speed gets its unit (pages.rs whole unit)
and spacemouse speeds already carry ranges; device presence text is
preferences-page content for U4l, recorded.
UI-b5-34 symbol defaults in mils: values convert mils->editor Units in
preferences edits_of/save (mod.rs), using grid_units for Eeschema.
UI-b0-52 move dialogs: defaults already 0 with unit suffix in field;
excess precision was theta fill_number {:.6}: fixed via fill_angle.
