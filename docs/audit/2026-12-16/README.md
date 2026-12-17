# Agent entry points

## Integration on December 16

Run `python -B docs/audit/2026-12-16/check_inventory.py "$TMP/access.json"` after collecting the live inventory below. It checks the 900 original rows, the 182 additions, the five newly registered calls and the Python tables. It rejects missing ranks, duplicate recommendations, unknown recommendation IDs, unresolved inherited lookups and live operations, commands, script calls or IPC handlers with no review row. Attached tools are reviewed from source. The inventory cannot detect a handler omitted from both the extraction and the audit.

The review covers 1,087 entries and 128 distinct recommendations. The separate Python index lists 3,595 definitions, 218 classes and 7,132 inherited lookups. Only 147 definitions had three specific source findings. Coverage checks fill the other slots and carry a separate marker. These counts measure review coverage. They say nothing about completion or token savings.

The Windows build at `033ffd9bb` passed 95 focused app tests with 9 ignored. The tests covered recovery after Revert, restoring replaced text variables and a concurrent edit during a recovery copy. The theme scan found zero problems. The asynchronous variables path still needs a live app exercise.

With real kipy and the same Windows executable, two reads of a 3–4–5 line followed by a move and another read made three engine requests in order, `Length`, `Move`, `Length`. The two reads before the move shared an answer. A create, save, reload and save-as preserved the single track and the exact board bytes. Two separate processes reopened the same demo and each read 376 tracks. A truncated board was refused. The run produced the DRC report and both drill files. The Python source included changes made after the executable was built.

For the seeded conversion comparison, the Windows KiCad process disables interactive wx assertion dialogs. Both implementations receive all the same inputs. The first comparison found 542 mismatches, all in `ValueFromString`. Probes at the 64-bit boundary showed how KiCad on Windows rounds overflow. After matching it, 54 helpers agreed on all 243,313 cases. Separate probes showed the opaque result of `CDPoint` must retain coordinates for `KiROUND`. The Python unit tests use a stand-in for kipy and run separately from the real engine checks.

## Windows integration results

The snapshots below are private Windows build inputs made from the shared working tree. Cargo ran with the workspace target and scratch paths for the PC. The logs are under `C:/kelvin-build/tmp-v02-seat-app1/access16`.

| Snapshot | Check | Result | Log |
| --- | --- | --- | --- |
| `033ffd9bb` | App, including recovery | 95 passed, 9 ignored | `app9.log` |
| `8a625dd70` | Focused engine tests | 393 passed, 40 ignored | `eng10.log` |
| `8a625dd70` | Plugin reference tests | 5 passed | `plugins10.log` |
| `8a625dd70` | Tracked pcbnew-helpers gate | 243,313 cases across 54 helpers, zero differences | `helper10.log` |
| `431385297` | Workspace check with all targets, CLI and xtask build | Passed with warnings | `check11.log`, `build11.log` |
| `431385297` | AX library | 213 passed, 1 ignored | `ax11.log` |
| `431385297` | Agent text and file sizes | Passed | `text11.log`, `size11.log` |
| `431385297` | Exact help, names, spelling and paging | Passed | `access11.log` |

The first access run missed all 212 Python functions in JavaScript help. The host now resolves the Python entries from the same external index as shell commands and IPC, caches it for the script and tells the caller to use Python. The repeat found no missing help, no failed exact lookups across 677 operations and no wrong names or nonzero help exits on 104 CLI paths. The CLI and MCP search can look up inherited methods. The 111 table-generated shape methods now show argument types, defaults and results. The extra 75 native Python probes matched on values and exception types after normalizing line endings and excluding the native wrapper's memory-leak notices.

The local Python suite passed 76 tests with kipy stubbed. All four TypeScript fixtures passed against the generated declarations where required. The inventory checker rejected a deliberately unreviewed name in each of the seven live categories it checks. General discovery still misses requests. In snapshot `033ffd9bb`, 426 of 673 independent operation requests found the target in the first three suggestions. The separate script check found it for 58 of 72 requests on `8a625dd70`. Neither measures end-to-end model cost. Full corpus comparisons, the live app restore path, ignored tests and some mutation checks are outstanding.

## Collect the live inventory

This check takes its list of engine operations and stock CLI paths from the compiled program. It also asks a running Kelvin process for the tools it offers in each standalone MCP mode. This makes it possible to find omissions in a source review, including tools exposed under a different name. A command can have several access paths. Do not sum the columns to count distinct tasks.

## Reproduce the inventory

From the workspace root, in a disposable checkout with a dedicated build directory, run the following commands. Keep the example in this directory outside the checked-in crates. The copy lets the compiler resolve Kelvin's internal registries.

```sh
mkdir -p crates/ax/examples
cp docs/audit/2026-12-16/registry.rs crates/ax/examples/registry.rs
blaze build -p kelvin-cli --bin kelvin
blaze run -q -p kelvin-ax --example registry > "$TMP/registry.json"
python -B docs/audit/2026-12-16/access.py "$CARGO_TARGET_DIR/debug/kelvin.exe" "$TMP/registry.json" "$TMP/access.json"
```

The probe creates a throwaway project. It lists tools, reads JavaScript help for every indexed operation, asks the shell for usage and sends a misspelled tool name for each listed tool. It checks that each misspelling is absent from the session before sending it. The recovery count measures whether the intended name appears in the first 512 characters. It gives credit for a name appearing by chance in a long list, so also inspect the maximum length and the correction itself.

The probe reads the IPC dispatch arms in source. It does not perform a live IPC request or control an app. It also excludes projects, plugins and actions installed by individual users. The separate workflow replays and Rust tests must exercise real changes, permission refusals, persistence, and Undo. No model scoring or paid run is part of this check.
