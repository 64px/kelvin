# S5a Dialog input validation: garbage in a field is an error on the field

| | |
| --- | --- |
| Track | Safety of the user's work |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group S-2 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Ember 1.1: the same change in about 14 setup pages and two tables, with the exact error shape and the proof spelled out. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group S-2 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 |
| Size | L, about 1,000 changed lines (fields.rs 120, 14 setup pages 450, tables 120, pad properties 60, BOM 20, tests 230) |
| Depends on | none |
| Blocks | none |
| Owns | `crates/app/src/setup/*.rs`, `crates/app/src/pad_table/mod.rs`, `crates/app/src/pin_table/mod.rs`, `crates/app/src/bom_dialog/mod.rs`, `crates/app/src/dialogs/pcb/pad_properties.rs`, `crates/app/src/preferences/view.rs` (Enter handling only, after step 6's check) |
| Shares | `crates/app/src/shell/palette/form.rs` with S5b: this package does not edit it. `crates/app/src/setup/mod.rs` with S5b only if S5b touches `apply_setup` (it does not plan to). |

## Outcome

- In Board Setup and Schematic Setup, a length or number field that holds text which is not a value, or is empty where a value is required, stops OK and shows the fault on the page and the field: nothing is saved as 0. This covers every page that reads a `Length`, `Number` or `Ratio` field, not only the three the audit named.
- In the Pad table and the Pin table, an invalid cell stays in edit with its text and the error; Enter and Tab do not move on.
- In Pad Properties with per-layer shapes, a typo in the custom-shape primitives of any layer is a field error, never an empty list.
- The BOM dialog's Add says why it did nothing.
- Enter in a setup or preferences text field does what KiCad does (first verified, step 6).

## Findings covered

| Id | Sev | One line | Anchor in the live tree |
| --- | --- | --- | --- |
| DLG-02 | S1 | Setup length and number fields turn garbage and empty text into 0 or the old value | `crates/app/src/setup/fields.rs:54` `Length::get`, `:82` `Number::get`, `:113` `Ratio::get`; callers that substitute 0: `teardrops.rs:68`, `tuning.rs:57`, `constraints.rs:63`, `defaults.rs:82`, `:84`, `:105`, `:106`, `:115`, `hatch.rs:59`, `:60`, `mask_paste.rs:50`, `:55`, `profiles.rs:172` to `:196`, `sch_formatting.rs:116`, plus `zone_defaults.rs`, `sizes.rs`, `stackup.rs`, `net_classes.rs:118`, `formatting.rs`; engine side `crates/engine/src/libeval/units.rs:149` |
| DLG-03 | S1 | Garbage in the custom-shape primitives line saves an empty list (holds in part) | `crates/app/src/dialogs/pcb/pad_properties.rs:216` `check`, `:525` and `:536` (the two `unwrap_or_default`) |
| DLG-08 | S2 | An invalid length typed in a table cell is thrown away on Enter | `crates/app/src/pad_table/mod.rs:259` `pad_table_parse`, `:286` `pad_table_commit`; `crates/app/src/pin_table/mod.rs:376` `pin_table_commit` |
| DLG-10 | S2 | BOM dialog Add silently does nothing when the script file does not exist | `crates/app/src/bom_dialog/mod.rs:190` `bom_dialog_add` |
| DLG-14 | S3 | Enter in a setup or preferences text field may trigger OK | `crates/app/src/setup/mod.rs:605`, `setup/fields.rs:211` `input_enabled`, `preferences/view.rs:524` |

## How the code works today

**Setup fields.** `Length { edit: TextEdit, shown, value: Option<i64>, kind, scale }` (`setup/fields.rs`). `Length::get(units) -> Option<i64>` (`:54`): if the text equals what was shown it returns the stored value; if empty it returns `None`; otherwise it runs `NumericEvaluator::process(typed)` and, if that fails, uses the raw text, then `value_from_string(scale, units, &value, kind)`, which (KiCad's `EDA_UNIT_UTILS::UI::ValueFromString`) reads a numeric prefix and gives 0 for `abc` and 1.5 for `1.5abc`. `Number::get() -> f64` (`:82`) does `text.parse::<f64>().map_or(self.value, ..)`: garbage returns the old value, and the result is clamped to a range. `Ratio::get` (`:113`) is built the same way. Callers: each page's `Draft` has `args(&self, units)`, some returning `Result<Value, (String, String)>` (field, message), which the dispatcher `setup/mod.rs:232` `args` and `apply_setup` show on the page, and some returning a plain `Value` (hatch, profiles, sch_formatting, formatting, layers and others), so they cannot report a fault today. Lengths are read as `length.get(units).unwrap_or(0)`.

**Constraints.** `constraints.rs:63` is the one page that validates a range after reading (`check_range(field.label, iu, range, units)`), so 0 is caught there when the range excludes it; Teardrops and Tuning have no range check and store 0.

**Pad table and Pin table.** `pad_table_commit` (`pad_table/mod.rs:286`): `let Some((row, column)) = t.cell.take() else { return }`; parse; set when valid; then `pad_table_step(rows, columns, tx)` always. `pad_table_parse` (`:259`) sets `t.status = Some(("The text is not a length.", true))` on failure and returns `None`. `pin_table_commit` (`pin_table/mod.rs:376`) is the same shape. The edit text lives in `t.edit` and survives; `t.cell` is what makes the cell "in edit".

**Pad Properties.** `check(values)` (`pad_properties.rs:216`) already refuses a primitives text that does not parse, for the layer being edited (`if !shown(values, "primitives") { return None }`, then `pad_primitives::parse(text).err().map(|reason| ("primitives", reason))`), and the form calls it before apply (`form.rs:851`). So the audit's main-layer case is already refused. The unchecked case is the per-layer store: with `padstack_mode != "normal"`, `args` (`:507` onwards) merges each other layer's saved shape (`layer_values` JSON) and parses its primitives with `unwrap_or_default()` (`:536`). A typo saved in layer A's text, then switching the edited layer to B, is never checked (only the layer being edited is), and `args` turns A's text into an empty list. The one at `:525` (the edited layer) cannot be reached with bad text, because `check` rejects it first.

**BOM dialog.** `bom_dialog_add` (`bom_dialog/mod.rs:190`) takes `adding`, checks the nickname, then `BomGenerator::new(&adding.path)`; when `!generator.is_ok` it returns with `adding` already taken and `error` `None`, so the form closes and nothing shows. `BomGenerator::new` leaves its reason in `generator.info`.

## Work, in order

1. **Fields return a result (DLG-02).** In `setup/fields.rs`: `Length::get(&self, units) -> Result<Option<i64>, String>`: `Ok(Some(stored))` when the text is unchanged, `Ok(None)` when the text is empty, `Ok(Some(value))` when the evaluator accepts the text and `value_from_string` parses all of it, else `Err("The text is not a length.")` (use this sentence; the tables use it too). Decide "parses all of it" as: run the evaluator; if `process` fails, `Err`; if it succeeds use its result string. Do not fall back to the raw text. `Number::get(&self) -> Result<f64, String>`: unchanged text gives the stored value; empty or unparseable gives `Err("The text is not a number.")`; a parsed value outside the range is clamped as today (a range clamp is the page's decision, not a parse fault). `Ratio::get` likewise. Keep a thin `Length::get_or(units, default)` only if a caller truly has a default (none should after step 2).

2. **Every caller propagates (DLG-02).** For each page in the "Owns" list that calls `get`: change `Draft::args` to return `Result<Value, (String, String)>` where it does not already, and replace `.get(units).unwrap_or(0)` by `.get(units).map_err(|message| (field_name.to_owned(), message))?.ok_or_else(|| (field_name.to_owned(), "Enter a length.".to_owned()))?` for a required length, and by `.get(units).map_err(..)?` (keeping the `Option`) for an optional one. How to tell: a `Length` built from `Length::new(None, ..)` or `Length::of(None, ..)` anywhere in that page is optional (net-class overrides, mixed values); one built only from `Some(..)` is required. `field_name` is the argument key the page already uses for that value (for `teardrops.rs:68` it is `"max_length"` and so on); the message the user sees is shown by `apply_setup` next to the page; read how `constraints.rs:63` does it and copy it. The dispatcher `setup/mod.rs:232` wraps each page; arms that returned a bare `Value` become `.map(..)` over the new `Result`. Go page by page and tick each in the progress file: `constraints, defaults, formatting, hatch, mask_paste, net_classes, profiles, sch_formatting, sch_annotation, sizes, stackup, teardrops, tuning, zone_defaults`; then `rg -n "unwrap_or\(0\)" crates/app/src/setup` and explain every remaining hit (the ones on JSON values read from the project, `as_i64().unwrap_or(0)`, are loading, not saving: they are not part of this finding). Reason for covering all pages: the audit named three, but the same `unwrap_or(0)` is on every page that stores a length.

3. **Pad Properties per layer (DLG-03).** Extend `check` (`pad_properties.rs:216`): when `text(values, "padstack_mode") != "normal"`, also parse the primitives text of every stored layer (`layer_values` JSON, skipping the layer being edited, whose text `check` already parses) and return `("primitives", format!("layer {layer}: {reason}"))` for the first failure; the form's error mechanism shows it on the field. Then in `args` (`:525` and `:536`) the parse cannot fail any more, because `check` runs before apply; replace both `unwrap_or_default()` by `.expect("check refused primitives text that does not parse")` (AGENTS.md allows a panic on a broken internal invariant, and this is one). Before doing so, read `form.rs:851` and the apply path (`form.rs:970`) and confirm that apply never builds the call when `check` returned an error; if it can, make it refuse there instead of using `expect`. Do not add validation on layer switch; the check at apply time is the guarantee.

4. **Tables keep a bad cell in edit (DLG-08).** In `pad_table_commit` (`pad_table/mod.rs:286`) and `pin_table_commit` (`pin_table/mod.rs:376`): when the cell edit does not parse, restore `t.cell = Some((row, column))`, leave `t.edit` as typed, leave the error in `t.status` (it stays until the next edit clears it: find where `status` is cleared on input and keep that), refocus the edit (`tx.focus_when_shown(view::EDIT, true)` as `begin` does), and return without calling the step function. `pad_table_parse` must report failure distinctly from "no change": today `.filter(|raw| *raw != current)` also turns "unchanged" into `None`; return `Result<Option<String>, ()>` (Err = invalid, Ok(None) = valid but unchanged) so only a real failure keeps the edit. Esc (`pin_table_cancel` and the pad equivalent) must still end the edit. A click on another cell while the edit is invalid takes the same refusal path: find the click handler (`rg -n "pad_table_begin|pin_table_begin"`) and make it call commit first.

5. **BOM Add (DLG-10).** In `bom_dialog_add` (`:190`): on `!generator.is_ok`, `dialog.adding = Some(adding); dialog.error = Some(generator.info.clone()); return;` (take `adding` back, show the reason the generator already wrote, "Script file ... not found"). Order: do this before the `take()` of the nickname so no state is lost: simplest is to build the generator from `&adding.path` before taking `adding`.

6. **Enter in setup and preferences text fields (DLG-14).** First verify what KiCad does and write the answer in the progress file: read `D:/kelvin/ref/kicad/common/dialog_shim.cpp` (`DIALOG_SHIM::OnCharHook`: Enter in a single-line `wxTextCtrl`) and `common/dialogs/paged_dialog.cpp` / the Board Setup panels. Rune's behaviour is documented: a focused text field with no `on_submit` presses the window's default button on Return (`vendor/rune/src/el/input.rs:56`, `el/text.rs:611`), and `setup/mod.rs:605` and `preferences/view.rs:524` register OK as the default button while the fields in `setup/fields.rs` install no `on_submit`, so Enter in a setup text field applies the whole dialog. If KiCad's Enter in a plain text control also activates OK, then this is parity: drop the finding, record the KiCad lines as evidence, change nothing. If KiCad does not (for example because its grid cells and combo boxes consume Enter), install `on_submit` on the setup and preferences inputs that commits the field and moves focus to the next field (`tx.focus_next()` if it exists; check `rune` for the call) and does not press OK. Then OK stays reachable by the button and by Ctrl+Enter if the dialog already binds it.

## Proof

Commands: `blaze test -p kelvin-app setup pad_table pin_table bom_dialog dialogs::pcb::pad_properties`. Each test is broken once (restore one `unwrap_or(0)`, one `take()`) and watched to fail first.

| Finding | Reproduction before, after |
| --- | --- |
| DLG-02 | `a_setup_length_that_is_not_a_length_is_an_error_not_zero` in `crates/app/src/setup/tests.rs` (pins the bug): for each page in the list, load a draft, set one required length edit to `abc` and to empty, call `args`; both return `Err((field, message))` naming that field; the optional-length pages return `Ok` with `Null` for empty. Before: `Ok` with 0 for Teardrops and Tuning (the tests assert the old value 0 to see the "before"). And `a_number_field_with_garbage_is_an_error_not_the_old_value`. Also one test through `apply_setup`: OK with a bad Teardrops field leaves the dialog open and the project settings unchanged (read the file back). |
| DLG-03 | `a_typo_in_another_layers_primitives_refuses_ok` (pins the bug): custom pad with per-layer shapes, layer A text `segmnt 0 0 1 1 0.5` saved, edited layer switched to B; `check` returns the error naming layer A; before: `args` yields `"primitives": []` for A and the pad loses its shape. |
| DLG-08 | `a_bad_cell_stays_in_edit` for both tables (pins the bug): begin a length cell, type `abc`, commit with `Step::Down`; assert `t.cell` is still `Some`, `t.edit.text == "abc"`, `t.status` is the error, and `t.active` has not moved. Before: edit gone, active moved. A valid second attempt commits and steps. |
| DLG-10 | `adding_a_missing_script_keeps_the_form_and_says_why`: nonexistent path, nickname, `bom_dialog_add`; `adding` is `Some` and `error` holds the not-found text. Before: form gone, no text. |
| DLG-14 | The KiCad answer in the progress file; if the behaviour is changed, `enter_in_a_setup_field_does_not_press_ok` as a Rune runtime test in the style of `crates/app/src/shell/focus_tests.rs`: focus a setup text field, send Enter, assert the dialog is open and no engine transaction ran. |
| Screens | If DLG-02 changes how an error shows, render the Board Setup Teardrops page with `abc` in a length field and the refusal showing: scene `setup_teardrops_error` in the existing setup scenes (`rg -n "fn .*scene" crates/app/src/setup`); the reviewer must see the message under or beside the field, in the error colour, and OK still enabled for correction. |

## Out of scope

- The generic form (`shell/palette/form.rs`) already refuses garbage through its own `refusal()`: unchanged.
- Dialog lifecycle (closing before applying, Cancel, queued confirmations, modeless keys): S5b.
- Engine unit parsing (`libeval/units.rs`): unchanged; the fix is in the dialog layer.

## Owner decisions

None. Step 6 is decided by what the KiCad source shows.

## Dropped

- **DLG-03, the main-layer case.** `pad_properties.rs:216` `check` already refuses unparseable primitives text for the layer being edited, and `form.rs:851` calls `(dialog.check)(&values)` before apply, so the audit's trigger (a typo on the custom primitives line, press OK) is refused. Only the per-layer store is unchecked; step 3 covers it. Not verified by running the dialog: read from the code.
