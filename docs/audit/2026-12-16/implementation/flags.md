# Shell command flags in search (K-CLI-03, K-CLI-04, K-KCLI-REPORT)

Status: written, not compiled or run. `rustfmt` parses the two new files.

## What changed

- `cli/doc_args.rs` fills `Doc.args` from the KiCad command tree: visible names joined with `|`, help, metavar, choices and declared default. Empty string defaults are left out.
- It lists the flags of `sim netlist`, `sch sim` and `fab check` by hand. A test compares them with each command's `--help`.
- `shell_docs` now includes `kelvin sim netlist` and leaves out both `hpgl` commands. `sch export hpgl` is described as "Export HPGL", so the filter goes by command name.
- The `--format` argument of `pcb drc` and `sch erc` shows a JSON example and names the arrays to count. The reports have no count keys.

## Tests

Filter: `cargo test -p kelvin-ax cli::doc_args`

| Test | Mutation that must fail it |
| --- | --- |
| `contract_shell_search_offers_no_removed_hpgl_command` | in `cli/mod.rs`, delete `&& sub.name != "hpgl"` |
| `contract_shell_docs_carry_flags_and_only_real_defaults` | in `doc_arg`, delete `.filter(\|value\| !value.is_empty())` |
| `contract_the_hand_listed_kelvin_flags_match_the_help_of_their_command` | delete the `--cross` line in `kelvin_arguments` |
| `contract_every_example_in_the_shell_docs_is_accepted` | in the step example, change `--force` to `--forced` |
| `contract_the_report_keys_named_in_the_check_examples_are_in_the_reports` | in the DRC example, change `--format json` to `--format report` |

Also run `cargo test -p kelvin-ax cli:: ax::tests ax::help_tests codemode` and `cargo test -p kelvin-cli --test help`.

## Expected failures and risks

- `ax::help_tests::a_netlist_simulation_is_told_that_the_simulator_runs_the_open_schematic` should fail for the query `kelvin sim netlist` only, which is now an exact hit. The other two queries should still return `kelvin.sim.run` first with its hint.
- `ax::tests::a_search_reply_gives_one_signature_line_per_hit_and_detail_stays_within_its_budget` may exceed 1500 B on `export gerber drill bom ...`. A shell hit's compact form now carries a signature, by my estimate about 200 B more per hit. If it fails, shorten `compact` in `ax/mod.rs` for `via == "shell"`.

## Limits

- Search lines and compact detail show up to 6 optional flags, the rule in `ax/mod.rs`. The exact name lists all of them.
- Other Kelvin commands (`pcb fab`, `parts`, `plugin` and the rest) still have no `args`.
- `kelvin.help` in scripts returns only `about` for a shell command (`plugins/src/host.rs`).
- The `## Shell` recipes in `ax/shell.rs` still write `.rpt` text reports. That file was outside this task.
- `pcb export dxf` plots value text only with `--exclude-value`, as the port does. The argument now says so.
