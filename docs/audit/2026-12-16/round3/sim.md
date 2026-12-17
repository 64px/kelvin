# R3-06: `kelvin sch sim` embedded analysis and standalone-netlist refusals

Status: code and tests written, **not compiled or run** (no Cargo allowed in this task). Syntax of all six files was checked with `rustfmt --emit stdout`; types, borrows and the new tests need the root build. Before-state evidence below comes from the existing debug CLI.

## What changed

All edits are in `crates/ax/src/cli/`. No guard was weakened. `crates/plugins` was not touched (nothing needed sharing).

| File | Change |
| --- | --- |
| `sim.rs` | `--signal`, `--brief`, `--at`, `--cross` no longer need `--command`. With no `--command`, `resolve()` takes the schematic's directives through `sch_text_sim_command`, the function JS `kelvin.sim.run` and the engine's empty-command path already use. Exactly one analysis line: it runs, and stderr says `Simulation command from the schematic: <line>`. None or several: error naming the `--command` to give. The readout (`--brief/--at/--cross`) and `--fourier` checks are built against the analysis that will run, so a mismatch is refused, not summarized. An explicit `--command` is untouched and wins. `--workbook` combined with `--command`, `--signal` or a readout flag is refused (it was silently ignored). A blank `--command` is refused (it read as "missing"). HELP text updated. |
| `sim_netlist.rs` | Refusal text only. Device lines (`D1`, `Q1`, `X1`, ...) and `.model/.subckt/.ends/.param/.func/.global` name the schematic route `kelvin sch sim FILE.kicad_sch --signal 'V(/net)' --brief`. `.control/.endc/.include/.inc/.lib/.csparam/.osdi` say they can read files or run programs and give **no** alternative. Other dot lines say what is accepted and "Remove it". The accepted-line set, the `line N:` prefix and exit code 3 are unchanged. HELP gains one paragraph on parts that need a model. |
| `doc_args.rs` | Shell-doc text for `--command`, `--signal`, `--brief/--at/--cross`, `--workbook`; one extra example (`kelvin sch sim --signal ... top.kicad_sch`). |
| `doc_args_tests.rs` | Example count 8 to 9 (the new example). |
| `sim_tests.rs`, `sim_netlist_tests.rs` | New contract tests below. One expectation changed: `need --command and --signal` is now `need --signal`. |

Error exit codes: embedded-analysis and readout/fourier mismatches exit 1 (`ERR_ARGS`), as `--signal: needs --command` did. Run failures stay 2.

## Evidence before the change (debug CLI, `KELVIN_OFFLINE=1`, isolated HOME/TMPDIR/XDG_CONFIG_HOME, `KELVIN_NGSPICE=/opt/homebrew/lib/libngspice.dylib`, fixtures copied from the KiCad demos into the scratchpad)

| Probe | Result |
| --- | --- |
| `kelvin sch sim sallen_key.kicad_sch --signal 'V(/lowpass)' --brief` (schematic holds `.ac dec 10 1 1Meg`) | rc 1, `--signal: needs --command ...` |
| Same, `--command '.ac dec 10 1 1Meg'` | rc 0, `peak 0.999983 V at 1 Hz, half power rising none, falling 1020.99 Hz` |
| MCP `--level all`, `kelvin.sim.run({signals:["V(/lowpass)"], brief:true})` | `command: .ac dec 10 1 1Meg`, `peak: 0.999983`, `half_power_falling: [1020.99]`. Same numbers: this is the target for the inferred run. |
| `--workbook /nonexistent.wbk --command ... --signal ... --brief` | rc 0, workbook silently ignored |
| `--command '' --signal ...` | rc 1 with the misleading "needs --command" |
| `kelvin sch sim rectifier.kicad_sch --command '.tran 1u 10m' --signal 'I(D1)' --brief` | rc 0, real numbers: the named alternative works for a diode circuit |
| `kelvin sim netlist diode.cir` (`D1`, `.model`) | rc 3, `line 4: 'D1' is refused: only R, C, L, V and I elements are accepted`, no pointer |
| JS on a schematic with two directives (`.tran` and `.ac`) | runs the joined text `.tran 1u 1m\n\r\n.ac ...` and returns a TRAN result for the lowpass signal. The second analysis is dropped without a word. |
| `kelvin sch sim two.kicad_sch` (no flags, same two directives) | runs "Analysis 1 - TRAN" only, same silent pick |
| JS with no directive | `The schematic has no simulation command.` with hint `pass command ... or add a simulation directive` (good) |
| MCP default `--level project` | refusal hint says only to restart with `kelvin mcp --level all` (`reason: permission`, `stop: only the user can grant this access`) |

So the "same semantics as JS" are: use `sch_text_sim_command`. JS is itself ambiguous with two directives; the CLI is stricter on purpose (asks for `--command`) rather than copying a silent pick.

## Constraints kept

- `shell_allows_programs("kelvin sch sim")` and `("kelvin sim netlist")` run exactly where they did. `KELVIN_LEVEL` below `all` still refuses.
- Standalone netlists: same accept list, same 64 KB / 100 element / point / cycle caps. No directive was added to the accepted set. The `.control/.include/.lib` hints deliberately omit any "use a schematic" advice, because a schematic run also reads those lines under the same level-all guard.
- Schematic directives that are not analyses (`.control`, `.options`, `.model`) are not counted as ambiguity; they flow into the netlist as before (this is existing behaviour of `sch sim`, e.g. sallen_key holds a `.control` text box; unchanged here and worth a separate look).
- Nothing suggests lowering a level or bypassing a permission.

## New tests (all `crates/ax/src/cli`)

`sim_tests.rs`
- `contract_a_signal_needs_no_command_and_its_readout_waits_for_the_schematic_analysis`
- `contract_a_workbook_or_an_empty_command_is_never_silently_ignored`
- `contract_the_one_embedded_analysis_is_found_and_the_explicit_command_wins` (writes a minimal `.kicad_sch` with text items to a temp dir)
- `contract_no_embedded_analysis_or_several_ask_for_an_explicit_command_with_its_syntax`
- `contract_a_measurement_option_is_checked_against_the_analysis_that_will_run`
- the `contract_a_summary_the_run_cannot_answer...` table gained `--brief` alone and `--at 1k` alone.

`sim_netlist_tests.rs`
- `contract_a_refused_device_or_model_names_the_schematic_run_and_a_refused_program_does_not`

None needs ngspice. The temp-schematic tests assume a bare `(kicad_sch ... (lib_symbols) (text ...))` loads through `with_netlist` the way the bare file in `doc_args_tests.rs` loads for `sch erc`; if it does not, add the minimum the loader asks for to `schematic()`.

### Mutation recipes (one line each; the named test must fail, then restore)

| Mutation | Fails |
| --- | --- |
| `sim.rs` `parse`: re-add `if !args.signals.is_empty() && args.command.is_empty() { return Err("--signal: needs --command".into()); }` | `contract_a_signal_needs_no_command...` |
| `resolve`: `if !args.command.is_empty()` to `if false` (embedded wins) | `contract_the_one_embedded_analysis...` |
| `embedded_command`: change the `several =>` arm to `Ok((command, several[0].clone()))` | `contract_no_embedded_analysis_or_several...` |
| `embedded_command`: drop `SimType::Fft`/`.filter(is_sim_command)`, or make `[]` return `Ok((command, String::new()))` | `contract_no_embedded_analysis_or_several...` or `...embedded_analysis_is_found...` |
| `resolve`: build the readout from `""` instead of `&command` | `contract_a_measurement_option_is_checked...` |
| `resolve`: delete the `--fourier` check | `contract_a_measurement_option_is_checked...` |
| `parse`: delete the `args.workbook.is_some() && ...` block | `contract_a_workbook_or_an_empty_command...` |
| `parse`: delete the blank-`--command` check | `contract_a_workbook_or_an_empty_command...` |
| `sim_netlist.rs`: append `{SCHEMATIC_RUN}` to `RUNS_PROGRAMS` | `contract_a_refused_device_or_model...` |
| `sim_netlist.rs`: drop `{SCHEMATIC_RUN}` from the `.model` arm or from `element()` | `contract_a_refused_device_or_model...` |
| `doc_args.rs`: delete the extra example | `contract_every_example_in_the_shell_docs_is_accepted` (count 9) |

## Proof the parent should run after building

```sh
export CARGO_TARGET_DIR=<stream dir>
cargo test -p kelvin-ax --lib cli::sim
cargo test -p kelvin-ax --lib cli::doc_args
cargo test -p kelvin-ax --lib cli::sim_netlist
cargo xtask comments        # no comments were added
cargo xtask file-size; cargo xtask dead-pub; cargo xtask dup-fn; cargo xtask swallow
```

Then, with `KELVIN_OFFLINE=1`, isolated `HOME`/`TMPDIR`/`XDG_CONFIG_HOME`, `KELVIN_NGSPICE=/opt/homebrew/lib/libngspice.dylib`, on copies of the demos:

| Command | Expect |
| --- | --- |
| `kelvin sch sim sallen_key.kicad_sch --signal 'V(/lowpass)' --brief` | rc 0, stdout byte-identical to the explicit `--command '.ac dec 10 1 1Meg'` run (`peak 0.999983 V at 1 Hz ... falling 1020.99 Hz`), stderr `Simulation command from the schematic: .ac dec 10 1 1Meg` |
| same with a copy that also holds `.tran 1u 1m` | rc 1, `2 simulation directives ('.tran 1u 1m', '.ac dec 10 1 1Meg')` and `Choose one, such as --command '...'` |
| same with the `.ac` text item renamed to a note | rc 1, `no simulation directive`, `--command '.tran 1u 10m'` |
| `... --signal 'V(/lowpass)' --fourier 'V(/lowpass)' 1k` on sallen_key | rc 1, `--fourier needs a .tran analysis, and the analysis is the schematic's '.ac dec 10 1 1Meg'` |
| `... --command '.tran 1u 1m' --signal ...` on the two-directive copy | runs the explicit transient (precedence) |
| `--workbook x.wbk --signal 'V(/out)'` | rc 1, `cannot be combined` |
| `kelvin sim netlist diode.cir --signal 'V(out)' --brief` | rc 3, message holds `kelvin sch sim FILE.kicad_sch --signal 'V(/net)' --brief` |
| netlist with `.include /etc/hosts` or `.control` | rc 3, `run programs`, no `sch sim` |
| `KELVIN_LEVEL=read kelvin sch sim ... --signal ...` | still `needs level all`, rc 1 |

`docs/audit/2026-12-16/round3/neon/probe.py` section 5: `r_sch_nocmd.returncode == 1` becomes 0, so `R3-06.reproduces` flips to false; the `nc07` control (`.include` and `.control` refused, rc 3) must stay true.

## Edits the parent still has to decide (shared files, not touched)

1. `crates/engine/src/ax/recipes.tsv` rows 40 and 41, and `crates/ax/src/ax/shell.rs:760` (the `kelvin.sim.run` paragraph): add "`--command` is optional when the schematic holds one simulation directive" so agents drop the extra guess. The shown commands stay valid.
2. `crates/plugins/src/sim.rs` (JS): reject two or more analysis lines the way the CLI now does (today it silently runs the first). Cleanest is to move `embedded_command` into `kelvin_engine::sim::simulator::circuit_model` and call it from both. Its refusal would reuse the JS `Failure` hint `pass command, such as ".tran 1u 5m"`.
3. MCP default-level refusal (`crates/plugins/src/policy.rs:102`, hint text around it): the audit asks it to name the shell route. The current hint says only that the user must restart with `--level all`, and `stop` says only the user can grant it. `access_hint` in `ax/mod.rs:575` already advertises the shell route in discovery. If the parent adds it to the refusal, keep it as an alternative the user may choose, never as a way around the session level, and note the shell route is itself refused under `KELVIN_LEVEL` below `all`.
4. Workbook path with two directives (`kelvin sch sim two.kicad_sch`, no flags) runs only the first analysis as "Analysis 1". Same family, different code (`engine .../workbook.rs` `init_workbook`); out of this scope.

## Limits

- Not compiled, not run. All behaviour claims about the new code are from reading the engine paths (`sch_text_sim_command`, `simulate`'s empty-command branch) and from the before-state runs above.
- Inference chooses the analysis from text items only, as JS does. A project workbook with its own tabs is ignored when `--signal` is given (JS does the same); `--workbook` plus `--signal` is refused.
- The stderr provenance line is a decision: stdout stays byte-identical to an explicit run. Move it to stdout if agents only read stdout.
