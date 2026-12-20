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

## Gates

`cargo check --workspace --all-targets` passed with warnings. Comments, dead-pub, dup-fn, swallow, test-bar and theme-check each reported 0 problems. The Mac line check reported 0 files over budget. Agent-text passed at 3,422 bytes for tools/list and 1,206 for instructions. Network-check recorded 0 attempts. The shared PC target was 14 GB. The PC seat wrapper manages that cache. There is no Mac target directory.

## Saved boards

All KiCad calls used the private wrapper, a 90-second timeout and a user-files check. Each comparison used private copies. For the QA cases the two programs independently ran `pcb upgrade --force` on copies of the original. KiCad also ran DRC on the Kelvin output. The report compares ordered violations, unconnected items and schematic parity with all their fields except transient item UUIDs absent from both boards. It excludes report headers. Board byte comparisons use the original bytes, including line endings. The separate zone comparison sorts intact teardrop zone blocks to distinguish changes to the blocks from changes to their order.

For the four synthetic cases Kelvin ran `pcb drc --refill-zones --save-board`. KiCad 10.0.8 read the boards, ran DRC, forced a save and ran DRC again. All four comparisons matched across both programs. `tj-straight` had 2 track-end zones and 3 findings, `tj-curved` 2 and 3, `tj-four` 4 and 5, and `tj-mixed` 2 plus one ordinary via zone and 6 findings. All 11 blocks survived the KiCad save byte for byte with no custom board tokens. The entire curved board matched. The other three differed only in zone order.

Stock KiCad refill on another copy removed all 10 T fillets and kept the mixed board's ordinary via teardrop (`refill/`). The setting cannot make KiCad regenerate these fillets. All 59 wrapper calls in `proof.log` and `followup.log` reported unchanged user settings.

### QA copies

The nine independent saves produced 15 ordinary teardrop blocks. All 15 matched byte for byte and 7 of 9 entire files matched. KiCad DRC on the Kelvin save matched KiCad DRC on the KiCad save on all nine. Kelvin matched on eight with the default environment and on the ninth with the same footprint library configured for both tools. See `report.txt`, `qa/` and `common/`.

| Source | Ordinary blocks | DRC findings | Whole file |
| --- | ---: | ---: | --- |
| issue18142 | 4 | 1 | identical |
| issue24649 | 1 | 2 | four new property UUIDs |
| large_circle_teardrop | 1 | 2 | identical |
| teardrop_arc_anchor | 0 | 2 | identical |
| teardrop_issue_JPC2 | 5 | 14 including 1 unconnected | identical |
| teardrop_multi_inside_via | 0 | 8 | identical |
| teardrop_offcenter_two_segment | 0 | 6 | identical |
| teardrop_spike | 3 | 8 | zone order |
| two_segment_teardrop | 1 | 9 | identical |

Two further independent KiCad saves per exception reproduced both sources of variation (`repeat/`). On issue24649 KiCad generated fresh Datasheet and Description property UUIDs on R9 and R10 each time. A Kelvin save of the first KiCad output kept those IDs but exchanged the position of the teardrop with another zone. On teardrop_spike one KiCad repeat exchanged zone order and one matched. Kelvin's forced save of the first KiCad output matched that file exactly. KiCad sorts these zones using IDs that do not survive in the file. A universal raw-byte match remains unproved. The writer still follows the upstream order.

For teardrop_spike the private KiCad configuration lacked Package_SO while Kelvin could resolve the stock library. KiCad reported a missing library and Kelvin reported a footprint mismatch. A private project-local fp-lib-table pointing at the installed Package_SO.pretty gave all 8 findings in the same order on the same saved board in both tools. The original board did not change.

Three extra cases in `filled/` start from KiCad's own refill and save, followed by a forced Kelvin save. The entire teardrop_arc_anchor file (1 zone, 2 findings) and teardrop_offcenter_two_segment file (0 zones, 6 findings) matched. This gives five corpus boards with saved ordinary teardrops and an exact whole-file match, including four in the table. For teardrop_multi_inside_via all 6 zone blocks matched, in a different order. All three DRC runs reported 57 findings, with differences in report order and in which teardrop comes first in a clearance pair.
