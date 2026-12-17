# Final blind check across seven workflows

Kelvin passed **8 of 8** under strict grading. KiCad with its guide passed **8 of 8**. On the 8 shared strict successes with complete receipts, Kelvin used 1,020,715 tokens against 2,334,646 for KiCad (−56.3%). The median paired change was −25.4%.

Kelvin used 43.7% of KiCad’s total, above the 25% goal. Both sides completed every task, so the totals here include every paid attempt.

The [earlier round](../round4/README.md) had 28 tasks. Kelvin and KiCad passed 26 and 27 respectively. The 26 shared successes used 26.9% fewer tokens overall with Kelvin, with a 9.4% median reduction. The final check used a different build and a new sample. The two rounds cannot isolate how much each fix saved.

## What counted

The [protocol](protocol.md), [frozen files](frozen.json) and [draw](draw.json) identify the benchmark. Seven separate Sonnet 5.5 authors each wrote five new tasks. From those 35, system randomness selected two design cases and one per other workflow without replacement. We excluded 230 previous job records and 137 reserved cases using exact checks. We retired all 35 new briefs. Related tasks can still share patterns. The authors and solvers used the same model family.

Each side got its guide, the same host tools and the same task. Kelvin also exposed its four default MCP tools. Four tasks started with each toolchain. The solver was Claude Sonnet 5.5 with a $6 and 1,800-second limit per attempt. We used KiCad 10.0.7 and the original Round 4 grader. We checked all 16 launches before spending. All 16 jobs completed in the locked order, once apiece, with no interruption. All 23 frozen file hashes still matched afterwards. The [independent reconciliation](verified.json) found 16 final provider receipts out of 16 attempts. The [per-task results](isolated-r5.json) include tool errors.

## Usage and outcomes

| Measure across all eight pairs | Kelvin | KiCad |
| --- | ---: | ---: |
| Strict passes | 8 | 8 |
| Ordinary passes | 8 | 8 |
| Tokens including cache reads | 1,020,715 | 2,334,646 |
| Cache reads | 889,624 | 1,984,230 |
| Cache writes | 95,916 | 237,296 |
| Other input | 15,495 | 15,443 |
| Generated tokens | 19,680 | 97,677 |
| Model responses | 62 | 76 |
| Tool calls | 59 | 77 |
| Tool errors | 4 | 12 |
| Elapsed seconds | 199 | 803.1 |
| Cost in USD | 0.6682 | 2.1226 |

Both designs passed. The other six workflows contributed one pair each.

| Workflow | Kelvin pass | KiCad pass | Matched | Kelvin tokens | KiCad tokens | Change |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Design | 2/2 | 2/2 | 2 | 720,363 | 1,708,641 | −57.8% |
| Route | 1/1 | 1/1 | 1 | 45,572 | 214,841 | −78.8% |
| Review | 1/1 | 1/1 | 1 | 89,137 | 246,954 | −63.9% |
| Setup | 1/1 | 1/1 | 1 | 78,506 | 70,070 | +12.0% |
| Library | 1/1 | 1/1 | 1 | 36,073 | 48,855 | −26.2% |
| Simulation | 1/1 | 1/1 | 1 | 27,907 | 28,354 | −1.6% |
| Fabrication check | 1/1 | 1/1 | 1 | 23,157 | 16,931 | +36.8% |

Kelvin used fewer tokens on 6 tasks and more on 2. The exact two-sided sign test gives p = 0.289. Leaving out each workflow in turn gives Kelvin-to-KiCad ratios from 0.416× to 0.480×. 2 of 8 matched pairs reached the quarter-token goal. With at most two cases per workflow, this cannot establish a population-wide advantage.

### Where the difference came from

The two designs account for 988,278 of the 1,313,931 tokens saved (75.2%). Kelvin used 131,162 tokens against 926,352 on design 02 and 589,201 against 782,289 on design 04. The latter took Kelvin 23 responses and KiCad 21. The result varies even within the same workflow. On the six tasks outside design, Kelvin still used 52.0% fewer tokens overall.

Across all eight pairs, 1,094,606 tokens of the gap came from cache reads. Counting only the other input, cache writes and output leaves 131,091 tokens for Kelvin and 350,416 for KiCad. The provider reported $0.6682 and $2.1226 respectively. The elapsed seconds above sum the individual attempts for each toolchain.

On the four tasks below 100,000 tokens for both tools, the totals were close. Library creation saved 12,782 tokens and simulation saved 447. The fabrication check cost Kelvin 6,226 extra tokens, including 5,931 more cache reads. Both sides made two calls in three responses with no errors. Setup cost Kelvin 8,436 extra tokens. It took seven calls against four, with one tool error on each side. Those four tasks together cost Kelvin 1,433 extra tokens (0.9%). The counts alone cannot distinguish necessary steps from avoidable ones.

## Independent design checks

We ran [the original comparison](../round4/quality.py) on private copies of all four design submissions. Each board column reports DRC errors, open connections, schematic mismatches and warnings in that order. We compared submitted fabrication data to fresh KiCad exports from that same board on a 5 µm grid with 0.5 µm drill tolerance. The [geometric results](quality-r5.json) do not change the official scores. All 18 comparisons matched. Each submission included two copper layers and an outline. KiCad used one combined drill file and Kelvin split plated and unplated holes. We found no differing pixels or missing or extra holes. This comparison covers those files only.

| Task | Solver | Saved board | After refill | Fabrication geometry | Pairs checked |
| --- | --- | --- | --- | --- | ---: |
| 02 | KiCad | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 | match | 4 |
| 02 | Kelvin | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 | match | 5 |
| 04 | KiCad | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 | match | 4 |
| 04 | Kelvin | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 | match | 5 |

The authors checked reference work and deliberately broken examples. Some reference plots came from author-written exporters. The route inputs had pre-existing power-pin ERC errors. The routing grader evaluates regressions from that baseline. The simulation grade checks the submitted value and allowed inputs, so another circuit with the same answer could pass. Passing a design grade cannot establish electrical function or manufacturability. We did not measure whether the model was more familiar with one toolchain.

## What changed on the final build

The installed guide now gives the MCP tool name and an executable first call for each common workflow. The library helper collects conflicting and unknown pin arguments before writing. Simulation commands can return measurements, interpolation bounds and explicit failures as JSON. The fabrication checker compares the layer identification inside Gerbers with unambiguous filename evidence. The review helper can show placements and pad nets together. Board queries expose drill geometry and identify open outline endpoints. Zone and pad settings accept `solid` alongside `full`.

The [offline check](examples.py) exercised [the installed examples](examples.json) through the frozen executable with stock libraries and ngspice. It resolved all 11 topic links, created a linked symbol and footprint, compared three pins and pads and rejected a duplicate without changing either file or library table. The earlier build reported a bad pin field without identifying the pins. The final build identified all three in the same reply. Both accepted the valid part.

One call built, saved and delivered the guide’s circuit. One review call returned five positions including the two mounting holes and all three nets with pad assignments. It also flagged a possible tombstoning risk on the LED. CLI and MCP both verified the export. When we swapped front and back solder-mask files in a loose package, the previous executable still passed it. The final executable failed it and identified both files. Both accepted the unchanged and restored packages. Removing a drill file made the CLI identify the missing file and fail. A settings change saved with exact approval. A 1 kΩ divider returned 1.25 V at 2.5 V input, located the 1 V crossing at 2 V and refused to extrapolate to 7 V. The previous executable rejected `--json` for that sweep. In a separate test the new `solid` spelling saved the same `connect_pads yes` as `full`. Both executables refused `solidish`.

### Discovery on 751 newly phrased requests

We ran the [same requests](sealed.tsv) against both frozen builds with [this evaluator](discovery.py). There was one request for each of 677 operations and 74 script calls. The authors saw short purpose statements and opaque IDs. The target had to match exactly, so another valid suggestion could count as a miss. [Raw ranks and paired counts](discovery.json) include every request.

| Expected tool rank | Previous | Final | Newly found | Lost |
| --- | ---: | ---: | ---: | ---: |
| First | 325 | 408 | 101 | 18 |
| Top three | 536 | 583 | 59 | 12 |
| Top five | 585 | 614 | 38 | 9 |

A command led 17 of 168 read requests, down from 28. Neither lookup executed the suggested command. First-place Git matches fell from 17 to 13 of 32. Script matches in the top five fell from 62 to 61 of 74. We left those misses in the sample and made no changes to either build after scoring it.

The [separate latency measurement](search-latency.json) used 677 development requests, four passes per executable and one warm-up per process. Median search latency including Python and MCP fell from 4.67 to 0.84 ms. The 95th percentile fell from 6.65 to 1.26 ms. The [script](../round4/search_latency.py) alternates the two frozen builds and excludes process startup. The Mac was in use, with 88% idle CPU just before the run and 57% just after it. This diagnostic does not qualify as a quiet-machine speed run. A quicker lookup does not establish fewer model turns.

### Build and operational checks

The Windows test run at `d0c41a7dd` covered the [same crates tree](frozen.json) across 39 suites. It passed 4,138 tests with 0 failures and 148 ignored. The locked Mac workspace check across all targets passed with warnings. The agent text, test, duplicate, dropped-error, unused public item, theme, network, KiCad invocation, comment and file-size checks passed. The tool listing used 3,780 bytes and the instructions used 892 bytes. These checks do not establish full GUI, live IPC, hardware or corpus parity.

The [website commit](https://github.com/hridaya423/kelvin/commit/aa9eeaf2419757874eade910c8f1cf5e8633ae93) contains the [17 December Windows measurements](../../../speed/scoreboard.md). Those numbers compare the earlier Windows snapshot to KiCad 10.0.8. The 106 comparable whole-process jobs had a 9.33× median speedup. There were also 15 phase timings and 17 estimates. One timeout and one error in KiCad have no ratio. The CPU samples before the run averaged 4.45%. [Run order and model coverage](../../../speed/README.md#how-to-interpret-this-run) matter here. KiCad ran first in each pair, and the machine had a partial installation of the 3D models. These figures cannot measure an improvement attributable to the final agent changes.

The earlier Windows pilot was excluded after a KiCad-side agent issued `taskkill /F /IM python.exe`. That stopped the controller and may have stopped unrelated Python jobs. The scored trials ran in isolated Mac sandboxes. During authoring, one setup author queried the KiCad version directly outside the wrapper. The Mac’s `kicad_common.json` was rewritten at 15:18. No project was opened by that command. We could not establish whether any preference value changed and left the file as found. Both that file and the Mac’s `kicad.json` matched their pre-trial hashes after the final paid run and the geometry checks.
