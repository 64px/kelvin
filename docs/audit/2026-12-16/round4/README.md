# A blind comparison across seven workflows

On 17 December 2026 Kelvin passed **26 of 28** assignments and KiCad passed **27 of 28**. On the 26 assignments where both passed, Kelvin used **26.9% fewer tokens in total**. The median reduction was 9.4%. Kelvin used fewer tokens on 14 and more on 12. Only one pair reached the goal of a quarter of KiCad's usage.

The paired sign test gives a two-sided p of 0.845. This sample gives little evidence that Kelvin will win more often on a new assignment. Approximate savings on these particular runs come mainly from long routing and design sessions. Kelvin made more tool calls, saw more errors and took more model turns overall. Fabrication checks, library creation and simulation cost more tokens as groups.

## All assignments

Each tool tried the same 28 tasks once. All 56 receipts were complete. Failures count in every row here.

| Measure | Kelvin | KiCad with skill |
| --- | ---: | ---: |
| Passed, ordinary and strict | 26 | 27 |
| Total tokens including cache | 3,982,117 | 5,652,993 |
| Output tokens | 83,077 | 289,229 |
| Responses | 225 | 201 |
| Tool calls | 230 | 199 |
| Tool errors | 28 | 19 |
| Elapsed seconds | 832.2 | 2,304.9 |
| Reported USD | 2.6947 | 6.2657 |

## Pairs where both passed the strict grade

The [protocol](protocol.md) fixed this comparison before the draw. Totals include input, cache writes, cache reads and output. The last column counts tasks where Kelvin used fewer tokens.

| Workflow | Pairs | Kelvin tokens | KiCad tokens | Kelvin share of KiCad | Lower on |
| --- | ---: | ---: | ---: | ---: | ---: |
| Design | 2 | 1,579,185 | 2,307,357 | 68.4% | 2 |
| Routing | 4 | 144,459 | 502,170 | 28.8% | 4 |
| Review | 4 | 848,517 | 1,088,189 | 78.0% | 3 |
| Setup | 4 | 231,063 | 306,886 | 75.3% | 3 |
| Library | 4 | 251,801 | 176,796 | 142.4% | 1 |
| Simulation | 4 | 95,066 | 79,825 | 119.1% | 1 |
| Fabrication check | 4 | 214,128 | 142,045 | 150.7% | 0 |
| Total | 26 | 3,364,219 | 4,603,268 | 73.1% | 14 |

Removing any one workflow leaves Kelvin at 70.3% to 78.5% of KiCad's total. The sample is too small to estimate the size of a typical gain in any one workflow.

| Matched measure | Kelvin | KiCad with skill |
| --- | ---: | ---: |
| New input | 49,815 | 49,511 |
| Cache writes | 339,107 | 635,504 |
| Cache reads | 2,902,367 | 3,683,423 |
| Output | 72,930 | 234,830 |
| Responses | 189 | 167 |
| Calls | 189 | 157 |
| Errors | 23 | 15 |
| Elapsed seconds, including the model and network | 720.6 | 1,876.2 |
| Reported USD | 2.3710 | 5.2498 |

## Did Kelvin itself improve?

The earlier build came from the 13 December source, including its own tools and guide. It ran on a balanced subset of the same draw. The two versions each passed 13 of 14. Across all 14, the new version used 2,650,110 tokens against 2,683,513 and took 523.8 seconds against 489.9. That is a small overall change in tokens and a slower aggregate time.

On the 12 shared successes, the new build used 886,145 tokens against 1,216,449, made 67 calls against 93, took 70 responses against 84 and saw 9 tool errors against 19. Seven token wins and five losses give a paired sign p of 0.774. The median ratio was 78.7%. **Neither design pair qualifies.** These 12 results miss the most expensive work and cannot establish how the changes affect complete designs.

## What was blinded

Seven separate Sonnet 5.5 sessions authored five cases each. The solver also used Sonnet 5.5. We froze the build and scoring rules, drew four cases per group at random without replacement, balanced which tool went first within each group and shuffled the schedule. Separate sessions worked on isolated copies. Both sides got the same task, tool limits and budget. Each side also got its own guide and product interface. KiCad on the Mac was 10.0.7. The trial measures that combined experience.

The cases were new to the evaluated build. We excluded exact matches to earlier work. Shared stock parts, similar circuits, the authors' model family, the grading rules and the mix of seven workflows can all affect the result. Random selection from this pool does not represent a random sample of engineering work. We retired all 35 cases after the run.

The first launcher stopped after three completed attempts because it looked for the older build's plan in the wrong directory. We copied the identical locked plan there. The [continuation](continue_draw.py) verified the three completed attempts before running the remaining 67 once. The [receipt check](verify.py) reconciled all 70 against the [draw](draw.json) and [frozen inputs](frozen.json). The launcher path fix came after the run. See [verified results](verified.json) and [individual scores](isolated-r4.json). Prompts, design files, solver transcripts and answers stay private.

## Design quality and scoring limits

One Kelvin design omitted a circuit branch. A separate case failed on both sides because the grader rejected a component value with a device prefix. In a [separate check](value-prefix.json) on copies, accepting the prefix passed both, and changing the resistance failed both. With that interpretation, pass counts would be 27 and 28, and the 27 shared successes would use 3,526,384 and 5,244,806 tokens respectively. The published grades above remain the original grades.

The [geometry check](quality.py) reran KiCad before and after refill on private copies. All eight main design outputs had zero DRC errors, opens and parity mismatches. The earlier build produced one board and missed one. Across the nine submitted packages, all 45 comparisons with fresh KiCad exports matched. One submission also contained five byte-identical duplicates, counted once each. [Altered controls](geometry-controls.json) rejected a missing drill hit, a copper change and an outline change. The [detailed results](quality-r4.json) retain warnings. Copper and outline comparisons use 5 µm pixels, and drill positions use a 0.5 µm tolerance. These checks cannot prove circuit function, assembly readiness or manufacturing yield. Fabrication inspection tasks concern the supplied files only, and some underlying designs have their own rule violations.

## Separate Windows runtime measurement

The [Windows recording](timing-r4-1217.json) and [full scoreboard](speed-r4.json) cover the same crates on a Core i9-13900K against KiCad 10.0.8. The idle check before the run averaged 4.45% CPU and peaked at 9.41%. All 106 paired whole-process medians favored Kelvin, with a median ratio of 9.33×. KiCad timed out on one IPC-2581 export and failed one STEP export. Neither contributes a speedup. Windows lacked some KiCad model data. Internal phases and derived estimates are separate. This three-run schedule did not balance the order of the programs. A later measurement should balance it. These times measure the tools independently of any model.
