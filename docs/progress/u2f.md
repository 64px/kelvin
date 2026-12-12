# U2f Numbers, units and net names

Branch `t3/u2f-numbers-units-names`. Implementation complete. U-2 owns the batch build, mutations, theme check and scene judgments.

## Decisions

The two searches on `7fe20cc00` found 69 decimal lines and 32 conversion lines after the theme scan's source and test exclusions. Five lines match both, leaving 96 distinct lines. The package estimated 70 and 28. The table uses the original paths under `crates/app/src` and line numbers. D means a decimal format and C means a conversion.

LENGTH and ANGLE use the engine's field or message formatter at the relevant scale. The ruler's shared branch at measure.rs line 183 handles both. KEEP covers non-display arithmetic, parsing, storage, scene data, zoom, ratios, money and diagnostics. Mixed helpers in Preferences, render jobs and forms retain formatting only for non-length, non-angle values. The theme list also covers two uppercase Gerber scale bounds outside the lowercase search.

| Source | Hit | Decision | Original expression |
| --- | --- | --- | --- |
| `calculator/format.rs:6` | D | KEEP | `format!("{value:.6}")` |
| `calculator/panels/cable_size.rs:29` | C | KEEP | `const M2_TO_MM2: f64 = 1e6;` |
| `canvas/compositor.rs:78` | D | KEEP | `format!("{name}: n={} mean={mean:.3} p50={:.3} p95={:.3} max={:.3} ms", sorted.len(), at(0.5), at(0.95), at(1.0))` |
| `canvas/timer.rs:53` | C | KEEP | `Some((end - start) as f32 * self.period_ns / 1e6)` |
| `dialogs/page_settings.rs:147` | C | KEEP | `args.insert(name.into(), json!(nm as f64 / 1e6));` |
| `dialogs/page_settings.rs:271` | C | KEEP | `let millimetres = \|name: &str\| (values.get(name).and_then(Value::as_i64).unwrap_or_default() as f64 / 1e6).clamp(MIN_USER_SIZE_MM, MAX_USER_SIZE_MM);` |
| `dialogs/pcb/import_graphics.rs:105` | C | KEEP | `args.insert("line_width".to_owned(), json!(nm as f64 / 1e6));` |
| `dialogs/pcb/outset.rs:110` | C | LENGTH | `form.fill("width", &(f64::from(width) / 1e6).to_string());` |
| `dialogs/pcb/pad_primitives.rs:11` | C | KEEP | `text.parse::<f64>().map(\|mm\| (mm * 1_000_000.0).round() as i64).map_err(\|_\| format!("{text} is not a number"))` |
| `dialogs/pcb/pad_primitives.rs:15` | DC | LENGTH | `let text = format!("{:.6}", f64::from(value) / 1_000_000.0);` |
| `dialogs/pcb/zone_properties.rs:385` | C | LENGTH | `let mm = \|nm: i32\| format!("{}", f64::from(nm) / 1e6);` |
| `dialogs/pcb/zone_properties.rs:400` | C | KEEP | `rows.insert(layer.trim().to_owned(), json!([(x * 1e6).round() as i64, (y * 1e6).round() as i64]));` |
| `dialogs/sch/import_graphics.rs:85` | C | KEEP | `args.insert("line_width".to_owned(), json!(nm as f64 / 1e6));` |
| `drawing_sheet_editor/mod.rs:498` | D | KEEP | `let zoom = format!("{:.0}%", canvas.points_per_nm / one_to_one * 100.0);` |
| `drawing_sheet_editor/panel.rs:107` | D | LENGTH | `let text = format!("{value:.4}");` |
| `drawing_sheet_editor/panel.rs:506` | D | LENGTH | `let page = format!("{} {:.0} x {:.0} mm", state.page.type_as_string(), state.page.width_mm(), state.page.height_mm());` |
| `drawing_sheet_editor/tools.rs:153` | C | LENGTH | `crate::shell::model::length_text((f64::from(grid(s)) / IU_PER_MM * 1e6).round() as i64, crate::shell::model::Units::Mm)` |
| `gerbview/draw_params.rs:25` | D | LENGTH | `let text = format!("{:.5}", f64::from(iu) / per_unit);` |
| `gerbview/draw_params.rs:30` | D | ANGLE | `let text = format!("{value:.3}");` |
| `gerbview/inspect.rs:72` | D | LENGTH | `let at = \|p: kelvin_engine::geom::V2\| format!("({:.4}, {:.4})", f64::from(p.x) / per_unit, f64::from(p.y) / per_unit);` |
| `gerbview/inspect.rs:86` | D | ANGLE | `list.push(("Rotation".to_owned(), format!("{:.6}", params.rotation)));` |
| `gerbview/inspect.rs:122` | D | LENGTH | `"D{}   V {:.4} {unit}  H {:.4} {unit}   {}  attribute '{}'",` |
| `gerbview/measure.rs:82` | D | ANGLE | `m.text.set(format!("D {d} {unit}   \u{394}X {}   \u{394}Y {}   {angle:.1}\u{b0}", length(dx, units).0, length(dy, units).0));` |
| `gerbview/print.rs:67` | D | KEEP | `print.custom = TextEdit::new(format!("{value:.6}"));` |
| `gerbview/zoom.rs:25` | C | KEEP | `View::Board => (BOARD, 1e6, app_settings(new_pcbnew_settings).base.window.inner.zoom_factors),` |
| `gerbview/zoom.rs:26` | C | KEEP | `View::Footprint => (FOOTPRINT, 1e6, app_settings(new_footprint_editor_settings).base.window.inner.zoom_factors),` |
| `interactive_bench.rs:80` | D | KEEP | `println!("interactive_bench: {adapter} run {run}: no board: first frame {:?} ms after start (app clock), {:.0} ms wall from spawn; GPU {}", start.first_frame_ms, start.wall_ms, start.gpu);` |
| `interactive_bench.rs:83` | D | KEEP | `"interactive_bench: {adapter} run {run}: board: first frame {:?} ms, first full frame {:?} ms after start (app clock), {:.0} ms wall from spawn; GPU {}",` |
| `main.rs:99` | D | KEEP | `eprintln!("kelvin: first frame {:.0} ms after start", started.elapsed().as_secs_f64() * 1000.0);` |
| `pcm_dialog/view.rs:39` | D | KEEP | `Some(b) if b >= 1024 * 1024 => format!("{:.1} MB", b as f64 / 1000.0 / 1000.0),` |
| `preferences/grid_list.rs:48` | C | LENGTH | `let size = \|size: &str\| message_text_from_value(scale, unit, crate::shell::grid_nm(size) as f64 / 1e6 * scale.iu_per_mm, true, EdaDataType::Distance);` |
| `preferences/grid_list.rs:66` | D | LENGTH | `let text = format!("{value:.6}");` |
| `preferences/grid_list.rs:156` | C | KEEP | `let parse = \|text: &str\| length_nm(text.trim(), units).map(\|nm\| nm as f64 / 1e6).filter(\|value\| (MIN_MM..=MAX_MM).contains(value));` |
| `preferences/mod.rs:161` | D | KEEP | `let text = format!("{value:.6}");` |
| `preferences/mod.rs:399` | D | KEEP | `TextEdit::new(if *path == "appearance.hicontrast_dimming_factor" { format!("{value:.0}") } else { shown(value) })` |
| `preferences/mod.rs:752` | C | KEEP | `let value = if integer { Value::from(stored.round() as i64) } else { Value::from((stored * 1e6).round() / 1e6) };` |
| `project_manager/welcome.rs:260` | DC | LENGTH | `format!("{:.1}", nm as f64 / 1e6)` |
| `remote_panel/interactive.rs:301` | D | KEEP | `println!("interactive result: {passed} of {} checks pass in {:.0} s", run.checks.len(), started.elapsed().as_secs_f64());` |
| `render_job/mod.rs:102` | D | KEEP | `let text = format!("{value:.3}");` |
| `setup/fields.rs:80` | D | KEEP | `let shown = format!("{value:.0}");` |
| `shell/agentbar/scenes.rs:134` | C | KEEP | `let (x, y) = (f64::from(at.x) / 1e6, f64::from(at.y) / 1e6 + 8.0);` |
| `shell/checks/panel.rs:75` | D | KEEP | `if seconds >= 60.0 { format!("{} min {} s", seconds as u64 / 60, seconds as u64 % 60) } else { format!("{seconds:.2} s") }` |
| `shell/engine_away.rs:628` | D | KEEP | `eprintln!("kelvin: headless engine wait {:.3} ms at {:.3} ms", waited.elapsed().as_secs_f64() * 1000.0, self.ui.now * 1000.0);` |
| `shell/engine_away.rs:630` | D | KEEP | `eprintln!("kelvin: engine command {ran_ms:.1} ms, back after {:.1} ms", since.elapsed().as_secs_f64() * 1000.0);` |
| `shell/export_3d.rs:186` | D | LENGTH | `(!closed).then(\|\| format!("Board outline is missing or not closed using {tolerance:.3} mm tolerance. Run DRC for a full analysis."))` |
| `shell/ghost_diff.rs:417` | D | LENGTH | `.child(text(format!("{label} {moved:.2} mm")).font(ty::MICRO).color(c.accent_ink)),` |
| `shell/ghost_diff.rs:459` | D | LENGTH | `.child(text(format!("{} {:.2} mm", now.label, moved)).font(ty::MICRO).color(c.accent_ink)),` |
| `shell/inspector/edit.rs:172` | D | KEEP | `eprintln!("kelvin: engine command {:.1} ms on the frame (inspector)", started.elapsed().as_secs_f64() * 1000.0);` |
| `shell/mod.rs:693` | C | KEEP | `(value * if unit == "mil" { 25_400.0 } else { 1e6 }).round() as i64` |
| `shell/mod.rs:1057` | D | KEEP | `"kelvin: {} opened: engine {:.0} ms, first sheet scene {:.0} ms, board scene {:.0} ms",` |
| `shell/mod.rs:1331` | D | KEEP | `eprintln!("kelvin: headless rebuild wait {:.3} ms at {:.3} ms", started.elapsed().as_secs_f64() * 1000.0, self.ui.now * 1000.0);` |
| `shell/mod.rs:1785` | D | KEEP | `eprintln!("kelvin: engine command {:.1} ms on the frame ({})", started.elapsed().as_secs_f64() * 1000.0, calls.first().map_or("", \|call\| call.command.as_str()));` |
| `shell/mod.rs:2749` | D | ANGLE | `format!("X {x}  Y {y}  {unit}  r {}  theta {theta:.3}", length(dx.hypot(dy).round() as i64, units).0)` |
| `shell/mod.rs:2761` | D | KEEP | `self.zoom.set(format!("{:.0}%", canvas.points_per_nm / one_to_one * 100.0));` |
| `shell/mod.rs:2832` | D | KEEP | `eprintln!("kelvin: first full frame {:.0} ms after start, board upload {:.1} ms", started.elapsed().as_secs_f64() * 1000.0, s.canvases[BOARD].timing.upload_cpu_ms);` |
| `shell/palette/form.rs:388` | C | KEEP | `Units::Mm => (EdaUnits::Mm, 1e6),` |
| `shell/palette/form.rs:442` | D | ANGLE | `*edit = TextEdit::new(&trim_zeros(&format!("{:.1}", f64::from(decidegrees) / 10.0)));` |
| `shell/palette/form.rs:776` | D | KEEP | `self.fill(name, &trim_zeros(&format!("{value:.6}")));` |
| `shell/palette/form_import.rs:175` | D | KEEP | `Some(format!("{}, {} \u{d7} {} {unit} at scale {}", held.join(" and "), size(width), size(height), trim(&format!("{scale:.6}"))))` |
| `shell/palette/form_zone.rs:41` | D | LENGTH | `format!("{:.1} mm\u{b2} at {:.1}, {:.1}", facts.area_mm2, facts.centre_mm.0, facts.centre_mm.1),` |
| `shell/palette/menu/view_rows.rs:38` | D | KEEP | `if (pct - pct.round()).abs() < 0.05 { format!("{pct:.0}%") } else { format!("{pct:.1}%") }` |
| `shell/palette/scenes.rs:290` | C | KEEP | `if canvas.points_per_nm > 14.0 / 1_000_000.0 {` |
| `shell/palette/scenes.rs:291` | C | KEEP | `canvas.points_per_nm = 14.0 / 1_000_000.0;` |
| `shell/pcb/jobs.rs:31` | D | KEEP | `eprintln!("kelvin: connectivity {:.0} ms, {} ratsnest lines", started.elapsed().as_secs_f64() * 1000.0, edges.len());` |
| `shell/pcb/tables.rs:45` | D | KEEP | `eprintln!("kelvin: pick geometry {:.0} ms", started.elapsed().as_secs_f64() * 1000.0);` |
| `shell/plugins/panel.rs:443` | D | KEEP | `return foot.child(status(format!("Running {elapsed:.1} s"))).child(spacer()).child(cancel);` |
| `shell/probe.rs:19` | C | KEEP | `text_size: 1e6,` |
| `shell/project_menu.rs:27` | DC | KEEP | `Memory::Measured(bytes) => Some(format!("{:.0} MB", bytes as f64 / 1e6)),` |
| `shell/props.rs:546` | D | KEEP | `let text = format!("{v:.6}");` |
| `shell/saving.rs:301` | D | KEEP | `eprintln!("kelvin: headless save wait {:.3} ms at {:.3} ms", started.elapsed().as_secs_f64() * 1000.0, self.ui.now * 1000.0);` |
| `shell/sheet_pin.rs:57` | DC | LENGTH | `let mm = format!("{:.2}", offset as f64 / 1e6);` |
| `shell/tools/angle_item.rs:92` | D | ANGLE | `let label = format!("{:.1}°", corner.angle);` |
| `shell/tools/clarify.rs:193` | C | KEEP | `s.canvases[super::super::BOARD].jump_to(([f64::from(centre.x), f64::from(centre.y)], 14.0 / 1_000_000.0));` |
| `shell/tools/draw/scenes.rs:20` | C | KEEP | `let unit = if s.ui.view == View::Footprint { 2e5 } else { 1e6 };` |
| `shell/tools/draw_marks.rs:16` | C | KEEP | `let arm = (1_000_000.0 / 2.0 * scale).max(5.0);` |
| `shell/tools/grid_view.rs:111` | C | KEEP | `let (per_x, per_y) = (f64::from(ux[0] - o[0]) / 1e6, f64::from(uy[1] - o[1]) / 1e6);` |
| `shell/tools/measure.rs:180` | D | LENGTH | `EdaUnits::Um => format!("{user:.0}"),` |
| `shell/tools/measure.rs:181` | D | LENGTH | `EdaUnits::Mm => format!("{user:.3}"),` |
| `shell/tools/measure.rs:182` | D | LENGTH | `EdaUnits::Cm \| EdaUnits::Inch => format!("{user:.4}"),` |
| `shell/tools/measure.rs:183` | D | LENGTH | `EdaUnits::Mils \| EdaUnits::Degrees \| EdaUnits::Percent => format!("{user:.1}"),` |
| `shell/tools/measure.rs:184` | D | LENGTH | `_ => format!("{user:.6}"),` |
| `shell/tools/route/loan.rs:275` | D | KEEP | `eprintln!("kelvin: route start shown {:.1} ms after the input", sent.elapsed().as_secs_f64() * 1000.0);` |
| `shell/tools/route/loan.rs:285` | D | KEEP | `eprintln!("kelvin: {} shown {:.1} ms after the pointer", name.replace('.', " "), (now - r.sent_at) * 1000.0);` |
| `shell/tools/route_hud.rs:264` | D | KEEP | `(Some(format!("\u{2248} {:.0} \u{3a9}{kind}", z.ohms)), format!("{name} {}{assumed}", planes.join(" and ")))` |
| `shell/tools/select.rs:499` | D | KEEP | `eprintln!("kelvin: headless pick wait {:.3} ms at {:.3} ms", started.elapsed().as_secs_f64() * 1000.0, now * 1000.0);` |
| `shell/tools/smart_guides.rs:311` | C | KEEP | `s.canvases[BOARD].jump_to(([at[0] * 1e6, at[1] * 1e6], points_per_mm * 1e-6));` |
| `shell/workspace/bom.rs:169` | D | KEEP | `return format!("${value:.2}");` |
| `shell/workspace/bom.rs:171` | D | KEEP | `let digits = format!("{value:.4}");` |
| `shell/workspace/mod.rs:478` | DC | KEEP | `eprintln!("kelvin: {} added {:.0} MB resident", s.doc.project, added as f64 / 1e6);` |
| `shell/workspace/mod.rs:497` | D | KEEP | `s.toast("Open tabs use much memory", format!("The {} open projects hold about {:.1} GB of this computer's {:.0} GB. Close a tab you do not need to keep Kelvin quick.", s.workspace.tabs.len(), gb(held), gb(physical)), false);` |
| `shell/zone_fill.rs:114` | D | KEEP | `self.toast("Fill all zones", format!("The board changed during the {seconds:.1} s of the fill, so the new fills were not kept. Fill again."), false);` |
| `simulator/tuner.rs:68` | D | KEEP | `let mut text = format!("{normalized:.3}");` |
| `vcs/compare/mod.rs:272` | D | KEEP | `eprintln!("kelvin: compare built in {:.0} ms", started.elapsed().as_secs_f64() * 1000.0);` |
| `viewer3d/mod.rs:628` | D | KEEP | `eprintln!("kelvin: 3D view built in {:.0} ms, {} triangles", built.seconds * 1000.0, built.lists.vertices.len() / 3);` |
| `viewer3d/mod.rs:684` | D | KEEP | `self.zoom.set(if shown { format!("{:.0}%", 100.0 / camera.zoom) } else { String::new() });` |
| `viewer3d/stock_models.rs:44` | D | KEEP | `let mut detail = format!("{} from KiCad's library {} ({}) in {:.1} s.", plural(outcome.fetched.len(), "model", "models"), stock::LIBRARY_TAG, megabytes(outcome.bytes()), outcome.seconds);` |

## Implementation

- The palette, inspector, vertex editor and setup tables show trailing units. Page size hints use the loaded page. Move Exactly and Position Relative clear offsets after loading saved choices.
- COPY-0261 through COPY-0273 cover board statistics, grid fields, zone offsets, the two plot widths, project size, render pivot and pan, drawing sheet size, move distances and zone area and centre. The grid editor keeps its existing range and parser.
- Preferences translate stored mils and millimetres in both directions. KiCad 10.0.8 `common/dialogs/panel_mouse_settings_base.cpp` lines 59 and 81 give the 1 to 10 range for zoom and auto-pan.
- `shell/net_name.rs` decodes names for display. Net pickers retain the selected stored value even for duplicate labels. The renderer calls the same engine decoder directly. The check report's HTML and table cell's backslash decoders handle other formats and stay.
- `ad_hoc_decimals` compares file and trimmed line against 47 entries. `raw_net_display` allows zero direct net-name arguments. The navigator's internal keys are outside both checks.

## Remaining proof

U-2 must merge with U2a and run the tests, negative mutations, theme check and scenes in the package record. The two allow-listed notifications in `shell/workspace/mod.rs` and `shell/zone_fill.rs` use `say` on the integration branch and `toast` here. Refresh those lines at integration without increasing the count.
