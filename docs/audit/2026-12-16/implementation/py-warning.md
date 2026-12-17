# M-PY-08: `kelvin plugin test` warns of raising `pcbnew` calls

## What changed

For a Python plugin, the test report has `pcbnew_warnings`: a note and one line per call, such as `p.py:11: pcbnew.PCB_TABLE.Autosize raises NotImplementedError: PCB_TABLE.Autosize needs text metrics: not provided`. The warning is advisory: `passed` and the exit code do not change. The MCP plugin test uses the same function. If the scan cannot run, the report has `pcbnew_unchecked` with the error.

| File | Change |
| --- | --- |
| `crates/ax/src/plugin_scan.py` | New. Reads source with `ast`. Nothing from the plugin is imported or run. It runs with `python -I -B`. |
| `crates/ax/src/plugin_raises.tsv` | New, generated: 179 definitions that always raise. |
| `crates/ax/src/plugin.rs` | Runs the scan and adds the report field. Two tests. |
| `crates/plugins/src/python.rs`, `lib.rs` | `python_program` is public, so the scan uses the same interpreter as the plugin. |

The scan reads `ax/ipc_docs/pcbnew_index.tsv` (not edited) for class lineage and aliases.

After a package change, regenerate the list:

```sh
python3 -I -B -c "$(cat crates/ax/src/plugin_scan.py)" --list crates/api/python/pcbnew > crates/ax/src/plugin_raises.tsv
```

## When it warns

Only when the receiver is certain: `pcbnew.f()`, a name from `from pcbnew import ...` (also `*`), `pcbnew.Class.method()`, `pcbnew.Class(...).method()`, or a variable whose every binding in the file constructs that class. A method is resolved through the class lineage, so an override that works gives no warning. No warning is given when the plugin folder has its own `pcbnew`, or when the plugin assigns an attribute of that name anywhere.

## Tests run (`python3 -B`, Python 3.14.2)

- Fixture with known and unknown receivers, a user class with `Autosize`, `str.replace`, a rebound variable, a parameter that hides a star import and a file with a syntax error: the 6 expected warnings and no other.
- The same file beside a local `pcbnew` folder: `[]`.
- The fixture of the Rust behaviour test: its expected single line.
- Two broken copies of the scanner (ambiguous bindings accepted; unknown receivers treated as `PCB_TABLE`) each gave extra warnings.
- `--list` output equals the committed TSV.
- Against the `unsupported` rows of `members/definitions.tsv` as they stood today: no listed name is outside that set.

**Not run:** no Rust build, so `plugin.rs` is not compiled and its two tests have not run. No xtask gate. No end-to-end `kelvin plugin test`.

## Gaps (missed warnings)

- Receivers from return values (`board.GetTables()[0].Autosize()`), parameters, attributes (`self.table`), containers, `getattr` and user subclasses of `pcbnew` classes.
- A class alias in a variable (`io = pcbnew.PCB_IO_MGR`), and `import pcbnew.x` forms.
- Conditional raises (`SaveBoard`, `ZONE_FILLER.Fill`) are excluded on purpose. So are bare `raise NotImplementedError` abstract hooks, `str_utf8_Map.asdict` (raises `SystemError`) and property setters.
- A call inside `try` or a dead branch still warns. Every `.py` file is read, imported or not.
- Limits: depth 3, 500 files, 1 MiB per file, 20 lines shown. Hidden folders, `venv`, `site-packages` and symlinked files are skipped.
