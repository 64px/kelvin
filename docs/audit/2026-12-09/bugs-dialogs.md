# Dialogs and satellite editors audit (DLG)

Worktree: `/Users/hridyaagrawal/Honey/kelvin-wt/audit` at `98a8c364c`. Paths below are under `crates/app/src/` unless stated. Severity/confidence per `SCOUT-BRIEF.md`.

Framework traced first: `dialogs/mod.rs` (`open`/`show`/`remember`), `shell/palette/form.rs` (`check`/`apply`/`close`/`enter`, `Field::value`, `convert`, `length_nm`), `shell/palette/form_export.rs` (`check`/`run`/`off_the_frame`), `shell/confirm.rs`, `shell/mod.rs` key routing (`modal_open` at `shell/mod.rs:3681`). Generic dialogs validate through an engine preview (`preview_batch_output`) and map `CommandError::Argument` back to a field (`form.rs:942-967`); unparsable numbers become a JSON string (`convert`, `form.rs:410-411`) and are refused by `refusal()` (`form.rs:841-853`) when the field is shown. The findings below are the paths that bypass or defeat that validation.

### DLG-01 Preferences (and Configure Paths, Calculator) OK closes and applies in memory even when the settings write fails
- Severity: S1
- Confidence: confirmed
- Where: `preferences/mod.rs:698` `preferences_ok` (writes at 720-748); `configure_paths/mod.rs:103` `configure_paths_ok` (write at 167); `calculator/mod.rs:100` `store` (write at 110); engine `crates/engine/src/settings/json_settings.rs:296` `save_to_file` returns `bool`
- Trigger: make the user settings folder read-only (or the settings file read-only), change any preference, press OK.
- What happens: the dialog closes, the new values apply for this session only, and nothing tells the user. Next start silently reverts. Only the graphics adapter, appearance and move-wires writes (lines 749-760) toast on failure; all eight per-editor settings files ignore the `bool`.
- Cause:
  ```rust
  preferences.pcbnew.save_to_file(Some(&dir), false);
  preferences.eeschema.save_to_file(Some(&dir), false);
  ```
  `save_to_file` is `self.try_save_to_file(dir, force).unwrap_or(false)`, so a failed write is indistinguishable from success at every call site above. Same pattern in `configure_paths_ok` and calculator `store()` (called on every button press/page change, so the failure is just as silent).
- Fix: in `preferences_ok`, collect the `bool` results (or use `try_save_to_file`) and, on any failure, restore `self.preferences` and toast an error naming the file, like the adapter write already does. Apply the same check in `configure_paths_ok` and calculator `store` (toast once). Size S.
- Check: point the settings dir at a read-only directory in a test, call `preferences_ok`, assert the dialog is still open (or an error toast recorded) and the file was not reported saved. Before the fix the dialog closes silently.

Related, same handler: a bad Python interpreter path is silently reverted to the previous value (`preferences/mod.rs:707-714`) with no message; the user sees OK close and only discovers later that the path did not take. S2, fold into the same fix (toast naming the rejected path).

### DLG-02 Board Setup / Schematic Setup length fields turn garbage and empty text into 0 (or back into the old value) with no error
- Severity: S1
- Confidence: confirmed
- Where: `setup/fields.rs:54` `Length::get`, `setup/fields.rs:82` `Number::get`; unvalidated callers `setup/teardrops.rs:68` `args`, `setup/tuning.rs:57` `args`, `setup/constraints.rs:57` `args` (`unwrap_or(0)` at 63); engine `crates/engine/src/libeval/units.rs:149` `double_value_from_string_units`
- Trigger: Board Setup > Design Rules > Teardrops (or Length-tuning Patterns, most Constraints fields): clear a length field or type `abc`, press OK.
- What happens: the field is saved as `0`. For constraints with a range the engine-side `check_range` catches 0, but Teardrops and Tuning Patterns have no range check at all, so 0 is written into the project settings (e.g. teardrop max length/width 0, tuning amplitudes/spacing 0). A `Number` field (counts/percents) with garbage silently keeps its old value instead. The user is told nothing in either case.
- Cause:
  ```rust
  let mut evaluator = NumericEvaluator::new(units);
  let value = if evaluator.process(typed) { evaluator.result().to_string() } else { typed.to_string() };
  Some(value_from_string(self.scale, units, &value, self.kind))
  ```
  On evaluator failure the raw text goes to `value_from_string`, whose numeric-prefix parse yields 0 for `abc` (and 1.5 for `1.5abc`); empty text returns `None` from `Length::get` and callers turn that into `unwrap_or(0)`. `Number::get` does `text.parse::<f64>().map_or(self.value, ...)` — garbage returns the old value. `setup/fields.rs:89`.
- Fix: make `Length::get`/`Number::get` return a parse failure (like the generic form's `refusal()`), have each `Draft::args` propagate it as its `(field, message)` error so `apply_setup` shows the fault on the page, and treat empty as an error for required lengths instead of `unwrap_or(0)`. Size M.
- Check: load a teardrops draft, set a length edit to `abc` and to empty, call `args` — before the fix both produce 0 with `Ok`; after, both produce `Err` naming the field. Repeat for a tuning field and a Number field.

### DLG-03 Pad Properties: garbage in the custom-shape primitives line saves an empty primitive list and wipes the pad shape
- Severity: S1
- Confidence: confirmed
- Where: `dialogs/pcb/pad_properties.rs` `args` (two `pad_primitives::parse(...).unwrap_or_default()` sites, main layer and per-layer merge); `dialogs/pcb/pad_primitives.rs:72` `parse` returns `Result<Vec<Value>, String>`
- Trigger: Pad Properties on a custom-shape pad, type a typo in the primitives text (e.g. `segmnt 0 0 1 1 0.5`), press OK.
- What happens: OK succeeds and the pad's custom primitives become empty. No field error, no refusal — the form's `refusal()` only checks number fields, and primitives is a text field.
- Cause:
  ```rust
  args.insert("primitives".into(), Value::Array(pad_primitives::parse(text(values, "primitives")).unwrap_or_default()));
  ```
  Any parse error (unknown kind, wrong arity, non-number, bad fill word) collapses to `[]`, which the engine accepts as "no primitives".
- Fix: validate in the dialog's `check` (or `args` refusal path): if primitives text is non-empty and `parse` errs, mark the field invalid with the parser's message. Size S.
- Check: open the pad dialog logic on a custom pad, set primitives to `bogus 1 2`, assert the form refuses (before: `args` yields `"primitives": []` and preview succeeds).

### DLG-04 Zone Manager Cancel undoes every engine change since the dialog opened, including Auto-assign/Refill button actions and edits made by anyone else
- Severity: S1
- Confidence: confirmed
- Where: `dialogs/pcb/zone_manager.rs:250` `cancelled`; `shell/palette/form.rs:1207` `close` (calls `cancelled` unconditionally); depth captured in `dialogs/mod.rs:203` `show`
- Trigger: open Zone Manager, press Auto-assign (or Refill all zones, or Edit properties and save), then press Cancel/Escape or the close control. Or: have an agent edit the board while the dialog is open, then press Cancel.
- What happens: all undo steps taken since the dialog opened are undone, in reverse order, with no warning. The side-button results the user explicitly asked for are reverted too, as is any unrelated work (agent/plugin) done meanwhile. Redo can recover them, but nothing tells the user this happened.
- Cause:
  ```rust
  let depth = form.undo_depth;
  while s.engine.as_ref().is_some_and(|engine| engine.undo_depth() > depth) && s.history_apply(false).is_ok() {}
  ```
  Revert is implemented as "undo by count", not by the zone-priority commands the dialog issued, and `form::close` runs it on every close path.
- Fix: record the specific `Applied` diffs/undo steps the manager's own buttons and priority edits created (or snapshot affected zone priorities) and revert only those; at minimum, do not revert steps whose command is not a zone command from this dialog. Size M.
- Check: open Zone Manager, auto-assign, close with Cancel, assert priorities are reverted but a marker edit made by a direct engine call while open survives (before: the marker edit is undone too).

### DLG-05 Modal dialog Apply closes the dialog before the engine runs; a late failure loses the user's input
- Severity: S2
- Confidence: confirmed
- Where: `shell/palette/form.rs:970` `apply` (non-modeless path at 1072-1112); `dialogs/mod.rs:179` `open` selection guard
- Trigger: open any modal properties dialog, then have the target change underneath it (agent deletes or edits the item, project switched by a plugin), press OK/Enter. The preview in `check()` succeeded moments before, so Apply proceeds.
- What happens: the dialog is already gone (`remember`, `form = None`, palette closed at 1073-1075) when `engine_call`/`send_soon` runs; on failure the user gets a "Not done" toast and the typed values survive only as remembered control state for that dialog title — the selection ids and context are gone, so reopening starts from whatever is selected then.
- Cause: close-before-apply ordering in `apply` (`if !modeless { remember; form = None; palette_open = false }` before `s.send_soon(call, then)`), designed for the away-worker path.
- Fix: for the synchronous path, apply first and close only on success (keep the dialog open with the error when `engine_apply` errs); for the away path, keep the form (disabled) until the result arrives and restore it on failure. Size M.
- Check: open Footprint/Text properties on an item, delete the item via the engine, inject Apply, assert dialog remains open with values intact after the fix (before: form is `None`).

### DLG-06 Showing a confirmation while one is open silently replaces it and drops the first dialog's callback
- Severity: S2
- Confidence: confirmed
- Where: `shell/confirm.rs:245` `show`
- Trigger: any flow that raises a second confirm while one is displayed — e.g. an error dialog (`display_error`) raised during a save that is itself inside an unsaved-changes confirm, or the Board Setup removed-layers warning (`setup/mod.rs:367`) fired while another confirm is up.
- What happens: the first dialog vanishes; its `then` closure never runs. The operation it guarded neither proceeds nor cancels cleanly — it just never happens, with no message.
- Cause:
  ```rust
  s.confirm.open = Some(Box::new(dialog));
  ```
  No guard, queue, or chaining.
- Fix: queue dialogs (show the next when the current answers), or refuse/chain by invoking the replaced dialog's callback with `Reply::Cancel` before replacing it. Size S/M depending on queue depth needed.
- Check: show confirm A with a recording callback, show confirm B, answer B, assert A's callback ran (with Cancel) or A is shown next (before: A never runs).

### DLG-07 Embedded Files OK takes the dialog first, then applies staged ops one by one; a mid-list failure leaves a partial apply and a closed dialog
- Severity: S2
- Confidence: confirmed
- Where: `embedded_files/mod.rs:156` `close_embedded_files_ok`
- Trigger: stage two file ops (add + remove, or embed-fonts toggle) where the second fails (file deleted from disk between staging and OK, read-only project dir).
- What happens: the first op is applied (its own undo step and toast), the failing op toasts an error, the dialog is already closed and the remaining staged ops are dropped. The user cannot see which ops landed or retry the rest without restaging.
- Cause:
  ```rust
  let Some(dialog) = self.embedded_files.take() else { return };
  for op in &dialog.ops {
      self.engine_call(op_call(&dialog.target, op));
  }
  ```
  `engine_call` per op, no batch, no result check, dialog state consumed up front.
- Fix: apply ops as one batch (`engine_apply_all`) and keep the dialog open with the error on failure, mirroring `pad_table_ok`/`fp_fields_ok`. Size S.
- Check: stage an add of a since-deleted file plus a valid remove, press OK, assert nothing applied and dialog still open with the staged list (before: remove applied, dialog closed).

### DLG-08 Pin Table / Pad Table: an invalid length typed in a cell is thrown away on Enter, leaving only a transient status line
- Severity: S2
- Confidence: confirmed
- Where: `pad_table/mod.rs:259` `pad_table_parse` + `pad_table_commit`; `pin_table/mod.rs:376` `pin_table_commit`
- Trigger: in either table, type `abc` (or clear a required length) in a Length cell and press Enter/Tab.
- What happens: the cell edit is discarded, focus steps to the next cell, and the only trace is a status message ("The text is not a length.") that the next action overwrites. The typed text is gone; KiCad keeps the cell in edit mode with the error on the field.
- Cause: `commit` takes the cell edit (`t.cell.take()`), calls `parse`, and on `None` simply does not `set` — then unconditionally steps:
  ```rust
  if let Some(raw) = self.pad_table_parse(column, &value).filter(...) {
      self.pad_table_set(row, column, &raw);
  }
  self.pad_table_step(rows, columns, tx);
  ```
- Fix: on parse failure, restore the edit into the cell (keep `t.cell = Some((row, column))`, keep the text, mark the field invalid) and do not step. Size S per table.
- Check: begin a length cell, type `abc`, commit with Step::Down, assert the cell is still editing with text `abc` and an error shown (before: edit gone, focus moved).

### DLG-09 Symbol editor: saving a schematic-owned symbol to the schematic reports "Saved" even when the library copy was not written
- Severity: S2
- Confidence: likely
- Where: `symbol_editor/mod.rs:205` `save_symbol_to_schematic`
- Trigger: edit a symbol opened from the schematic, save, in a state where the schematic-copy library doc is absent from the design (project reloaded/changed under the dialog, copy library evicted).
- What happens: the toast says the symbol is saved to the schematic when `save_library` never ran. The `Ok(files)` empty case also reports "saved" via the same arm, though there the copy may genuinely equal its file.
- Cause:
  ```rust
  let copy_saved = self.engine.as_mut().and_then(|engine| engine.design().library(SCHEMATIC_COPY).map(|doc| engine.save_library(doc)));
  match copy_saved {
      Some(Err(error)) => self.toast("Not saved", error.to_string(), false),
      _ => { /* "Saved" toast */ }
  }
  ```
  `None` (no engine or no copy library) falls into the success arm.
- Fix: treat `None` as "Not saved" with a reason; only toast Saved on `Some(Ok(_))`. Size S.
- Check: call the save path with the copy library removed from the design, assert the toast is the failure one (before: success toast, `edited` cleared by `rebuild_symbol`).

### DLG-10 BOM dialog Add silently does nothing when the chosen script file no longer exists
- Severity: S2
- Confidence: confirmed
- Where: `bom_dialog/mod.rs:190` `bom_dialog_add`
- Trigger: choose a generator script, then delete/rename it (or choose a path that only resolved via search), enter a nickname, press Add.
- What happens: the add form closes, no entry appears, no error shows. The selected file and nickname are lost.
- Cause:
  ```rust
  let mut generator = BomGenerator::new(&adding.path);
  if !generator.is_ok {
      return;
  }
  ```
  `adding` was already taken with `.take()` and `error` stays `None`; `BomGenerator::new` sets `info` to "Script file ... not found" but that text is never shown on this path.
- Fix: on `!is_ok`, put `adding` back and set `dialog.error = Some(generator.info)`. Size S.
- Check: add with a nonexistent path, assert the add form stays open with the not-found message (before: form gone, no message).

### DLG-11 Gerbview file loading panics the whole app if the reader thread cannot start
- Severity: S2
- Confidence: likely
- Where: `gerbview/mod.rs:528` `spawn_gerbers`
- Trigger: open Gerber files while the process is at its thread/handle limit (many queued board loads plus dialogs), or any OS thread-creation failure.
- What happens: `expect("the Gerber reading thread starts")` panics; the window dies with all gerbview state unsaved (view state only, but the app exits).
- Cause:
  ```rust
  std::thread::Builder::new().name("kelvin-gerbers").spawn(move || { ... })
      .expect("the Gerber reading thread starts");
  ```
- Fix: on spawn error, fall back to loading on the calling thread (`load::open_files` inline, as the headless path at `queue_gerbers` already does) or surface an error toast and clear `loading`. Size S.
- Check: force spawn failure (inject a failing spawner or exhaust threads in a test harness), call `open_gerber_list`, assert no panic and files either load or an error is shown.

### DLG-12 Modeless dialogs (Update PCB, Annotate, Cleanup, …) block all canvas keyboard control while open
- Severity: S2
- Confidence: suspected
- Where: `shell/mod.rs:2931` and `shell/mod.rs:2936` (key routing); modeless forms keep `palette_open = true` (`shell/palette/form.rs:1103-1110`)
- Trigger: open Update PCB from Schematic (modeless), click the canvas, press R (rotate), arrow keys, or any tool hotkey.
- What happens: nothing reaches the canvas tool layer; keys are swallowed by the palette gate even though KiCad's modeless dialogs explicitly allow working on the canvas while they are open. Mouse canvas interaction may still work, which makes the keyboard death easy to misread as a hung app.
- Cause: key routing gates `tools::on_key` and action dispatch on `!s.ui.palette_open` with no exception for `form.dialog.modeless`.
- Fix: when the open form is modeless and focus is not in a text field, let canvas keys through (and give the form's own Escape/Enter handling priority only while a field is focused). Size M.
- Check: open a modeless dialog, focus the canvas, send a tool key, assert the tool receives it (before: swallowed). Needs a Rune runtime test like `shell/focus_tests.rs`.

### DLG-13 Symbol/footprint chooser picking into a form field fills the text but never runs the dialog's `changed` logic
- Severity: S3
- Confidence: likely
- Where: `shell/chooser.rs:634` `pick` (`for_field` arm); `shell/palette/form.rs:810` `fill`
- Trigger: in a dialog with a footprint/symbol text field that has a picker (e.g. Assign Footprints field, symbol properties footprint field), pick via the chooser, then look at dependent fields/preview.
- What happens: the text is set, but dependent-field updates (`dialog.changed`), pickers that key off the value, and the live preview do not refresh until some other field is edited. Apply still validates via `check()`, so the saved result is right; the dialog just shows stale companions.
- Cause: the `for_field` arm calls `form.fill(field, &lib_id)` and returns, without the `changed(s, field)` call every other edit path makes (`form.rs:1220`).
- Fix: after `fill`, call `changed(s, field)` (needs the `&'static str` field name the chooser stored). Size S.
- Check: pick a footprint into a field whose `changed` rewrites a companion field, assert the companion updated (before: stale until next keystroke).

### DLG-14 Enter inside a Board/Schematic Setup or Preferences text field may trigger the default OK button and apply the whole dialog
- Severity: S3
- Confidence: suspected
- Where: `setup/mod.rs:605` OK `.default_button()`; `setup/fields.rs:211` `input_enabled` (no Enter handler); `preferences/view.rs:524` OK `.default_button()`
- Trigger: in Board Setup, edit a text field (layer name, netclass name) and press Enter expecting to commit just the field.
- What happens (if Rune activates the default button while a text input is focused): the entire setup — all pages — is applied immediately, including half-typed values on other pages. In KiCad, Enter in a setup text control commits the control and does not dismiss the dialog.
- Cause: setup/preferences inputs install no `on_input_key` Enter consumption (unlike the generic form's `text_field`, which maps Enter to its own apply logic), while OK is registered as the default button.
- Fix: verify Rune's default-button focus behavior; if it fires, consume Enter in setup/preferences text inputs (commit + move focus) instead. Size S once confirmed.
- Check: focus a setup text field, send Enter, assert the dialog is still open and no engine transaction ran.

## Counts by severity

| Severity | Count |
| --- | --- |
| S0 | 0 |
| S1 | 4 |
| S2 | 8 |
| S3 | 2 |
| Total | 14 |

## Fix first (ten)

1. DLG-02 — Setup garbage/empty lengths save as 0 in project settings.
2. DLG-01 — Preferences OK lies about saving when the settings write fails.
3. DLG-03 — Pad primitives typo wipes the custom pad shape on OK.
4. DLG-04 — Zone Manager Cancel undoes unrelated/agent edits made while open.
5. DLG-05 — Modal Apply loses dialog input when the engine fails late.
6. DLG-06 — Second confirmation silently replaces and drops the first.
7. DLG-07 — Embedded Files OK partially applies then closes on failure.
8. DLG-08 — Pin/Pad table invalid cell text discarded on Enter.
9. DLG-09 — Symbol-to-schematic save can falsely report "Saved".
10. DLG-11 — Gerbview loader thread-spawn failure panics the app.

## Not covered

Read in full or in the traced paths named above: `dialogs/mod.rs`, `dialogs/page_settings.rs` (skimmed), `shell/palette/form.rs`, `shell/palette/form_export.rs` (check/run/off_the_frame), `shell/confirm.rs`, `shell/chooser.rs` (close/pick/preview), `setup/mod.rs` + `setup/fields.rs` and the args of constraints/teardrops/tuning/sizes/net_classes/layers, `preferences/mod.rs` (open/edit/OK/apply), `symbol_editor/mod.rs` (open/save/commit), `footprint_editor/mod.rs` (open/save/export), `fields_table/` (mod commit/set/persist, presets persist), `library_tables/mod.rs` (verify/OK/migrate), `pin_table/mod.rs`, `pad_table/mod.rs`, `lib_fields/mod.rs` (apply entry), `fp_fields/mod.rs` (apply/close), `lib_properties/mod.rs` (calls/OK), `footprint_assignment/mod.rs` (save/close/equivalence), `embedded_files/mod.rs` (OK/ops), `configure_paths/mod.rs`, `bom_dialog/mod.rs`, `start_wizard/mod.rs` (finish/cancel/apply_defaults), `simulator/mod.rs` (open/close/use_path), `drawing_sheet_editor/mod.rs` (save/save_as/apply), `gerbview/mod.rs` (queue/spawn/apply display), `calculator/mod.rs` (store/dispatch, top level only), `image_converter/mod.rs` (close/write), `remote_symbols/mod.rs` (add/refresh/sign-in/OK entry), `remote_panel/mod.rs` (close/select entry), `pcm_dialog/mod.rs` (close/load entry), `destination_dialog/mod.rs` (open/browse entry), `dialogs/pcb/pad_properties.rs`, `dialogs/pcb/pad_primitives.rs`, `dialogs/pcb/zone_manager.rs`, `dialogs/pcb/update_pcb.rs`, `dialogs/sch/rescue.rs`, `shell/design_blocks.rs` (save entry points), `shell/plot_board.rs` (function inventory only), `shell/export_3d.rs` (function inventory only), `project_manager/mod.rs` (close_current/open entry).

Not read (named by the task, skipped or only inventoried): the remaining individual dialogs under `dialogs/pcb/` and `dialogs/sch/` beyond those listed above (their shared `args`/`load`/`check` patterns were sampled via pad_properties, zone_manager, update_pcb, rescue; per-dialog field-drop bugs like DLG-03 may exist in others and were not exhaustively traced); `setup/` page views beyond the args functions named (stackup, rules/rule_editor, component_classes, formatting, severities, buses, hatch, defaults, mask_paste, profiles, finish, pin_map, sch_annotation, sch_formatting, bom_presets, field_names, text_variables, embedded page); `preferences/pages.rs`, `preferences/view.rs`, `preferences/maintenance.rs`, `preferences/appearance.rs`, `preferences/adapter.rs`, `preferences/layer_names.rs` beyond the traced OK path; `symbol_editor/` (`edit.rs`, `side.rs`, `tree.rs`, `parts.rs`, `import.rs`, `strip.rs`) and `footprint_editor/libraries.rs`; `symbol_viewer/`, `footprint_viewer/` (open entry only); `fields_table/` (`panel.rs`, `view.rs`, `variants.rs`, `export.rs` internals beyond persist, `fields.rs`, `presets.rs` beyond persist); `lib_fields/` and `fp_fields/` internals beyond apply/close; `pin_table/rows.rs`, `pad_table/` view code; `library_tables/` view and scenes; `footprint_assignment/` model/view internals and auto-associate; `simulator/` (`view.rs`, `tabs.rs`, `export.rs`, run/stop internals); `sim_model_dialog/`; `drawing_sheet_editor/` (`panel.rs`, `tools.rs`, `tree.rs`, `strip.rs`); `gerbview/` (`export.rs`, `print.rs`, `load` internals, pick); `calculator/panels/` (all panels beyond the store path); `vcs/` (panel, compare, all operations); `remote_panel/host.rs` and panel internals; `remote_symbols/` view and token flows beyond add/sign-in entry; `pcm_dialog/work.rs` install/queue internals; `project_manager/` (`jobset.rs`, `tree_ops.rs`, welcome, files pane beyond close/open); `job_settings/`, `render_job/`, `check_job/` (Form/JobSpec-driven; export-job failure handling traced in `form_export.rs` only); `report_dialog/` beyond close; `shell/plot_board.rs` and `shell/export_3d.rs` bodies (only inventories taken); `start_wizard/` page views and `agents`/`environment` internals.
