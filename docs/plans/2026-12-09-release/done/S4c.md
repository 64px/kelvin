# S4c. Rules from the open design

The lane worked on `t3/S4c` from 737c7623b through 841c2b7bd. It switched placement, courtyards, routing and tuning to use unsaved changes in the open design. File-only tools retain a path for loading rules from disk.

The original courtyard and placement failures reproduced. The first courtyard assertion also failed on the fixed build, so the test now checks the rebuilt clearance cache. That revised assertion was only run after the fix. Windows passed the five courtyard checks with two ignored. Adding a via and placing a footprint from a library also passed.

Follow-up changes covered zone filling, route verification and three IPC queries. The workspace check and both verification regressions passed. The lead accepted the result with batch 4.

[Full lane record, commands, results and deviations](../../../progress/release-S4c-evidence.md)
