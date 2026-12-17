# Agent efficiency and performance rerun

Target at equal or better correctness is Kelvin at 25% of KiCad's total tokens, counting cache reads. Keep cost, time, errors, turns, output, other input and cache reads separate. Check all seven families. A small pilot can falsify the goal. It cannot establish superiority on arbitrary boards.

The starting [paired run](../../../progress/access-pilot-1216.md) used 5,017,867 tokens for Kelvin against 2,472,572 for KiCad. It took 80 responses against 46. The first [Neon](../neon-journeys/README.md) and [Opus](../opus-journeys/README.md) investigations found repeat work during discovery, placement, cleanup, review and delivery. The [earlier checks](../journeys.md) cover the path through the first repairs.

## Proof sequence

1. Exercise real projects in isolated settings. Check both the outcome and what gets written on refusal. Record live CLI and MCP results separately from stubs and source inspection.
2. Have Opus and Neon examine the integrated binary again independently. Fix the remaining high-cost loops, including omissions in the earlier inventory.
3. Freeze eight new paired cases with the existing task generator. Exclude earlier jobs and sealed cases. Use the same model, budget, guide notice, grader and timeout on each side. Preserve failures and all transcripts. Keep prior examples as development tests.
4. Use a quiet Windows PC and a fresh perf build for the full timing run. Measure working sets separately. Update only claims the measurements support.

No benchmark or product deployment follows from starting a build. The Windows and Mac builds may use Cargo under the user's approval.

## First frozen comparison (exploratory)

The agent processes initially inherited an empty global library configuration. The grader had stock tables. A separate reproduction found that the empty configuration added 41 DRC and 44 ERC findings to the KiCad PIC demo. Treat these comparisons as diagnostic evidence. We stopped a later run of plan `561178196f32` before all pairs finished when we found the mismatch. No partial result contributes to the final comparison. Both sets of tasks stay excluded.

Windows perf snapshot `d6ae7c753e632b377fb9d3c7ef95b98ab1f67bca`, Sonnet 5.5. [All eight pairs](eight.json) passed strict grading in both arms. The plan was frozen before either arm ran. Each run had the same $6 limit. Each arm had its own guide. Neither had the answer key in its working folder. Folders under one Windows account do not provide process isolation.

Kelvin used 10,560,097 total tokens, including 10,010,133 cache reads, across 162 model responses and 212 tool calls. KiCad used 2,838,691 tokens, including 2,396,766 cache reads, across 70 responses and 68 calls. Kelvin cost $3.9147 and took 1,101.0 seconds summed across tasks. KiCad cost $2.6357 and took 1,547.1 seconds. The two design tasks took 9,135,825 Kelvin tokens. Review, route and fabrication inspection used fewer tokens with Kelvin. Neither the aggregate nor any individual pair reached the quarter target.

In the two design transcripts the model spent 114 responses on resolving parts, adjusting anchors, routing, editing copper, repairing silkscreen and moving generated schematic items. One session lost the exact review offer on a complex rule change. The other tried to read wires before the API supported that. Both followed a placement-only code example that required a separate routing script. The third pass targets those paths. The eight tasks are now development evidence and cannot count as fresh cases again.

## Third pass on the Mac

The [complete board](complete_board.py) example created a routed three-part board, then approved just the two board-only mounting holes and delivered 15 files in the second call. A fresh process checked connectivity, DRC, ERC, parity and a full refill. The two replies used 4,720 bytes in this scripted run. This measures the calls the interface allows. A model can take more.

The loose-file fabrication check missed a missing outline segment when the Gerber still had the same extents and end marker. A modified StickHub export passed before the fix. Now it exits 5 with the file and both endpoints, and the original exits 0. Checking nine additional demo exports revealed three false alarms. CM5 Minima needs the 0.01 mm tolerance the board reader already uses to join outlines. Complex Hierarchy reorders teardrops by regenerated identifiers. Royalblue54L Feather regenerates identifiers for hidden footprint text. The comparison now handles both forms of reload without changing normal board serialization. All three passed after rebuilding. The outline test and the reload test each failed with their fix disabled and passed with it restored. The reload test also refuses changed text, changed source identity and changed copper. A loose export still reports unchecked preflight.

Moving a footprint by zero on Complex Hierarchy replaced a teardrop and created a revision. The engine now resolves and validates the board item but skips the translation. A real move and its inverse can still leave stale copper. The MCP regression checks the empty diff, refusal to save before refill, successful refill and save, a new error, and restoration of the original board. The test failed before the change and passed afterwards.

The review snapshot now indexes the affected nets and footprints by rule. A 205-segment fixture checks the 199-marker ceiling, the stored net, layer, widths, aggregate length and live refill source. Disabling the index failed the test. The restored review and fabrication group passed 57 tests.


## Recovery, verification and routing

The [retry probe](complete_board.py) calls a failing build, discards its result in the script and requests a save and delivery. The engine now records the refusal independently of the script return value. No delivery appeared. The correction took 71 bytes of JavaScript for a 446-byte specification. A dry run of the correction left the live draft alone. A real retry, exact rule approval and independent reopen verified the result.

The [matched routing runs](matched.json) used the same stripped `interf_u` board and a 240-second search budget. The [driver](route_compare.py) ran the old, new, new and old versions in that order. The old runs stopped at 126 and 124 of 162 requested connections in 243.66 and 242.73 seconds including checks. The new runs reached 142 in 113.84 and 113.65 seconds. They left 24 open connections, 22 parity findings and 22 warnings. This is an incomplete route. The change avoids 20 repeated searches that made no progress.

A real Python plugin using the local kipy environment wrote a scratch board in preview. Writing the project export was refused until the non-preview run. The shipped adapter is a convenience for trusted plugins. Python code can still use ordinary file I/O.

## Test results on 17 December

The Mac workspace check passed for all targets. All nine source checks passed, as did the agent text check with 3,791 bytes for the default tool list and 885 for instructions.

- Engine tests passed 2,998 of 2,998 with 128 initially ignored. We ran 69 of those 128 separately in the performance build. All 69 passed. The remaining 59 are outside this run.
- API, AX, CLI and plugins passed 826 of 826 with 16 initially ignored. All 14 extra CLI and plugin cases passed, including six with the ngspice library. The Python install test that needs network access and the ray-tracer release test were outside this group.
- Attached-session tests passed 56 with two ignored. The benchmark harness passed 56 with four ignored.

The first full engine run had seven failures. A net rename produced a second footprint change because the last comparison printed the old net name. It now compares the old and new footprint using the same net names. Correcting the other tests involved injecting real DRC and ERC findings, separating platform settings from process protection, checking both rejected coordinates in an oversized table, recognizing the new DIP package and reviewing the library folder and draft writes. The first extended run had two more failures. A clean board gave the cancellation tests nothing to cancel. They now use a 0.5 mm silk label under a 0.8 mm minimum and an unconnected schematic label.

## Quiet performance run

On 17 December 2026 the Windows PC ran the [full suite](../../../speed/scoreboard.md) on private snapshot `8a74c5861`. Both tools read the same stock library tables. The CPU averaged 2.85% and peaked at 9.63% over 30 seconds before launch. The startup scan found no compiler or other Kelvin process. We kept builds and paid jobs off the PC until sampling ended. The timing suite took 74.3 minutes. The [evidence](timing-clean-1217.json) includes the 30 samples, binary hashes, three paired working set samples and tool counts.

Of 140 rows, 138 had comparable times with matching shared work counts. Kelvin was faster on those rows. The median speedup across 106 whole processes was 9.6×. The remaining comparisons cover measured or estimated phases. The largest ERC ratio is based on subtracting KiCad's schematic load time from the whole ERC process. It cannot be used for end-to-end ERC. KiCad timed out on Jetson IPC-2581 and exited 2 on Video STEP. Neither has a ratio. The KiCad installation lacks some 3D model directories.

The website [measurement record](../../../../site/measured.json) names its sources. The [frame trace](frame_cpu.json) came from a separate Mac mini M4 snapshot. The CPU median of 0.515 ms hides long frames at the 95th percentile of 144.1 ms. This measures CPU work only. The site was generated locally and inspected on the Mac mini. It has not been deployed.

## Isolated comparison on 17 December

A Windows pilot stopped in the first KiCad run. The agent ran a process-name kill against Python and the controller died. We cannot tell whether it killed unrelated Python jobs. The remaining identified trial processes were stopped by PID. The private KiCad settings check passed. The pilot contributes no score. All its cases stayed excluded.

We moved both arms to macOS, KiCad 10.0.7 and the same five isolated MCP tools for shell, files and guides. Both had separate working directories and private copies of the same KiCad library tables. The trial profile restricts process signals and file access. Both model calibrations saw exactly the expected servers. Both tools read 63 footprints on the same test board, with zero DRC violations. KiCad Python, ERC, Kelvin rendering and simulation also worked. See [the launcher controls](../../../ax/bench-agent.md#isolated-paired-runs-on-macos). We excluded 128 earlier job records, 68 reserved cases and the calibration job. These are randomized tasks from existing families. Familiar circuit types and board fixtures can recur.

The [original score](isolated-eight.json) is frozen. In eight pairs the two tools each passed seven strict grades. Sonnet 5.5 used 2,890,625 tokens with Kelvin and 4,066,301 with KiCad. The costs were $1.5052 and $3.0555. Elapsed times summed to 499.3 and 1,510.5 seconds. Kelvin needed 122 model responses and 124 calls with 24 errors, against 91 responses and 93 calls with five errors. Kelvin used fewer tokens in four pairs and more in four. The median pair used 1.37 times the KiCad tokens. Only routing met the quarter target. Setup took 4.46 times as many tokens. The overall saving of 29% depends on the mix of tasks. These data cannot establish a win in each family or a trend across hosts.

Both failed grades rejected the requested module, then rejected five required connections that depend on finding it. The generator used the human-readable display name as a wildcard. Both designs used the exact stock symbol `MCU_Module:Arduino_Nano_v3.x`. The matcher now also recognizes the exact source ID in the generator's existing stock catalogue. A test failed before the change and passed afterward, with two similar but different sources excluded. [Regrading private copies](isolated-regrade.json) gave eight strict passes per arm. Only those two grades changed. No prompt, agent file, original score, usage or cost changed.

## Changes after the first isolated comparison

The setup agent used 17 responses and hit eight tool errors. It needed examples, an unambiguous way to open a project and a way to replace the class list without losing assignments. Search now accepts linked filenames and topics such as `guide:settings`. Opening a bare project name can resolve the matching project file. Two different files that share a stem no longer select the same draft by accident.

On a copy of the earlier setup project, three scripted calls retrieved the example, submitted the settings and approved the exact rule diff. The grader passed the saved result with no DRC, ERC, unconnected or parity findings. With `patterns:"keep"`, GND and VCC stayed assigned to the renamed Power class. The engine test first showed that a case change dropped a 0.275 mm differential via gap. It now checks that the gap and an unknown vendor field both survive. A second replay created a linked symbol and DIP footprint in a single checked save even without the footprint directory. These replays demonstrate what the API can do. They do not measure model responses.

After those changes, the workspace check passed for all targets, 54 engine setup tests passed and the AX, CLI and plugin suites passed 764 with 15 ignored. The nine local source checks passed. The default tool list and instructions measured 3,790 and 881 bytes respectively. The Windows timing snapshot predates these changes.

## Second isolated comparison on 17 December

[All eight fresh pairs](isolated-confirm.json) used the same isolated macOS launcher, Sonnet 5.5 and KiCad 10.0.7. Plan `71608a1d754f` excluded 128 job records and 76 reserved cases, including the first isolated sample. Two tasks were new designs. Every other family appeared once. All 16 dry launches matched on a second check. The grader contained the module lookup correction before the plan was frozen. The measurements below come from the first grading pass. No run was repeated or excluded.

| Measure | Kelvin | KiCad |
| --- | ---: | ---: |
| Strict passes | 8 | 8 |
| Total tokens | 2,548,352 | 6,623,400 |
| Cache reads | 2,300,422 | 6,096,817 |
| Input, cache writes and output | 247,930 | 526,583 |
| Output alone | 50,520 | 167,259 |
| Responses | 90 | 131 |
| Tool calls | 94 | 126 |
| Tool errors | 7 | 13 |
| Billed cost | $1.4612 | $3.6599 |
| Sum of elapsed times | 487.8 s | 1,578.4 s |

Kelvin used 61.5% fewer tokens in total and 32.2% fewer on the median pair. It used fewer tokens in six pairs. One design and the route met the quarter-token target. Fabrication inspection used 2.14 times and simulation 1.45 times KiCad's tokens. Both agents solved the simulation in one tool call and two responses. In each pair the first response had between 2,130 and 2,133 more input tokens with Kelvin. The four Kelvin tools and their instructions were available in addition to the same five trial tools. A single-call job cannot recover much of that overhead. These samples use different tasks. The change from the earlier sample does not measure the effect of an individual fix.

The design with more components and the review accounted for 84.7% of Kelvin's tokens. The design passed with two silkscreen edge warnings. The KiCad design had none. The review had many existing violations in both copies. The fabrication agent inspected Gerbers with shell commands. A later offline call to Kelvin’s package check found the missing outline segment and both endpoints. That replay does not change the model's score.

## Independently authored comparison on 17 December

Kelvin passed 15 of 16 strict checks and KiCad passed 13. On the 12 pairs both passed, Kelvin used 1,162,793 tokens and KiCad used 2,061,756. Kelvin used 43.6% fewer in total and 19.4% fewer on the median pair. Seven wins in 12 pairs give little evidence of a consistent win (two-sided sign test, p = 0.774). Both route tasks met the quarter-token target. The other ten matched pairs missed it.

The [protocol](../round3/independent-protocol.md) predates the paid trials. Four independent authors made 18 challenges. We sampled library and simulation tasks, included every other task and balanced which tool went first. The mix deliberately gives design four places. Each arm had its own guide and workspace. A task author disclosed some defect categories after the binaries were built. No subsequent change went into this run. The same Sonnet 5.5 model had 30 minutes and a $6 limit on each side. KiCad was 10.0.7 on macOS. This tests the whole workflow on a small challenge set. It cannot establish a gain for every hardware task or isolate the impact of particular changes.

| Work | Kelvin strict | KiCad strict | Fewer tokens for Kelvin on strict pairs | Kelvin share of KiCad tokens on strict pairs |
| --- | ---: | ---: | ---: | ---: |
| Design | 4/4 | 1/4 | 1/1 | 63.4% |
| Fabrication checks | 2/2 | 2/2 | 0/2 | 132.3% |
| Library | 1/2 | 2/2 | 0/1 | 160.2% |
| Review | 2/2 | 2/2 | 2/2 | 53.0% |
| Routing | 2/2 | 2/2 | 2/2 | 17.2% |
| Setup | 2/2 | 2/2 | 1/2 | 78.0% |
| Simulation | 2/2 | 2/2 | 1/2 | 105.7% |

The [original scores](isolated-r3.json) include every trial. KiCad timed out on designs 02 and 16 without final usage receipts. The sums across all trials, 7,805,215 and 8,999,230, include their partial counts. The [independent audit](../round3/independent-audit.json) reconciles all 30 complete receipts, including cache reads and auxiliary models. Across all trials Kelvin needed 201 responses and 208 calls against 180 and 178. On the 12 matched pairs it needed 81 responses and 82 calls against 91 and 87, with 11 tool errors against 6. The matched subset excludes two of Kelvin's most expensive successes. It cannot describe the cost of the full workload.

Two successful designs took 82.6% of Kelvin's tokens. The transcripts show repeated manual placement and routing attempts. The agents wrote both libraries by hand, using Kelvin to check one. Both fabrication agents inspected files through the shell. The authors' cases are now development material. Subsequent reruns on them do not count as new independent evidence.
