# Agent benchmark on unseen jobs

`cargo xtask bench-agent` makes a job from a seed, runs one agent on it and grades the saved files with `kicad-cli`. Kelvin never grades its own work.

Tasks 1 to 12 of `cargo xtask bench-ax` are the tuning set. Their text and solutions have been in this repository since 2026-12-04, and three engine verbs were added for tasks 9 to 12. `bench-ax` stays as the cheap regression run for engine behaviour. It makes no claim about agents.

## Commands

```
cargo xtask bench-agent list
cargo xtask bench-agent make <family> [--seed N] [--variant frozen] <dir>
cargo xtask bench-agent run <family> --arm kelvin --kelvin BIN --root DIR [--seed N] [--dry]
cargo xtask bench-agent grade <run dir>
cargo xtask bench-agent report --out FILE <label>=<root>...
```

A seed drawn from the operating system is used unless `--seed` is given, and it is written into the result. The same seed gives the same job. `--dry` does everything up to starting the agent and prints the command that would run.

`make` writes `job.json` beside the work folder. For a review job it holds the injected defects. `run` writes it only after the agent has ended.

## Families

| Family | The job | Graded on |
| --- | --- | --- |
| `design` | a board from a drawn specification: module, power input, regulator, sensors, LEDs, buttons, header, layers, size, holes | the netlist (parts and connections), board size, copper layers, holes, fab files, DRC and ERC |
| `route` | one of 8 corpus boards with all routing, its multi-pad nets or one net class removed | DRC with no new error, no unconnected item, footprints unmoved, schematic unchanged |
| `review` | one of 6 corpus boards with 100 parts or more, with 4 to 6 planted defects | design files unchanged, `review.md` written, half of the planted defects named in `findings.json`; recall and precision are recorded |
| `change` | a second session on a finished design job: put the power input on the left edge with the LED or header beside it | DRC and ERC, and the two positions |

`--variant frozen` runs the three jobs of 2026-12-09 (design `sensor-node`, route `pic_programmer`, review `cm5_minima`) with their prompts verbatim, from `xtask/src/bench_agent/frozen/`.

For route and review jobs the DRC and ERC are compared with the board before the agent started (route) or the untouched corpus board (review), because most corpus boards carry errors of their own. A finding is matched to a planted defect when it names one of its parts or nets, or points within 3 mm of it, and uses a word of the defect's kind. A finding that matches nothing planted but sits on a violation of the untouched board is not scored.

A planted defect is not always a DRC violation: a narrow track on a board with a low minimum width, for example, is only visible to a reader.

## The grading environment

The grader gives `kicad-cli` a settings folder of its own with KiCad's stock global library tables. Without them every library reference is a warning. Measured on 2026-12-09 with KiCad 10.0.7 on an untouched copy of `pic_programmer`:

| Settings folder | DRC `lib_footprint_issues` | ERC `footprint_link_issues` |
| --- | --- | --- |
| no global tables | 41 | 44 |
| stock global tables | 0 | 0 |

The 41 and 56 library warnings of the audit of 2026-12-09 came from the grading environment. Kelvin's own checks gave the same counts as `kicad-cli` under both settings folders (package A2b, finding AXT-13), so there is no fault in Kelvin's checks.

## What is held out

`generated` and `sealed` jobs rank. `frozen` jobs and `bench-ax` are printed under "tuning numbers". The generators are in this repository, so a tuner can read them: a generated job is unseen, not secret.

A sealed pool is a folder outside the repository with one `*.json` file per job:

```json
{"family": "route", "name": "my_board", "project": "my_board", "prompt": "...", "expect": {"route": {"nets": [], "track_mm": 0, "vias": 0}}}
```

`project` is a folder relative to the pool, or `null`. `--sealed DIR` picks one job of the family by the seed. No sealed pool exists yet, and the report says so.

## Cost

Estimated from the three real jobs of 2026-12-09 on Sonnet 5.5, not measured with this suite: `design` about 1.9 USD, `route` about 0.5, `review` about 2.0, `change` about 0.4. Four families with three seeds are 12 runs, about 15 USD for one arm.

## Limits

- The agent is told to work only inside its folder. Nothing stops it from reading the corpus.
- The `route` family measures the router; it does not rank pair routing.
