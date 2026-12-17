# Four paired Sonnet 5.5 tasks, 16 December 2026

Both tools passed all four tasks. Kelvin finished sooner on every task but also used more tokens and more calls on every task. The reported costs differed by just $0.0115 in Kelvin's favor. The eight sessions cost $3.6149 in total.

| Task | Tool | Grade | Tokens | Calls | Responses | Tool errors | USD | Seconds |
|---|---|---|---:|---:|---:|---:|---:|---:|
| Six-layer setup | Kelvin | Pass | 206,797 | 11 | 8 | 1 | 0.1955 | 34.2 |
| Six-layer setup | KiCad | Pass | 128,908 | 6 | 5 | 0 | 0.1845 | 78.2 |
| DIP‑10 part | Kelvin | Pass | 115,198 | 10 | 6 | 0 | 0.0978 | 25.7 |
| DIP‑10 part | KiCad | Pass | 101,135 | 5 | 5 | 1 | 0.1231 | 38.3 |
| Field logger | Kelvin | Pass | 4,184,725 | 65 | 51 | 8 | 1.2358 | 728.1 |
| Field logger | KiCad | Pass | 1,739,215 | 26 | 24 | 1 | 1.0612 | 1471.2 |
| Sonde Xilinx | Kelvin | Pass | 511,147 | 23 | 15 | 2 | 0.2726 | 135.2 |
| Sonde Xilinx | KiCad | Pass | 503,314 | 14 | 12 | 2 | 0.4444 | 259.1 |

| Total | Kelvin | KiCad |
|---|---:|---:|
| Input | 7,420 | 7,312 |
| Cache writes | 219,106 | 196,665 |
| Cache reads | 4,746,134 | 2,187,839 |
| Output | 45,207 | 80,756 |
| All tokens | 5,017,867 | 2,472,572 |
| Tool calls | 109 | 51 |
| Model responses | 80 | 46 |
| Tool errors | 11 | 4 |
| Reported USD | 1.8017 | 1.8132 |
| Agent seconds | 923.2 | 1,846.8 |

Board design accounted for 2,445,510 of Kelvin's 2,545,295 excess tokens (96%). The difference came from reading prior context on additional turns. Excluding cache reads, Kelvin used 271,733 tokens and KiCad used 284,733. The provider reported costs directly for all eight runs. Raw token totals give cached and uncached tokens equal weight.

## Where Kelvin spent the calls

For setup, Sonnet tried to read settings without naming a page, then used search and the setup helper. It previewed the change, applied it and approved the returned rule changes separately. Its extra `open` returned the current session without rereading the files. For the DIP‑10 part it used two searches, a single creation call and three renders. Both tools passed all 12 setup checks and all four library checks, including loading the symbol and footprint.

Kelvin's field logger passed 27 structural checks, with zero DRC errors, ERC errors and unconnected items. The grader allowed three warnings, two for silkscreen edge clearance and one for silkscreen over copper. The 65 calls included 49 `do` calls, eight renders and four searches. Eight tool calls failed. Examples include an invalid rule name, a failed copper repair, an oversized candidate list and a rejected text lookup. Sonnet used Undo three times during label placement.

| Field logger work in Kelvin | Calls in transcript | Model responses | Cache reads |
|---|---:|---:|---:|
| Read guidance, look up parts and build | 1–6 | 5 | 91,959 |
| Place and route | 7–24 | 16 | 834,088 |
| Inspect power symbols, change the schematic and reconnect | 25–39 | 12 | 973,490 |
| Set up copper zones | 40–44 | 5 | 500,351 |
| Adjust labels and inspect the board | 45–57 | 7 | 809,562 |
| Prepare and verify delivery | 58–65 | 5 | 672,239 |
| Final response | None | 1 | 138,806 |

These are consecutive groups of responses, grouped by the work Sonnet was doing. All 51 response IDs matched the recorded cache reads in order. A response can issue several calls. Cache reads measure context reused across the conversation, so the numbers include earlier work. The seven responses spent adjusting labels alone reread almost as much context as the 16 spent placing and routing.

KiCad's field logger passed the same checks with zero warnings. Its 26 calls included 21 shell calls. A single shell call can run a long Python script. Kelvin needed more back-and-forth but generated 30,718 output tokens against KiCad's 51,558 on design.

## Routing quality

Both tools reconnected the Sonde Xilinx board with no DRC errors, no unconnected items, no moved footprints and no schematic changes. Both results had 25 schematic parity findings, one DRC library warning and two ERC warnings. Neither increased the parity count or library warnings over the seed.

| Routing | Track length | Vias |
|---|---:|---:|
| Original board | 637.8 mm | 3 |
| Kelvin | 533.3 mm | 3 |
| KiCad | 512.0 mm | 5 |

Kelvin's seventh call reported zero opens and 533.6 mm of track. Sonnet spent 16 more calls on inspection, cleanup, repair and verification. Cleanup introduced clearance issues that it fixed before the final save. KiCad used two more vias and 21.3 mm less track. A passing grade covers the listed checks. It does not certify manufacturing readiness.

## Run record

The Windows run used `claude-sonnet-5-5` and KiCad 10.0.8 from 18:58:30 to 19:49:44 UTC. Agent seconds exclude separate grading and archival time. The runner drew four distinct task families, excluding 102 previous job records and 40 sealed specifications by seed, expected answer and normalized prompt. Task families and stock boards can recur. This sample has one new instance per family. It cannot establish a trend or measure standalone simulation, fabrication review or general design review.

Each tool received the same starting files and task requirements, its own guide and shell access in a separate working directory under the same account. Kelvin had its MCP server. Both agents loaded their guide on every task. KiCad ran first for setup and library creation. Kelvin ran first for design and routing. No retries, timeouts or budget stops occurred. Each session had a $6 budget and 1,800 seconds.

All eight dry launches matched before and after the run. The [cost audit](../audit/2026-12-14/context_cost.py) reproduced the totals, skipped eight duplicate records and found no unreadable records. The user settings check passed. The Windows archive is `D:/kelvin/bench-runs/access-four-1216`. The binary came from the private working tree snapshot `431385297b5226e0c2641652abdba36761c9b97f`.

| SHA-256 | Value |
|---|---|
| Plan | `12faff08a5229db60935016ad5867b3169b53f3132330f2e10036a839d3864fb` |
| Runner | `e5f1c28f7efeb088eae5798875d2032bee4b4ecec1c88a6a1691bd487a39e73f` |
| Kelvin CLI | `e88fa9bc22e53a4129d290b5bf783dc277acd0ce2aa9c925a9fe4fc4dfb407d7` |
| xtask | `b9ecfe5b597b87eaebb7405f4d2d356e321a00298861c4f3f5112f297ae24b50` |
