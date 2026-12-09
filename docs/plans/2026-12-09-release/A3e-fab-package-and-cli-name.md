# A3e A fab package in one call, with a preflight verdict, and a CLI that names itself

| | |
| --- | --- |
| Track | Agents |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group A-2 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Ember 1.1: the pieces exist (exporters, house presets, preflight sheet); this package wires a default, a reply shape and a help text, with each step spelled out. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group A-2 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 |
| Size | M, about 600 changed lines (about 250 code, 150 docs and d.ts, 200 tests) |
| Depends on | A1a step 1 (it removes the shell recipe from the `do` description; this package adds its replacement) |
| Blocks | A5 |
| Owns | `crates/plugins/src/export/fab.rs`, `crates/plugins/src/export/mod.rs` (the `fab` registration), `crates/plugins/src/prelude.js` (`fab` alias, one block), `crates/plugins/kelvin.d.ts` (block), `crates/ax/src/cli/mod.rs` (`PROGRAM_NAME`, help head), `docs/deviations.md` (one entry) |
| Shares | `crates/ax/src/fab.rs` is read, not edited (it is the `kelvin pcb fab` command); `kelvin.d.ts` and `prelude.js` with A2b, A3a, A3b, A3c, A3d (separate blocks) |

## Outcome

- `kelvin.fab({folder})` writes a complete, plain KiCad-format package (gerbers with a job file, drill files, a BOM CSV with references, value, footprint and quantity, a position CSV) and returns the file list with sizes and a preflight verdict `ready: true|false` with the rows that decide it. No shell command, no flag memory, no `kicad-cli`.
- `kelvin.fab({house: "jlcpcb"})` keeps doing what `kelvin.export.fab` does today (house formats); `kelvin.export.fab` stays as the long name.
- `kelvin --help`, `kelvin pcb --help` and every usage line print `kelvin`, not `kicad-cli`, and name Kelvin's own commands first.

## Findings covered

| Id | Sev | One line | Anchor in the live tree (commit `fbc72a129`) |
| --- | --- | --- | --- |
| AXT-12 | S1 | Fab files were made with `kicad-cli`, not Kelvin (j1 calls 93, 94): `kelvin --help` prints `Usage: kicad-cli` (call 3) and no `do` verb said "make the fab package" | `crates/ax/src/cli/mod.rs:30` `PROGRAM_NAME = "kicad-cli"`; the verb `kelvin.export.fab({house, folder})` exists (`crates/plugins/src/export/fab.rs:6` `use kelvin_engine::fab::house::House`, `:55` house lookup, house ids `jlcpcb pcbway oshpark`) but takes only those three houses and the description steers to shell commands (`crates/cli/src/surface.rs:15`, removed by A1a step 1) |

## How the code works today

`kelvin.export.fab` is the host op of `crates/plugins/src/export/fab.rs`: it takes `{house, folder, refill, smd_only, drc, view3d}`, looks the house up (`House::from_id`, an unknown id fails with "house is jlcpcb, pcbway or oshpark", `:55-56`), defaults the folder to `fab/<house id>` (`:57`), and produces a bundle: a gerber zip, a BOM, a CPL, a preflight sheet PNG, a report JSON, and top and bottom pictures (`BUNDLE_ENDS`, `:16`). The same bundle comes from the CLI `kelvin pcb fab BOARD --preset jlcpcb|pcbway|oshpark` (`crates/ax/src/fab.rs:8`): "Each preflight row reads pass, info (a fact, not a check), warn or FAIL. DRC errors under the project's own rules..." (`fab.rs:13`). So the preflight exists in the CLI reply and in the report JSON; the code-mode reply gives `files` and the house (`:96-98`).

The plain KiCad files (what task 7's recipe and j1's call 93 made) are the ports of `kicad-cli pcb export gerbers`, `drill`, `pos` and `sch export bom` in `crates/ax/src/cli/` (dispatch `crates/ax/src/cli/pcb.rs`, `sch.rs`; Kelvin's binary answers `kelvin pcb export gerbers ...`). They are reachable from a script only as shell commands; a script has no file system (`policy::refusal`, `crates/plugins/src/policy.rs:148`).

`PROGRAM_NAME` is the program name that the ported argument parser prints in `Usage:` lines (`crates/ax/src/cli/mod.rs:30`; `argparse.rs` is the port of KiCad's argparse).

## Work, in order

1. **Plain package: `kelvin.fab({folder, ...})`.** In `crates/plugins/src/export/fab.rs` add a house value `"kicad"` (the default when `house` is absent) that produces KiCad's own files in `folder` (default `fab`):
   - gerbers for the board's enabled copper layers, mask, paste, silkscreen and `Edge.Cuts` (the same layer list KiCad's plot dialog defaults to), plus the job file, through the engine's plot functions (the host calls into the same code as `kelvin pcb export gerbers`; find it with `rg -n 'fn export_gerbers\|ExportPcbGerbers' crates/ax/src crates/engine/src/core`);
   - drill: Excellon, PTH and NPTH in separate files plus a drill map PDF is not wanted: files only;
   - `bom.csv`: fields `Reference,Value,Footprint,Quantity`, grouped by Value and Footprint, no reference ranges (the same arguments as KiCad's `sch export bom --fields 'Reference,Value,Footprint,${QUANTITY}' --group-by Value,Footprint --ref-range-delimiter ''`; put the exact argument set in one constant with a name, not a prose recipe);
   - `cpl.csv`: positions, millimetres, both sides in one file (KiCad `pcb export pos --format csv --units mm --side both`).
   Files go through `crate::outputs::write` (confinement to the project folder, `crates/plugins/src/outputs.rs`), as the house bundle does.
2. **The reply.** For both the plain package and house packages return at most 1.2 KB:
   ```
   house: kicad
   folder: fab
   files[9]{path,bytes}: fab/x-F_Cu.gtl,48210 ...      (names shortened to the part after the folder; at most 12, then files_more)
   ready: false
   preflight[5]{check,status,detail}:
     drc,FAIL,"3 errors, 0 unconnected (first: clearance at 112.4,98.1)"
     erc,pass,"0 errors"
     parity,pass,
     outline,pass,"closed, 30 x 45 mm"
     house_limits,info,"min track 0.15 mm, min drill 0.3 mm"
   next: ["render {violation: 1}"]
   ```
   `ready` is true only when no row is `FAIL`. Rows: `drc` (errors, unconnected; DRC run with the project's own rules after a zone refill unless `refill: false`), `erc` (when a schematic exists), `parity` (schematic against board), `outline` (closed, size), and for a house the limits rows the CLI already produces (`crates/ax/src/fab.rs`: read how the `report.json` rows are built and reuse the same function; do not duplicate the checks). When a check could not run, the row is `FAIL` with "not checked: <why>", never `pass` (checklist E3). The existing house reply keys (`house`, `files`, `would_write`) stay; add `ready` and `preflight` to it.
3. **`kelvin.fab` alias.** In `prelude.js`, `kelvin.fab = (opts) => kelvin.export.fab({ house: "kicad", ...opts })`. In `kelvin.d.ts` add the block with the argument list `{house?: "kicad"|"jlcpcb"|"pcbway"|"oshpark", folder?, layers?, refill?, drc?, smd_only?}` and one example; keep `kelvin.export.fab`'s block and say it is the same call. `dry_run` is `preview` as for every export (`would_write`).
4. **The CLI names itself.** `PROGRAM_NAME` becomes `"kelvin"` when the binary is Kelvin's (the library `kelvin_ax::cli` is used by the `kelvin` binary only: `rg -n 'PROGRAM_NAME' crates`; if another crate or `xtask` relies on `kicad-cli` in the text, compare outputs: the oracle gates compare machine output, not help text, but run `cargo xtask oracle` for the help-sensitive kinds if one exists: `rg -n '\-\-help' xtask/src`). Then `kelvin --help` lists, before KiCad's tree (`pcb sch fp sym jobset version`), Kelvin's own commands with one line each: `mcp`, `ax`, `lib`, `plugin`, `render`, `api`, `pcb fab|ibom|stitch|update|diff|place|plot|models|stackup`. The list is a constant next to `PROGRAM_NAME`; a test asserts that every first word of `main.rs`'s dispatch (`crates/cli/src/main.rs:15-64`) appears in it (guards a contract: the help may not lie about commands).
5. **Deviation entry.** The program name in usage text differs from KiCad's `kicad-cli`. Reason class: cannot exist outside KiCad's own program (the binary is not named `kicad-cli`). Write the entry in `docs/deviations.md` in the same commit, in the form of that file: Lane, Reason class, KiCad source (the `argparse` program name in `kicad-cli/command_*.cpp`; I did not open the file: read it in `D:/kelvin/ref/kicad` on the PC and name the exact file and line), KiCad does, Kelvin does (`crates/ax/src/cli/mod.rs:30`), Why (an agent that reads `Usage: kicad-cli` takes `kelvin` for KiCad's program: j1 call 3), Test, Outputs (every file and number equal; only the program name in help and usage text differs). The orchestrator decides the entry (rule 37 of `docs/briefs/lanes.md`): write it, and keep the exact port in the code until the answer if it has not come; the default is below.

## Proof

- AXT-12, before: j1 calls 3, 93, 94 (`~/kelvin-build/audit/ax-runs/j1`, `analyze.py j1 --full 3`): `kelvin --help` begins `Usage: kicad-cli`; the fab files came from `kicad-cli`. After: `kelvin --help` begins `Usage: kelvin`; `do {code: "return kelvin.fab({folder: 'fab'})"}` on a copy of `pic_programmer` writes the files and returns `ready` with its rows; paste the reply and the file list.
- Independent check of the plain package: `kicad-cli pcb export gerbers`, `drill`, `pos` and `sch export bom` with the same arguments (through `~/kelvin-build/kcli`) produce byte-identical files to `kelvin.fab` for the same board, except where the KiCad version string differs (record the diff command and its output). `cargo xtask oracle` kinds for gerbers, drill and pos already compare these exporters on the corpus; do not add another gate, run them.
- Tests under the bar of AGENTS.md "Verification": `fab_ready_is_false_when_the_drc_has_an_error_and_says_which` (guards a contract: no false "ready"; seed a board with one clearance error; break: set `ready` true always), `a_check_that_could_not_run_is_a_fail_row_and_not_a_pass`, `kelvin_help_lists_every_command_the_binary_dispatches`. Break each once.
- Regression: `cargo test -p kelvin-plugins -p kelvin-ax`; the `fab` tests at `crates/plugins/src/tests.rs:667-829` keep passing (they call `kelvin.export.fab({house: 'jlcpcb', ...})`).

## Out of scope

- House limits data and new houses (the house tables belong to the fab package of the engine).
- The `do` description text and the instruction text: A5.
- `kicad-cli` itself and the oracle's use of it (`xtask/src/kicad_cli.rs`): unchanged.

## Owner decisions

1. The usage text prints `kelvin` instead of `kicad-cli`: a deviation entry under rule 37. Recommendation: accept (the cost of the exact port is an agent that hands the user's fab job to another program, as j1 did). Default if no answer: the executor makes steps 1 to 3 and 4's help list, and leaves `PROGRAM_NAME` as it is, writing the finding under `## For the orchestrator` in its progress file.

## Dropped

None.
