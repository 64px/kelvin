# Named libraries for `kelvin.lib.create`

Status: implemented, **not compiled** (no builds were allowed). Syntax was checked with `rustfmt --check` (parses, only layout differences from the repo's own style). The script layer is proven with Node. The Rust tests and mutations below are for the root run.

## The shape

```js
// manual pads, one call, library created and registered
kelvin.lib.create({ library: "Local", register: true, name: "Header", reference: "J",
  pad: { size_mm: [1.6, 1.6], drill_mm: 0.8 },
  pins: [{ number: 1, name: "A", type: "passive", at_mm: [0, 0] }, { number: 2, name: "B", type: "passive", at_mm: [2.54, 0] }] })

// package form, same library
kelvin.lib.create({ library: "Local", register: true, name: "Probe", package: { type: "connector", ... }, pin_type: "passive", pins: ["A", "B"] })
```

`library` plus `register:true` is the opt-in. Nothing else changes meaning:

| call | route | changed? |
| --- | --- | --- |
| `register:true`, no `library` | kelvin-parts, `part_create` as before | no (same spec keys, same messages except the manual-pads hint) |
| `library`, no `register` | existing registered library, `apply` of `footprint.new` + `lib_symbol.from_pins` | no (only the hint after "project does not register" is longer) |
| `library` + `register:true` | **new**: `part_create` with `spec.library`, routed in `parts::create` to `parts/named.rs` | new |

I chose this over a new method because the issue statement asked for exactly this call, `register:true` already means "write files and tables now, say so in the result", and the failure hint for an unknown library can now name the route. A separate `kelvin.lib.register` was the alternative; it would have meant a second prelude entry and a second help page for a call that is always followed by the create.

## What the call does

Engine: `crates/engine/src/parts/named.rs` (`plan_named`, `NamedSpec`, `NamedReport`). Plugins: `crates/plugins/src/parts/named.rs`, entered from `parts::create` when `spec.library` is present.

1. Names: `library` is `[A-Za-z0-9_-]{1,64}`, never `kelvin-parts` in any case. `name` must survive `dialog_symbol_name` unchanged. `footprint_name` (default `name`) must survive `cleaned()` unchanged and be at most `NAME_BYTES`. Nothing is cleaned or guessed; a bad name is refused.
2. Footprint: `explicit_land` (manual pads) or `package_land` (package), the same builders as `footprint.new`, then the same footprint-checker error gate as `footprint.new` (errors by the project's severity table refuse, warnings do not).
3. Symbol: `linked_symbol`, the builder of `lib_symbol.from_pins`. Pin and pad numbers must match, or nothing is written.
4. Where it writes, all project relative: `libs/<library>.kicad_sym`, `libs/<library>.pretty/<footprint_name>.kicad_mod`, and rows `${KIPRJMOD}/libs/<library>.kicad_sym` and `${KIPRJMOD}/libs/<library>.pretty` in `sym-lib-table` and `fp-lib-table`.
5. Registration states, decided from the two project tables:
   - neither table names the library: create it. Refused if either file or folder already exists (a leftover **empty** `.pretty` folder is accepted: that is what a withdrawn run leaves), or if another table (the user's) already uses the nickname.
   - both name it with exactly the project-relative uris above, type `KiCad`, not disabled: add to it.
   - anything else (one table only, another uri, another type, disabled, a nickname that differs only in case): refused with the row quoted.
6. Conflicts refuse and never replace: the symbol name (case-insensitive, as `lib_symbol.create`), the footprint file name (case-insensitive), `replace:true`.
7. Existing `.kicad_sym` is rewritten only if re-serialising what was parsed gives the same bytes. Otherwise refused ("not in the layout that Kelvin writes"), so other symbols in it can never be reformatted or lose content. Table files are re-serialised the way `PartLibrary::table_writes` already does (rows and version are all the parser accepts, so no row is lost; the layout is normalised).
8. Writes go through `write_all` (atomic per file, rolled back in reverse on the first error), after `outputs::confined` (symlink and `.git` guard) and after `Outputs::provisional` records every path's previous bytes, so a later failing statement of the same script withdraws them (existing mechanism, same as `part_create`).
9. `preview` (`Reach.dry`) plans, runs every check and the optional picture, and writes nothing. The plan and the write are the same function, so the preview cannot disagree with the write.
10. Permissions: `FilesWrite`, the gate and the preview/agent rules of `part_create`. The gate in `host.rs` is untouched. Nothing here widens it. Note that tables are written under `FilesWrite` only, as kelvin-parts already does.
11. Engine state: before planning, `Engine::reread_library(nickname)` reloads the library tables and drops the cached library (fixes a stale manager after a withdrawn run); after the write it does the same, so `kelvin.lib.create({library:'Local', ...})` (the edit path) sees the new library in the same run. Refused first when the library has unsaved edits (`Engine::library_has_unsaved_edits`, symbol and footprint documents).

Result (same family as the kelvin-parts result, so `kelvin.d.ts` already types it): `name, library, symbol_id, footprint_id, symbol_file, footprint_folder, library_created, units, verification, notes, written` (absolute paths; `brief:true` makes them project relative). `verification` is reported, not enforced beyond the footprint-checker gate and the pin/pad match (manual pads are often deliberately unusual).

## Files touched

- new `crates/engine/src/parts/named.rs`, `named/tests.rs`
- `crates/engine/src/parts/mod.rs` (2 lines: `mod named;`, re-export)
- `crates/engine/src/core/parts_library.rs` (`reread_parts_library` now calls the new `reread_library(nickname)`; adds `library_has_unsaved_edits`)
- new `crates/plugins/src/parts/named.rs`, `named_tests.rs`
- `crates/plugins/src/parts.rs` (3 lines routing + 3 lines of `mod`)
- `crates/plugins/src/prelude.js`, `createPart` only: `named` flag, nickname checks, spec for `part_create`, hints
- two expectations changed because a call they used is now valid: `crates/plugins/src/parts/tests.rs` (`register:true, library:'Local'` became `footprint_library:'Local'`, same 7 problems) and `docs/audit/2026-12-16/round3/library_proof.mjs` (same swap, plus the manual-route hint text)
- new `docs/audit/2026-12-16/round3/named_libraries_proof.mjs`
- not touched: `host.rs` (the `part_create` op, its gate and its permission are reused), `reference.rs`, `kelvin.d.ts`, guides, recipes

## Verification done here

Script layer (`node docs/audit/2026-12-16/round3/named_libraries_proof.mjs`), real `createPart` text against stubs: 11/11. Negative controls, each a one-line change to the extracted text, all caught:

| mutation | tests failing |
| --- | --- |
| `named-ignored` | 6 |
| `any-nickname` | 2 |
| `kelvin-parts-allowed` | 1 |
| `split-libraries` | 1 |
| `pads-dropped` | 1 |
| `register-without-opt-in` | 2 |
| `silent-register-hint` | 1 |
| `kelvin-parts-spec-changed` | 1 |

`node docs/audit/2026-12-16/round3/library_proof.mjs`: 9/9 (after the two expectation edits above).

Baseline of the gap, offline with the existing debug binary (no rebuild, so it predates this change): `kelvin do proj/t.kicad_pro "return kelvin.lib.create({library:'Local',register:true,...manual pads...})" --json` is refused with `2 problems: (1) register:true needs a package ... (2) library is not used with register:true`, disk unchanged. The new path cannot run on that binary. Environment: `env -i` with private `HOME`, `TMPDIR`, `KICAD_CONFIG_HOME` under `$HOME/kelvin-build/tmp-tokens16/named-lib`, `KELVIN_OFFLINE=1`; the stock KiCad data was found automatically. The binary is 267 MB, over the 160 MB scratch limit, so the scratch "copy" is a hard link (no extra disk). Scratch holds one 3 KB board and the link.

## Not verified (needs the root build)

Everything Rust. In particular, the likeliest compile faults, in order: the `use crate::...` paths in `named.rs` (copied from neighbours: `Severity`, `BoardDesignSettings`, `Board`, `LibraryKind`, `run_checks`), the `Display` bound on the symbol-library parse error in `existing_symbols`, and `let`-chains in `plugins/src/parts/named.rs` (edition 2024, already used in `parts.rs`).

Tests that rest on an assumption I could not run:
- `the_registered_library_takes_the_existing_edit_path_afterwards` and `a_library_with_unsaved_edits_open_in_the_editor_is_not_written_under`: assume the `Apply` run leaves the edit-path library documents unsaved (modified). If the run saves them, the second test is wrong, not the code.
- `a_run_that_fails_after_the_call_...`: assumes `Outputs::withdraw` runs on a script error in `go` (it does in `run.rs`).
- Pad `pos` of `2_540_000` assumes `explicit_land` leaves pad coordinates untouched.

## Mutations to run (one line each, restore after)

| # | file | change | test that must fail |
| --- | --- | --- | --- |
| 1 | `engine/src/parts/named.rs` | `if symbol_name_in_use(&symbols, name) {` to `if false {` | `a_name_that_exists_is_never_replaced_and_nothing_changes` |
| 2 | same | `if taken {` to `if false {` | same test (footprint cases) |
| 3 | same | in `check_nickname`: `library.eq_ignore_ascii_case(LIBRARY_NICKNAME)` to `false` | `a_nickname_is_a_plain_file_stem...`, `a_name_that_leaves_the_libs_folder...` |
| 4 | same | in `check_file_name`: `cleaned(name) != name` to `false` | `a_footprint_name_that_the_file_system...`, `a_name_that_leaves...` |
| 5 | same | `if symbol_file.symlink_metadata().is_ok() \|\| !free_folder(&folder) {` to `if false {` | `files_the_project_did_not_register_are_not_adopted...` |
| 6 | same | `Some(row) if row.uri == uri && row.library_type == "KiCad" && !row.disabled` to `Some(_)` | `a_nickname_that_a_table_points_elsewhere...` |
| 7 | same | `if symbol_registered != folder_registered {` to `if false {` | same test |
| 8 | same | `if write_symbol_lib(&parsed) != text {` to `if false {` | `a_library_file_that_kelvin_would_reformat_is_left_alone` |
| 9 | same | delete the `table_write` pushes (`if !registered { ... }`) | `manual_pads_in_a_named_library_write_the_pair...` |
| 11 | `plugins/src/parts/named.rs` | `if reach.dry {` to `if false {` | `a_preview_plans_the_part_and_writes_nothing...` |
| 12 | same | delete the `written.provisional(OP, &write.path)?;` loop | `a_run_that_fails_after_the_call_takes_the_files...` |
| 13 | same | delete the first `engine.reread_library(&spec.library);` | same test (the retry hits a stale library manager) |
| 14 | same | delete `if engine.library_has_unsaved_edits(...) { ... }` | `a_library_with_unsaved_edits...` |
| 15 | same | delete `confined(engine, OP, &planned.writes)?;` | none (needs a symlinked `libs`; see limits) |
| 16 | `plugins/src/prelude.js` | `const named = register === true && library !== undefined;` to `const named = library !== undefined;` | `register-without-opt-in` in the Node proof |

## Remaining limits

- Docs not edited by request. Wording to add where `kelvin.lib.create` is described (`kelvin.d.ts` doc comment, `shell.rs` parts guide): "To create a new named library in this project, add `library:"Local", register:true` to a manual-pad or package call; it writes `libs/Local.kicad_sym`, `libs/Local.pretty` and both table rows now, refuses an existing symbol or footprint, and a `do` preview writes nothing. Omit `register` to add to a library the project already registers." The typed return union in `kelvin.d.ts` already fits. The line "For an existing library replace `register:true, brief:true` with `library:"Local"`" in `shell.rs` stays true.
- One nickname for the pair: `footprint_library` must be omitted or equal `library`. Different symbol and footprint library names go through the existing registered-library route.
- No replace, no linking an existing footprint, no adoption of an existing unregistered `libs/<name>` files, no global (user) tables. By design.
- Refusing a `.kicad_sym` that Kelvin would reformat means older or hand-formatted libraries need one save in the symbol editor first. Text-splicing the new symbol in would lift this; not done to keep other symbols byte-identical without a compiler to test it.
- After a withdrawn run the engine's library manager still holds the withdrawn rows until the next library call (the named path reloads it first); other library commands in the same session can still list the withdrawn library. Empty `libs/` and `libs/<library>.pretty` folders stay behind (the next named call accepts them).
- `pin1_mark_mm`, `shape` and `picture` pass through but have no Rust test of their own; `confined` against a symlinked `libs` has none either (needs a symlink fixture).
- `kelvin.parts.create({spec:{library:...}})` reaches the same function, since the route is on `spec.library`; it validates identically. `kelvin.parts.create` is documented only for the kelvin-parts library, so this is an undocumented alias.
- The MCP `do` with `save:true` is unaffected: the files are written directly, as for kelvin-parts, and survive a refused save ("direct file outputs such as registered libraries can survive a refused save" in `kelvin do --help`). A `preview:true` do writes nothing.
