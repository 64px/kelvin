# K-OP-DTS: strict direct calls

State on 2026-12-16: written on `v02`. `kelvin.d.ts` is type-checked with `tsc` 5.9.3 against a hand-written stand-in for the companion. The Rust is parse-checked only: not compiled, no Rust test run. The real generated companion was never type-checked.

This replaces the "untyped forms" limits and the direct-call limits in `types.md`.

## What changed

| File | Change |
| --- | --- |
| `crates/plugins/kelvin.d.ts` | Empty `KelvinCommandArgs` and `KelvinQueryArgs`, the type helpers after `interface Call`, and new `apply` and `query` signatures. Nothing else is mine. |
| `crates/plugins/src/operation_types.rs` | The companion only fills the interfaces (its `apply`/`query` overloads are gone). A command that stages files (`stages_files`) is a plan step only. Header text. 1 new test. |
| `crates/plugins/src/scaffold.rs` | A JavaScript plugin gets `kelvin-operations.d.ts`, and scaffold does not overwrite one. |
| `docs/audit/2026-12-16/strict-ts/` | `strict.ts` (with the companion) and `standalone.ts` (without). |

## Behavior

| Call | Without the companion | With it |
| --- | --- | --- |
| Literal name, direct or in a call object | any | must be declared, arguments checked |
| Name of type `string` | any | any object |
| Unknown literal name | accepted | error |

- A command that stages files (`project.create`, `sheet.add`, `design_block.delete` and so on) was declared as callable by `kelvin.apply`. `Engine::extend_draft_until` refuses it. `design_block.place` and `place_linked` stay callable.
- Arguments are now optional for a wide name and, without the companion, for any name. The prelude already sends `{}`.
- The string overload of `apply` is first. With the list form first, `tsc`'s language service offered no command names and no argument keys. With the string form first it offers both.

## Proof for the parent

```
kelvin plugin api > kelvin.d.ts
kelvin plugin api --operations > kelvin-operations.d.ts
F=docs/audit/2026-12-16/strict-ts
tsc --noEmit --strict --target es2020 --lib es2020 kelvin.d.ts kelvin-operations.d.ts $F/strict.ts
tsc --noEmit --strict --target es2020 --lib es2020 kelvin.d.ts $F/standalone.ts
cargo test -p kelvin-plugins operation_types
```

Both `tsc` runs must exit 0. Every negative line carries `@ts-expect-error`, so an accepted bad call fails the run. `--lib es2020` matters: the DOM library has its own `Report` type.

Also scaffold one JavaScript plugin and check that it holds both `.d.ts` files.

## Mutations

TypeScript, one change in `kelvin.d.ts` at a time. Observed here with the stand-in (errors in `strict.ts` / `standalone.ts`, both 0 unchanged):

| Change | Errors |
| --- | --- |
| `K extends keyof M ? unknown : never` to `unknown` | 9 / 0 |
| `KelvinArgs`: arguments always optional | 2 / 0 |
| `KelvinScriptCall`: `KelvinCall<KelvinCommandArgs>` to `Call` | 4 / 0 |
| `KelvinDynamicCall`: `command: K` | 4 / 0 |
| `KelvinName`: drop `string extends K ? unknown :` | 4 / 0 |
| `KelvinArgs`: `K extends never` | 11 / 0 |
| `KelvinName`: drop the empty-interface branch | 0 / 5 |
| Compile `strict.ts` without the companion | 27 |

Rust, not run:

| Test | Mutation |
| --- | --- |
| `a_command_that_writes_files_is_a_plan_step_and_placing_a_design_block_is_not` | `let staged = false;`, or `let staged = op.effects.contains(&kelvin_engine::core::Effect::StagesFiles);` |

## Wiring

1. `crates/plugins/src/reference.rs`, not mine. The error hint for an unreadable `apply` payload takes the first `function apply` line, which is now the string form. To keep the list form in the hint, in `signature_of` look for `function apply(calls` when `segment == "apply"`, before the general search. Without this the hint reads `kelvin.apply(command: KelvinCommandName<K>, ...args: KelvinCommandRest<K>)`.
2. `types.md` lists two open lines in `ax/shell.rs` (the skill text). Not checked again here.

## Expected failure outside this task

`policy::tests::every_engine_doc_says_the_route_the_policy_decides` should panic on a staged command: `route_of` says `Script`, and `engine_docs` now says `plan` (`needs_plan` in `engine/src/ax/reference.rs`). This is from reading the code, not from a run. `reference::operations`, `search` and `policy::similar` also still list staged commands as script commands, because they filter on `refusal()` only.

## Constraints

- A call object stored in a variable without a type has `command: string`, so it is not checked. Annotate it with `KelvinCommandCall`.
- A wrong direct call reports "No overload matches this call" with three overloads. The useful line is in the second.
- `footprint.set_equivalence_files` with `files: []` passes the host, but stays a plan step in the types, as in `engine_docs`.
- The declarations apply to a plugin only when the editor or `tsc` includes them. Scaffold writes no `jsconfig.json` and no reference line, as before. Plain `tsc` on `index.js` also reports its top-level `return`.
- `Json` arguments stay `unknown`, results stay `any`.
