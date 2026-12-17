# Four fresh Sonnet 5.5 comparisons after the board finishing changes

Both agents passed all four tasks. Kelvin used fewer tokens and cost less for simulation and board setup. It used more for review and fabrication checks. The review alone accounts for 621,255 of the 669,944 extra tokens (92.7%) and 18 of the 19 extra calls.

| Task | Tool | Grade | Calls | Tool errors | Responses | Tokens including cache | USD | Seconds |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Design review | Kelvin | Pass | 29 | 2 | 19 | 1,028,205 | 0.7212 | 203.7 |
| Design review | KiCad | Pass | 11 | 0 | 8 | 406,950 | 0.5315 | 158.5 |
| Simulation | Kelvin | Pass | 1 | 0 | 2 | 27,085 | 0.0200 | 5.8 |
| Simulation | KiCad | Pass | 2 | 0 | 3 | 31,790 | 0.0208 | 8.6 |
| Fabrication check | Kelvin | Pass | 6 | 1 | 6 | 157,035 | 0.1244 | 30.2 |
| Fabrication check | KiCad | Pass | 5 | 1 | 5 | 100,703 | 0.0923 | 21.8 |
| Board setup | Kelvin | Pass | 7 | 0 | 6 | 150,881 | 0.1392 | 20.0 |
| Board setup | KiCad | Pass | 6 | 0 | 6 | 153,819 | 0.1541 | 32.7 |

## What the sessions show

- **Review.** Kelvin made 12 scripted calls, five render calls, nine shell calls, one search with Grep, one project open and one guide load. Three separate scripts requested DRC. One render used a 3D-only argument in a 2D view and one query lacked a document selector. KiCad used eight shell calls, two file reads and one guide load. Kelvin received 889,685 bytes of tool results against 308,186. The 19 versus 8 responses accumulated 598,130 more cache-read tokens. The transcripts establish where the extra context accumulated. They do not establish the individual token cost of each image.
- **Review grading.** Both scored 3/4 injected faults. Both identified the correct C17 net and described a segment as “0.05 mm wide” against a 0.3 mm minimum. The [matcher](../../xtask/src/bench_agent/review.rs) only accepts “width”, “narrow” or “thin” for this defect. The official scores stand. Kelvin grouped the RV16 silk issue with other mask openings. KiCad named the affected pad. The grader credited both. Its precision scores of 18.75% and 15% measure matches to injected faults after limited exclusions, not the validity of every other reported finding.
- **Simulation.** Both calculated the cutoff near 3,386.28 Hz and provided a working netlist. Kelvin also ran the sweep in the same shell call. KiCad wrote the files in its second call. Neither loaded a guide.
- **Fabrication.** Both identified the empty back silkscreen file. Each had one shell command return a nonzero status. Kelvin spent an extra call comparing the outputs.
- **Setup.** Kelvin applied a six-layer stackup in a single setup operation. The session also inspected the project, confirmed the rule change, reopened the result and searched the saved files. It used one more call but finished 12.7 seconds faster and generated 2,111 output tokens against 4,118.

## Metered totals

| Metric | Kelvin | KiCad |
| --- | ---: | ---: |
| Passed | 4/4 | 4/4 |
| Model responses | 33 | 22 |
| Tool calls | 43 | 24 |
| Tool errors | 3 | 1 |
| Uncached input | 6,918 | 6,856 |
| Cache writes | 140,294 | 116,644 |
| Cache reads | 1,182,937 | 541,407 |
| Output | 33,057 | 28,355 |
| All tokens | 1,363,206 | 693,262 |
| Reported USD | 1.0048 | 0.7987 |
| Session seconds | 259.7 | 221.6 |

The [usage check](../audit/2026-12-14/context_cost.py) accepted all four pairs. Cache reads account for 95.8% of the token difference. Kelvin used 1.97 times the total tokens and cost 25.8% more. The eight sessions cost $1.8035 together. No estimated records, retries or timeouts.

## Scope and evidence

The [paired runner](../../tools/ax/paired.py) ran on Windows on 14 December 2026 from 20:20 to 20:29 UTC. It excluded prior seeds and graded specifications from 70 job records and 24 sealed cases, which overlap. These are new variants of existing task families, one example each. This sample cannot establish performance on routing, library creation or full board design.

All eight dry launches matched the locked inputs. Each pair shared its task and starting files, with one guide available per arm. Kelvin went first on review and fabrication. KiCad went first on simulation and setup. All eight sessions reported `claude-sonnet-5-5` and Claude Code 2.1.346. Each had a $6 cap and 30 minutes. Separate directories shared one Windows account. The user KiCad settings check passed.

Windows evidence lives under `D:/kelvin/bench-runs/finish-four-1214/pilot/runs`. Each run retains its result, private transcript and working files. No further paid jobs are queued.

| Pinned file | SHA-256 |
| --- | --- |
| plan.lock.json | `2c6531a6debe296530d75fd896853e1f6fb862601fc1b1b7cd03bc04544fc004` |
| kelvin.exe | `378302ea9d4802d5c131ee5ed2e8b177c6e4dde660059800f5f6ece26955a083` |
| xtask.exe | `f5a0eb61475256e79048cacbd4ab2de8e5704565e466cf31bd27e859752bac60` |
| paired.py | `c2b115316dba92f1d8841afff19fe1d6449d30e05f629cb00e37e4a03870096a` |
