# Agent access checks, 16 December

The [previous audit](agent-reuse-1215.md) covers 48 sessions from six pilots across design, review, library work, board setup, routing, fabrication and simulation. Repeating a model turn made the agent pay for all the earlier context again. This follow-up tests ways to get enough evidence on the first call and recover from mistakes without repeating work. These are offline checks. They cannot establish how often a model will choose the new paths or how Kelvin scores against KiCad.

## What changed

* **Discovery.** A list of exact names returns their contracts in request order. The three names in the StickHub replay previously matched 328 entries. They now return three contracts in 862 bytes. Script help distinguishes a type from a function with a similar name. A failed track query now gives an executable read that found the 219 GND tracks in the fixture.
* **Results.** The first call can select a field or column and still keep the detailed result. Requesting all footprint references on StickHub returned 94 in 390 bytes. Reading the value of the first part from that same result returned TVS. A missing field leaves the result available for a corrected selection. This also keeps save failures and next actions visible. Results expire and do not certify later revisions.
* **Shell and MCP.** Search works without opening a project. Shell queries only allow design reads. The checks refuse edits and higher-permission operations. Pagination returned all 1,113 distinct board segments, and the last page had no cursor. The shell can target renders by side, layer, item or finding. MCP reuses the tool definitions within a session.
* **Libraries.** A named footprint search used to open unrelated libraries before filtering. It now restricts loading to the chosen nickname. Script search and raw search use the same engine ranker. The directory previously returned 40 entries and announced 116 more with no way to request them. An inaccessible project library looked empty. The new directory supports paging after filtering, a names-only mode and a read error per failed count.

## Reproduction

Use the [access runner](../audit/2026-12-14/README.md#access-through-the-shell-and-mcp) on a copy of the archived StickHub project. The runner checks all advertised tool schemas in the default, legacy and full configurations. It performs representative requests in each, checks all 72 script methods against help and search, and compares hashes of the input files before and after. The exact-name test covers 791 definitions. It looks up each definition without executing all possible commands.

On Windows snapshot a1b466004, the seven-workflow replay covered an eight-pin DIP, cross-document endpoints, setup units, review groups, a missing Gerber, a truncated AC sweep and a 64-connection plan. Two requested routes succeeded and a stale result was held for review. A separate review replay used StickHub, PIC and the multichannel mixer. Both compact and detailed fabrication checks identified the empty back silkscreen in the damaged video package. Compact output was 594 bytes against 6,405. No source or package file changed. The first attempt had pointed at a different video input without a fabrication folder. The correct input was in finish-four-1214, slot 03.

The library and setup runners read back persisted designs. The three-pin symbol and footprint previews agreed on pin positions. The gray reference under the header pads overlaps the pad labels at the preview scale. I also inspected the BGA, QFN, SOIC and two-column connector previews. The images are in the scratch folders `sweep16/parts` and `sweep16/parts-proof` on Windows. This checks the sampled previews only.

## Measured footprint lookup cost

The same Windows installation ran the pre-filter build ea679a17f and the follow-up c95a8b988 in alternating order. Each build opened a fresh session three times, then ran the same five MCP calls in order. All 15 pairs matched, including order and pagination. These are median milliseconds with the project already open. The Windows machine was also running tests. These timings do not predict model tokens or end-to-end design time.

| Request | Earlier | Follow-up |
| --- | ---: | ---: |
| Resistor_SMD, first three candidates | 2,751.56 | 160.70 |
| Same search, skip three | 531.43 | 119.97 |
| Missing library | 531.98 | 107.96 |
| Capacitor_SMD, 0603 | 532.69 | 179.72 |
| Resistor_SMD, R1 pin count | 546.10 | 103.62 |

The directory check enumerated 156 unique footprint libraries. The two search paths agreed on every four-item page. The 20 project IDs matched the actual footprint files. Taking the project library offline on a copy returned its unreadable path. Restoring it left the input hashes unchanged.

## Follow-up checks

Snapshot c95a8b988 passed the workspace check for all targets, the agent-text check and the eight source checks (comments, file size, test quality, swallowed errors, duplicate functions, unused public items, KiCad invocation and network checks). Compilation still produced warnings. Strict TypeScript checking passed for the script reference.

The replays passed 108 workflow assertions, 32 parts and setup checks, 34 library checks, 44 guide checks, 24 finishing checks and 31 earlier replay checks. These overlap in scope. The access, reuse, agent-path and inspection runners also exited successfully. All seven preview files matched the inspected images byte for byte. On c95a8b988 the damaged-video replies were 586 and 6,397 bytes with the shorter scratch paths.

The agent library passed 170 standard tests and one release check, plugins 265 and one, the CLI binary 95 and seven. CLI integration passed 10 fabrication, 10 MCP, two help and six real or missing simulator cases. The separate idle latency check is covered below. The harness passed 22 standard tests and three offline release checks. The latter rejected a single open connection, compared ngspice with the analytic result and checked the generated jobs against reference solutions. They left the user's KiCad settings unchanged. The desktop benchmark transport test needs the application beside the runner.

The first attached-agent run passed 47 cases and failed one at scratch cleanup. Windows reported sharing violation 32 while the test deleted the local history repository during a pending save. The test now joins the save worker before deleting its directory. Its checks that no file is written without up-to-date human approval are unchanged. No screen or production save path changed in this fix.

The failing test passed six consecutive repeats on 5a3d3e854, then all 50 attached-agent tests passed together. The IPC API passed 39 tests and the plugin bridge passed eight tests with a local test interpreter. The real Python environment install requires a network connection and was skipped. The engine passed 206 focused tests, the refill parity test and 34 additional release checks, including all three 40-edit sequences with restricted DRC rules. Two largest comparisons specify optimized builds and remain outside the debug run.

## Script startup

The idle MCP regression failed on the first run. Preparing each fresh script interpreter included compiling 65,488 bytes of build, setup and inspection code before a script used any of it. Snapshot 1220a9cf9 loads each of those three fixed embedded modules only when requested, once per interpreter. It still starts each script with a clean context and the same time and memory limits. The loader takes no source, filename or path from the script. A call that uses all three helpers still pays to load all three.

The same warm-call integration test dropped ten warmups, then timed 500 calls per operation in alternation. At p95 the no-op went from 7.715 to 3.744 ms and finding U1 went from 8.158 to 4.238 ms. The original limits were 5.220 and 10.000 ms. Windows load can affect these results. The measurements are in sweep16/latency16.json and sweep16/latency12.json respectively.

Two further runs passed with p95 values of 3.437 and 3.198 ms for the no-op and 4.158 and 3.647 ms for U1. Reports are in sweep16/latency12-2.json and sweep16/latency12-3.json. The first measurement on the old build had no concurrent Kelvin tests. Other processes on the shared PC were outside our control.

On 1220a9cf9 I reran all the access and workflow scripts above. They passed again with the same three skips. The new binary passed 171 agent, 266 plugin, 102 CLI binary, 29 CLI integration, 50 attached-agent and 22 standard harness tests. This counts the latency case once. The final checks also passed for the workspace, source scans and agent text. The 241 engine, 47 IPC and plugin-bridge tests and three external grader checks above were on the earlier build. The later changes touched one app test and five files in the JavaScript runtime.

The test inputs are internal snapshots of the v02 worktree. Run records are under C:/kelvin-build/tmp-v02-seat-app1 on Windows. Use proof-lat12.log, proof-app13.log, proof-repeat14.log and sweep16/lazy for the final build. I retained the checked CLI in sweep16/kelvin-1220a9cf9.exe and ran cargo clean on that seat only. There was no local target directory on the Mac.

## Limits

The workflow runner skips disk exhaustion and concurrent publication, internal check counts invisible to MCP, and variant or selection behavior absent from the fixture. A passing script cannot prove all device pinouts, every loose Gerber geometry, every routing task or every possible agent request. No new model calls, full corpus run, desktop session or public release took place.
