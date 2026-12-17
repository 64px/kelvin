# Sonnet 5.5 after the parts and setup changes

The user authorized four new tasks on both tools. The Windows run started on 14 December 2026 at 18:17:07 UTC. The [paired runner](../../tools/ax/paired.py) excluded seeds and graded specifications from 62 job records and 20 sealed cases. The counts overlap. The cases are new draws from existing task families. Each pair shares the starting files and task, with one installed guide per tool. KiCad goes first for setup and library creation. Kelvin goes first for design and routing. Each session has a $6 client budget and a 30 minute limit.

Eight dry launches matched on a second pass. The plan pins the tools, prompts, starting files and guide checks. The sessions run in separate folders under one Windows account. This provides no account isolation.

| Windows files under `D:/kelvin/bench-runs/parts-four-1214` | SHA-256 |
| --- | --- |
| `pilot/plan.lock.json` | `d951ef6b25465c8c8d4a490d9849cca0df8ddf387add5b545a6d25593f0a0258` |
| `kelvin.exe` | `6e16ab1cc85a3b01e361b3c41c636d44e4105e62c98ab7c2a531b58e4f97174d` |
| `xtask.exe` | `a1a135f0b1a0146944446baadcef770fd86bbd92c95b960607401e3c16ff60a8` |
| `paired.py` | `c2b115316dba92f1d8841afff19fe1d6449d30e05f629cb00e37e4a03870096a` |

## Results

Kelvin passed all four. KiCad passed three. All eight sessions requested and reported Sonnet 5.5 with Claude Code 2.1.346. Each loaded its guide once. The last session timed out at 19:21 UTC. No session was rerun.

| Task | Tool | Grade | Calls | Errors from tools | Responses | Tokens with cache | USD | Seconds |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Setup | Kelvin | Pass | 5 | 0 | 5 | 113,767 | 0.1339 | 17.6 |
| Setup | KiCad | Pass | 5 | 0 | 4 | 92,375 | 0.1402 | 24.8 |
| Library | Kelvin | Pass | 9 | 1 | 6 | 138,952 | 0.1046 | 20.4 |
| Library | KiCad | Pass | 3 | 1 | 3 | 53,996 | 0.1019 | 31.7 |
| Design | Kelvin | Pass | 60 | 7 | 44 | 3,308,773 | 1.1070 | 776.9 |
| Design | KiCad | Pass | 22 | 1 | 18 | 1,076,474 | 0.8005 | 932.9 |
| Routing | Kelvin | Pass | 19 | 0 | 13 | 513,132 | 0.2947 | 126.6 |
| Routing | KiCad | Timeout | 26 | 4 | 25 | Incomplete | Estimated 0.4930 | 1800.2 |

Kelvin's four runs cost $1.6402 on 4,074,624 tokens and 93 calls. KiCad made 56 calls. Its last session has no final usage record. The runner gives a provisional total of $1.5356 and 2,651,688 tokens including that session. The [usage check](../audit/2026-12-14/context_cost.py) rejected this four-pair aggregate and accepted the three complete pairs below. The timeout still counts in the grade.

| Three fully metered pairs | Kelvin | KiCad |
| --- | ---: | ---: |
| Input | 5,631 | 5,541 |
| Cache writes | 153,050 | 122,675 |
| Cache reads | 3,362,774 | 1,049,940 |
| Output | 40,037 | 44,689 |
| Total | 3,561,492 | 1,222,845 |
| Calls | 74 | 30 |
| Model responses | 55 | 25 |
| Cost | $1.3455 | $1.0426 |

### What the sessions show

- Setup passed all 12 checks for both. Kelvin's agent used the setup helper, then submitted a separate exact rule approval. Both took five calls. Kelvin generated 972 fewer output tokens but read 21,563 more cached tokens.
- Both created a 14-pin SOIC and passed all four checks. Kelvin used `kelvin.lib.create`, retried an unsupported footprint annotation and made three render calls. KiCad used two shell calls after the guide. Kelvin needed 9 calls compared with 39 on the [previous library task](paired-1214.md), but these were different draws.
- Both designs passed 22 checks with no DRC or ERC errors or warnings. Design accounts for 95.5% of the token difference across the three complete pairs. Kelvin used 40 `do` calls, nine renders, six searches, four shell calls and the guide. The seven errors included a wrong title key, Undo sent through the wrong interface, the wrong symbol field shape, a nonexistent board text query, a script error, a via clearance refusal and a missing job ID. The last of Kelvin's 44 responses read 116,569 cached tokens. KiCad used 18 responses. Across the three pairs, repeated cache reads account for 98.9% of the token gap.
- The routing input had 64 open connections. Both outputs had zero open connections, zero parity findings and zero vias. Kelvin used 932.8 mm of track. KiCad's last saved output used 1,018.9 mm. Its session hit 30 minutes while running a routing script. Its board also introduced one `starved_thermal` error, so the timeout was not the only reason it failed.

### Independent checks and run recovery

I ran KiCad DRC again on three scratch copies with zone refill, schematic parity and all track errors. The starting board and Kelvin output had identical violation records, including one silk overlap error and four silk edge warnings. The separate wrapper configuration also reported 42 missing library warnings on all three copies. The grader supplies stock library tables and reported zero new library warnings. The independent check reproduced the new thermal error only on KiCad's output. Reports are in `C:/kelvin-build/tmp-parts-four-1214/routecheck-tlN8iV`. The user's KiCad settings check passed.

After the sixth trial, the Windows cross-drive move copied the results and then failed to remove read-only files. All 32 residual files matched their archived copies byte for byte. I removed only the temporary copies. I verified the locked plan again, checked the first six grades, guides, prompts, MCP settings and inputs, and ran only the untouched fourth pair with the original runner's trial function. I stopped two leftover Python processes in the timed-out job's scratch folder after grading. The results and preflight logs are available through `~/kelvin-build/release-exec/parts-four-1214/pilot report` and the adjacent logs.

One fresh instance per family cannot establish a general ranking. The [previous sample](paired-1214.md) included simulation instead of design. Keep the two draws separate.

## Why the design took 44 responses

I matched each distinct assistant message ID in the eight private transcripts to its recorded cache reads in order. All eight sequences matched. The phase counts below use only cache reads. The per-response output counts are incomplete, so the cost and output figures above come from finished session records.

| Kelvin design responses | What the agent did | Tool calls | Cache reads |
| --- | --- | ---: | ---: |
| 1–8 | Inspect stock parts, build and place | 11 | 196,342 |
| 9–15 | Set rules, route, undo, change placement and pours, continue | 10 | 343,646 |
| 16–28 | Add labels and fields, correct silk and track crossings, check the sheet | 17 | 998,918 |
| 29–30 | Review the rule changes, save and export | 2 | 173,291 |
| 31–38 | Inspect exports and connect power pads to planes | 12 | 787,252 |
| 39–44 | Export again, try and undo extra vias, update BOM and verify | 8 | 663,426 |

Kelvin read 743,855 cached tokens in the first 18 responses. KiCad read 954,355 in its entire 18-response session. Kelvin's next 26 responses added 2,419,020. This comparison shows when the gap opened. The two agents had reached different points at response 18. Kelvin generated 35,765 output tokens versus 37,323 for KiCad over the design session.

KiCad's agent wrote a reusable Python script containing its own path search, pad connections, plane drops, zone creation and text placement. It had its own failed commands and timeout. Kelvin's agent also batched commands in JavaScript. Its work repeatedly crossed back to the model to decide how to recover, how to assess geometry and when to finish. These are observed choices in one session. The trace cannot establish that Kelvin required every call.

### Evidence and priorities for the next change

1. **Finish physical work before delivery.** At response 15 the continuation connected 24/24 remaining edges. At 30 the saved board passed the export checks. The next search for pad fanout returned [edge and zone stitching](../../crates/engine/src/core/stitch_vias.rs#L16). The [router](../../crates/engine/src/core/pcb_route_auto.rs#L508) already handles open edges and some plane connections. It did not give the agent a decision about local power paths on already connected pads. The agent wrote its own placement loop, caught failures silently, then undid the result and rewrote the loop. Vias went from 9 to 29. These extra vias were the agent's choice. Neither the task nor a passing DRC establishes that they were necessary. Offer an explicit power connection policy, report which pads meet it, and preview checked changes before export. Leave adequate copper alone. Retain the original if refill, connectivity or DRC regresses.
2. **Keep a bad edit local.** At 23 a manual VBUS shortcut introduced two crossings. It took further queries and edits to resolve them. Let a script try a candidate, check the affected copper and roll back that candidate alone with the offending geometry. Validate argument shapes before editing. Give precise corrections for wrong operation names and nesting. Keep the full final check and surface unresolved choices.
3. **Make the saved result authoritative.** The [rule response](../../crates/ax/src/do_tool.rs#L454) printed the same 4,615-character, 19-entry diff at 11, 14, 15 and 29. Show unchanged details on request, with a current [revision-bound approval](../../crates/ax/src/do_tool/saving.rs#L132). At 41, Undo left zero reported differences. At 42, [fab.check](../../crates/plugins/src/export/fab_check.rs#L357) still saw the [modification flag](../../crates/engine/src/core/engine_apply.rs#L353). Check exact saved content and external changes before clearing a warning. A visual diff alone cannot prove equality. Support the requested output layout and BOM columns in the verified export so no shell copy or CSV rewrite invalidates the receipt.

For each change, replay the failing operation offline with positive and negative controls. Compare final connectivity, DRC, ERC, plane paths, antenna clearance and actual exported files. Use a fresh paired draw only with new authorization. Keep task instructions and grading identical between tools. Measure model responses, cache reads, calls, output and dollars separately. No additional paid run was used for this analysis.

## Offline follow-up on the completed room-node board

Six Sonnet 5.5 High lanes worked on the operations that cost extra calls in this pilot. This follow-up reuses a known board and starts no model. The old paid comparison above still stands.

The new [offline replay](../audit/2026-12-14/finish.py) opens a scratch copy through the real MCP server. It sends a direct VBUS track between J1.A9 and J1.B9 across the CC pads. `kelvin.tryCopper` must reject that path, return the conflicts and leave the draft usable. The engine tests also require a safe alternative to survive as one undoable change.

`board.fanout` previews a local power connection policy. On this board the requested maximum distance was 1 mm from pad copper. Five ground pads gained one stub and one via each. J1.A12 already had a route, but no short path passed the local checks. All 237 existing copper items stayed intact. The ESP32 keepout lives inside the footprint. The new U2.38 via at (132.75, 106.49) mm has a radius of 0.30 mm. Its edge meets the keepout at y = 106.19 mm. There is no extra margin there.

The flat delivery contained 17 files. The replay checked all 14 BOM groups for quantities and the requested headers, reused the package after Undo and refused to overwrite an edited BOM. The repeated rule response shrank from 5,495 to 1,190 bytes on a 12-class change. The original values remained available by job ID. These are reply bytes for the replay. They cannot predict how many calls a model will make.

The Windows seat used the project Cargo wrapper. The workspace check passed for all targets. In a separate temporary build, deliberate faults across the six changes caused 23 test failures. Several faults ran together, so the count measures affected tests. It does not give a separate mutation score for each test.

### Verification on the restored build

Windows CLI SHA-256 `378302ea9d4802d5c131ee5ed2e8b177c6e4dde660059800f5f6ece26955a083`.

- All 130 selected tests passed, including the 23 that failed under deliberate faults. The run covered 44 engine, 68 plugin, nine CLI and nine AX tests, with the two matching release tests included.
- All 24 room-node checks, 44 guide checks and 34 library checks passed. The replay confirmed that changing the revision invalidated the old rule approval and left the saved settings intact.
- KiCad checked scratch copies before and after the change with zone refill, all track errors, schematic parity and ERC. Without library tables both copies had identical findings, all library warnings (21 board and 62 schematic). With KiCad’s stock tables both copies had zero warnings, errors, opens and parity findings. The wrapper confirmed the user’s settings stayed unchanged.
- The nine source checks passed. The agent interface matched the pin at 4,473 bytes for the tool list and 2,083 for instructions. Extracting the footprint model reader and writer removed a file-size exception.

The offline test covers one routed board. It does not establish clearance beyond the keepout edge, speed on dense boards or a change in model behavior. A new paid comparison requires separate authorization.
