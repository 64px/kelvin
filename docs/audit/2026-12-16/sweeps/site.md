# Site: updating the measured values

The completed run and its limits are in [the sweep report](README.md#quiet-performance-run). The steps below describe how to regenerate the local site. The original inventory predates that run.

## Run it

1. Run the whole scoreboard on the PC, on a quiet machine (`docs/speed/README.md`; `docs/progress/v02-bench.md` plans `--runs 3 --timeout 300 --quiet-check` for it). Do not use `--job`, `--board` or `--reuse`. Copy `scoreboard.json` and `scoreboard.md` from the same run into `docs/speed/`.
2. Measure the four manual values below.
3. Fill in `site/measured.json`. `scoreboard.date` and `scoreboard.head` are copied from the new `scoreboard.json`; they are your sign-off that this run is the one to publish.
4. Generate, bake, check and build:

```sh
cd site
node scripts/measured.mjs
python3 bake/scenes.py speed memory
node scripts/measured.mjs --check
pnpm test
pnpm run build
```

The bake needs numpy, scipy and Pillow, which this MacBook's `python3` has.

## Manual inputs

Each block in `measured.json` also takes `source.date` (ISO, after 2026-12-08), `source.commit` and `source.command`.

| Field | What to measure | How it was measured last (`docs/progress/v02-bench.md`) | Published now |
| --- | --- | --- | --- |
| `idle_memory.kicad_mb`, `kelvin_mb`, `runs` | Working set with the Jetson AGX Thor board open and no view: `pcbnew` and `kelvin mcp`. Median of the runs. | PC, `C:/kelvin-build/tmp-v02-bench/mem.sh` | 594, 240, 3 |
| `mcp_tools.default`, `full` | Tools in `tools/list`, without and with `--full-tools` | `echo '[]' > calls.json; python3 tools/ax/mcp_session.py --kelvin <kelvin> --calls calls.json`, then add `--flag=--full-tools` | 4, 679 |
| `frame_cpu.ms` | Median CPU time of a pan and zoom frame | Mac mini M4, 2880x1800, `kelvin-app --script <script> --trace` (the script's name is not recorded) | 2.8 |
| `rust_lines.count` | Rust lines in `crates/`; the page rounds to the nearest thousand | `git ls-files 'crates/*.rs' \| tr '\n' '\0' \| xargs -0 cat \| wc -l` (913,227 on 2026-12-16) | 858,000 |

`frame_cpu.ms` is not the "pan frame CPU" row of `cargo xtask bench-app` (10.9 ms in the 2026-11-29 run). Use the same method as before or change the sentence.

## Where the numbers are

| Place | Values | Updated by |
| --- | --- | --- |
| Speed heading, six race rows, footnote | job count, seconds, multipliers, CPU, date, runs, machine load | generator |
| Speed chart and tooltips (`every.json`) | 140 rows | generator |
| Notes for jobs KiCad did not finish | timeout, Kelvin seconds | generator |
| Chart positions (`every-layout.json`) and the `speed`, `memory` slab images | bar lengths, square sizes | `bake/scenes.py` |
| Memory section | idle pair and factor; three job peaks | manual input; scoreboard |
| Agents section | full and default tool counts, Gerber multiplier and two terminal times | manual input; scoreboard |
| Views sentence | 2.8 ms | manual input |
| FAQ | line count | manual input |
| `copy.json` `alts` (unused headlines, still shipped in the bundle) | job count, median speedup, median memory saving, one memory peak, tools, lines | generator |
| `seo/llms-full.txt` | method paragraph, six-row table, tool counts | generator |
| Static HTML for crawlers | same as the page, rendered from `copy.json` | build |
| JSON-LD, `index.html` meta, `seo/llms.txt`, `sitemap.xml` | no measured values | |

`measured.provenance.json` records the scoreboard's SHA-256, date, commit, CPU, run count, load and command, plus your manual inputs. Commit it with the content.

## When it stops

- A Kelvin job fails or is not faster than KiCad. The page says "Faster on all".
- Kelvin uses more memory than KiCad on the idle pair or a published peak.
- The run is the 2026-11-30 one, is a cut or reuses rows, differs from your sign-off, or lacks a published row.
- A sentence lost the number's usual wording. The generator edits only the number inside your copy, so update the pattern in `measured.mjs` if you rewrite that part.

A new job name also needs an entry in `src/content/every-ops.json`.

The memory stop is likely to matter: the 2026-12-08 loaded run measured ERC at 190 MB and netlist export at 178 MB against 100 and 110 MB on the page (`v02-bench.md`). Those still beat KiCad, so the page would update, with a smaller gap.

## Not covered

- **`public/og.png`** reads "7x faster on KiCad's own boards." under "KiCad, reimagined.", while the page headline is "PCB design, reimagined." I found no source for the image in the repo. Re-export it after the rerun, or drop the number from it.
- **The agents animation** ("Route the DDR bus and match the lengths", "Checks pass") is a written illustration with no recorded run behind it.
- **Outside `site/`:** `README.md`, `.github/assets/speed-*.svg` and `docs/launch/` carry their own copies.
- **Fixed facts** stay hand-edited: 11 importers, six views, KiCad 10.0.8, glibc 2.35, 1357.77 K.
- **Screenshots** used by the page carry no benchmark figures. `shots/checks.webp` shows "Completed in 1.41 s", and I found no reference to it in the page code.
- `site/dist/` is old build output.

## Check by eye after baking

Look at the speed race, the chart and a tooltip, the memory section and the agent terminal at 1440 and 390 px. The memory section's small square starts to overlap the job table when Kelvin's idle memory passes about 60 % of KiCad's (40 % now).

## Verified here (2026-12-16)

- Fed the 2026-11-30 scoreboard and the published manual values, `derive` reproduces `copy.json`, `every.json` and `llms-full.txt` with no differences.
- A rehearsal in a scratch copy, with that run relabelled as 2027-01-01, wrote the files and passed `--check`. Only the dates changed.
- `node --test`: 3 passed. Each test failed when the line it guards was broken.
- `tsc --noEmit` passed. The layout function returns the committed `every-layout.json` (bake times aside).
- Not run: a bake, a Vite build, a browser, or a new benchmark.
