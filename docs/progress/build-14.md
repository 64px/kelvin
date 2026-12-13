# 14 · Protect project files and retries

The launch batch covers create, recovery and retry safety. It preserves the existing job protocol. Further changes to job and permission reporting remain outside this batch.

## Reproduction and fixes

A preview used to create a new project before validation. The CLI now applies the request parser before creating a directory. Removing the preview check created the supposedly absent directory. Restored, eight creation and surface tests passed. The three previously failing preview cases now pass, including the throwing script and invalid plan. A valid create followed by a runtime script error can still leave a project. The first error reports those files. A retry does not create them again.

Recovery now checks the snapshot and disk contents under the same history lock for Restore and Keep Current Files. An external edit with the same modification time blocked both answers and the keyboard default. Files and draft survived. A fresh offer restored the schematic. Restoring without rechecking overwrote the external board edit. Bypassing the decline check continued opening when the test required cancellation. After restoration 55 app cases passed, three were ignored. An outside writer that ignores the history lock can still race the final copy.

An edit with a key records the request digest and revision. A changed request fails. A replay returns original and observed revisions without an old write list. The first save on a standalone PCB changes its display name from the containing folder to the board stem. The initial guard rejected a valid replay. The local session now retires consumed keys on project changes instead of relying on that name. A different folder containing a board with the same name passed the refusal check. The active history is bounded to 200 edit keys per session. The attached protocol still provides a display name, so matching names alone cannot prove attached project identity.

## Windows evidence on 13 December

- Disabling intent checks accepted BETA under ALPHA's key and returned 7 for a changed create that asked for 8. Substituting the original revision for the current revision reported 1 after undo and save at 2. The corrected test reopened the board in a separate process and confirmed neither title returned.
- A 1 mm U1 move on a StickHub copy triggered a refused save. Forcing blocked to false failed the test. Restored, both the refusal and replay left the file byte-identical. The retry stayed at revision 1.
- AX passed 27, CLI 19 and MCP 10. The idle timing test was excluded from this shared run. All 17 offline replay checks and nine source gates passed. No paid jobs ran.
- Evidence under ~/kelvin-build/release-exec/studio includes pc-safety.log, pc-safety-ui.log, pc-retry.log, pc-retry-trace.log, pc-retry-local.log and safety-replay.log. Inspected recover-unsaved and recover-unsaved-newer-files at 960×640 and 1440×900 in safety-ui-f5518d625. Both choices and changed filenames are readable. Desktop crash recovery and forced volume exhaustion remain unverified.
