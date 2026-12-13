# 0.2.0 release checks

No release run has started. Record the date, release commit, command, exit status and evidence for each [gate](../plans/2026-12-09-release/L3-release-gate.md#the-gate-in-the-order-to-run-it). The [owner checklist](../plans/2026-12-09-release/L2-human-and-real-machine-checks.md) is separate.

| Gate | Evidence still needed |
| --- | --- |
| G0 | Clean release tree and version |
| G1 | Workspace checks |
| G2 | Tests and ignored count |
| G3 | Network log after tests |
| G4 | Round trips, oracles, independent comparisons and heavy-board DRC |
| G5 | Parity ledger |
| G6 | Run `package-check FOLDER` per platform. Once all three archives exist, use `package-check FOLDER --archives DIR` to verify their SHA-256 values against the notes. |
| G7 | Full scene comparison and review of any identical pairs |
| G8 | Human review of first-run screens and keyboard pass |
| G9 | Desktop smoke reports on three platforms |
| G10 | One approved agent campaign |
| G11 | Owner checklist and first-run study |
| G12 | Claims against a fresh scoreboard. The checked-in run is from 2026-11-30. |
| G13 | 13 Dec, draft 1f7c900ec covers 23 of 23 limits. Review again after the final fixes. |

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
