# Four fresh tasks after the agent workflow fixes

The user approved four new matched tasks on Sonnet 5.5. The runner started at 16:09:51 UTC on 14 December. Each trial has a 30 minute limit and a $6 client budget. Only this eight-trial run is authorized. Do not restart either pilot.

The [runner](../../tools/ax/paired.py) now accepts `prepare --pairs 4`. It drew four distinct families at random. Kelvin goes first on library creation and setup. KiCad goes first on routing and simulation. The generator excluded earlier seeds and graded specifications from 54 job records and 16 sealed cases, including cases never run. These sets overlap. This checks for new instances within familiar task families. Eight dry launches passed twice with unchanged starting files, prompts and guides.

The approved run uses Windows CLI `ff30ae9fb9d531f7368059717d6e9d92f85f66475f329037151101b759776be4` and plan `9d33c8cfa591864922f30f6cd0b6dbe4f026f4756f241e1cfbaddd6b3cce6487`. The frozen files are in `D:/kelvin/bench-runs/efficiency-four-1214`. Read completed results with `~/kelvin-build/release-exec/efficiency-four-1214/pilot report`. The two tools share a Windows account and have separate working folders. The locked plan and the separate folders do not isolate the account.

## Results

All eight sessions completed and passed. The model was Sonnet 5.5 on both sides. The runner's totals include small Haiku 5.5 usage the client reported on both sides ($0.000852 for Kelvin, $0.000850 for KiCad). Costs below sum per-session values rounded to four decimal places. No price estimates were needed.

| Task | Tool | Calls | Tool errors | Responses | Tokens including cache reads | Reported USD |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Library | Kelvin | 39 | 7 | 25 | 925,212 | $0.4191 |
| Library | KiCad | 4 | 0 | 4 | 74,886 | $0.1311 |
| Routing | Kelvin | 12 | 1 | 7 | 198,928 | $0.1865 |
| Routing | KiCad | 8 | 1 | 8 | 209,325 | $0.2267 |
| Simulation | Kelvin | 2 | 0 | 3 | 39,238 | $0.0212 |
| Simulation | KiCad | 4 | 1 | 4 | 62,958 | $0.0661 |
| Setup | Kelvin | 8 | 1 | 8 | 208,548 | $0.1637 |
| Setup | KiCad | 7 | 0 | 7 | 189,494 | $0.1797 |

| Measure | Kelvin | KiCad |
| --- | ---: | ---: |
| Input | 7,247 | 7,167 |
| Cache writes | 115,743 | 89,660 |
| Cache reads | 1,228,302 | 419,355 |
| Output | 20,634 | 20,481 |
| Total tokens | 1,371,926 | 536,663 |
| Tokens excluding cache reads | 143,624 | 117,308 |
| Responses | 43 | 23 |
| Tool calls | 61 | 23 |
| Tool errors | 9 | 2 |
| Total cost | $0.7905 | $0.6036 |
| Cost per pass | $0.1976 | $0.1509 |

The cost gap was $0.1869. Kelvin spent $0.2880 more on library creation and $0.1011 less across the three other tasks. Of 835,263 additional tokens, 808,947 came from cache reads. Tool calls differ in scope. One shell call can run a complete script.

- **Library.** Both eight-pin QFN parts passed without warnings. Kelvin made 15 searches, 13 edit or query calls, six renders, four shell calls and one skill call. Three errors involved finding or moving pads and four involved rendering the new library entries. KiCad used its guide and three shell calls.
- **Routing.** Both passed with zero vias and two DRC warnings. Trace length was 160.7 mm for Kelvin and 161.2 mm for KiCad. Kelvin's agent made manual edits after autorouting. KiCad's client submitted its answer after 253 seconds. A stalled shell remained from an earlier attempt. The orchestrator ended that child process after checking its ownership and the completed transcript. The client then acknowledged the background failure. The reported 489.4 seconds include that wait. The totals use the final cumulative client record, including the acknowledgement. Do not draw a speed conclusion.
- **Simulation.** Both high-pass netlists measured 3,386.272 Hz against a calculated 3,386.275 Hz. Kelvin used the standalone simulator directly. KiCad's agent searched for ngspice, loaded the guide and used the shell.
- **Setup.** Both passed with no warnings. Kelvin used the short approval ID but tried an invalid title command, fetched more help and edited classes twice. The agent used eight calls on this four-layer setup. The earlier two-call scripted replay on a two-layer board did not predict actual agent usage.
- **Limits.** No tool arguments examined pointed at the private specifications or another session's results. This is a transcript check only. Both tools ran under the same Windows account. One case per family cannot establish a general ranking. The independent Windows settings check passed.

## Follow-up after the four pairs

These are offline checks of Kelvin. The paid results above still describe the older build. No task generator, grader, cost accounting or KiCad instructions changed in this follow-up.

### What changed

- **Library creation.** `kelvin.lib.create` builds a linked pair from numbered pins and physical pad geometry. Pins and pads may have different layouts. The default drawing follows pad bounds, so check the component body against the drawing before fabrication. The renderer reads unsaved symbols and footprints, including renames and deletions. The pad table exposes millimetre positions to scripts. Moving one pad preserves its electrical length and refuses ambiguous or locked targets.
- **Save checks.** New linked pairs in project libraries must pass both editor checks and match pin numbers to pad numbers. The check accounts for the sorted symbol order and file header that KiCad writes. An existing footprint, changed symbol, shared library or unrelated edit still requires review. This is a check before saving. Power loss between writes remains outside the proof.
- **Setup.** The initial MCP instructions now show the title, variable, net class and stackup fields together. Two front-to-back thickness lists cover simple stacks. Existing materials survive. Kelvin refuses inconsistent layer counts, integer overflow and attempts to flatten distinct sublayers. A rule change still needs inspection and a separate approval tied to the revision.
- **Routing.** An ambiguous folder lists the candidate designs. Reports distinguish the requested connections from opens on the whole board. They include the length and width range per copper layer and the total via count. A nested route can point at the retained full result without losing other data in the script response. A zone refill no longer hides the saved route ID. The route search algorithm is unchanged.

### What the measurements mean

The [offline runner](../audit/2026-12-14/README.md) uses a synthetic crossing board. The same script returned a route and an unrelated value on both builds. Both routed six of six requested connections, left the other 36 open, reported 296.8 mm of track and used zero vias. The older CLI returned 6,784 bytes. The final Windows build returned 1,110 bytes, 84% less. The runner retrieved the original pages separately to check them. These calls measure MCP reply bytes. They cannot establish token usage, model decisions, cost or a win over KiCad.

The direct library call saved an eight-pad surface-mount part in one call. The setup script applied an eight-layer stack, title and class in two calls including approval. The simulation script measured 3 V from a divider in one call without changing its files. A script knows the API in advance. A new paired run is needed to measure whether an agent discovers it. Keep both pilots closed.

### Windows proof

The test snapshot `e6f6457e5` built Windows CLI `9771e1ee669a79ca85bad9679f68a21d3b0644013da42cb735d76712ff967c16`. The locked workspace check passed for all targets. The nine source checks and the agent text check passed. The tool list stayed at 4,320 bytes and startup text fell from 1,985 to 1,902 bytes. The build still emits warnings. All 44 guide checks and 108 checks across 18 offline workflows passed. Three items were outside the runner’s coverage, including races during publication, internal check counts and editing with an active variant or selection.

All 34 [library checks](../audit/2026-12-14/library_workflows.py) passed. A disposable test with two consecutive eight-pin parts also passed KiCad's symbol and footprint SVG exports. KiCad produced four XML-readable drawings, and the private settings check passed after each invocation. I inspected `current/symbol.png` and `current/footprint.png` in `~/kelvin-build/release-exec/flows2-1214`. The narrow header's centre pad overlaps the grey fabrication reference in the combined view. The yellow silkscreen reference is clear above the pads. Check the body dimensions and assembly drawing against the real part.

On the preceding snapshot `3c558ba07`, 394 focused tests passed and 31 were ignored after restoring the deliberate changes. The mutation checks included losing custom script data, hiding route IDs on refill, ignoring locks, reversing dielectric order and rendering from disk. The subsequent changes were confined to the saved library comparison, the pad filter and offline checks. The previous 31-case offline replay passed before those last changes. The Mac installation is unchanged.

## Previous eight-pair pilot

**Stopped at the user's request during the sixth trial. Do not restart.** The launcher started at 14:44 UTC on 14 December. The Windows process check confirmed zero pilot processes after stopping the runner and its remaining helpers. The settings check passed. Five completed trials report $1.5945 in total. The interrupted KiCad design trial has no final cost or grade. Its transcript was preserved byte for byte under `D:/kelvin/bench-runs/workflows-1214/interrupted-03-kicad`. The earlier pilot stays sealed.

## Why the two completed pairs used more tokens

Both arms passed simulation and setup. The [usage counter](../../xtask/src/bench_ax/agent.rs) includes repeated reads from the prompt cache, cache writes, fresh input and output. Client costs are reported separately. These observations apply only to the two matched tasks.

| Measure | Kelvin | KiCad |
| --- | ---: | ---: |
| Model responses | 14 | 7 |
| Tool calls | 17 | 7 |
| Input | 3,446 | 3,412 |
| Cache writes | 50,505 | 33,403 |
| Cache reads | 299,831 | 80,289 |
| Output | 6,619 | 3,935 |
| Total | 360,401 | 121,039 |
| Reported cost | $0.2959 | $0.1790 |

Cache reads explain 219,542 of the 239,362 extra tokens. Excluding those reads, the totals are 60,570 and 40,750. The repeated reads still cost money. The counts come from the five completed run records and the associated private transcripts. No paid replay was used.

- **Simulation, 6 vs 3 calls.** Neither agent loaded a guide or ran SPICE. Both supplied a netlist and a number. KiCad's agent wrote both files together using the closed form. Kelvin's agent made two searches, checked the shell for ngspice and evaluated the sweep in Python. The shell probe returned 8,480 bytes, including the search path. The suggested simulation API needs an open schematic. This trial cannot establish simulator quality.
- **Setup, 11 vs 4 calls.** Both loaded guides and inspected files. KiCad's agent put two DRC checks and the edits into one 2,325-character shell script. Kelvin's agent followed the file read with more queries. Call 4 treated text variables as graphical text. Call 5 found the right command but showed only `variables: json`. Call 8 passed an array where [the command](../../crates/engine/src/core/setup.rs) requires a map. Call 9 repeated the edit successfully. Call 10 sent a 2,337-character save request containing the full rule diff, which the reply then repeated. Call 11 checked the files again. Setup accounts for 171,204 extra tokens. Tool count alone hides how much work one shell call does.
- **Design, Kelvin only.** The grader passed the result with one DRC warning. Of 3,384,676 tokens, 3,239,480 were cache reads. Calls 27–32 included a route timeout, an undo, a reroute and a final single-net route. Calls 58–63 included two refused saves, one successful save with failed delivery, a manual reopen and separate export and inspection. The [delivery check](../../crates/cli/src/delivery.rs) detected different board serializations on reload. The follow-up below tracks this to ordering by internal net number. The interrupted KiCad trial provides no comparison.

## Offline fixes

The paid pilot is stopped. These checks use copies of completed tasks, synthetic designs and existing demos. No model chose the steps. Keep unstarted cases private.

- **Setup.** Search confused project variables with graphics. It now shows the object shape and suggests `kelvin.setup` for a combined edit. The first offline run preserved the POWER class, which violated the requirement for exactly two classes. Ordinary edits still merge by name. The guide now shows how to replace an entire list explicitly, including the pattern assignments. On a fresh scratch copy, two scripted calls set all four pages and approved the changes. No board or project file changed before approval. A separate parser confirmed exactly the two requested classes and two variables, title and 0.035/1/0.035 mm stackup. Both schematic files were byte-identical. All 63 placements and 400 routing and drawing records matched. KiCad found zero errors and zero unconnected items. Its private settings wrapper passed the user file check.
- **Approval.** Users still see the rule changes. They can approve the exact diff with a short ID bound to the session, revision and project. A different ID and an ID from before a subsequent edit both failed. The explicit array still works. With compact JSON on both sides, the old approval request was 2,138 bytes and the new one was 75.
- **Simulation.** `kelvin sim netlist FILE --signal 'V(out)'` uses ngspice for a restricted RLC circuit. A 10 mH inductor and 10 nF capacitor have a calculated resonance of 15,915.49 Hz. On a 10,001-point sweep at 1 Hz intervals the measured peak was 15,915 Hz. A missing library, unsupported directives and a working-folder initialization file outside the home folder each cause a refusal. Both pilot agents supplied numbers without running the simulator. A grader rerun cannot establish how the agent obtained its answer.
- **Routing.** An interrupted run keeps the untried connections, unfinished shove work and net protections. A continuation can follow the final routing step in a committed batch. A discarded batch preview cannot hand out a new usable ID. Full failure lists remain available by cursor. An early stop still holds the save for inspection. On a board with a keepout across all eight requested connections, both binaries tried all eight and routed zero. The initial reply fell from 3,951 to 1,451 UTF-8 bytes. Kelvin returns three examples and a cursor for the other five. Fetching details costs another call. A timed board finished different numbers of connections in the two builds, so its reply sizes are excluded.
- **Delivery.** The two serializations from the completed board differed in 44 places. The same top-level forms occurred the same number of times. Reopening assigned new internal net numbers and changed the track order. The comparison now groups tracks by net name on both sides. The normal file writer is unchanged. Changed endpoints, widths and nets still fail. The scratch project delivered 16 fabrication files on Windows.

### Windows verification

The offline build from snapshot `9a3495893` has CLI SHA-256 `ff30ae9fb9d531f7368059717d6e9d92f85f66475f329037151101b759776be4`. The tool definitions and initial instructions together use 6,305 bytes. The pilot used 6,772. The existing ceilings stayed fixed.

The targeted test run passed 84 AX, 7 CLI, 148 engine and 26 plugin tests. It skipped 31 ignored engine tests. In the preceding build, deliberate changes made 23 tests fail. After restoration all 264 selected tests passed. The added replacement test failed under a separate deliberate change and passed on restoration. Two real CLI simulation checks passed in the earlier integration run, including the local initialization refusal.

The locked workspace check passed with warnings. Nine source checks passed, as did the agent text check, 41 installed guide checks and 31 offline replays. All 105 checks in 17 workflow scenarios passed. Three matrix items remain outside this suite. They cover disk exhaustion and simultaneous discard, internal verification pass counts, and edits with a variant or an active selection. A routing continuation does not retune pairs routed before the stop. The guide replay refuses both a wrong approval and one issued before another edit. Offline recovery, editing and delivery tests exercise a scripted sequence. They do not measure a model's choice of operations.

The comparison of blocked routes and the 16-file delivery used the preceding build `805b4737`. The final build adds explicit list replacement and its guidance. The PC used Cargo because Blaze was unavailable. An earlier build cache was moved to `D:/kelvin/efficiency-1214/parked-eng`. No Mac build or app installation ran in this pass.

Keep response counts, tool calls, bytes, cached input, fresh input, output, cost and artifact quality separate. These replays do not measure new model usage. Do not reuse completed trials as evidence on unseen work.

## Workflow build, 14 December

The Windows copy at `D:/kelvin/bench-runs/workflows-1214` uses the [tested CLI](agent-workflows-1214.md) from b1898027e. The generator excluded 49 previous records. All 16 dry launches passed and matched on a second check. The client reported signed in. The initial report showed no completed trials. This was the preflight state. After the stop, the investigation used completed trials only.

| Artifact | SHA-256 |
| --- | --- |
| Approval digest | `31294513e0b963c28c0ea0428b8b2adf243e8c3a24089c8fc8d72da633aefea6` |
| Windows Kelvin | `695c43c279605bf3bdc909ace2be1d903cce52c358ef1120f2d034d1c4c07015` |
| Grader and harness | `34583d5e61ad6cfb5755fb6d534b21b82775115e76c5a752ecd055e2aa91fefd` |
| Python runner | `4f27705dab67c85a61362f31b159ebdc7c3820885d775cfdaef74ada6fa24e9e` |

The current Mac launcher is `~/kelvin-build/release-exec/paired-workflows-1214/pilot`. Use `report` to check completed trials. The same directory holds `paid.log`, `paid.pid` and, after exit, `paid.exit`. Do not start a second paid run. The 16 Sonnet 5.5 sessions have a combined configured budget of $96. Separate working folders share one Windows account with shell access and permission prompts disabled. Check the transcripts for access outside the assigned folder before interpreting scores.

## Prepare the next comparison

After the workflow and grading checks pass, freeze the CLI and xtask together outside the build seat. Set `BENCH_AX_CLAUDE` to the benchmark client, `CANDIDATE` to the frozen binary directory, `HISTORY` to the prior job records and `PILOT` to a new path. Use the private Windows benchmark environment with the same KiCad libraries on both sides.

These commands generate eight matched tasks, stage both arms and verify the frozen inputs without calling a model.

```sh
python tools/ax/paired.py "$PILOT" prepare --xtask "$CANDIDATE/xtask.exe" \
  --kelvin "$CANDIDATE/kelvin.exe" --exclude "$HISTORY"
python tools/ax/paired.py "$PILOT" verify
```

Record the approval hash and the count of excluded jobs. The generator checks previous `job.json` seeds and expected results. It samples familiar task families and cannot guarantee a novel type of engineering problem. Keep the private task files, prior transcripts and sibling outputs outside the model account's reach.

Only after fresh approval for the displayed hash, run `python tools/ax/paired.py "$PILOT" run --approve-paid "$APPROVED_SHA256"` once. Use `python tools/ax/paired.py "$PILOT" report` to inspect the results. A partial run cannot support an aggregate claim.

## Earlier frozen pilot

The Mac launcher connects to the Windows PC. Run the first command to check the files without spending anything. The second prints completed jobs and reports totals only for eight complete pairs.

```sh
~/kelvin-build/release-exec/paired-1214/pilot verify
~/kelvin-build/release-exec/paired-1214/pilot report
```

Keep the earlier pilot sealed. The existing agent harness gives the model shell and file access with permission prompts disabled. Use the benchmark account and keep unrelated sensitive files out of reach. The runner separates working directories. It does not isolate accounts or restrict the operating system.


Each of the 16 trials requests Sonnet 5.5, a 30 minute limit and a $6 client budget. That totals $96 in configured budgets. The provider determines billing. Each job gets a new session. Failed attempts count. The runner refuses a second start, changed inputs and an incorrect approval digest. If the run stops, keep all evidence. Resolve the interruption before any further paid work.

## What the test measures

The [runner](../../tools/ax/paired.py) drew two designs and one task each for routing, review, setup, library creation, simulation and fabrication inspection. It used operating system randomness, rejected seeds and expected outcomes found among the 49 retained job records and rejected duplicates within the pilot. These are new instances of existing task generators. The stock boards, parts and task families may be familiar. Nobody selected cases by expected winner or inspected the new prompts to improve either guide.

- Both tools get identical task text and byte-identical starting files. Four pairs start with each tool. The only prompt difference describes the available tools. Both sides see the same notice about a project skill. Kelvin has MCP and its CLI. KiCad has its CLI and Python bindings. Both can edit files directly. Guide use is optional and counted.
- Each client runs in a fresh temporary directory. The grader writes the answer key there after the client exits. Successes and failures retain transcripts and grades. The separate pilot folder on the PC holds the frozen specifications. Do not inspect the keys or tune on these tasks before the run.
- Read the task outcomes, changed files, new errors, warning counts, review precision and recall, route lengths and vias first. Check missing deliverables and transcripts before accepting any automated pass. Inspect antenna clearance, actual ground connectivity and correspondence between final copper and manufacturing files by hand. The improved grader verifies content and filled polygons but does not prove all three.
- Report responses, calls, tool errors, tokens, time and total cost including failures. Divide total spend by correct completions. Keep estimates separate. A useful result would be at least 25% lower cost per verified success without fewer completions, worse warning counts or damage to protected work. For review, look for at least 90% precision and recall and no missed critical issue. A pilot with one review is weak evidence. The [claim rule](../ax/bench-agent.md#the-claim) requires a larger independent study.

## Earlier pilot reproduction

The private Windows folder is `D:/kelvin/bench-runs/blind-1214`. The local logs and operator launcher are under `~/kelvin-build/release-exec/paired-1214`. The pilot runs the Windows development CLI. The installed Mac app predates these changes. Do not use these timings as release performance figures.

| Artifact | SHA-256 |
| --- | --- |
| Private plan | `f5a089ef23dc12af871c3806aefdf1d72259ec989b99d5ff4cfd7512d9250736` |
| Windows Kelvin | `ab9ca430e3cfa8c89a4e83e75b9761977f10ea3c766fc7e713917a3addc4fbc7` |
| Grader and harness | `f42619be508af99921ab4e50ddea4d76d5b829b73c0571b314adfc24539ec00a` |
| Python runner | `4f27705dab67c85a61362f31b159ebdc7c3820885d775cfdaef74ada6fa24e9e` |

The [release checks](release-checks.md) track the proof and outstanding work. Leave the earlier comparison untouched. This pilot uses a stricter grader.
