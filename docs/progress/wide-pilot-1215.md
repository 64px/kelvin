# Sonnet 5.5 paired results, 15 December 2026

Both passed four of four. Kelvin used 55.4% fewer tokens including cache and cost 43.2% less. It used fewer tokens on setup and review and more on fabrication and simulation. Review accounts for 97.8% of the token gap. Excluding review, Kelvin used 194,324 tokens and $0.1870 versus 210,301 and $0.1908 for KiCad. That leaves a 7.6% token advantage and a 2.0% cost advantage across three tasks.

| Task | Tool | Grade | Calls | Tool errors | Responses | Tokens including cache | USD | Seconds |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Board setup | Kelvin | Pass | 3 | 0 | 4 | 70,399 | 0.0960 | 12.6 |
| Board setup | KiCad | Pass | 6 | 0 | 6 | 111,518 | 0.1207 | 25.2 |
| Fabrication | Kelvin | Pass | 5 | 0 | 6 | 96,595 | 0.0675 | 22.0 |
| Fabrication | KiCad | Pass | 5 | 0 | 6 | 77,204 | 0.0523 | 16.4 |
| Design review | Kelvin | Pass | 18 | 5 | 14 | 402,966 | 0.2438 | 64.9 |
| Design review | KiCad | Pass | 24 | 1 | 24 | 1,129,938 | 0.5671 | 522.8 |
| Simulation | Kelvin | Pass | 1 | 0 | 2 | 27,330 | 0.0235 | 8.0 |
| Simulation | KiCad | Pass | 1 | 0 | 2 | 21,579 | 0.0178 | 7.2 |

## Metered totals

| Metric | Kelvin | KiCad |
| --- | ---: | ---: |
| Tasks passed | 4 | 4 |
| Model responses | 26 | 38 |
| Tool calls | 27 | 36 |
| Tool errors | 5 | 1 |
| Uncached input | 6,926 | 6,910 |
| Cache writes | 67,608 | 101,493 |
| Cache reads | 510,962 | 1,208,198 |
| Output | 11,794 | 23,638 |
| All tokens | 597,290 | 1,340,239 |
| Reported USD | 0.4308 | 0.7579 |
| Session seconds | 107.5 | 571.6 |

## What actually happened

- **Board setup.** Kelvin inspected the PIC programmer and read its rules together, applied setup, then confirmed the exact rule changes. KiCad used the skill, inspected the project and edited it with a script. Both saved the required changes.
- **Fabrication.** Both identified the empty front silkscreen in five shell calls. Neither loaded its guide. The Kelvin agent never tried the compact fabrication check. This run provides no measurement of its benefit.
- **Review.** Both reported the displaced J4, the small via drill on TVRAM5, the R23 silk overlap and the 0.05 mm DQ15 track against a 0.20 mm minimum. Both received 3/4 under the [unchanged matcher](../../xtask/src/bench_agent/review.rs), which recognizes “width”, “narrow” and “thin”. Both described the track as “wide”. The pass threshold was half the injected faults. Kelvin reported 11 findings and KiCad 16. No independent review validated every additional claim.
- **Review quality.** Kelvin reported a short to +5 V at J4 based on existing zone fills. KiCad also saw clearance errors on the saved fill. After refill its 14 violations contained no zone clearance errors. Nine unconnected items remained. Kelvin should distinguish stale fill from a confirmed short before making a fabrication judgment.
- **Simulation.** Both produced a netlist and calculated 338.63 Hz. Kelvin also ran the simulation in its one shell call. The independent grader measured 338.6272 Hz for both.

## Where Kelvin lost calls

All five Kelvin tool errors occurred during review. Sonnet converted the inspection object to a truncated string, then followed a field-selection hint that Kelvin still returned for the stored string. Three pointer reads failed. The other errors were an incorrect DRC object assumption and an unsupported pagination argument. The agent invoked inspection four times and DRC twice separately.

I replayed the first call on a scratch copy of the same board. `JSON.stringify(r).slice(0,9000)` gave a scalar and the suggested lookup failed. Returning `kelvin.inspect()` directly produced a 3,305-byte reply with 16,345 bytes retained. Reading `/review/findings` then succeeded in 1,521 bytes. Project hashes were unchanged. The replay used no model calls.

## Timing and scope

The KiCad review agent issued 60- and 90-second sleeps while waiting for a background pcbnew script. It obtained the data another way and returned a successful result at 437.56 seconds. Its helper remained blocked. I verified the process belonged to the task and stopped only that Python process after the report was written. Sonnet acknowledged the background job in a follow-up. The table includes the harness's full 522.8 seconds and final cumulative usage, including that follow-up. This is session time, unsuitable for a tool speed claim.

The [runner](../../tools/ax/paired.py) locked four new seeds and graded specifications against 78 prior job files and 28 sealed specifications, which overlap. The four categories coincided with the [previous pilot](finish-pilot-1214.md). Three prompts were new. The video review prompt appeared twice in earlier generated runs with other injected faults. The boards came from the existing pool. These measurements cover one fresh variant per category.

All eight dry launches matched. Each pair shared its input files and had one project skill per arm. KiCad ran first on setup and simulation. The Windows account was shared across separate folders. Claude Code 2.1.346 reported `claude-sonnet-5-5` for all eight sessions, with KiCad 10.0.8. The [usage check](../audit/2026-12-14/context_cost.py) accepted all four pairs. All eight were metered, with no paid retries or estimates. Combined cost was $1.1887. The user KiCad settings check passed.

Windows records are under `D:/kelvin/bench-runs/wide-four-1215/pilot/runs`. The run started at 07:33 UTC and finished at 07:46 UTC. No further paid sessions are queued.

| File | SHA-256 |
| --- | --- |
| plan.lock.json | `7b23751e129ee61ed02a61f4b7d83dc4e2469b240f791e5e34270c45cdc45a55` |
| kelvin.exe | `fe06eb10e853141bbca1ac4c9b1899d18a612bdd77cbd5a1c2155a4ccf5f98c7` |
| xtask.exe | `e511001d9d268236d15f7f22cf52d889b9b66714b2ac3c10cd0ad7c2caefe9f6` |
| paired.py | `c2b115316dba92f1d8841afff19fe1d6449d30e05f629cb00e37e4a03870096a` |
