# SIG-UNTYPED-D-TS: typed operation declarations

State on 2026-12-16: implemented, parse-checked with `rustfmt`, not compiled and no Rust test run.

## What changed

| File | Change |
| --- | --- |
| `crates/plugins/src/operation_types.rs` | New. `declarations() -> String` and `FILE_NAME` (`kelvin-operations.d.ts`). 5 tests. |
| `crates/ax/src/ax/install.rs` | The skill install writes the companion beside `kelvin.d.ts`. One helper, `write_beside`, now installs the workflows, `kelvin.d.ts` and the companion. 1 test. |

`kelvin.d.ts` now gets a `.bak` copy when the installed file differs, as `kelvin-workflows.md` already did. Before, it was overwritten.

The generator reads `engine_docs()` for text and units, and `policy::operations()` and `PROJECT_OPS` for kinds, required arguments, enum values, file arguments and script refusal.

## What the types say

| Name | Holds |
| --- | --- |
| `KelvinCommandArgs` | Commands that `kelvin.apply` accepts, with the arguments that `sugar.rs` adds |
| `KelvinQueryArgs` | Queries that `kelvin.query` accepts |
| `KelvinPlanArgs` | Refused in a script, or takes a file the script cannot name: a `do` plan step only |
| `KelvinCommandCall`, `KelvinPlanStep` | `{command, args}` unions for a checked value |

Limits, all stated in the file header or here:

- The untyped `apply` and `query` forms in `kelvin.d.ts` accept anything, so a direct call with a wrong argument is not an error. Only an annotated value is checked.
- In a direct `kelvin.apply("item.move", {...})` the editor completes command names but not argument keys. In an annotated `KelvinCommandCall` it completes both. Making direct calls strict needs a change to `kelvin.d.ts`.
- `Json` arguments are `unknown`. Query results are `any`.
- The multiple of 100 nm on a sheet and the refusal of plain numbers from 1 to 999 on a board are comments, not types.
- Forgiving spellings (`id` for `ids`, a count as a string) are not declared.
- `PAD_ENDS` repeats `anchors::TRACK_ENDS`, which is private. `WAYPOINT_KEYS` repeats a literal in `sugar::expand_routes`; a test compares them.

## Integration

Done by the parent and seen in the tree: `pub mod operation_types;` in `crates/plugins/src/lib.rs`, and `kelvin plugin api --operations` in `crates/ax/src/plugin.rs`.

Still open, in files this task does not own:

1. `crates/ax/src/ax/shell.rs`, the "Details" paragraph of the skill. Replace `The [API](kelvin.d.ts) gives types.` with:

   ```
   The [API](kelvin.d.ts) gives types. For the arguments of one operation, search [kelvin-operations.d.ts](kelvin-operations.d.ts) for its quoted name; do not read the whole file.
   ```

2. Same file, the "For a board edit without MCP" paragraph: after "`kelvin plugin api`" add "; argument types: `kelvin plugin api --operations`".
3. `crates/plugins/src/scaffold.rs`, so local JavaScript authors get the file. Add `operation_types::FILE_NAME` to the list of names that must not exist, and in the `Runtime::Js` branch:

   ```rust
   write(operation_types::FILE_NAME, &operation_types::declarations())?;
   files.push(operation_types::FILE_NAME);
   ```

   Check for tests that compare the scaffolded file list.

## Proof still needed

```
cargo test -p kelvin-plugins operation_types
cargo test -p kelvin-ax install
```

Then type-check the real output, which only a build can produce. This catches a duplicate property or a bad name across the whole registry:

```
kelvin plugin api > kelvin.d.ts
kelvin plugin api --operations > kelvin-operations.d.ts
printf '// @ts-check\n/** @type {KelvinCommandCall} */\nconst c = { command: "item.move", args: { ids: ["R1"], dx: "1mm" } };\n' > probe.js
tsc --noEmit --allowJs --strict --target es2020 kelvin.d.ts kelvin-operations.d.ts probe.js
```

Note the file size then. It is on disk only and enters no prompt unless an agent reads it.

## Mutations

Break each line, see the named test fail, restore.

| Test | Mutation |
| --- | --- |
| `each_operation_is_declared_only_where_it_can_run` | In `declarations`, set `let script = true;` |
| `a_move_requires_its_items_and_takes_offsets_with_units` | In `type_of`, make `scalar` always `"number"` |
| `every_unit_the_type_allows_is_one_the_host_reads` | In `PREAMBLE`, change `"thou"` to `"ft"` |
| `the_waypoint_form_takes_exactly_the_keys_the_host_takes` | Remove `"net"` from `WAYPOINT_KEYS` and set its length to 4 |
| `a_script_type_declares_each_extra_argument_the_host_rewrites` | Delete the `properties.push` in the `sugar::SUGAR` loop |
| `a_users_edit_to_an_installed_type_file_is_kept_as_a_backup` | In `write_beside`, delete the `backed_up` line |

## Checked so far

`tsc` 5.9.3 (already on this Mac), with the real `kelvin.d.ts`, the real `PREAMBLE` and `EPILOGUE` strings, hand-written entries in the generator's output format, and 700 filler operations:

- Valid JavaScript passed: unit strings, `mm()`, pad names, both `board.route` forms, a plan with a Git step.
- 11 invalid values were each rejected: unitless string, missing `ids`, unknown key, bad enum, waypoints without `layer`, a Git step as a script call, a Git step without `args`, arguments on an operation that takes none, and arguments of another command.
- `Record<string, never>` for an operation without arguments made every error read `not assignable to type 'never'`. The generator emits `{ [key: symbol]: never }`, which gives the correct message.

This does not show that the Rust generator emits that format without error.
