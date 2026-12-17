# CLI discovery fixes

Status: written, not compiled or run. The task allowed no builds. `rustfmt` parses the edited Rust files, which checks syntax only.

## What changed

| Gap in `baseline.md` | Change |
| --- | --- |
| 18 `--help` requests exit with an error | `crates/cli/src/help.rs` answers help before any command is dispatched. |
| Root and group usage names `kicad-cli`; nested usage names a partial path | Help prints `kelvin <full path>`. A refused command line prints the same path. `cli::execute` is unchanged, so the `kicad-cli` parity paths stay. |
| `pcb drill` and `pcb render --studio` show the plain KiCad help | Their help names `--drill-offset`, `--gerber-format-unset` and the studio options. |
| Groups hide Kelvin commands | Group and leaf help list the matching entries of `KELVIN_COMMANDS`. `fab --help` lists `fab check`. |
| Root list misses commands | Added `pcb export pcb3d`, `pcb export glb --studio`, `pcb render --studio`, `sch sim`. |
| `mcp --attach --help` shows the parent help | It has its own help. The argument is a port, not a session name. |
| Shell search misses Kelvin commands | `shell_docs` adds `KELVIN_COMMANDS`, except `ax` and `sim netlist`. |

Plugin help comes from the usage text of `plugin.rs`, so `api [--operations]` appears there.

Usage constants became `pub` in `parts.rs`, `cli/api.rs`, `preview.rs`, `plot.rs`, `update.rs`, `studio.rs` and `exporters.rs`. `exporters.rs` gained `VRML_USAGE` for the string it already printed.

## Tests

`crates/cli/tests/help.rs` has four new tests:

- every command path answers `--help` and `-h` with exit 0, its own name, no `kicad-cli`, and an empty working folder afterwards
- group and wrapper help names the Kelvin commands and options
- refused command lines print the Kelvin path
- `kelvin ax search` finds the commands that only Kelvin has

They replace `help_works_without_a_project_or_server`, whose paths and root usage line they also check.

## Proof still owed

No test has run. No mutation has been run. Run the tests, then break each line below, see the named test fail, and restore it.

| Mutation | Test that must fail |
| --- | --- |
| delete the `["pcb", "plot", ..]` arm in `help.rs` | `contract_every_command_path_answers_help_under_its_own_name_and_writes_nothing` |
| drop the `extensions` push in `from_tree` | `contract_group_and_wrapper_help_names_the_kelvin_options_and_commands` |
| print `outcome.stdout` without `relabel` in `main.rs` | `contract_a_refused_command_line_prints_the_usage_of_the_kelvin_path` |
| delete the `KELVIN_COMMANDS` loop in `shell_docs` | `contract_shell_search_finds_the_commands_that_only_kelvin_has` |

## Limitations and handoff

- Search ranking is not verified. The new shell entries enter the pool that `ax/help_tests.rs`, `ax/tests.rs` and the `search_needs_*.tsv` sets rank. Run them.
- `sim netlist` has no shell entry. An exact entry would rank first for `kelvin sim netlist`, which `a_netlist_simulation_is_told_that_the_simulator_runs_the_open_schematic` reserves for `kelvin.sim.run`.
- The search text changed, so `xtask/checks/agent-text-hash.txt` needs a refresh.
- The `kicad-cli` help parity check already differs at the root because of the Kelvin list. Four more entries add lines to that difference.
- `kelvin ax --help` lists `setup --print` but not `setup --install`. That row is in `ax/shell.rs`, outside this task.
- An unknown `lib` or `plugin` subcommand with `--help` still fails as a usage error.
