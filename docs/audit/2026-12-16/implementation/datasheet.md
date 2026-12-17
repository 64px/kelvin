# M-JS-01 and M-JS-02: datasheet path, cache and alias

State: implemented, not built or tested. The parent runs the Windows checks.

## M-JS-01

- `datasheet::load` (`crates/plugins/src/datasheet.rs`) now holds the web-address check, path resolution, PDF check and page cache. `kelvin.datasheet` and `kelvin.parts.specFromDatasheet` both call it, so one run parses a file once across both.
- `specFromDatasheet` passes the cached pages to `datasheet::interpret`.
- Removed `kelvin_engine::parts::datasheet::read`. It had no other caller and would fail `dead-pub`.

## M-JS-02

The shipped `part-import` plugin called the alias, so the alias stays as deprecated.

- `kelvin.parts.datasheet` still runs. It is non-enumerable and is gone from `kelvin.d.ts`, the recipe row and the search expectation. A TypeScript plugin that uses it now gets a type error.
- `kelvin.help('kelvin.parts.datasheet')` returns the `specFromDatasheet` entry with a `deprecated` note.
- `part-import` calls `specFromDatasheet`.

## Permissions

The `files.read` requirement, `policy.rs`, `outputs.rs` and the Unix modes of the edited files (100644) are unchanged.

The paths `specFromDatasheet` accepts have changed. They now match `kelvin.datasheet`, as M-JS-01 asks:

| Caller and path | Before | After |
| --- | --- | --- |
| Agent script, level `all`, absolute path outside the project | refused | read |
| Agent script below `all`, the same path | refused | refused, "needs level all" |
| Agent script, absolute path inside the project | refused | read |
| Plugin, any absolute path the user did not choose | refused | refused |

The inside-project absolute path skips the check for version control, history and `.kelvin` folders. `kelvin.datasheet` already behaves this way.

## Other visible changes

A missing or non-PDF file now gives the `kelvin.datasheet` error under the `specFromDatasheet` name. A missing file lists the project's PDFs.

## Verification

Ran: `rustfmt` parse of the edited Rust files, `node --check` on `prelude.js`.

Not run: any cargo build or test. The new assertions have not been seen to fail, which `AGENTS.md` requires before commit.

Parent, on Windows:

```
cargo test -p kelvin-plugins datasheet
cargo test -p kelvin-plugins reference
cargo test -p kelvin-engine datasheet
cargo xtask dead-pub
cargo xtask test-bar
```

Also run the script-search ranking gate, since one `kelvin.d.ts` entry is gone.

To see each new assertion fail:

- `the_part_reader_and_the_text_reader_share_one_parse_of_a_file`: remove the `contains_key` guard in `load`.
- `a_file_outside_the_project_needs_level_all`: remove the `level.require` line in `load`.
- `the_deprecated_datasheet_alias_still_runs_and_help_names_the_new_call`: remove the alias branch in `help`.
