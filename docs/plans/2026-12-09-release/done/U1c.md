# U1c. Move the wide and sidebar dialogs onto the shell

Status: done (batch-built)
Branch: t3/U1c. Base b7e2721c7 (batch 5 handover); merged v02 (7374df6b6, head
0a4e1cca6) on 2026-12-12 after the owner's pause, clean ort merge, no conflicts
(the v02 delta since the base touched ax, cli, plugins and docs only). Work was
done 2026-12-10, compiled and tested 2026-12-12.
Commits: 578eb6f81 (migration, 20 files), 157e4deaf (merge v02), a70225625 and
29ff19f28 (fp_undo and fp_save return bool; block their footer closures), plus
this record.
Owns: the 19 files of the package table, `HAND_BUILT_DIALOG_FRAMES` in
`xtask/src/theme_scan.rs`, this record. `crates/app/src/shell/dialog_shell.rs`
not edited; no modeless entry point was needed. `crates/app/src/theme/grid_budget.txt`
unchanged (see Ran).
Files: preferences/view.rs, setup/mod.rs, setup/rule_editor/view.rs (both
frames), library_tables/view.rs, library_tables/options.rs,
lib_fields/view.rs, lib_links/view.rs, lib_properties/view.rs,
fp_fields/view.rs, pad_table/view.rs, pin_table/view.rs,
fields_table/view.rs, footprint_assignment/view.rs,
footprint_viewer/view.rs, symbol_viewer/view.rs, pcm_dialog/view.rs,
bom_dialog/view.rs, sim_model_dialog/view.rs, simulator/view.rs (expanded
layout only; the docked panel is untouched), xtask/src/theme_scan.rs.

## What changed

Every frame in the table now builds through
`dialog_shell::dialog(s, window, spec, body, footer)` with qualified
`dialog_shell::` calls (setup/mod.rs has its own `dialog` accessor, so the
brief's shadowing fault applied there). Sidebar and form dialogs keep
`Width::Fixed(old WIDTH)`: Preferences 980, Setup 1040, Rule Editor 980,
Symbol Properties 1240, BOM 920, Simulation Model 1080. Table dialogs use
`Width::Wide{ideal: old WIDTH, max: 1.4x}`: Library Tables 1240, its Options
760, Library Fields 1320, Library Links 960, Footprint Fields 1360, Pad Table
1200, Pin Table 1320, Symbol Fields Table 1120, Assign Footprints 1240, both
viewers 1240, PCM main 1180, Simulator 1180. All take `Body::Fill` with
`height_hint: Some(HEIGHT - HEADER_H - DIALOG_FOOTER_H)`, so each dialog
keeps its old total height; panes that sized themselves from the old `room`
now fill (Preferences, Setup, Rule Editor, PCM), or size from
`dialog_shell::fit` where the pane math needs the height (Assign Footprints,
Simulator). Pane scrolls gained `scroll_edge_fade(24.0)` where missing
(Preferences tree and page, Setup tree and page, Rule Editor pages, both
library-table grids and substitutions, Library Fields grid and sidebar,
Library Links rows, Symbol Properties tab bodies, the three field/pad/pin
grids, Fields Table grid, Assign Footprints three panes, both viewer lists,
PCM reports and repository rows, BOM lists and messages, Sim Model lists,
params, pins and code, Simulator signal and console panes). Small cards that
the package did not name but that share the same hand frame moved too: the
PCM progress card is named in the table; its confirm-close and Manage
Repositories cards used the same `card`/`scrim` helpers, so all four PCM
cards now use the shell and the helpers are deleted. The Rule Editor prompt
(named frame) is a shell dialog over the editor.

Footers map onto `Footer::Actions`: the old status or fault text is the
summary (error colour where the old text was red), routine buttons are
`extra` actions, destructive ones carry `.danger()`, Cancel or Close sits in
the cancel slot, and the old primary is `Primary::Ready`, `Blocked` with a
reason where the old button was disabled over a visible error, `Risky` for
the Rule Editor merged-rules warning, or `Built` where the press needs the
transaction (Setup OK scrolls to the fault field; Library Tables OK). Every
old `default_button()` primary stayed the default button: Preferences OK
(Blocked while invalid), Rule Editor Save, Library Tables OK, Setup OK, PCM
Apply and Save, BOM Generate, Sim Model OK, Fields Table Close. Subjects
moved into the shell header (document names, library and symbol, viewers'
libraries); viewer footer lines that repeated the library now carry only the
count. The Fields Table Edit/Export tabs moved from the hand header into the
body top. The Simulator's Dock pill moved to a footer extra action. The
Rule Editor's Esc still dismisses an open prompt before the editor
(`close_or_dismiss_prompt`), and the Simulator's Esc still cancels an open
analysis before closing (`close_or_cancel_analysis`), both as `Spec.close`.
Preferences keeps its Enter-to-the-invalid-field key handling on the shell
root.

## Ran

Seat runs on 2026-12-12 after the merge; both app seats were contended all
day (exit 76 from other lanes throughout, plus one SSH timeout and one
pc-sh lock race, all retried in-loop). Verbatim decisive lines:

- First compile (seat-app2): `crates\app\src\footprint_assignment\view.rs:516:100: error[E0308]: mismatched types: expected '()', found 'bool'` and the same at 517:114, then `error: could not compile 'kelvin-app' (bin "kelvin-app") due to 2 previous errors`. The 516/517 pair was first the fp_undo closures, then, after blocking those, the fp_save closures (both return bool); fixed in a70225625 and 29ff19f28. Every other handler wrapped in an action closure returns `()`.
- Compile after the fixes (seat-app1): `Finished 'test' profile [unoptimized] target(s) in 46.32s`, Executable unittests src\lib.rs built. No errors.
- Touched-module tests (seat-app1, filters by the touched module names: preferences setup library_tables lib_fields lib_links lib_properties fp_fields pad_table pin_table fields_table footprint_assignment footprint_viewer symbol_viewer pcm bom sim_model simulator): `test result: ok. 132 passed; 0 failed; 10 ignored; 0 measured; 1023 filtered out; finished in 5.35s` for the main.rs unittest target; the other targets matched 0 tests each, all ok.
- Frame budget replica of theme_scan's detector (same file selection and outside-tests rule): `frames count=4 budget=4`, remaining counted files project_manager/view.rs, shell/chooser.rs, shell/palette.rs, start_wizard/view.rs. `HAND_BUILT_DIALOG_FRAMES` lowered 23 to 4 in 578eb6f81.
- Grid budget replica (same spacing-call rule): `grid files=117 budget lines=117 mismatches=0`, identical before and after the migration (checked against HEAD copies too): the literals the migration removed were all on-grid, so grid_budget.txt needs no change. The batch's `cargo xtask theme-check` is the authority.
- Not run, per EXECUTION section 4 and the lane brief: the app, scenes, the full test suite and the xtask gates. Pre-seat local checks only: rustfmt parse-check of every changed file (no parse errors), no `.fill(c.scrim)` left in any target file, no new comments anywhere in the diff.

## Deviations and decisions

- PCM confirm-close and Manage Repositories cards migrated although the
  table names only frames 325 and 482 for pcm_dialog/view.rs (21 frames
  there). They shared the deleted `card`/`scrim` helpers with the progress
  card, so leaving them would have left hand-built frames and dead helpers.
  The progress card at the old 325 frame and the main dialog at 482 are the
  package's two; the other two cards are the same migration within the file.
- Rule Editor Save is `Blocked` while the rule name is empty ("Enter a
  rule name.") or the Numeric constraint value parses to 0 ("Enter a
  value above 0 mm.", the reason text the package prescribes; which values
  block is U4k2's content decision, only the mechanism lands here). Other
  unsaveable states (read-only, unedited) stay `Blocked` with an empty
  reason, so the button stays disabled and the fault or note summary shows.
  A merged-rules-only message makes Save `Risky`, which keeps the warning
  colour on the summary.
- Primaries that were not `default_button()` before are now the shell
  default button (Enter): Library Fields OK, Library Links OK, Symbol
  Properties OK, Footprint Fields OK, Pad Table OK, Pin Table OK, Library
  Options OK, both viewers' Close, Simulator Close, Rule Editor prompt Yes.
  This is the shell's one-primary design (U1b accepted the same for the
  image converter). The PCM confirm-close is the exception: it had no
  default button and its action discards work, so it has no primary; Close
  and Discard is a danger extra and Enter does nothing, as before.
- Preferences: the invalid-field footer note is no longer clickable (the
  shell summary is plain text). Enter still jumps to the field through the
  preserved `on_key`. While invalid, OK is `Blocked` with the old
  `invalid_message()` as the reason.
- Disabled extras and blocked primaries gained short reason texts where the
  old buttons were silently disabled: Apply and Discard with no changes
  ("No changes to apply." / "No pending changes to discard."), PCM Apply at
  zero pending, Assign Footprints Undo/Redo ("Nothing to undo." / "Nothing
  to redo."), Pin Table Delete with an empty layout keeps its old help text
  "Select a pin first", Library Tables Reset off the first tab, Setup Reset
  on a non-resettable page, Rule Editor Show Matches on a read-only or
  missing draft, BOM Generate ("The selected generator is missing." or
  "Select a generator first.", or the dialog's own error text when set),
  PCM progress Close while running ("Still applying changes.").
- Library Tables while a migration question is open: the question is the
  summary and Yes/No are extra actions beside Reset and Migrate, so the
  four extras collapse into the shell's More menu for that state. Assign
  Footprints normally shows four extras (Undo, Redo, Save to Schematic, Save
  to Schematic and File), likewise behind More; the Ask states show only
  their danger action.
- The Fields Table Undo extra loses its shortcut hint text (the shell's
  Action has no shortcut slot); the shortcut itself still works.
- Simulator width is Wide although the package gives no width verdict for
  it: the plot grows with the window, and pane heights come from
  `dialog_shell::fit` so the plot shrinks instead of clipping the footer at
  short windows. Assign Footprints takes its pane heights from the same fit.
- `library_tables::options::view` gained an `&State` parameter (the shell
  needs it); its only caller is library_tables/view.rs, updated in the same
  commit.
- Grid budget left unchanged (see Ran): lowering it to what the migration
  leaves is lowering it to the same numbers.

## Unsure

- Visual judgement is the batch's: Preferences at design and small sizes
  (total height now header-fit plus hint; the picker overlay still sizes
  from the old constants), the Simulator plot size from the fit room at
  short windows, the Fields Table tabs row under the shell header, the PCM
  cards over the main dialog, and the Rule Editor prompt over the editor.
- Esc layering for nested cards (Rule Editor prompt, PCM progress, confirm
  and manage cards, Library Options, Setup import): each card carries its
  own `Spec.close`, and the Rule Editor and Simulator main dialogs guard
  their close for the state above them. If the shell sends Esc to the
  topmost dialog first, as the old modal chain did, behaviour matches; the
  batch's interactive passes should confirm.
- Footer summaries at the minimum window widths: the shell truncates with a
  help tooltip where the old hand footers wrapped to two or three lines
  (Preferences invalid message, Rule Editor merged-rules message, Setup
  fault). The batch renders at small sizes should judge the cut text.
- Library Fields still decides its wide-column scrollbar from `ROOM_W`
  keyed to the ideal width; at Wide widths past the ideal the grid may
  scroll sideways earlier than needed. Content behaviour is U4's; noted
  here only.
- The 132-test filtered run covers tests named for the touched modules.
  Stage-level dialog tests that name none of those modules were not run;
  the batch's full kelvin-app suite covers them.

## Next

Batch: merge t3/U1c, run theme-check (frame budget 4; grid replica says
unchanged), the full app suite and scenes for these dialogs, and judge the
renders and the unsure items above.

## Lead's verdict

Accepted with lead fixes (batch 7 and 8). The migration builds and passes the
kelvin-app suite; `theme-check` counts 4 hand-built frames. Fixed by the lead:
the library migration answers had gone into the More menu; the package progress
panel showed a close button that did nothing while it ran; Preferences had lost
the press on the invalid-field note (now a Show Field button); Undo and Redo of
Assign Footprints had gone into the More menu (now in its toolbar); the library
path column collapsed and the package details were cut at 960x640; four stale
`scene-two-dialogs.txt` lines. Open for U1d: the one-dialog rule does not count
a dialog that is inert under a modal.

