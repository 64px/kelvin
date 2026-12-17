# Where Kelvin makes agents repeat work

We reviewed all 48 archived sessions from six four-task pilots. Kelvin passed 24 tasks and KiCad with its skill passed 23. The grader accepted work that still needed engineering checks. For example, a part can have eight pins and eight pads with the wrong numbering. A passing task says little about how efficiently the agent got there.

The largest recurring cost was carrying the same design context through more model responses. On the two board designs, Kelvin took 119 responses to KiCad’s 45 and read 9,668,805 cached tokens to KiCad’s 2,789,413. Kelvin generated fewer output tokens on those tasks (80,341 against 121,652). An agent that has to reconstruct a netlist, rerun a check or repair a generated footprint pays for the accumulated conversation again. The changes below target those repeated decisions.

## Historical pairs

These are the original scores, **before this change**, across several builds. Each cell shows Kelvin / KiCad with its skill. The counts come from the two run records for each matched seed in `D:/kelvin/bench-runs/*four*/pilot/runs`. Responses count entries in `turns_usage`. Tokens include cache reads and writes. Errors count tool errors. We also inspected the calls and failures in the retained transcripts. No paid runs or grading changes were made for this review.

| Pilot and slot | Family | Calls | Responses | Tool errors | Tokens | Pass |
|---|---|---:|---:|---:|---:|---|
| columns-four-1215 01 | library | 5 / 3 | 5 / 3 | 1 / 0 | 76,280 / 49,603 | yes / yes |
| columns-four-1215 02 | design | 87 / 26 | 75 / 27 | 12 / 1 | 6,693,602 / 2,041,325 | yes / yes |
| columns-four-1215 03 | sim | 2 / 1 | 3 / 2 | 0 / 0 | 36,472 / 21,969 | yes / yes |
| columns-four-1215 04 | review | 13 / 11 | 9 / 12 | 3 / 3 | 189,188 / 309,721 | yes / yes |
| efficiency-four-1214 01 | library | 39 / 4 | 25 / 4 | 7 / 0 | 925,212 / 74,886 | yes / yes |
| efficiency-four-1214 02 | route | 12 / 8 | 7 / 8 | 1 / 1 | 198,928 / 209,325 | yes / yes |
| efficiency-four-1214 03 | sim | 2 / 4 | 3 / 4 | 0 / 1 | 39,238 / 62,958 | yes / yes |
| efficiency-four-1214 04 | setup | 8 / 7 | 8 / 7 | 1 / 0 | 208,548 / 189,494 | yes / yes |
| finish-four-1214 01 | review | 29 / 11 | 19 / 8 | 2 / 0 | 1,028,205 / 406,950 | yes / yes |
| finish-four-1214 02 | sim | 1 / 2 | 2 / 3 | 0 / 0 | 27,085 / 31,790 | yes / yes |
| finish-four-1214 03 | fabcheck | 6 / 5 | 6 / 5 | 1 / 1 | 157,035 / 100,703 | yes / yes |
| finish-four-1214 04 | setup | 7 / 6 | 6 / 6 | 0 / 0 | 150,881 / 153,819 | yes / yes |
| parts-four-1214 01 | setup | 5 / 5 | 5 / 4 | 0 / 0 | 113,767 / 92,375 | yes / yes |
| parts-four-1214 02 | library | 9 / 3 | 6 / 3 | 1 / 1 | 138,952 / 53,996 | yes / yes |
| parts-four-1214 03 | design | 60 / 22 | 44 / 18 | 7 / 1 | 3,308,773 / 1,076,474 | yes / yes |
| parts-four-1214 04 | route | 19 / 26 | 13 / 25 | 0 / 4 | 513,132 / 1,428,843 | yes / no |
| pins-four-1215 01 | fabcheck | 3 / 4 | 3 / 4 | 2 / 0 | 42,890 / 75,025 | yes / yes |
| pins-four-1215 02 | sim | 2 / 1 | 3 / 2 | 0 / 0 | 39,462 / 22,334 | yes / yes |
| pins-four-1215 03 | library | 12 / 10 | 7 / 10 | 0 / 0 | 148,883 / 272,029 | yes / yes |
| pins-four-1215 04 | review | 36 / 14 | 22 / 9 | 3 / 0 | 1,182,142 / 661,935 | yes / yes |
| wide-four-1215 01 | setup | 3 / 6 | 4 / 6 | 0 / 0 | 70,399 / 111,518 | yes / yes |
| wide-four-1215 02 | fabcheck | 5 / 5 | 6 / 6 | 0 / 0 | 96,595 / 77,204 | yes / yes |
| wide-four-1215 03 | review | 18 / 24 | 14 / 24 | 5 / 1 | 402,966 / 1,129,938 | yes / yes |
| wide-four-1215 04 | sim | 1 / 1 | 2 / 2 | 0 / 0 | 27,330 / 21,579 | yes / yes |

Together, the tasks used 15,815,965 tokens on Kelvin and 8,675,793 on KiCad. Board design accounts for 6,884,576 of the 7,140,172 excess tokens. There are only two board designs and two routing tasks. One of the two KiCad routing runs failed. These figures identify where to investigate. They do not estimate a new model’s expected cost.

## Changes and evidence

### Work from a prior result

A script can take a kept response as data. For example, after returning `kelvin.inspect({per_rule:3})` on ColdFire, the next call can return the locations of shorts involving tracks in the same check. This returned nine locations.

```
do {
  snapshot: "r1",
  code: `const {drc, more} = params.snapshot;
    return [...(drc.shorting_items ?? []), ...(more?.drc?.shorting_items ?? [])]
      .filter(v => v.items?.some(i => i.text?.startsWith("Track "))).map(v => v.at);`
}
```

Use the actual result ID. A snapshot is a historical answer. It cannot certify the current board or bypass a checked save. Changing the JavaScript copy leaves the original intact. Switching projects clears the results. Missing and expired IDs stop the call before the script runs. At most eight results of up to 256 KiB each are kept per session. For larger answers, filter in the first script. A retention limit still applies even when a preview fits.

On ColdFire the same 159-part query went from 7,014 bytes on the previous pilot binary to 1,888. Both kept the complete 11,079-byte result. An intermediate build needed 6,937 bytes to preview a 4,096-row array. It now takes 1,788 bytes, including the pointer to the stored data. Reading the last row returned the expected value of 8,190. We kept short results and the normal text budget unchanged. The server advertises the new argument in the tool schema. Tool definitions and instructions together went from 4,454 to 4,412 bytes.

### Board design

`kelvin.connections({ref:"R1"})` finds the nets touching R1, then returns all their endpoints. Passing `source:"board"` reads pads instead of schematic pins. Both showed R1.2, R2.1, C2.1 and U1.41 together on StickHub. The ColdFire endpoint lists matched the source reads across 278 nets, with 803 schematic pins and 810 board pads. A query for three pins with only the requested columns was 171 bytes. A misspelled column used to fetch all fields. The same query now identifies all invalid columns and lists valid names. The agent can correct the request without inspecting a wide table. Project switching and save errors distinguish abandoning a draft, a missing file and an external write.

### Review

The inspection summary and its retained details now share the rule counts, coverage and error totals. The retained answer also carries ignored rule names. When the detail fits, markers past a requested example limit remain under `more`. The review cursor advances by the number of rows in the selected view.

On ColdFire we read all four ignored rules and all 13 rule groups in a single selection. The larger groups contained 123 markers, including all 21 shorts in a group where the first page showed three. Filtering that retained data required no recheck. Across three interleaved runs with other work on the PC, median wall time to retrieve the same 13 counts was 18.3 ms for the snapshot and 2,029.6 ms for a fresh DRC. The final build repeated the comparison at 7.0 ms and 1,948.6 ms respectively. These are local operation timings. They say nothing about model latency. KiCad independently identified the track at (125.807, 96.631) mm as /URTS2.

### Library

A two-column connector counts across rows. A DIP counts down the left and up the right. We gave dual in-line packages their own explicit type, geometry checks and example. Existing connectors keep their old convention. Previously generated files have not been renumbered. The search example generated a preview with pin 1 at top left and 8 at top right. A 24-pin preview worked and a 23-pin declaration was refused. Reading both written files independently confirmed all eight pad positions, names and opposite symbol rows. The picture reviewed on the Mac is `~/kelvin-build/release-exec/agent-1215/flow4-dip.png`.

### Setup

Standalone `do {setup:…}` reads back layer thicknesses and the requested class widths from the resulting settings in millimetres. The retained result keeps the native values for existing scripts. The preview showed 0.035 mm copper, a 1.43 mm dielectric and a 0.51 mm trace in 383 bytes. The raw width was 510,000 nm. The clean-project path still checks the exact rule changes before saving. This does not grant approval to arbitrary scripts.

### Routing

Complex Hierarchy had 167 generated teardrops left over from earlier copper. Planning treated them as existing zone destinations. Normal automatic routing now regenerates these on a planning copy and keeps the real pad settings. Scoped repair still uses its existing preparation because it relies on stable item indices.

The saved board showed 61 open connections. KiCad and Kelvin each found 64 after refill. The new plan covered those 64. It routed both requested connections on Net-(D202-K). Saving against the stale original was refused. The original design files stayed unchanged. A separate scratch copy refreshed by KiCad using `pcb drc --refill-zones --save-board` started with 64 opens. Kelvin saved the same two routes there, leaving 62 opens. The track count rose from 91 to 102. All 165 pad teardrop records were unchanged. This is a scoped repair check. It does not demonstrate a fully routed board or a clean DRC.

### Fabrication

Explicit layer requests now fail if the board disables the layer or a house preset controls the layer list. A missing layer names the likely Gerber when other files unambiguously establish the naming convention. StickHub was missing F.Silkscreen, and the check named StickHub-F_Silkscreen.gto. KiCad's separate export without X2 metadata was recognized with nine drawn layers and 88 holes. The loose folder correctly left archive and board preflight unchecked. No claim of geometric equality between every loose Gerber and the board follows from this check.

### Simulation

The five historical pairs took 13 model responses on each arm. Extra help calls were not a recurring cause. The real risk was interpreting a truncated frequency sweep. A 1 kΩ and 4.7 nF high-pass circuit has a corner near 33.86 kHz. Stopping the measurement at 10 kHz produced a half-power crossing at 6,921.77 Hz relative to the largest measured point. Full and brief ngspice output now flag a peak at the sweep edge and ask for a wider sweep.

## Reproduction and limits

Run [reuse.py](../audit/2026-12-14/reuse.py) with the built executable and the Windows benchmark archive as positional arguments. The runner makes temporary copies, opens real MCP sessions, parses written files and calls the CLI with ngspice. It needs the archived inputs from `pins-four-1215` and `parts-four-1214`. The separate KiCad checks above used the private configuration wrapper on scratch copies. No pilot prompt, scoring threshold or answer key changed.

Windows verification used the guarded Cargo runner after Blaze installation failed certificate validation. The CLI built and the app compiled with warnings. No desktop interaction was tested.

| Check | Passed | Failed | Ignored |
|---|---:|---:|---:|
| Plugin library | 265 | 0 | 1 |
| Agent library | 167 | 0 | 1 |
| CLI surface | 10 | 0 | 0 |
| Focused engine tests for routing, parts and saving | 56 | 0 | 1 |
| Offline workflow checks | 108 | 0 | 3 |
| Part creation and setup checks | 32 | 0 | 0 |

The engine tests ran on `c5b589614`. No engine source changed after that run. The broader workflow scripts, including `agent_paths.py` and `reuse.py`, passed on `7c36a6b41`. The first counts-only replay failed because the summary dropped its cursor. We restored the expected starting offset of zero and kept the detailed page cursor separate. Disabling the sweep-end warning made the AC regression fail. Restoring it passed the full agent library suite.

The test quality check flagged a diagnostic print in the exact operation lookup test. The final snapshot `57b40481d` moves the counts into its assertion failure. The test quality check and all 167 active agent library tests passed again. Comments, file size, duplicate functions, dropped errors, unused public items and the pinned agent text passed. The unused-public-item scanner warns that items with duplicate names can mask one another. The snapshots are internal Windows test inputs. The edits remain in the shared working tree.

Three offline workflow cases remain outside this proof. They cover publication races and disk exhaustion, internal check counts unavailable to MCP, and variant or selection behavior absent from the fixture. The simulator measurement, package naming and routing checks cover specific designs. We did not run a full corpus comparison, a release build or a new model benchmark. Existing generated parts need pinout review if a connector package was used for a DIP. Agents may still need to compare loose Gerber geometry, resolve incomplete board designs or obtain a fresh result after an edit.
