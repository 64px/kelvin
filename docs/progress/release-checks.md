# 0.2.0 release checks

The Windows release run started on 13 December 2026 from the clean 97f7f88f0 tree. It is still in progress. Use the commands in the [gate checklist](../plans/2026-12-09-release/L3-release-gate.md#the-gate-in-the-order-to-run-it). The [owner checklist](../plans/2026-12-09-release/L2-human-and-real-machine-checks.md) is separate.

Windows logs are in `~/kelvin-build/release-exec/studio/`. The first batch used `release-start-1213.sh` and wrote `pc-release-start-1213.log`. The build seat snapshot a63da0733 has the same tree 06b79c3d5 as 97f7f88f0. Full logs on Windows are under `C:/kelvin-build/tmp-v02-seat-router/gate1213.GYVpKT/`.

| Gate | Evidence and open work |
| --- | --- |
| G0 | Pass on 97f7f88f0. The clean seat matched the source tree, kelvin --version printed 0.2.0 and this file existed. |
| G1 | Pass on 97f7f88f0. All nine G1 checks exited 0. Font boundary deviation was 0 nm. The separate agent-text check passed with 4,432 bytes of tools and 2,499 bytes of instructions. |
| G2 | Open. The first run had one engine and six other failures. The integration suite passed 100 with three ignored. See the retests below. The release-only and desktop checks are still open. |
| G3 | Pass on 97f7f88f0. Zero attempts after the full suite, guard active. Zero attempts on the scene seat and AX retest logs too. |
| G4 | Open. Board and schematic saves matched. The project key order, six unavailable KiCad DRC reports and a known ERC difference are listed below. The affected fabrication comparisons passed on retest. The unusual-input corpus is still outstanding. |
| G5 | The two printer entries now reflect the working picker. Six hardware entries remain for L2 row 27. Rerun parity-without-oracle after the ledger changes. |
| G6 | The Linux archive passed the scripted checks with the documented simulator exception. Windows is building. The MacBook lacks the required space. Once all three archives exist, use `package-check FOLDER --archives DIR` to verify their SHA-256 values against the notes. |
| G7 | Failed without fixtures. 49 processes failed and 176,817 pairs matched, many showing only the empty workspace. Retest against the per-scene design rules. |
| G8 | Human review of first-run screens and keyboard pass |
| G9 | Desktop smoke reports on three platforms |
| G10 | One approved agent campaign |
| G11 | Owner checklist and first-run study |
| G12 | Open. The Windows probe counted 4 default tools and 679 with `--full-tools`. The release notes now match. The tracked README still says 650. The 30 November scoreboard does not support all the displayed figures. The quiet run and package sizes are pending. |
| G13 | 13 Dec, draft 1f7c900ec covers 23 of 23 limits. Review again after the final fixes. |

## Windows retests on 13 December

The logs below are in the same studio folder as the first run. Each log starts with the seat scratch directory and source snapshot. The first run of the remaining workspace tests passed 1,864, failed six and ignored 143. Three app integration tests also ran in the integration suite.

- Engine. The plane bridge case was missing from the test of blocked routes. With that case and 11 tests moved into the ordinary suite, 2,823 passed and 130 were ignored in `pc-g2-test-inventory.log`. Both newly scheduled release tests passed separately. The literal ignore count is back to 267, with 220 reserved for release and 47 others, as at 270597329. Six more Windows ODBC cases come from a macro.
- Plugins. All 180 tests passed, one ignored in `pc-retest1213.log`. The field classification, script reference check and blocked route fixture were stale. The board now has a barrier the router cannot go around.
- App. All 1,209 ordinary binary tests passed, 92 ignored in `pc-verify-print-g2.log`. Saved replies include persistence and replay fields. Moving a routed part far enough to need repair shows a single Repair prompt. The small move remains silent.
- The initial release-only app run had 51 passes and ten failures in the binary, plus the cached picture integration failure. Five measure time on Jetson. The Windows keyboard test requires a desktop session. Both focus checks, drag and first picture passed. The second small move displayed 8 connection lines before the final 10, and Undo displayed 10 before the final 8. This debug run exceeded the 50 ms wait. The optimized run matched the rebuilt lines on all three moves at 37, 22 and 20 ms.
- AX. The 1,200-byte search limit includes the three bytes of the ellipsis. The search regression passed after the fix. The separate Unicode test expected 1,202 bytes. The revised cases check truncation on either side of a two-byte letter and preserve an exact 1,200-byte string. All 111 AX tests passed with one ignored in `pc-claims1213.log`. The workspace check and tool text checks passed on the same snapshot.

The cached board test expected a picture under both docks. The corrected test passed on 214b0f1ee. It checks the actual 924 × 822 canvas in a 1440 × 900 window, a second open with the same bytes and stable frames, the 584 × 622 canvas after resizing and a fresh picture after a board edit.

The first complete release-only command reported 53/64 app, 1/1 AX, 8/8 CLI, 116/118 engine and 0/33 render. The renderer exited with code 2173 before it wrote a final count. Its log shows 24 passes and a zoom-dependent board mismatch. Eight cases had no verdict. Recheck those nine separately.

- The 40 dense router boards completed 611 of 622 connections, repeated the same copper and met the DRC, connectivity and pad checks. Seed 3 took 190.37 seconds in debug against the 60-second bound. The other engine failure sent a 1 nm endpoint through a guard that refuses sub-micrometre coordinates. Retest both on the optimized build with an explicit 1 mm endpoint.
- Five of six optimized Jetson cases passed in `pc-jetson-perf.log`. The frame blocking probe exceeded its 0.1 ms target. Selecting all footprints took 184.329 ms and clearing them took 145.368 ms under load. The frame budget remains open.

## Windows file comparisons on 13 December

Use `pc-g4-corpus-1213.log` and `C:/kelvin-build/tmp-v02-seat-app2/corpus1213.6ewX3y`. The full corpus ran with no path filter and no custom corpus root.

- The syntax check initially failed on the 29-byte placeholder in `qa/data/pcbnew/plugins/fakeboard.kicad_pcb`. The rerun in `pc-retest1213.log` counted 767 byte matches, 351 legacy files and that one required rejection. The same bytes under a custom root still failed at byte zero.
- Board saves had 602 identical files including four with pointer ordering, 47 matches to KiCad resaves and three refusals by both programs. Schematic saves had 689 matches and two newer files refused. Neither had differences or errors.
- Project saves had 323 exact matches, 126 older files and one known ordering difference in `keepout_disallow.kicad_pro`. Kelvin sorts the severity keys. The input places keepout_disallow after missing_courtyard. No values changed. The project gate remains red.
- DRC matched all 301 available reports. KiCad returned 3 on issue24201, issue24201_label and the fake board. It returned −1 on issue24543, issue24544 and legacy_power4. The [earlier run](finish-gates-board.md) lists the same six. They remain outside comparison coverage.
- ERC matched 360 exactly and 61 apart from pointer order. The two differences in `erc_test_dynamic_power_symbol_subsheet.kicad_sch` are on the existing ledger. KiCad refused two newer files as expected. No new differences or Kelvin failures.
- Fabrication. The first comparison had 580 drill matches and one usage text difference, 73 GenCAD matches and 17 differences, 269 position matches, 46 IPC-D-356 matches, 91 statistics matches, 133 IPC-2581 matches and 132 ODB++ matches. The oracle reported zero unexpected failures. Three IPC-2581 and three ODB++ cases have no KiCad result.
- Retest in `pc-fab-g4.log` at 175d383ea. All 22 affected drill cases and all 90 GenCAD comparisons matched. The CLI again prints KiCad’s “Output directory” in usage errors. For Windows line endings the comparator now recognizes the GenCAD header. It masks only KiCad’s address-dependent PART and PACKAGE choices in the devices section. The CRLF probe kept the DEVICE name and an outside PART intact.
- Schematic SVG comparison. Across 192 roots, 433 outputs matched. KiCad exited 3 for issue24543 and issue24544. Kelvin had no failures.

## Window checks on 13 December

In `pc-focus-g2.log` eight tests passed and one failed on 214b0f1ee. The real-board drag test passed. The failed connection-line check is under G2 above. All eleven source checks and the print scene comparison passed. Inspected 14 screenshots in `studio/focus` at 960 × 640 and 1440 × 900. Board Print, its printer chooser and its custom scale showed the expected controls. The chooser showed the system default plus Office laser, Label printer and Microsoft Print to PDF. Image Converter had no active export without an image. Annotate, Update PCB and Delete Items showed disabled actions. The no-project renders gave a generic missing-fields explanation. Verify the reasons again with PIC open.

## Linux archive on 13 December

The WSL Ubuntu 22.04 build of tree 4db3e8809 took 445 seconds. The extracted CLI returned 0.2.0. All libraries resolved, with GLIBC_2.35 the newest required symbol. The package passed library, intro film and demo checks. The simulator did not run because neither the archive nor WSL supplied ngspice. This is the documented Linux exception. The archive at `C:/kelvin-build/linux-1213-c572acc557/Kelvin-linux-x86_64.tar.xz` is 95,937,776 bytes. The Windows and Linux SHA-256 readings agreed on `d10a69c41d312f9eba16fb425ef1b38de07dfe57a8cd51ebf47c4e95981b8ac6`. Inspected `studio/linux-wizard.png` and `studio/linux-board.png`. The setup page showed the import choices and Continue, and the editor drew the PIC board between its docks. G9 still needs a real window.

## Owner results

There are 27 checks. G11 needs 21 results including the five-person study. G9 requires a working window on all three platforms. G12 needs the quiet-machine measurements in row 23. G5 uses row 27 to account for hardware exceptions.

Use the [L2 checklist](../plans/2026-12-09-release/L2-human-and-real-machine-checks.md#work-in-order) for the steps. Record the date, machine and build hash from `kelvin --version` for each run. A blank result means the check is pending.

Record **pass** with evidence, **fail** with the symptom and finding ID, or **cannot run** with a reason for the release notes. G11 requires a pass or a documented failure in the notes for rows 1 through 14 and 16 through 21. Row 22 must pass. G9 also requires rows 1, 16 and 21 to pass.

| L2 | Check | Date | Machine | Build | Result | Evidence or finding |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | Clean Mac account without KiCad | | | | | |
| 2 | Import a real KiCad profile | | | | | |
| 3 | File access prompt | | | | | |
| 4 | Claude Code in the Agent Bar | | | | | |
| 5 | Codex in the Agent Bar | | | | | |
| 6 | Droid in the Agent Bar | | | | | |
| 7 | Attach MCP to the open window | | | | | |
| 8 | Open from Finder, Dock and drag and drop | | | | | |
| 9 | Zone fills after autorouting | | | | | |
| 10 | Continue after fixing a differential pair | | | | | |
| 11 | Keyboard focus, overlays and units | | | | | |
| 12 | DRC count on the untouched Jetson demo | | | | | |
| 13 | Large board frame times | | | | | |
| 14 | Cancel fill and plugin jobs | | | | | |
| 15 | Manual interaction checks | | | | | |
| 16 | Clean Windows account | | | | | |
| 17 | Interactive Windows tests | | | | | |
| 18 | Codex and Droid on Windows | | | | | |
| 19 | Studio 3D on Intel UHD 770 | | | | | |
| 20 | Unsigned Windows installer | | | | | |
| 21 | Linux package on a physical GPU | | | | | |
| 22 | First run with five KiCad users | | | | | |
| 23 | Benchmarks and memory on an idle PC | | | | | |
| 24 | Older macOS guest | | | | | |
| 25 | Manufacturer acceptance of a real order | | | | | |
| 26 | Mixed StickHub panel DRC on an idle PC | | | | | |
| 27 | Hardware limits and missing devices | | | | | |
