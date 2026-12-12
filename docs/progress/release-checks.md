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
| G13 | Review the Known limits section against the final fixes |
