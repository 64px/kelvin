# What the agent spends before its first tool call

On the [last paid run](wide-pilot-1215.md), Kelvin and KiCad both finished fabrication in five shell calls and simulation in one. The difference in context was already present in the first response. These counts include uncached input, cache reads and cache writes.

| First response | Kelvin | KiCad | Difference |
| --- | ---: | ---: | ---: |
| Fabrication | 11,965 | 9,201 | 2,764 |
| Simulation | 12,057 | 9,303 | 2,754 |

The extra context gets carried through later turns. The run doesn't isolate how much came from MCP, the host or other startup text. Both fabrication agents used their own shell checks. Only the Kelvin simulation agent also ran the circuit. The comparison therefore measures different amounts of verification.

## Changes in the local build

The four MCP tool definitions and instructions now total 4,475 bytes, down from 6,532. The [budget](../ax/text-budget.md) limits the sum to 4,700 bytes. The installed guide gives short examples for the shell and MCP. The grader and benchmark launcher are unchanged.

- Run `kelvin fab check . fab` in a saved project to check an existing folder without writing. Use `--json` to read the same compact evidence as `kelvin.fab.check({folder:"fab",compact:true})`. Exit 5 means a defect. A loose folder has no export report or archive to verify. A matching ZIP alone cannot establish that the design passed preflight. The command reads the export's DRC status and does not perform a new DRC.
- Run `kelvin sim netlist circuit.cir --signal 'V(out)' --brief` for peak and half-power frequencies or the range and final value of a sweep. The AC band surrounds the largest sampled peak. Check the frequency range before interpreting an unresolved edge. Omit the flag for endpoints and phase.
- Return `kelvin.inspect({refill:true})` directly to review a project. This refills board pours on a copy with saved project settings and the open rules. Footprint pours retain existing fills. Check completion and coverage before drawing conclusions. For a quick review the default still uses existing fills.
- Combining `{i:kelvin.inspect(),r:kelvin.rules()}` now sends a summary while retaining the original object up to 256 KiB. Use `/i/details/review/findings/0` to retrieve the first finding. Returning only the inspection uses `/review/findings/0`. If a script returns a string, Kelvin offers byte paging instead of suggesting that the string has fields.

## Reproduction

The [offline replay](../audit/2026-12-14/agent_paths.py) uses copies of saved designs and independently calculated circuits. [Commands and inputs](../audit/2026-12-14/README.md#fabrication-simulation-and-review-replay) are recorded alongside it.

The baseline accepted a matching ZIP even when the export report said the board failed. In a copy of room-node, changing one track to 0.02 mm reproduced the contradiction. On the final CLI and MCP, the unchanged board passed. The modified board failed with the track width listed. The ZIP and folder still matched on both. In separate damaged packages, the shell command named the empty front silk on PIC and the empty back silk on video. These checks did not modify the inputs.

On video the combined inspection and rules reply fell from 6,741 to 4,772 bytes, including variable timing fields. The replay retrieved one original value by JSON pointer. A stringified result now gives paging instructions.

The video board's saved pours produced 12 clearance markers. After refill the clearance group disappeared and nine open connections remained. A subsequent check without refill still reported the original markers. Project file hashes were unchanged. This checks the specific stale-fill diagnosis, not every finding against KiCad.

The 2 kΩ and 200 nF low-pass circuit gave 397.889 Hz against 397.887 Hz calculated. The 20 Ω and 20 mH series circuit gave a 159.207 Hz bandwidth against 159.155 Hz calculated. Default output matched the earlier CLI. Brief output fell from 229 to 135 bytes and from 221 to 141 bytes respectively.

No new model sessions were run. Smaller replies and correct offline results do not establish a win on metered cost, tool use or unseen tasks.

## Windows verification

CLI SHA-256 `1540e0b8d7e525cc3888f77fbc8b6012bf816bf9bca25dec2dcc56ab4664a230`.

- The focused Rust run passed 131 tests. I temporarily broke the new behavior in the isolated Windows checkout. Seventeen tests caught the combined faults. With the export preflight guard separately disabled, the matching ZIP regression got exit 0 instead of 5. It passed after restoration.
- The existing offline suite passed 108 of 108 checks across 18 scenarios before the last export preflight fix. The final CLI repeated 19 checks for delivery, simulation, review and route summaries. All 19 passed. Three gaps remain outside that runner, covering publication races, internal check counts and variant or selection workflows.
- The agent text hash and size check passed. Test quality, unused public items, comments, file size, duplicate functions, swallowed errors, empty hints, theme and KiCad CLI checks each reported zero problems.
- The final installed guide passed 44 checks. The all-target workspace check passed with warnings. No local Mac build or installation changed.

## Follow-up on review, simulation and fabrication

On video, `kelvin.inspect({samples:1})` showed one finding and returned `next_from:4`. Following that offset skipped three findings. The summary now resumes at the first example it omitted. The stored review holds up to 20 findings, with its own offset. A script can set `kelvin.review({from:1,limit:5})` to control the page size. The default for a direct review stays byte-limited.

The [replay](../audit/2026-12-14/agent_paths.py) recovered all 13 IDs in order and checked a zero-example summary. Reading three IDs together from the same snapshot took 161 bytes in one reply. Reading them separately took 265 bytes in three replies. The combined inspection and rules reply grew from 4,772 to 5,079 bytes as six review examples now fit the sample count. Timing fields vary. To reduce the first reply, set `samples` lower.

Use `do {job:"r1",select:["/review/findings/0/id","/review/findings/0/at_mm"]}` to read up to eight JSON pointers in order. A bad path refuses the selection and lists fields or valid indices at the nearest parent. No command runs. A single pointer still returns a single value.

For a circuit with 80 tap nodes and a specified analysis, the old simulator printed 1,164 bytes for the first misspelled probe and missed the second. The same request now reports both in 101 bytes. With the analysis omitted it reports the two sweep choices and both bad probes in 183 bytes. The corrected probes ran in ngspice. No suggested name is applied automatically.

For a corrupt JLCPCB archive the old suggested repair previewed a generic KiCad export into the same folder. The verifier now names a recognized board house from the report and asks for a fresh folder. If the preset is unknown it asks the caller to confirm it. The replay damaged a scratch ZIP, checked for that advice, rebuilt with the same preset and verified the new archive while retaining the damaged copy.

Windows CLI SHA-256 `fb411574e727c4fa124523dadc11d1cfb8ca6bf79927f629140422a4d67498f5`. The Windows runner used the guarded Cargo wrapper because Blaze was absent and the installer failed certificate validation. I cleared three idle engine incremental caches from the Windows build slot when space ran low. No paid run or Mac install.

All 62 focused Rust tests and 44 installed guide checks passed. Reversing the selection order and returning at the first probe error each broke the intended test. Restoring both changes made them pass. The agent text check passed at 4,456 bytes. Test quality, file size, comments, dropped errors, unused public items and duplicate functions each reported zero problems. The unused item scan warned that two names overlap. This run covered the CLI and affected libraries. It did not repeat the full workspace check.

## Drill locations, job files and differential voltages

The previous Windows binary accepted three damaged exports. A pad drill moved from 107.46 to 108.46 mm, a via and a pad exchanged tools, and a Gerber job named an absent front copper file. Counts and diameter lists alone could not identify where the holes went. The job reader counted entries without checking their names.

The [drill check](../../crates/plugins/src/export/fab_check/drills.rs) now matches each board hole to one Excellon hit. It checks diameter, both endpoints of a slot in either direction, and plating where known. Positions use the board origin with a 0.005 mm per-axis tolerance. An offset, mirrored or custom-origin drill export can fail even if it is intentional. The check reports the first unmatched hole per drill group. A curved cut is reported as unchecked and fails the package. The check does not establish that every trace in a loose Gerber matches the design.

The [job check](../../crates/plugins/src/export/fab_check/anomalies.rs) compares each reference with the package inventory. It opens no path from the job file. Missing, repeated and empty file lists fail. This checks the references, not the layer metadata. A folder without a job file can still be checked.

Use `kelvin sim netlist pair.cir --signal 'V(a,b)'` to measure the voltage at a relative to b. The simulator subtracts the two complex samples at each step before measuring the AC peak or phase. In a circuit driven by two 1 V sources at 90° and 0°, the measured difference was 1.41421 V at 135°. Reversed, it was 1.41421 V at −45°. The same circuit at 4 V and 1 V DC returned +3 V and −3 V.

### Windows proof

CLI SHA-256 `dbcac05702b176e28d3136400fa11237cb408207da777a2b536d0c1ccb473e6d`. The guarded Windows Cargo wrapper built the CLI and xtask with warnings. The 11 source and test files in the Windows snapshot matched the local files byte for byte.

- All 48 focused tests passed, including real ngspice. Ignoring drill geometry, ignoring missing job references and adding the imaginary component instead of subtracting it broke the four new tests. They passed after restoration.
- The slot check accepted cuts at 0°, 37°, 90° and −57°, accepted a reversed cut and rejected an altered length. The PIC and video exports matched 251 and 1,720 drill hits respectively. Both still failed on the expected empty silkscreen.
- The SPICE replay covered operating point, DC sweep, transient and AC, with ground on either side. Two unknown nodes and a malformed pair produced three diagnostics in one call. The existing low-pass and band-pass examples retained their full output.
- The first mutation launch selected Windows’ Linux shell and stalled in the build queue. I stopped that launch and ran the mutations through Git Bash. The Windows checkout was restored before the passing run.
- The CLI and MCP replay passed on a clean bundle, a failed preflight with a matching archive and a rebuilt JLCPCB bundle. All 44 installed guide checks passed. Agent startup stayed at 4,456 bytes. Test quality, file size, comments, dropped errors, unused public items and duplicate functions reported zero problems. The unused item scan still warns about two items sharing a name.
- This was a focused Windows run. No full workspace suite, paid model comparison or Mac installation ran.

## Focused inspections and marker positions

`return kelvin.inspect({checks:["erc"]})` runs the schematic check. Select `["drc"]` for board checks or `["review"]` for review findings. Combine names in the array to run several. Omitting `checks` retains the full inspection. A board check still compares the schematic when both are available. Refill requires DRC. Skipped checks have no findings section. The summary reports how many rules were disabled. Select `/ignored_rules/drc` or `/ignored_rules/erc` for their names.

The previous API lost the board marker location during conversion. On a copy of video, the first clearance marker was at 54.894, 144.945 mm. The old reply gave only the pad box. On a separate fixture with 205 undersized tracks, the first width example pointed to the start at 105, 101 mm. The engine marker was at the midpoint, 115, 101 mm. The corrected summary and saved row both give the midpoint. The checker listed 199 width errors and 199 dangling warnings. The new reply carries both overflow flags, so callers can treat the totals as lower bounds. The engine limits remain in place.

The [offline replay](../audit/2026-12-14/agent_paths.py#L115) checked a copy of video on Windows. The full reply took 3,710 bytes. The board check took 2,367 bytes, the schematic check 572 and review 1,479. The 12 clearance markers, empty schematic result and 13 review findings matched their full inspection counterparts. On a second copy, moving SELECT- to 35.6789, 63.5678 mm produced one dangling label at that position. Its saved row matched across schematic-only, full, and combined DRC with refill plus ERC. File hashes stayed unchanged during inspection.

The restored Windows build passed 22 plugin and nine AX tests. Four separate mutations changed the coordinate scale, dropped the overflow flags, forced DRC during review and accepted duplicate checks. Each failed the intended test. The installed guide passed 44 checks. The agent text gate passed with 3,677 bytes of tool definitions and 779 bytes of instructions. Test quality, file size, comments, swallowed errors, unused public items and duplicate functions reported zero problems.

The Windows CLI SHA-256 was `daa571869fb4296309334aefede65ae201be0852cf26fbd7a25c97eadfb30afc`. These are offline reply sizes on one project. They do not measure model token usage, task success rates or a new comparison with KiCad. The 256 KiB snapshot limit still applies.

## Gerber layer assignments and AC gain

The old checker accepted an export after the front and back copper paths were exchanged in the Gerber job file. The filenames still existed and the artwork itself had both layers. The checker now compares each job entry with the file's declared function, including the side and copper layer number. The job and file may use different names for paste and drawing layers. A job can also say `Profile` where the file specifies `Profile,NP`. A missing function on either side leaves that comparison unavailable. This check cannot detect swapped artwork if both declarations still agree.

The [fabrication regression](../../crates/cli/tests/fab_check.rs) exports a board, swaps the paths and checks for exit 5 and both assignments. I also exported two copper layers, paste, mask, silk, four user layers and an outline. The valid ten Gerbers and their drill file passed the folder check. An export report and ZIP were outside this loose folder.

For small-signal voltage gain use `kelvin sim netlist circuit.cir --signal 'V(out)/V(in)' --brief`. Kelvin divides complex voltages at each frequency before finding the peak and half-power crossings. Either voltage can be differential. An input of zero at any sampled frequency stops the command without a partial report. A voltage ratio requires an AC analysis.

The old CLI rejected the ratio. With a 4 V source at 90 degrees driving two equal resistors, ngspice gave 2 V at 90 degrees for the output and 0.5 V/V at zero relative phase for the gain. A second check used a ladder of 1 kΩ and 1 µF followed by 2 kΩ and 100 nF. The output alone crossed half power at 138.517 Hz. In the same call, dividing by the middle node voltage isolated the second stage at 795.772 Hz, within 0.003 Hz of 1/(2πRC). Two misspelled node names and a current ratio were all diagnosed in one response.

The Windows run passed 10 fabrication CLI tests, four simulation CLI tests with real ngspice enabled, 24 plugin tests and 12 simulator tests. Disabling the function comparison reproduced exit 0 on the swapped package. Reversing the complex division sign gave +90° where the expected phase was −90°. Both regression tests failed on those faults and passed after restoration. With ten missing paths the report named four and counted six more. The agent text gate passed. File size, comments, test quality, swallowed errors, unused public items and duplicate functions reported zero problems.

Windows CLI SHA-256 `ebf86a268b412b99319b527315a38f4f16e11fad1ae9446706507cad94288f61`. Tests used the guarded Windows Cargo setup because Blaze was unavailable on that host. No new paid comparison or Mac installation.

## Conflicting Gerbers and requested sweep readings

I exported a two-layer board, added one stale file at a time and ran `kelvin fab check . fab`. The previous checker accepted a third copper layer, a second outline and a second front silkscreen. Without a job file, it also accepted front copper labelled as bottom or inner copper. The [checker](../../crates/plugins/src/export/fab_check.rs) now reports copper outside the stack and contradictory side declarations. It identifies both files when multiple Gerbers claim one outline, copper, mask, paste or silkscreen layer. These checks depend on the declared file functions, with a filename fallback for the outline. They cannot establish that a correctly labelled image contains the right artwork.

The [simulator](../../crates/ax/src/cli/sim_netlist.rs) used to refuse `--at`. To read specific frequencies in one sweep, run the following command on an AC netlist.

```sh
kelvin sim netlist circuit.cir --signal 'V(out)/V(in)' --at 1kHz --at 2kHz
```

Each signal gets up to eight readings. Transient sweeps accept times and DC sweeps accept the source voltage or current. Kelvin labels each sample and gives the interval for interpolated values. Interpolation is linear in the sweep coordinate and uses both components of the complex signal or gain. Use a finer sweep near sharp changes. A point outside the measured range fails the whole request without partial results.

The Windows ngspice run on a 1 kΩ and 159.154943 nF low-pass circuit measured 0.707107 V/V and −45° at 1 kHz. At 2 kHz it estimated 0.447333 V/V between samples at 1995.26 and 2511.89 Hz. The exact theoretical value there is about 0.447214 V/V. A separate current sweep through 1 kΩ returned 1.25 V at 1.25 mA. Wrong units, the ninth point and an operating point request with `--at` were refused.

All five bad folders returned exit 5 with the offending filenames. The original loose folder passed with ZIP and preflight explicitly unchecked. Removing each of the three fabrication protections, dropping the second gain point and disabling interpolation on descending sweeps made the five new tests fail. After restoration, 10 fabrication CLI tests, 6 simulation CLI tests, 27 plugin tests and 12 simulator unit tests passed. All 44 installed guide checks and the agent text check passed. File size, comments, test quality, swallowed errors, unused public items and duplicate functions reported zero problems.

Windows CLI SHA-256 `6e5405411069042e89245861121a4cdba6560652bcefde96fbfb42415619f0ac`. The Windows build used the guarded Cargo setup because Blaze was unavailable. No new paid comparison, full corpus run or Mac installation.

## Reading columns from a saved result

Use `do {job:"r1",select:"/review/findings/*/id"}` to get IDs from every finding in a saved inspection. With `select:["/parts/*/reference","/parts/*/value"]`, the first list holds references and the second holds the corresponding values. This reads the original snapshot. It does not rerun the script or fetch rows beyond the saved page.

Each array keeps its order, nesting, nulls and empty groups. A star on an object still names its literal `*` field. A missing field refuses the entire selection. The error identifies the first incomplete row for each failed path. A malformed list reports all malformed indices before looking up fields. Long results still page at 6,000 bytes.

Before this change, the [video replay](../audit/2026-12-14/agent_paths.py) rejected the array path. Reading the same 13 IDs by numeric index took two requests and 554 reply bytes. The new request returned all 13 in 224 bytes. Fetching all fields of those findings took 5,056 bytes. A request with three bad paths now explains all three in one reply.

I also saved `const parts = kelvin.footprints(); return kelvin.brief(parts.length,{parts})` on scratch copies of three boards. I compared `/parts/*/reference` with groups of eight explicit paths and a direct JavaScript map of the references. All 271 references matched in order. Project hashes stayed unchanged.

| Board | References | Indexed requests | Indexed reply bytes | One column reply in bytes |
| --- | ---: | ---: | ---: | ---: |
| StickHub | 94 | 12 | 3,322 | 798 |
| PIC programmer | 63 | 8 | 2,208 | 548 |
| Multichannel mixer | 114 | 15 | 4,094 | 973 |

These figures measure text returned after the snapshot already exists. An agent that knows the fields in advance can still map them in the first script. No paid run measured how often a model chooses either approach.

The guarded Windows Cargo build passed 52 AX tests and 10 CLI tests. Disabling array traversal broke the nested array test. Suppressing all but the first selection error separately broke the diagnostic test. The restored code passed all 11 result and retry tests again. The video replay and 44 installed guide checks passed. The served tools and instructions total 4,454 bytes. The agent text gate passed and the file size, comments, test quality, swallowed errors, unused item and duplicate function scans reported zero problems. The unused item scan still warns about a shared name.

Windows CLI SHA-256 `5e64efc36f9a9898679593eb687d19dc93ee16e61dff0d22cb0a3f1e053e87a9`. Blaze was unavailable on Windows. No paid comparison or Mac installation ran.
