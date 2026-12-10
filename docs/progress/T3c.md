# T3c unsure rows, traced 2026-12-09

CMD-1095 Simulator analysis dialog Cancel: verified. `simulator_analysis_cancel` (`simulator/analysis.rs:248`) sets `sim(self).analysis = None`.
CMD-1097 Simulator format dialog Cancel: verified. `simulator_format_cancel` (`simulator/format.rs:113`) sets `sim(self).format_form = None`.
CMD-1098 Use this path: verified. `simulator_use_path` (`simulator/mod.rs:319`) stores the path, writes the ngspice path file, toasts on write failure, then `simulator_check_ngspice()`.
CMD-1099 Close simulator: verified. `close_simulator` (`simulator/mod.rs:330`) stops the run, drops the simulator, clears the operating points.
CMD-1111 PCM Close / Keep Open: verified. `close_pcm` (`pcm_dialog/mod.rs:308`) refuses while a transfer runs and asks when changes are pending; `pcm_keep_open` (`pcm_dialog/mod.rs:323`) clears the confirm.
CMD-1118 3D export dialog Cancel: verified. `close_export_dialog` (`viewer3d/export_dialog.rs:169`) clears `export_dialog`.
CMD-1124 Project manager Create: verified wired. `create_button` (`project_manager/new.rs:107`) binds `create(s, false)` when ready; the creation itself is the project-manager track's.
CMD-1126 Jobset Save: verified wired. The Save button (`project_manager/jobset.rs:544`) calls `save(s)`.
CMD-1129 Calculator keys and panels: verified wired. `pressed` (`calculator/mod.rs:130`) dispatches `Event::Press(button)` and stores. Test run: not run in the lane (EXECUTION section 4, a lane builds nothing; the batch runs `cargo test -p kelvin-app calculator`). Panels with tests: board_class, electrical_spacing_ipc2221, regulators, track_width. Panels without a test: cable_size, color_code, electrical_spacing_iec60664, eseries_display, fusing_current, galvanic_corrosion, resistor_calculator, rf_attenuators, transline, transline_models, via_size, wavelength.
