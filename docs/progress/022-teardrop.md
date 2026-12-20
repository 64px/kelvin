# 022 teardrops

Branch `022-teardrop` includes the release baseline 620a30841 through ea104ba46. All results below come from Windows seat-eng2 in debug on 2026-12-20. Evidence lives in `~/kelvin-build/022/teardrop/`. The scripts are `proof.sh` and `followup.sh`. The orchestrator owns final saved-file review.

## Changes

- c0da37086 restored three imports dropped by the file error split. The first build had seven errors.
- dfbf0e5ce puts the board-wide T-junction checkbox at the top of Board Setup → Teardrops, makes it searchable and warns that KiCad 10 removes the fillets on refill. Apply sends only changed targets. Set Teardrops offers a board-wide scope for Add and Remove, hidden for specified values and Remove all. Its scope remembers the last selection independently of the Board Setup enable flag.
- dd501b1b1 applies a pending project edit before the engine creates its undo picker, and clears that signal after a fill. Disabling the target removes the fillets. KiCad omits UUIDs on saved teardrops, so testing the UUID version after reopening did not work. Kelvin now marks generated zones in memory. On opening an enabled project with track-end zones, it regenerates a copy and matches the saved layer, net and exact outlines. It leaves unmatched zones alone. No board writer change. The existing project setting stays under `board.design_settings.teardrop_t_junction`. See the T-junction entry in `docs/deviations.md`.

## Regression checks

The two new tests failed on the pre-fix build (`red.log`), failed after separate one-line mutations in one build (`mutants.log`), and passed after restoring both lines (`green.log`).

- `turning_t_junctions_on_and_off_in_board_setup_updates_only_the_fillets_and_undo_restores_them` failed with 1 zone instead of 3 when `edit_project` left the pending flag false. It also compares the entire board after disabling the target and after undo.
- `reopening_a_t_and_editing_an_unrelated_drawing_does_not_duplicate_its_fillets` produced 4 fillets instead of 2 when the saved outline match was disabled. It compares the saved zone blocks after a Dwgs.User edit and checks that disabling the target removes both.

`cargo te -- core:: pcb:: kiid:: offline::` passed 1,620 with 0 failures and 66 ignored. This includes 67 teardrop tests, the loaded-byte tests (including issue24649), priority tiebreaks, sparse settings, curve counts, undo and 1,280 full-rebuild comparisons (16 runs of 80 edits). App filters `setup:: dialogs::pcb:: shell::dialog_tests:: zone_fill teardrop` passed 94 with 0 failures and 3 ignored.

## Screen evidence

I inspected these `--scene --snap` images of a private copy of pic_programmer and their Rune trees. Scripted pointer input selected each option. Space switched it off again. Board Setup went from one changed section to none. Set Teardrops went from 175 added zones and 64 changes to 187 and 65, then back to 175 and 64.

- Before, neither control existed in `before-board-setup-teardrops.png` or `before-teardrops.png`.
- Board Setup, grade A. The label, refill warning and footer are readable at both sizes. `setup-960-light.png`, `setup-960-dark.png` (off at 960×640), `setup-1440-light.png`, `setup-1440-dark.png` (on at 1440×900), `setup-key-off.png`.
- Set Teardrops, grade A. Scope and preview are visible together in `dialog-960-light.png`, `dialog-960-dark.png`, `dialog-1440-light.png`, `dialog-1440-dark.png`, `dialog-key-off.png`. In `specified.png` the T option is absent from the form and tree. Grade B for that existing scrolling form because a partial row reaches the fold.
