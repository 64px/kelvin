# Agent workflow integration, 14 December

Branch v02 over 12f238116. The [plan](../plans/2026-12-14-agent-workflows.md) is in implementation. No paid run. The sealed pilot uses an older build. Keep its files separate from offline tests. The Mac app and public release are unchanged.

Source and tests are in the shared checkout. The original diff and new source files are backed up under ~/kelvin-build/release-exec/workflows-1214. The same folder holds seat-app1 logs. Each worker left proof instructions under ~/kelvin-build/release-exec/inbox/exec-*.md.

First integration checks exposed compile errors in the save, search, silk and route code. The fixes compiled.

## First Windows passes

The CLI and xtask built. All 31 replay checks passed on the first candidate. The wider workflow run passed 65 of 70 assertions. Missing target names, unstructured nested validation and a bad step reference account for the failures. The first eight source scans passed on the next snapshot, after removing duplicate type handling and reducing two files. Agent text measured 4,299 tool bytes and 2,473 instruction bytes. The old pin still needs replacement after proof.

Engine filters reported 237 passed, 16 failed and 36 ignored. Missing-outline errors had lost their board UUID before incremental invalidation. Test fixtures also used duplicate field IDs, mixed units and assumed the stock tables did not exist. Test4 reruns these failures. The workspace check found that the API crate uses the JSON type helper. Restored its public visibility. Recovery now stores the resolved contract when continuing a route. Added separate checks for package tampering, a local library overriding stock and a process killed during routing.

## Windows integration

The workspace check passed on the second snapshot. All 26 focused CLI tests passed, one ignored. The workflow runner passed 80 of 81 checks. Its package test looked for a generic Gerber extension, while the actual files use .gtl and .gbl. It now requires both copper layers and the drill file in addition to recomputing every artifact hash. The guide runner had asked for an unchanged minimum and used LED_A instead of the saved /LED_A.

The third CLI (d76b8bfe) passed all 81 workflow checks, with five areas explicitly outside the runner, and 19 guide checks. The 255 focused engine tests passed with 36 ignored. The log also contained four history lock collisions between unsaved drafts and later writes. The next run tests serialization of those writes and protection for a draft that a new session has not inspected. It adds a separate score for the 12 search paraphrases and tries a deliberately different rule approval before using the exact changes from the reply.

## Save safety, recovery and search

Two recovery regressions failed with the write guard disabled. Both passed with it back in place. The focused rerun had no history lock warnings. The CLI now waits for the last recovery writer and keeps a pending draft until the user loads or discards it.

The Windows engine suite selected 292 tests on snapshot 5e3c94b97. All 256 that ran passed, 36 were ignored. A deliberate change erased a 0.275 mm differential via gap when the class pattern changed. Restoring the code preserved it. An older test expected the same loss after editing clearance. Its replacement compares the whole project with only the requested clearance changed. The workspace check, all eight source scans, agent-text and the 31 earlier replay checks passed.

The unmodified search rules found the right top result in five of twelve extra phrasings in a Python model. The compiled candidate reached eleven and then twelve after class scope was given priority over individual via edits. The twelve are development examples now. The simulation fixture returned 3 V without changing the schematic.

Windows tests used a 42-connection board and the real MCP server. A one-second routing budget left disk unchanged, continuation ran, and the old ID was refused on reuse. Discard retracted a published result. A process killed after publication offered the route on restart in ordinary backup mode and in local history. Inspecting the offer wrote nothing. A modified backup could not be saved automatically. Blocking the backup path caused a failed checkpoint report, and killing that process left the project and conflicting directory intact.

## Integrated CLI and routing controls

The eighth build accepted the explicit rule diff on the legacy save path. All nine full and legacy tool checks and all three reference tests passed. The agent-text pin is now 3fcd5aca. The app attachment filter passed 48 tests with two ignored on an earlier snapshot. The benchmark harness filter passed 22 with four ignored. Neither run exercised a live editor.

The four Windows routing controls used debug code and a 35-second search budget. KiCad reported no new DRC violations on any of the four. ECC83 completed 14 of 14 connections with zero opens. Sonde completed 32 of 48 with 16 opens. PIC completed 64 of 86 with 22 opens. StickHub completed 10 of 125 with 118 opens. The last three hit the time limit. Counts of opens come from the checker, which can count different connections from the router. Use the recorded values independently. These runs establish neither speed nor routing superiority.

The ninth build (67c1b4077, Windows CLI SHA-256 77a7cffba9e3ad368d38a4b17e00fc037b9ef0812b16532c9b94d4834ebdc9d0) passed 103 checks across 17 workflows. It rejected a scope change without consuming a valid route continuation. Three matrix items remain outside that runner. The separate AX test failed on two stopped runs in one reply because it chose the first run. The two route replies were 13,556 and 14,512 bytes. The next build selects the latest stopped run and pages the untried rows.

The installed recipe check caught another failure. Copying four-layer approval data from text changed 1.0 and 0.0 to 1 and 0 inside sublayers. The old exact JSON comparison rejected the copied values. The fix compares identical integer and floating values only within the exact integer range. A separate harness bug compared the installed guide against the guide plus the registration instructions. Compare the JSON skill field alone.

## Installed guide and exact approval

Windows snapshot 2b566e4a1, CLI SHA-256 bd1e686ec83c9c0fce2c0526f0f50656d40a3de0f48c557c816777bab63fa3a0. All 36 installed checks passed in a temporary Claude Code profile, including repeat installation, preview without writes, rule mismatch refusal, inspected draft recovery and four-layer approval. The saved file contained F.Cu, In1.Cu, In2.Cu and B.Cu in order. Its dielectric thicknesses were 0.2104, 1.065 and 0.2104 mm. Project settings retained the 1.1 mm diameter, 0.55 mm drill and 0.19 mm minimum track width. Disabling exact numeric equivalence failed the nested approval test. With it restored, AX passed 138 tests with one ignored, including the multiple stopped runs test.

A new size check failed on the earlier binary with 13,990 bytes and again after paging the diagnostics with 9,111 bytes. The sandbox returns a standalone expression even without a return statement. A separate diagnostic measured 1,883 bytes for the route summary, plus 5,568 for a truncated preview of the same result. The next candidate replaces that duplicate with the run ID only when a single report matches and the full payload remains available. The runner reads all pages back after using the continuation.

## Route preview and offline acceptance

The focused engine rerun passed 256 with 36 ignored. Eight source checks, agent-text and the locked workspace check passed on 2b566e4a1. The preceding run on 67c1b4077 passed 91 CLI tests with seven ignored, two additional tests, ten MCP tests with one ignored and 199 plugin tests with one ignored. Its AX failure is the multiple-run case fixed in 2b566e4a1. Do not add results from overlapping runs.

Windows snapshot b1898027e, CLI SHA-256 695c43c279605bf3bdc909ace2be1d903cce52c358ef1120f2d034d1c4c07015, passed 105 of 105 checks across 17 real MCP scenarios. All 36 installed-guide checks passed again against this exact executable. The five-call continuation case went from 31,194 to 10,534 bytes. The original report still contained every untried connection after the token had been used. The [diagnostic README](../audit/2026-12-14/README.md) explains the measurements and the three skipped matrix items.

The deliberate duplicate-preview mutation failed the new regression test. Restoring the implementation passed all seven route-report tests. All 31 earlier replay checks passed, including both refusals for a stale on-disk schematic. All eight source checks, agent-text and the locked all-targets workspace check passed on b1898027e. Compiler warnings remain, including future incompatibilities in nom 3.2.1 and quick-xml 0.22.0. The Windows seat used Cargo because the Blaze installation failed. Logs are workflow11.log and guide11.log. The earlier Windows engine-test incremental cache was removed to keep the seat above its disk floor.

## Remaining evidence by package

- A and B. Exact help, compound search, reference and handle resolution, field patches, mixed plans and setup changes are in the candidate. Search ran against development requests. The 12 extra phrasings must never count as unseen. The field test exercises a variant, but checking live selection still needs the editor. The setup file checks cover the four-layer recipe and the drill edit. They do not cover every zone or symbol-field combination.
- C and D. The CLI exercised nested input failures, refusal before a partial write and protection against an externally modified project. The engine counts check passes separately. The CLI can compare complete receipts and shorten unchanged warnings. It still checks the saved baseline again because the old cache missed changes to libraries. Full refill timing and calibration on large boards remain open.
- E and F. Timeouts keep checked work separate from a save request. The exercised cases include stopping, continuing, reusing an expired ID, process termination, tamper detection and refused writes. Blocking a path does not establish full-disk behavior. Concurrent discard during publication and an actual routing win from the optional retry need further proof.
- G and H. The CLI checked exact approval, delivery from reopened files, reuse, stale input and tampering. A real app attachment with an independent user decision still needs a current package. The Windows guide ran in an empty profile. Calibrating review findings still requires independently labeled positive and negative designs.

No aggregate bug-free or release claim follows from the focused gates. The user-facing Mac install still has the prior binaries. No GitHub push, paid job or change to the old sealed pilot. The working tree includes pre-existing local edits and untracked files. Do not commit it wholesale. Keep test mutations separate from shipping changes. The [next comparison instructions](paired-1214.md) require fresh inputs, isolated access and approval of the new digest.
