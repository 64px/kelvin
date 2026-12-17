# Four fresh Sonnet 5.5 tasks on 15 December 2026

Kelvin passed 4 of 4 and KiCad passed 4 of 4. Kelvin used 2.89 times the tokens and 2.61 times the tool calls. Claude Code reported $3.7722 at list prices for all eight sessions. Each task ran once per tool, so the result describes this draw only.

| Task | Tool | Grade | Tokens | Calls | Responses | Tool errors | USD | Seconds |
|---|---|---|---:|---:|---:|---:|---:|---:|
| QFN library | Kelvin | Pass | 76,280 | 5 | 5 | 1 | 0.0885 | 14.4 |
| QFN library | KiCad | Pass | 49,603 | 3 | 3 | 0 | 0.0782 | 20.2 |
| ESP32 board | Kelvin | Pass | 6,693,602 | 87 | 75 | 12 | 1.6611 | 1017.2 |
| ESP32 board | KiCad | Pass | 2,041,325 | 26 | 27 | 1 | 1.5072 | 651.2 |
| RC simulation | Kelvin | Pass | 36,472 | 2 | 3 | 0 | 0.0194 | 7.8 |
| RC simulation | KiCad | Pass | 21,969 | 1 | 2 | 0 | 0.0199 | 8.8 |
| CM5 review | Kelvin | Pass | 189,188 | 13 | 9 | 3 | 0.1536 | 42.5 |
| CM5 review | KiCad | Pass | 309,721 | 11 | 12 | 3 | 0.2443 | 410.5 |

| Total | Kelvin | KiCad |
|---|---:|---:|
| Input | 7,364 | 7,228 |
| Cache writes | 183,041 | 163,291 |
| Cache reads | 6,753,400 | 2,153,441 |
| Output | 51,737 | 98,658 |
| All tokens | 6,995,542 | 2,422,618 |
| Tool calls | 107 | 41 |
| Model responses | 92 | 44 |
| Tool errors | 16 | 4 |
| Reported USD | 1.9226 | 1.8496 |
| Session seconds | 1081.9 | 1090.7 |

The board design accounted for 95.7% of Kelvin’s tokens. On the other three tasks combined, Kelvin used 301,940 tokens, 20 calls and $0.2615. KiCad used 381,293 tokens, 15 calls and $0.3424. Session totals include repeated cache reads. Timing covers the agent session and its tools.

## What happened

- **Library.** Both created the eight-pin symbol and matching QFN footprint at the specified pitch and pad size. Kelvin refused overlapping pads on the first generated package. Sonnet looked up the interface again and placed the pads by coordinate. KiCad used its guide and two shell calls.
- **Board design.** Both saved the four-layer ESP32 and TMP117 design with filled ground, connected nets, zero ERC or DRC errors and fabrication files that met the grader’s checks. Kelvin had two silkscreen edge warnings, two silkscreen over copper and two overlaps. KiCad had none. Neither grade certifies a board for production.
- **Recovery.** On Kelvin call 31 the agent deleted its scratch design on disk while the editor still had changes. The save guard later refused to overwrite the changed files. On calls 71 to 73 the agent recreated starter files in the shell, reopened them and rebuilt. The first successful export had copper and outline Gerbers only. The agent changed enabled board layers and exported again. The grader counted nine drawn Gerber layers for Kelvin and ten for KiCad.
- **Context.** Board design alone cost Kelvin 6,505,930 cache reads against KiCad’s 1,835,058. Kelvin generated fewer output tokens on this task (44,576 versus 84,329), but took 75 model responses against 27. Ten Kelvin calls requested images. There is no controlled measurement of how many tokens each retry or image caused.
- **Simulation.** Both reported 720.484 Hz for a high-pass filter. The independent grader measured 720.483 Hz from each netlist. The Kelvin agent ran the simulator after calculating the answer. The KiCad agent wrote the netlist and calculated the answer in one shell call without running the simulator itself.
- **Review.** The grader credited both with three of four injected defects on CM5. Both identified missing C503 and a 0.1 mm drill on +5V. Both received credit for a 0.05 mm clearance. KiCad’s agent named GND instead of the injected clock request net. The [matcher](../../xtask/src/bench_agent/review.rs) accepts one shared net and a keyword. Neither identified the specific silk over U703. The [pass threshold](../../xtask/src/bench_agent/grade.rs) is two of four. No independent review established whether all 16 Kelvin and 19 KiCad findings were valid.

## Run integrity

The paired runner drew four distinct families with random seeds. It excluded seeds, grading specifications and normalized prompt text from 86 archived jobs and 32 sealed cases. A fresh task can use a familiar source board or task template. KiCad went first on library and review. Kelvin went first on design and simulation.

Both arms used Sonnet 5.5 through Claude Code 2.1.346, with one installed guide each, a 30-minute limit and a $6 cap per session. The agents used separate working folders under the same Windows account with shell access. They had no OS barrier between them. No coaching or paid reruns. The session totals come from the client’s cumulative model usage. The usage checker matched four pairs, skipped eight duplicate copies and found no unreadable records. Costs include the client’s additional Haiku usage where present. All eight dry launches matched again after the run.

KiCad’s review time includes waiting for a stalled shell after the agent had written both files and returned success at 199.1 seconds. I stopped that shell and the client acknowledged its background failure. The runner counts the extra response, including 35,419 tokens and about $0.009. The acknowledgement made no tool calls. The reported 410.5 seconds should not be used to compare speed.

After the fourth session the runner copied KiCad’s design archive to drive D but Windows denied removal of a footprint on C. The recovery wrapper rechecked all eight dry launches, the first four records and archived input hashes, and compared the remaining source files to their copies. Only the four unstarted sessions ran after that. The tests and grader stayed unchanged.

The Windows evidence directory is `D:/kelvin/bench-runs/columns-four-1215`. It contains the frozen plan, the paired runner with the extra prompt check, both logs, the recovery wrapper and the usage report. The workspace holds the [runner](../../tools/ax/paired.py) and [usage checker](../audit/2026-12-14/context_cost.py).

| SHA-256 | Value |
|---|---|
| Plan | `e07c4f004b0b0f8303208f129ada29be6cdfa67aa02be25a9ce13abc413b3b66` |
| Paired runner | `497b0a59bd1e58510afe16a47df8ee52b330f8796f5f0bd1580b6411bb5b7ffc` |
| Kelvin CLI | `5e64efc36f9a9898679593eb687d19dc93ee16e61dff0d22cb0a3f1e053e87a9` |
| xtask | `138c2f239347bbd782a2756176e524d15e41bebc335d7ec5e92ca4073db0c36c` |
