# S-JS-06 and S-JS-07: namespace rows and returned types in script search

Status: edited `crates/plugins/src/reference.rs` only. No Rust build or test ran (task rule), so compilation is unproven.

## Done

- S-JS-06: the rows `kelvin.blender`, `kelvin.export`, `kelvin.panel`, `kelvin.parts` and `kelvin.sim` end with `Calls: <name>: <first sentence>` for each member. The list comes from the parsed members.
- `doc_signature` stops at `Calls: `, so these five rows still have no signature. Without the stop, `kelvin.export` would get one from the parenthesis in a member sentence.
- S-JS-07: a type row that a call returns now starts with `Returned by kelvin.a(), kelvin.b().`, generated from the return types in `kelvin.d.ts`. A type held by a returned type counts (`Violation` is inside `Report`). An indexed access such as `Report["coverage"]` does not.
- `search` and the new member list share one `first_sentence` helper.
- Two tests: `a_namespace_row_names_its_calls_and_gains_no_signature` and `a_type_row_names_the_calls_that_return_it`.

The recommendation words the line as `Returned by: ...` at the end. It is at the start and has no colon, because a compact search line shows only the first sentence and cuts it at `: `.

## Checked on the Mac

A Python port of the parser and of both additions, run over the current `kelvin.d.ts`:

- No signature of any row changes.
- No row has an empty text.
- The member lists match the names in the first test.
- `Footprint` gives `kelvin.footprints(), kelvin.footprint()`. The other expectations of the second test were compared by eye with the printed list and match.

The port is a mirror of the logic, not a run of the Rust code. `git diff --check` is clean. `rustfmt` did not run.

## Parent commands (PC)

Set `CARGO_TARGET_DIR`, `TMP`, `TEMP` and `KICAD_CLI` as in `AGENTS.md`.

```
blaze test -p kelvin-plugins reference
blaze test -p kelvin-plugins
blaze test -p kelvin-ax
blaze build --bin kelvin
kelvin ax search kelvin.blender
kelvin ax search kelvin.export
kelvin ax search type:Footprint
kelvin ax search "footprint position"
```

`the_docs_name_every_member_of_the_prelude_and_no_other` may fail for the `prelude.js` reason recorded in `jsdoc.md`. I did not check whether that still holds.

## Mutations

Run each, see the named test fail, restore.

| Change in `reference.rs` | Test that must fail |
| --- | --- |
| Remove the `list_members(&mut docs);` call | `a_namespace_row_names_its_calls_and_gains_no_signature` |
| In `doc_signature`, use `let text = &doc.about;` | `a_namespace_row_names_its_calls_and_gains_no_signature` |
| Remove the `name_returning_calls` call | `a_type_row_names_the_calls_that_return_it` |
| In `name_returning_calls`, remove the `holders.push(owner);` line | `a_type_row_names_the_calls_that_return_it` (`Violation`) |

## Limits

- The added words are indexed by search. A namespace row can now match words of its members, and ties go to the shorter name, so it can rank above a member. Type rows now match words such as `drc` and `footprints`. The search corpus tests in `crates/ax/src/ax/help_tests.rs` and `tests.rs` decide this, and they have not run.
- A compact search line for a namespace still shows only the namespace's first sentence. The member list is in the exact-name lookup, in `detail` results and in `kelvin.help`. `kelvin ax search blender` finds `kelvin.blender.open` as its own row.
- A compact line for a returned type now shows the calls in place of the type's description. The exact-name lookup shows both.
- `Place` says `Returned by kelvin.near().` because that reply echoes the input place.
- The longest namespace row, `kelvin.export`, is about 1 KB.
- `reference.rs` and `kelvin.d.ts` also hold uncommitted changes by others, which I kept. A diff of the file against `HEAD` shows more than this task.
