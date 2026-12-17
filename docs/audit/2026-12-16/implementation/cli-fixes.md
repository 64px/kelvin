# K-CLI-06 to K-CLI-10

Status: written, not compiled or run. No test or mutation has run. `rustfmt` parses the edited files, which checks syntax only.

## What changed

| ID | Change | Files |
| --- | --- | --- |
| K-CLI-06 | `pcb update`, `pcb autoroute` and `pcb stitch` run the `do {save: true}` gate before they write. `--force` writes anyway and says why it was held. `autoroute --json` has a `written` list. | `cli/gate.rs` (new), `update.rs`, `autoroute.rs`, `stitch.rs` |
| K-CLI-07 | `plugin test` exits 3 when the script ran and adds DRC or ERC errors. `plugin run --if-clean` runs the gate and does not save when it holds: exit 3, `not_saved` in the report. | `plugin.rs` |
| K-CLI-08 | `lib import --json` prints `{imported, failed: [{number, error, code}]}`. A malformed number no longer stops the good ones in `--json` mode. | `parts.rs` |
| K-CLI-09 | `kelvin parts` is the documented name, `kelvin lib` is an alias, both help rows say LCSC. | `parts.rs`, `cli/mod.rs`, `crates/cli/src/{main,help}.rs` |
| K-CLI-10 | `pcb place -o FILE` writes the bytes that the JSON `text` holds. It refuses a `kicad_*` target. Without `-o` the JSON reply is unchanged. | `exporters.rs` |

The gate calls `do_tool::legacy_save` over `ax::call`, so it holds what `do {save: true}` holds: new errors, changed rules, parity (pads off their nets), checks that did not run, capped rules, files that no check covers, and a design that moved. It then calls `checked_save_holds`.

## Behavior changes for scripts

- `pcb update` exits 1 and writes nothing when a report row is an error. It also does so when the gate holds. An update that adds unplaced footprints adds unconnected-item errors, so it now needs `--force`.
- `pcb autoroute` exits 2 and writes nothing when the run stopped early (`--max-seconds` included) or `--require-complete` fails. A dry run that stopped early also exits 2. A gate hold exits 1.
- `pcb stitch` exits 1 when it gives up. It places no via then, so `--force` has nothing to write.
- `plugin test` exit code 3 is new. `plugin run` without `--if-clean` is unchanged.
- `lib import --json` is an object, no longer an array.

## Tests and mutations

Break each line, see the named test fail, then restore it.

| Test | Mutation |
| --- | --- |
| `contract_an_unfinished_run_writes_the_board_only_when_forced_and_json_names_the_files` | `autoroute.rs`: `.filter(\|_\| !options.force)` to `.filter(\|_\| false)` |
| `contract_update_with_a_missing_footprint_writes_the_board_only_when_forced` | `update.rs`: `if !force {` to `if false {` |
| `writers::contract_plugin_test_exits_three_on_new_errors_and_run_if_clean_does_not_save_them` | `gate.rs`: replace the `else { return Err(..) }` value with `return Ok(())`; separately, `(true, true) => ADDS_ERRORS` to `0` in `plugin.rs` |
| `writers::contract_parts_import_json_names_the_failed_numbers_beside_the_imported_ones` | `parts.rs`: delete `failed.push(..)` |
| `writers::contract_pcb_place_output_holds_the_text_of_the_json_and_never_replaces_a_design` | `exporters.rs`: `if design {` to `if false {`; separately, write `b""` |

## Proof commands for the parent

Set `KELVIN_REF`, `KICAD_CLI` and `CARGO_TARGET_DIR` as usual. Run one at a time.

```
cargo check --workspace --all-targets
cargo test -p kelvin-ax --lib -- contract_an_unfinished_run contract_update_with_a_missing autoroute stitch update
cargo test -p kelvin-ax --lib -- kelvin_help_lists_every_command help search
cargo test -p kelvin-cli --test writers
cargo test -p kelvin-cli --test help
cargo xtask comments
cargo xtask test-bar
cargo xtask dead-pub
cargo xtask file-size
cargo xtask dup-fn
cargo xtask swallow
```

The existing tests `update_given_a_project_file_writes_the_board_and_leaves_the_project_file`, `an_autorouted_board_is_saved_with_a_backup_and_reports_what_stayed_open` and `stitch_given_a_project_file_writes_the_board_and_leaves_the_project_file` are the proof that the gate lets a clean change through. If one fails, read the `nothing was written:` text first.

## Limits

- No test reaches a `pcb stitch` gate hold or give-up: the engine takes out any via that adds a violation.
- No test reaches a `pcb update` hold by the gate alone, or an autoroute run stopped by time. The gate itself is proved through `plugin run --if-clean`.
- The gate runs DRC (and ERC with a schematic) on the saved files and on the change, so the three writers are slower.
- `--if-clean` keeps only the design from being saved. Files that a plugin writes itself are written.
- `plugin test` compares error counts per rule. `--if-clean` compares violation by violation, so it can hold a plugin that fixes one error and adds another of the same rule.
- `--json` for `lib import` still reports a project that cannot be opened on stderr only.
- `pcb place -o` overwrites an existing file that is not a `kicad_*` file, as the other exports do.
- `ax/shell.rs` was outside this task. Its workflow text still says `run` saves even with new errors. Proposed: "`test` exits 3 when the change adds errors. `run --if-clean` then saves nothing."
- Errors raised by the parts engine still suggest `kelvin lib ...`, which works.
- New shell-search rows (`kelvin parts`) and changed `about` text can move search ranking and need a refresh of `xtask/checks/agent-text-hash.txt`.
