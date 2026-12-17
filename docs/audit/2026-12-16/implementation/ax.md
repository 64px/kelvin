# `kelvin ax`: K-AX-01 to K-AX-04, 2026-12-16

Source: `docs/audit/2026-12-16/opus/recommendations.json`, branch `v02`. Nothing was built or run on the machine that wrote this. `rustfmt --emit stdout` parses the three Rust files. Every result below is **unverified** until the PC proof runs.

## Changes

| Item | Behaviour | Where |
| --- | --- | --- |
| K-AX-01 | Without `--out`, `render` and `diff` create a new file: `kelvin-render.png`, then `-2`, `-3`. `diff` does the same for each strip (`kelvin-diff-board-2.png`). The reply prints the name used. A named `--out` still replaces the file. | `ax/shell.rs` `save_picture`, `ax/diff.rs` |
| K-AX-02 | With `--fail-on error` or `warning`, a check or region check that did not run exits **3** and prints `not checked: <reason>` on stderr. The report still goes to stdout. | `ax/shell.rs` `unread` |
| K-AX-03 | `review` takes `--fail-on`. `error` fails on findings of severity `warning`, the highest a review has. `warning` also fails on `advisory`. The counts cover all findings of the run, not only the printed page. | `ax/shell.rs` `gate_keys` |
| K-AX-04 | `setup --print` says to save `kelvin plugin api` as `kelvin.d.ts` beside `SKILL.md`. `--json` gains a `types` key with that text. | `ax/shell.rs` `setup` |

Unchanged: exit codes without `--fail-on` or with `never`, the `check` thresholds, `--out`, the existing JSON keys, `skill()` and `workflows()`. `install.rs` needed no edit.

`ax/diff.rs` is a sibling of `shell.rs`, not a submodule. It was clean before this work. The edit is the call to `save_picture`, the `keep` flag and the import.

## Test filters and commands (PC)

New standalone file: `crates/cli/tests/ax_gate.rs`. It runs the `kelvin` binary in a temporary folder with inline boards, so it needs no corpus. The two picture tests need a GPU device.

```sh
export CARGO_TARGET_DIR=C:/kelvin-build/target-<lane> KICAD_CLI=D:/KiCad/bin/kicad-cli.exe
export TMP=C:/kelvin-build/tmp-<lane> TEMP=C:/kelvin-build/tmp-<lane>
cargo test -p kelvin-cli --test ax_gate
cargo test -p kelvin-ax --lib ax::shell
cargo test -p kelvin-ax --lib ax::diff
cargo test -p kelvin-ax --lib check_with_fail_on_error
cargo check --workspace --all-targets
cargo xtask comments && cargo xtask file-size && cargo xtask dead-pub && cargo xtask swallow && cargo xtask dup-fn && cargo xtask test-bar && cargo xtask agent-text
```

`agent-text` should pass with the pinned hash, because no pinned text changed.

## Mutations

Make one change, run `cargo test -p kelvin-cli --test ax_gate`, see the named test fail, restore.

| Test | Change | Expected failure |
| --- | --- | --- |
| `contract_check_fail_on_exits_three_when_the_drc_did_not_run` | delete `return NOT_CHECKED;` in `run` | exit 0 where 3 is wanted |
| `contract_review_fail_on_gates_on_the_severity_of_the_findings` | drop `"advisories"` from `("review", "warning")` | advisory board exits 0 where 1 is wanted |
| `contract_render_without_out_never_replaces_a_picture` | `File::create_new` to `File::create` in `save_picture` | reply names `kelvin-render.png` |
| `contract_diff_without_out_never_replaces_a_picture` | `let keep = false;` in `ax/diff.rs` | reply names `kelvin-diff.png` |
| `contract_setup_print_says_where_the_api_types_come_from` | remove the `TYPES_NOTE` line in `setup` | note not found after the registration |

## Assumptions the proof must confirm

- `(constraint no_such_constraint)` in `.kicad_dru` makes both the board and the region DRC return `unread`.
- A board with only an outline has no DRC error and no warning.
- The inline review boards give exactly one `warning` (`decoupling.missing`), one `advisory` (`power.one_pad`), and none. The test asserts these counts before it asserts exit codes.

## Limits

- Only a check that did not run exits 3. A check that ran with partial coverage, or a scoped check whose `not_checked` names the skipped whole-board rules, still passes.
- `review` has no `unread` state. A design it cannot read already exits 1.
- With two documents, each diff strip is numbered on its own, so the two suffixes can differ.
- A write that fails after the file was created leaves a partial numbered file.
- `setup --print --json` grows by about 48 KB.

## Integration needs

- `RECIPES` in `shell.rs` (installed as `kelvin-workflows.md`) still says the shell exits 0, 1 or 2. It does not mention 3, `review --fail-on` or the numbered picture names. That is agent skill text and was left alone. A later edit needs `cargo xtask agent-text --update` and a line in `docs/ax/text-changes.md`.
- CI that gated on `check --fail-on` for a board the DRC refuses now fails with 3. This is the intended change and belongs in the release notes.
- `crates/cli/tests/ax_gate.rs` is new and untracked.
