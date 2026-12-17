# Kelvin agent workflows, 15 December 2026

The last five pilots exposed costs in board design and library work. The changes below fix specific failures. We need a fresh paired run to measure the effect on agent cost. No paid agents ran during these checks.

## Where the calls went

The table sums 20 matched Sonnet 5.5 tasks from five Windows pilots. Each row compares the same prompts. The Kelvin builds changed between pilots. Token totals include repeated cache reads. One long session can dominate a small group. Sources are the paired run.json files under D:/kelvin/bench-runs/*four*/pilot/runs and the [latest four pairs](columns-pilot-1215.md).

| Task | Pairs | Passes Kelvin / KiCad | Kelvin tokens | KiCad tokens | Calls Kelvin / KiCad | Tool errors Kelvin / KiCad |
|---|---:|---:|---:|---:|---:|---:|
| Board design | 2 | 2 / 2 | 10,002,375 | 3,117,799 | 147 / 48 | 19 / 2 |
| Library | 3 | 3 / 3 | 1,140,444 | 178,485 | 53 / 10 | 9 / 1 |
| Fabrication check | 2 | 2 / 2 | 253,630 | 177,907 | 11 / 10 | 1 / 1 |
| Review | 3 | 3 / 3 | 1,620,359 | 1,846,609 | 60 / 46 | 10 / 4 |
| Routing | 2 | 2 / 1 | 712,060 | 1,638,168 | 31 / 34 | 1 / 5 |
| Board setup | 4 | 4 / 4 | 543,595 | 547,206 | 23 / 24 | 1 / 0 |
| Simulation | 4 | 4 / 4 | 130,125 | 138,296 | 6 / 8 | 0 / 1 |

In the latest draw alone, board design took 87 calls against 26. Kelvin spent 95.7% of its tokens on that one design. The simulation agent ran a real sweep while the other agent calculated the result. Both submitted a netlist that the grader could simulate. Record whether the requested evidence was produced when comparing those costs.

## Failures and changes

- Exact search failed on two catalog entries. The lookup now resolves the exact operation or explicit type before ranking words. The test checks the returned name, invocation method, single result and argument names. It does not execute every operation or assess arbitrary natural language.
- The placement heuristic centred footprints on their origins. A six-pin header extended beyond an outline that could fit it. Placement now uses courtyard offsets, accounts for rotation and reserves space for existing and anchored parts. An agent can specify a few origins in board.anchors_mm and read sizes and offsets for unplaced parts. The bounds check uses a rectangle. Check cutouts, irregular edges, antenna clearance and real mechanical constraints independently.
- The guide's small board needed space for repair after moving a resistor. Uniform extra spacing then left /ALERT open on the denser ESP32 design. The placement pass now budgets space against the board area left after reserved parts. Overlapping reserved rectangles make that estimate conservative.
- Deleting the open project's files stranded a dirty session. Explicit create with discard can restart that same project when all three starter files are gone. Tests cover a surviving board, unrelated target, missing consent and successful restart. This action intentionally loses the draft.
- A missing disabled mask with real pad openings previously passed package verification. The checker now flags missing disabled layers used by pads and gives a correction. This does not check every disabled artwork layer or certify manufacturing readiness.
- The CM5 review dropped parity and open-connection paths, failing a multi-path request. The snapshot retains those paths and an example per rule. Asking for the three paths together returned 4,119 bytes including U703. An example cannot guarantee that a model will identify every defect. Snapshots have a 256 KiB limit.
- An invalid QFN failed without enough information to correct it. Replaying the previous request showed the new diagnostic comparing a 1.10 mm inner gap against a 1.15 mm span. The explicit-coordinate call wrote the eight-pad footprint and symbol in a scratch copy.
- Guidance now covers recovery, placement anchors, exact pad geometry, review paths and when routing continuations expire.

## Offline evidence

I tested snapshots from the v02 working tree on the Windows seat. The Windows Blaze bootstrap failed TLS certificate validation. I used the repository's guarded Cargo runner. The working files remain local, with scratch verification refs on the build PC.

- The baseline missed 2 of 782 exact lookups. After the fixes and two new type aliases, the catalog has 784 entries. The split is 405 edits, 91 script entries, 109 plan entries, 137 queries and 42 shell entries. Multiline type aliases initially exposed three fields as separate entries, so the new declaration stays on one line. Strict TypeScript checking and both JavaScript syntax checks passed.
- On 29c4bb4d2, seven runners under docs/audit/2026-12-14 exited successfully. The workflow runner passed 108 checks across 18 scenarios. Guide recipes passed 44 checks, parts and setup 32, library workflows 34 and finish 24. Inspection and agent paths also passed. Logs are under C:/kelvin-build/tmp-v02-seat-app1/scope-proof.n77woi. These checks missed the dense board regression.
- On 83fe8f843, I reran the guide after budgeting the placement gaps. All 44 checks passed, including repair after a move. The log is in scope-proof.yM7TaM. I used the working specification from call 73 of the last ESP32 task, with U2, H1 and H2 anchored from its manual layout. I added the four-layer stack, three pours and power fanout, then requested automatic routing with retry. Kelvin connected all 20 remaining links. After label cleanup and refill it reported zero DRC errors, zero ERC errors, zero opens and zero parity markers. Nine silk overlaps and eight silk-over-copper warnings remain. This was a scripted in-memory replay. It omitted save, fabrication and independent grading.
- The final snapshot 2f77c62f3 differs from 83fe8f843 only in the formatting of one TypeScript declaration. The explicit pads fallback saved a matching symbol and footprint in a fresh copy. The local files match the 13 source files in this snapshot byte for byte.

- Windows proof-catalog12.log records 43 focused plugin tests, 167 AX library tests and 10 CLI surface tests passed. No failures. One release ray tracing test was ignored. The agent-text check passed. No full workspace test run was attempted.

## Follow-up on library work, placement and measurements

The snapshot for this round was 054e7b6e1. The Windows evidence lives in proof-checked17.log and scope-proof.h52gPh under C:/kelvin-build/tmp-v02-seat-app1. The red runs were proof-red13.log and proof-simred15.log. I also reproduced the missing-pad failure on the previous pilot binary.

| Need | Change and observation |
|---|---|
| Check part numbers and pin assignments | `kelvin.lib.resolve` accepts up to 32 requests. An unqualified name with ambiguous, incomplete or non-exact search results returns candidates. A missing item does not discard successful matches in the same call. The ESP32-S3-MINI-1 check returned all 65 pins and the default footprint with matching copper numbers in 2,014 bytes. Returning both library cards took 6,265 bytes and the pin preview was truncated. The cards include additional metadata and geometry. |
| Avoid a broken net | A three-pin connector paired with a two-pad resistor previously placed both components and reported zero unresolved parts. The new preflight returned BUS, J1 and missing pad 3 and left the board empty. A correct header then worked. The guard applies to connected pins on new parts during board creation. An extra pad alone can be intentional. TMP117xxDRV's default footprint has an extra pad 7. Consult the drawing and datasheet before approving a package. Existing edited footprints still need parity and DRC. |
| Read only useful settings | `kelvin.setup(["title_block","text_variables"])` returned 40 bytes against 1,252 for all settings on a blank project. The populated regression case retained the title and the KEEP variable. |
| Verify exported layers | The compact fabrication report and shell list recognized layers with actual drawing items. The damaged PIC package returned exit 5 with six drawn layers and named the empty front silk. This is an inventory, not full artwork equivalence. |
| Get summary and samples together | Previously `--at` suppressed `--brief`. Using both on a 1 kΩ, 100 nF low-pass produced a half-power point of 1,591.49 Hz and 0.846733 V/V at 1 kHz in a single sweep. The command matched the separate results after removing the repeated sweep header. |

The known ESP32 layout still routed 20/20 with three specified positions. Final refill found zero opens, parity markers, DRC errors or ERC errors. The same 17 silk warnings remain. The verification run passed 61 plugin, 167 AX, 10 CLI surface, 6 simulation and 10 fabrication tests. One release ray-tracing test was ignored. The 785 exact lookups, 44 installed guide checks, agent-text check and strict TypeScript check passed. The 785 lookups are cases within one test. No new paid run. Reply sizes above are bytes, not model tokens.

## Pin filters, rotated parts and repair instructions

The final Windows snapshot was 8f368c868 on the shared v02 tree. Check C:/kelvin-build/tmp-v02-seat-app1/proof-wider-4.log and scope-proof.EhLlau. The ESP32 routing and six-layer review replays used 2087d2672. The final changes after those replays corrected command suggestions, tests and guide text. The first six regression cases failed on the previous code in proof-wider-red.log. A broader run exposed a wrong command suggestion and two tests that still read an obsolete routing report. The tests now check the failed net, the blocker and the retry constraints. Removing the failed rows broke both tests in wider-report-mut.log.

| Area | What the agent can do | Evidence from the Windows CLI and MCP |
|---|---|---|
| Library | Pass `{pins:["EN","65"]}` as the second argument to `kelvin.lib.resolve`. Pass `{pins:[]}` for a package check alone. | The ESP32-S3-MINI-1 result bodies were 1,992 bytes for all pins, 300 for two pins and 239 without pin rows. These sizes exclude the MCP header and timing fields. Filtering a three-pin connector to pin 1 still reported missing pad 3. |
| Board design | Add an absolute rotation to a new part in `board.anchors_mm`. The engine rotates it before placement reserves its space. | The 0603 test placed R1 at [105,110,90]. Both pads were at x 105 mm and their y coordinates were 109.175 and 110.825 mm. An unsupported 45 degree angle left the board empty. |
| Routing | Read `kelvin.board.opens()` for pad pairs and locations in mm. Use `{limit:0}` to get counts by net. | The two-resistor board named R1.1 and R2.2. The counts reply was 52 bytes. The known ESP32 example routed 20 of 20 remaining connections. After silkscreen tidy and refill there were zero unconnected items, parity findings, DRC errors or ERC errors. Nine silkscreen overlaps and eight silkscreen over copper warnings remain. |
| Setup | Use `kelvin.setup({board_layers:{enable:["F.Mask","B.SilkS"]}})`. Omitted layers stay enabled. | A batch with a bad layer left the title and layer settings unchanged. On a scratch board the save held until the test accepted the exact settings change. |
| Fabrication | Check disabled layers used by pads or drawings. The repair hint uses the API layer ID. | A three-Gerber folder failed for missing mask openings and a back silkscreen line. After the settings change, save, reopen and export, the folder passed with five Gerbers. This test did not check a ZIP or board preflight. |
| Simulation | Ask for up to eight `--cross` thresholds with samples and a summary in one sweep. | ngspice measured a falling 0.707107 V/V crossing at 1,591.49 Hz on a 1 kΩ, 100 nF low-pass and no crossing at 1.2 V/V. The descending divider sweep crossed 0.75 V at 1.5 V. Crossings use interpolation between samples and can miss events between them. |
| Review | Use `kelvin.inspect({refill:true,samples:0,per_rule:2})` for counts with two examples per rule kept for follow-up. | On the six-layer, 111-part design, the default returned 4,733 bytes. The counts request returned 1,985. Both showed four DRC errors. With only `per_rule:2`, the first reply grew to 4,939 bytes because it listed omissions. Retained details dropped from 82,673 to 19,227 bytes. |

The final Rust runs passed 266 plugin tests, 168 AX tests, 10 CLI surface tests, 6 simulation tests and 10 fabrication tests. These totals include the separate simulator stop and ray tracer runs. The 786 exact lookups are cases within a test. The agent-text, strict TypeScript, JavaScript syntax and whitespace checks passed. The final guide, parts and setup, and library replays passed 44, 32 and 34 checks respectively. All 108 checks in 18 workflow scenarios passed. The three skipped scenarios are listed below. I inspected parts/SOIC.png, parts/BGA.png, parts/QFN.png, parts/preview.png, parts/register.png, symbol.png and footprint.png in scope-proof.EhLlau. The pin labels agree with the package numbering, including the vacant B2 location and the QFN exposed pad. The three-pin header footprint shows a reference placeholder beneath the pad labels.

The measurements above are scripted replays. Reply bytes exclude model reasoning and prior context. They cannot establish an advantage over KiCad. The rotation and routing tests ran in memory. The fabrication test reopened saved files. The routing query reads existing fills, so use a separate refill check to verify final connectivity.

## Remaining proof

The next comparison should freeze the build and use new tasks, matched starting files, equal model settings and budgets, equivalent access to each tool's shipped guidance, and separate scratch directories. Score saved designs, connectivity, expected checks, actual simulation output and manufacturing artifacts before comparing calls, tool errors, tokens, cost and time. Report per-task failures and both-arm successes separately. Include more than one board density and package family.

The workflow runner skips publication races and disk exhaustion, internal check-pass counts and variant/selection edits. Interactive use, external integrations, the full KiCad compatibility suite and arbitrary user hardware remain outside this check. The replay uses known tasks. It cannot measure model choices on new designs.
