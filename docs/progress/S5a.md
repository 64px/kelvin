# S5a progress (stream S5a, branch t3/S5a)

Package: docs/plans/2026-12-09-release/S5a-dialog-input-validation.md
Task: who edits Board/Schematic Setup, tables, Pad Properties, BOM dialog; how often: every dialog session; shortest path: type value, press OK or Enter, fault shows on the field and nothing is saved as 0.

## Step 6 (DLG-14) KiCad answer, verified before any edit

KiCad 10.0.8, common/dialog_shim.cpp, DIALOG_SHIM::OnCharHook (line 1871):
- Plain Return/NUMPAD_ENTER is not intercepted; it falls through to aEvt.Skip() (line 2032), so wxWidgets activates the dialog default button. No wxTE_PROCESS_ENTER in unit_binder.cpp/unit_binder.h.
- Shift+Return (line 1905 comment) in a non-multiline wxTextCtrl posts wxID_OK (lines 1912-1915): "If the text control is not multi-line, we want to close the dialog".
- Ctrl+Return (line 1948 comment) posts wxID_OK (line 1951).
Conclusion: Enter in a plain single-line setup/preferences text field pressing OK is KiCad parity. Kelvin matches already (setup/mod.rs OK default_button; preferences/view.rs OK default_button, with Enter+invalid showing the invalid field). Finding dropped, no code change in step 6.

## Steps

- [ ] 1 fields return Result
- [ ] 2 pages propagate: constraints, defaults, formatting, hatch, mask_paste, net_classes, profiles, sch_formatting, sch_annotation, sizes, stackup, teardrops, tuning, zone_defaults (via defaults)
- [ ] 3 pad properties per-layer primitives
- [ ] 4 tables keep bad cell in edit
- [ ] 5 BOM Add keeps form
- [x] 6 Enter = KiCad parity, no change (evidence above)
