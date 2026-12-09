# S5b Dialog lifecycle: Cancel, OK, stacked confirmations, modeless keys

| | |
| --- | --- |
| Track | Safety of the user's work |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group S-2 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5: it changes how a dialog closes and applies (`form.rs`, `confirm.rs`, the engine hand-back in `engine_away.rs`) and the key router, which every dialog shares. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group S-2 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: orchestrator |
| Size | L, about 1,000 changed lines (form apply and close 250, engine hand-back 150, confirm queue 120, zone manager 120, embedded files 60, key routing 80, chooser 20, tests 250) |
| Depends on | none |
| Blocks | none |
| Owns | `crates/app/src/shell/palette/form.rs`, `crates/app/src/shell/confirm.rs`, `crates/app/src/shell/chooser.rs` (the `for_field` arm), `crates/app/src/shell/engine_away.rs` (the call hand-back only), `crates/app/src/shell/mod.rs` (`on_key`, lines 2905 to 2945 only), `crates/app/src/dialogs/mod.rs`, `crates/app/src/dialogs/pcb/zone_manager.rs`, `crates/app/src/embedded_files/mod.rs` |
| Shares | `crates/app/src/shell/mod.rs` with every package that touches the key router: this package edits only the block named. `crates/app/src/setup/mod.rs` with S5a: S5b does not edit it. |

## Outcome

- Cancel in the Zone Manager undoes only the refills the dialog itself started, and only if nothing else has been done since; an agent's or plugin's edits made meanwhile are never undone. If it cannot undo cleanly it says so and leaves everything.
- OK in a modal properties dialog closes the dialog only after the change is applied. If the apply fails (the target is gone, the engine refuses) the dialog stays open with the values and the reason.
- A confirmation raised while another is open waits its turn; no callback is lost.
- Embedded Files OK applies all staged operations as one undo step, or none, and keeps the dialog open with the reason on failure.
- While a modeless dialog (Update PCB, Annotate, Cleanup, ...) is open and focus is on the canvas, tool keys and hotkeys reach the canvas.
- Picking a footprint or symbol in the chooser for a form field refreshes the dialog's dependent fields and preview at once.

## Findings covered

| Id | Sev | One line | Anchor in the live tree |
| --- | --- | --- | --- |
| DLG-04 | S1 | Zone Manager Cancel undoes every engine change since the dialog opened | `crates/app/src/dialogs/pcb/zone_manager.rs:250` `cancelled`, `shell/palette/form.rs:1207` `close` (line 1209), depth captured at `dialogs/mod.rs:203` `show` (`form.undo_depth`), the buttons `zone_manager.rs:55` and `refill` at `:158` |
| DLG-05 | S2 | A modal dialog closes before the engine runs; a late failure loses the input | `shell/palette/form.rs:970` `apply` (modal path from `:1072`), `shell/engine_away.rs:265` `engine_send`, `:244` `send_soon`, `:487` the call hand-back |
| DLG-06 | S2 | A second confirmation replaces the first and drops its callback | `shell/confirm.rs:245` `show` (`s.confirm.open = Some(Box::new(dialog))`), `:112` `Confirm` |
| DLG-07 | S2 | Embedded Files OK closes first, applies ops one by one, partial on failure | `crates/app/src/embedded_files/mod.rs:156` `close_embedded_files_ok`, `:192` `apply_embedded_fonts`, `:225` `op_call` |
| DLG-12 | S2 | Modeless dialogs block all canvas keyboard control | `shell/mod.rs:2928` and `:2931` (`!s.ui.palette_open && !modal`), `:2936`; modeless forms keep `palette_open = true` (`palette/form.rs:1072` onwards) |
| DLG-13 | S3 | The chooser fills a form field without running the dialog's `changed` | `shell/chooser.rs:634` (the `for_field` arm), `palette/form.rs:810` `fill`, `:1220` `changed` |

## How the code works today

**Dialog and form.** A properties dialog is a `Form` (`palette/form.rs`) with `form.dialog: Option<&'static Dialog>`; `dialogs::show` (`dialogs/mod.rs:197`) loads it, records `form.undo_depth = engine.undo_depth()` and sets `ui.palette_open = true`. `apply` (`form.rs:970`) builds the `Call` from the values. For a modal dialog (`!dialog.modeless`) it does, before the engine runs (`:1072` to `:1076`): `crate::dialogs::remember(s); s.palette.form = None; s.ui.palette_open = false;`. Then `s.send_soon(call, then)` (`engine_away.rs:244`): when the engine can go to its worker thread, `next_frame(.. engine_send(call, Preview::None, then))`, else `engine_call(call); then(self)`. `engine_send` (`:265`) builds the command with `engine_command` (which can refuse: "A plugin is running ...") and sends it away, and on a refusal toasts "Not done" and still calls `then`. `Returned::Call(calls, applied)` (`:487`) is the hand-back; on `Err` it toasts. In every path `then` runs whether the call worked or not. The form is gone before any of this, so its typed values live only in the remembered control state (`dialogs::remember`, keyed by the dialog title).

**Close.** `form::close` (`:1207`) is the single path for Cancel, Esc and the close control: `dialogs::remember`, then `zone_manager::cancelled(s)`, which runs for any form but acts only when `form.dialog` is `ZONE_MANAGER`: `while engine.undo_depth() > form.undo_depth && s.history_apply(false).is_ok() {}`.

**Zone Manager.** Priority edits are form fields, applied at OK by `zone.set_priorities`. The side buttons: "Auto-assign" (`zone_manager.rs:auto_assign`) only asks the engine (`zone.auto_assigned_priorities` query) and fills form fields, so it changes nothing in the engine and Cancel needs nothing for it (the audit lists it; it is not an engine change: evidence `zone_manager.rs:166` to `:178`). "Refill all zones" (`refill`) calls `s.engine_call(Call { "zone.fill" })`, one undo step (or several). "Edit properties" applies the priorities (`engine_apply(call)`) and then closes the form without `close`, so `cancelled` does not run for it. So the engine changes that a Zone Manager Cancel reverts today are: its own refills and everything anyone else did while it was open.

**Confirm.** `Confirm { open: Option<Box<Dialog>>, .. }` (`confirm.rs:112`); `show(s, dialog)` (`:245`) stores the dialog, replacing whatever is open, and the replaced dialog's `then: Box<dyn FnOnce(&mut State, Answer)>` is dropped without running.

**Embedded files.** `close_embedded_files_ok` (`embedded_files/mod.rs:156`): `let Some(dialog) = self.embedded_files.take()`, then `for op in &dialog.ops { self.engine_call(op_call(&dialog.target, op)); }`, then the fonts flag through `apply_embedded_fonts` (`engine_call` too). `engine_call` toasts a failure and goes on. Compare `pad_table_ok` (`pad_table/mod.rs:389`) and `fp_fields_ok` (`fp_fields/mod.rs:425`), which apply first and close only when the apply returned true. `State::engine_apply_all(&[Call]) -> Result<Option<(String, usize)>, String>` (`shell/mod.rs:1749`) applies several calls as one step and returns the error text.

**Keys.** `on_key` (`shell/mod.rs`): `let modal = modal_open(s)` (`:3681`: a list of dialogs, none of which is the palette form); tool keys run only when `!s.ui.palette_open && !modal` (`:2928`, `:2931`), and an action found by the keymap is run only when `!(s.ui.palette_open && a != Action::Palette) && !modal` (`:2936`). A modeless form keeps `palette_open = true`, so with focus on the canvas no key reaches `tools::on_key` or the action table. Mouse input is unaffected.

**Chooser.** `chooser::pick` (`:625` onwards): for a chooser opened from a form field (`chooser.for_field: Option<&'static str>`) it does `form.fill(field, &lib_id)` and returns; the typing path calls `changed(s, name)` (`form.rs:1220`), which calls `(dialog.changed)(form, name)` and then `check(s)`.

## Work, in order

1. **Own steps, not a count (DLG-04).** Replace `Form.undo_depth` by `Form.own_steps: Vec<(usize, usize)>`, pairs of undo depth before and after each engine change that the dialog itself made. Add `State::dialog_change(&mut self, act: impl FnOnce(&mut State))` in `dialogs/mod.rs`: reads the depth before, runs `act`, reads it after, and when it rose pushes `(before, after)` to the open form. Where the engine call is sent away (`refill`'s `engine_call` may go to the worker: read `engine_call` and `engine_away.rs:244` to see when it does), the depth after is only known when the call returns, so record from the completion: use `engine_send(call, Preview::None, then)` with a `then` that reads the depth, not the line after `engine_call`. `refill` uses it. `properties` already applies synchronously with `engine_apply` and closes; leave it. `zone_manager::cancelled(s)` becomes: from the last pair backwards, `top = engine.undo_depth()`; while the last remaining pair has `after == top`, set `top = before` and pop; then undo while `engine.undo_depth() > top`; if pairs remain (something else was done after the dialog's steps, so the depths do not chain), undo nothing for them and toast "Zone Manager closed. The refill stays because other changes were made after it; use Undo to take it back." Reason: undoing by count assumes the dialog owns the top of the stack; this keeps it only when that is true, and never touches a step it did not make. Unchanged: `form::close` still calls `cancelled`; the "OK" path does not.
   Trap: `history_apply(false)` is the app's undo (it also drops selections and reloads the board view); keep using it, do not call `engine.undo()` directly.

2. **Apply, then close (DLG-05).** In `form.rs:apply` for a modal dialog: do not clear `s.palette.form` first. Mark the form `applying` (new `bool`; while true the controls are disabled and OK shows its busy look; read how `Form` draws OK for an existing disabled state and reuse it), send the call with a new `engine_send_checked(call, then_ok, then_failed)` in `engine_away.rs` where `then_ok(s)` is today's `then` plus the closing (`remember`, `form = None`, `palette_open = false`) and `then_failed(s, error)` clears `applying`, keeps the form with all values, and shows the error on the form (`form.messages` / `form.outcome` is the existing place; read how `check` reports a refusal and use the same line) as well as a toast. Both the pre-flight refusal at `engine_send` (`engine_command` returning `Err`) and the run-time `Err(applied)` at the hand-back (`:487`) go to `then_failed`. For the not-away path (`engine_call` then `then`), use `engine_apply(call)` (it returns `Result`) and branch on it. `remember` is called in `then_ok` only: a failed apply must not forget the user's input twice. Modeless dialogs are unchanged (they already stay open). Trap: `then` today runs on failure too (`engine_send` calls `then(self)` after the toast); the callers that rely on that (they do not know the call failed) keep `engine_send`; only the form path uses the new function. Trap: the form is borrowed by `then_failed` through `s.palette.form`; check it is still the same form (a title or id compare) before writing to it, because the user may have opened another dialog.

3. **Queue confirmations (DLG-06).** `Confirm` gets `queue: VecDeque<Box<Dialog>>`. `show`: if a dialog is open, push to the queue and return; the `do_not_show_again` shortcut at the top runs first as it does now. When a dialog is answered or closed (find where `open.take()` is done: `rg -n "open.take\(\)" crates/app/src/shell/confirm.rs`), after its `then` ran, pop the next one into `open`. `is_open()` stays true while the queue is not empty. A dialog queued behind another is not shown stale: nothing else in the code can know it is stale, so show it as is. Unchanged: dialog content and the `then` contract.

4. **Embedded files all or nothing (DLG-07).** `close_embedded_files_ok`: build `calls = ops.iter().map(op_call(..))` plus the fonts call (factor `apply_embedded_fonts` into a function that returns its `Call`), then `self.engine_apply_all(&calls)`. On `Ok`: `take()` the dialog, `restore_kept_form`, done (one undo step). On `Err(error)`: leave `self.embedded_files` in place, set an `error: Option<String>` on the dialog state and show it in the dialog (the view reads `embedded_file_list`; add one line above the buttons in the error colour; see `docs/design-bar.md`), and toast nothing else. Reason: it mirrors `pad_table_ok` and `fp_fields_ok`.

5. **Canvas keys for modeless dialogs (DLG-12).** In `shell/mod.rs` define `fn palette_blocks_canvas_keys(s: &State, tx: &Tx) -> bool { s.ui.palette_open && !(modeless_form_open(s) && tx.focused().is_none_or(|key| key.starts_with("canvas"))) }` where `modeless_form_open` is `s.palette.form.as_ref().is_some_and(|form| form.dialog.is_some_and(|dialog| dialog.modeless))`. Use it for the three `s.ui.palette_open` terms at `:2911`, `:2928`, `:2931` and `:2936` (for `:2936` the term is `s.ui.palette_open && a != Action::Palette`). While focus is in a form field the form keeps Escape, Enter and typing as today. Trap: Escape with focus on the canvas and a modeless form open should still reach the canvas (cancel the tool), not close the form: today it does neither; closing the form is the form's own Escape when the form has focus.

6. **Chooser refresh (DLG-13).** In `chooser.rs` the `for_field` arm: after `form.fill(field, &lib_id)` call `crate::shell::palette::form::changed(s, field)`. `chooser.for_field` is `Option<&'static str>`; the borrow of `form` must end first (`s.chooser = None;` then fill in a block, then `changed(s, field)`). `changed` ends with `check(s)`, which refreshes preview and companions.

## Proof

Commands: `blaze test -p kelvin-app dialogs shell::palette shell::confirm embedded_files`, plus the Rune runtime test style of `crates/app/src/shell/focus_tests.rs` for the keys. Each test is broken once (restore the count loop, the early `form = None`, the replacing `show`) and watched to fail first.

| Finding | Reproduction before, after |
| --- | --- |
| DLG-04 | `zone_manager_cancel_keeps_edits_that_are_not_its_own` (pins the bug) in `crates/app/src/dialogs/pcb/zone_manager.rs` tests: open the Zone Manager, press "Refill all zones" (one step), then make a direct engine edit (a marker or a footprint move through `engine_apply`), then Cancel: the engine edit survives, the refill stays, and the toast says why. Before: both undone. Second test `zone_manager_cancel_undoes_its_own_refill_when_it_is_alone`: refill, Cancel: back to the depth at open. |
| DLG-05 | `a_failed_apply_keeps_the_dialog_and_its_values` (pins the bug) in `shell/palette/form.rs` tests: open Footprint (or Text) properties on an item, type a value, delete the item through the engine, press OK: the form is still `Some`, its values are intact, `outcome` or the message line shows the reason. Before: the form is `None`. And `a_successful_apply_closes_the_dialog_after_the_change`. |
| DLG-06 | `a_second_confirmation_waits_for_the_first` in `shell/confirm.rs` tests (pins the bug): show A (recording callback), show B, answer A: A's callback ran, B is now open; answer B: B's callback ran. Before: A never runs. |
| DLG-07 | `embedded_files_ok_applies_nothing_when_one_op_fails` (pins the bug): stage an add of a file that has been deleted since, plus a valid remove; OK: neither applied (undo depth unchanged), the dialog is still open with the staged list and an error line. Before: the remove applied, dialog closed. |
| DLG-12 | `a_tool_key_reaches_the_canvas_while_a_modeless_dialog_is_open` (pins the bug) Rune runtime test: open Update PCB (modeless), focus the canvas, send `R`; the tool receives it. With focus in a form field, `R` types into the field. Before: swallowed. |
| DLG-13 | `picking_in_the_chooser_runs_the_dialogs_changed` (pins the bug): a dialog whose `changed` rewrites a companion field when the footprint field changes (use a real one, for example Assign Footprints, or a test `Dialog` constant); after the pick the companion has changed. Before: stale until the next keystroke. |
| Screens | Embedded Files with the error line: scene `embedded_files_error` next to the existing embedded files scene (`rg -n embedded_files crates/app/src/embedded_files`); the reviewer must see the staged list still shown, the error in the error colour above the buttons, OK and Cancel enabled. A modal dialog in the `applying` state: scene `dialog_applying`: controls dimmed, OK in its busy look. |

## Out of scope

- Setup, tables and field validation: S5a.
- The engine's own refusal texts.
- The Preferences and Setup Enter key: S5a step 6.
- A general "dialog stages its changes on a copy of the design" mechanism: not planned. Dialogs with live preview change the engine only through the steps recorded in step 1.

## Owner decisions

1. Should Cancel in the Zone Manager undo the refills it started at all? The code does today (by count), so step 1 keeps it for the case where the dialog owns the top of the undo stack. A fill is derived data and slow to compute; KiCad's dialog may keep fills. Recommendation: keep today's behaviour as described in step 1 (least change to what users see), and look at `D:/kelvin/ref/kicad/pcbnew/zone_manager/dialog_zone_manager.cpp` (`OnCancel`, the refill button handler) while doing it; if KiCad keeps the fill on Cancel, follow KiCad and delete `cancelled` for refills. Default if no answer: step 1 as written.

## Dropped

- **DLG-04, "Auto-assign is reverted on Cancel".** `auto_assign` (`zone_manager.rs:166`) only queries the engine and fills form fields; it adds no undo step. The finding's other claims hold (Refill, and foreign edits, are undone by count). Evidence: `zone_manager.rs:166` to `:178` has no `engine_apply` or `engine_call`.
