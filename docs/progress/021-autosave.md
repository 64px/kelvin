# 0.2.1 lane autosave

Source: Backplane_KiCad PR 53 (`HeadNewerThanProjectFiles`, `wxNO_DEFAULT`).

## Audit result (probes run on the PC)

- crash (files older than the autosave): offered, plain form. Correct.
- file saved outside after the autosave: offered in the warning form (Keep Current Files default). Correct, already so.
- project file rewritten after the autosave with the content of the last save, or only `.kicad_prl` rewritten: still offered as plain "newer than the saved project files", with a "last saved" time after the auto-save time. Gap 1 (narrower than the audit said). Fixed in `checked_recovery_offer`.
- `check_autosave_files`: default Restore, marked destructive. Gap 2, fixed: default Keep Current.

## Decisions

- The plain crash dialog (`after_crash`) keeps Restore as default. It shows only when no file changed since, Restore keeps a copy of the current files, and 5 existing tests pin Enter = Restore there. The PR changed the default of its only dialog, which has no warning variant.
- Where the autosave is not offered, history is not touched (the PR snapshots and tags the disk). Kelvin's offer is a pure query, also run under lock to verify an offer, and the answer stays None until the next autosave.
- Comparison is strict `>` in seconds, not the PR's `>=`: tests and quick sessions write in the same second, and a content change already gets the warning form.
- Files the session wrote itself (`own`) and files left alone are not counted as newer writes.

## Done / gates

See the end of this file for numbers.
