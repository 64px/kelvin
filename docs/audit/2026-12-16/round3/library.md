# R3-07: lib.create package convention, collected errors, fresh project

Date 2026-12-17. Scope kept to `crates/plugins/src/prelude.js` (library/parts/create section), `crates/plugins/src/parts.rs`, `crates/plugins/src/parts/tests.rs`. No engine edit, no guide or `kelvin.d.ts` edit, no `do_tool`/`build.js`.

**Status: the JS is proven by a node run of the real prelude text. The Rust changes and Rust tests were written without Cargo (not allowed here), so they are unbuilt and unrun. `rustfmt` parses both files. Run the commands below before merging.**

## What changed

| Need | Behaviour now |
| --- | --- |
| One package convention | Engine names stay canonical (`pitch`, `body`, `lead_length`, `type`). Every size also takes `_mm` (`pitch_mm`) and `type` also takes `kind`. Counts and flags (`pins`, `rows`, `family`, `density`, ...) take no suffix; `pins_mm` is refused with "pins is not a size so drop the _mm". |
| No guessing | `pitch` with `pitch_mm`, or `type` with `kind`, is refused even when the values are equal. No default lead sizes are invented. Type names are not case-folded. Different keys may mix spellings. |
| Independent faults together | `lib.create` collects every top-level, package and per-pin fault and throws once: `7 problems: (1) ... (2) ...`, with `error.problems` (`{path, reason, allowed?}`, the engine `Problem` shape) and `error.total`. Missing package fields are all listed (the engine says one at a time). A hint shows the matching call and the package type's fields. |
| Fresh project | `library:"Local"` on a project that does not register it now refuses with `the project does not register a library named "Local", so nothing was created`. The hint names the deliberate route (`register:true`, no `library`, no footprint names) or, for manual pads, `kelvin.lib.libraries({match:"kelvin-parts"})`. Nothing is registered or written unasked, and the success path costs nothing extra (it matches the engine refusal text after the fact). |
| `kelvin.parts.create({spec})` | Same alias and collected-error check on `spec.package`. A spec without `package` passes through untouched. The datasheet reading (`land`, no `span`) passes. |
| Long duplicate lists | New opt-in `brief:true` (register route and `kelvin.parts.create`): `written` becomes project-relative paths. Default stays absolute, as before. The `do` envelope `files` list is outside this scope and unchanged. |

Wiring: `packageKinds` table, `packaged` (alias, conflict, unknown, missing), `packageNote`, `refuse`, `createPart` at `prelude.js:162-312`; `createSpec` at `:314`; `parts.create` at `:1048`. `parts.rs:62` adds `brief` to `CreateArgs`; `parts.rs:140` and the `relative` helper rewrite `written`.

## Baseline reproduced (old debug binary `~/kelvin-build/target-tokens16/debug/kelvin`, offline, private HOME/KICAD config)

- `library:"Local"` on a new project: `no footprint library table names the library "Local"` from `footprint.new`.
- `kind` + `_mm` package: `part spec: missing field type`.
- Omitted `lead_length`: one error, `package.lead_length is required without package.land`.
- `value`: `unknown part fields: value` with the manual-pad hint.
- `register:true` reply repeats the absolute `written` list next to `files`.
- The old engine accepts 8 minimal packages and rejects removal of each field my table calls required (every one of 42 cases), and its unknown-field message lists exactly my table's keys.

## Proof

JS (run, passing):

```
node docs/audit/2026-12-16/round3/library_proof.mjs            # 9/9
node docs/audit/2026-12-16/round3/library_proof.mjs --mutate=<m>
```

Mutations, each one changed line in the real `prelude.js` text, each caught:

| `--mutate=` | Change | Result |
| --- | --- | --- |
| `alias-ignored` | `_mm` names no longer map | 5/9 |
| `conflict-allowed` | twin spellings accepted | 8/9 |
| `stop-at-first` | only the first fault reported | 7/9 |
| `silent-register` | a fresh-project failure also calls `part_create` | 8/9 |
| `brief-always` | `brief:true` always sent | 8/9 |

Rust (written, not run). In `parts/tests.rs`:

```
cargo test -p kelvin-plugins parts::tests
```

| Test | Guards | Mutation recipe |
| --- | --- | --- |
| `the_package_fields_that_lib_create_checks_are_the_ones_the_engine_reads_...` | the JS table equals the engine `Package` (known keys from serde's message, required keys by removing each from 8 valid samples) | rename `lead_width` to `lead_wdth` in the `soic` row of `packageKinds`, or drop `"ball"` from `bga`.need |
| `an_aliased_package_is_built_like_the_bare_one_...` | aliases reach the engine; a conflict writes nothing | in `packaged`, change `packageSizes.has(base) && known.includes(base) ? base : undefined` to `undefined`; or `if (given.has(name)) flag(` to `if (false) flag(` |
| `independent_invalid_fields_...through_the_script_boundary` | 7 problems, the `Detail` still deserializes with `problems` and `total` | add `problems.length = Math.min(problems.length, 1);` before the first `refuse(` in `createPart` |
| `a_library_the_project_does_not_register_is_refused_...` | the refusal text, the deliberate hint, no `libs/` or tables written, then `register:true` works | delete the `catch` block in `createPart` (the engine text returns) |
| `brief_gives_the_written_files_relative_...` | `brief` relative and existing, default absolute | delete `relative(&mut shown, &project);` in `parts.rs` |

The two existing `CreateArgs` literals in `parts/tests.rs` gained `brief: false`.

## Risky assumptions for the parent

1. The Rust side is unbuilt. Likeliest compile slips: the test helper imports (`crate::tests::{BOARD, error, go, value}` are `pub(crate)`), `detail.total` as `Option<usize>`.
2. The sandbox binary embeds the old prelude, so the new JS never ran inside QuickJS. The node proof stubs `call`, `apply`, `bad`. Syntax used (`??`, `?.`, `Map`, regex `exec`) already appears in the prelude.
3. The table is a second copy of the engine `Package` fields (`land.rs` is under edit by others). The drift test is the guard; if it goes red, update the table, not the test. A key the engine adds but the table lacks would be refused as unknown for `lib.create` and `parts.create`.
4. `error.problems` must stay in the engine `Problem` shape (`reason` is one of `unknown_key`, `missing`, `wrong_type`, `invalid_value`); a bad shape makes the sandbox drop the whole `Detail`. The uncaught-error test covers it.
5. The fresh-project match depends on two engine texts: `no footprint library table names the library "X"` and `no symbol library is named "X"`. A reworded engine message turns this back into the raw engine error; nothing breaks.
6. Error wording of `lib.create` changed (no repo test or doc quoted the old strings; `docs/audit/.../neon/README.md` does, as history).
7. Not done, outside scope: `kelvin.d.ts` needs `brief?: boolean` and a note that `package` takes `_mm` names and `kind`; the shell guide (`ax/shell.rs:515,710-723`) still shows `library:"Local"` as the first example for a new project and should lead with `register:true` there; `do {look}` dropped after `picture` (`do_tool.rs:557`) and the repeated absolute `files` list belong to `do_tool`.
8. Shared tree: `prelude.js`, `parts.rs`, `parts/tests.rs`, `land.rs` carry other agents' uncommitted edits. My edits were in-place string replacements in the library/parts section only.
