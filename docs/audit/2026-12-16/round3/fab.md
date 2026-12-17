# R3-05 fab check: one reply that says what is missing, unverified or wrong

Status: implemented, **not compiled and not run** (no cargo allowed). Every changed file was parsed with `rustfmt --edition 2024` from stdin, which proves syntax only. The root build must run the commands under "Proof to run".

Source of the finding: `docs/audit/2026-12-16/round3/neon/README.md` F-03 (R3-05) and `findings.json`. No trial data, task or transcript was read. The only probe was the old debug binary `~/kelvin-build/target-tokens16/debug/kelvin` on a scratch project, `KELVIN_OFFLINE=1`.

## Behaviour after the change

`kelvin.fab.check`:

| Input | Reply |
| --- | --- |
| nothing | compact (new default): `files` lists only flagged files, `other_files` counts the rest |
| `compact: true` | same as the default |
| `compact: false` | the full reply, unchanged from before |
| `all_files: true` (new) | the full reply, and per-problem file lists are uncapped |
| `compact: true` with `all_files: true` | refused as `bad arguments` ("opposite replies") |

New fields, all additive:

- `problems[].files` (and `files_more`): the files a problem is flagged on, copied from the existing per-file flags. Capped at 8 in the compact reply, uncapped with `all_files`. Problems that name a layer rather than a file (`copper_layer_missing`) carry no `files`. Their `detail` already names the expected file by sibling naming ("t-B_Cu.gbl").
- `not_checked_files` (and `not_checked_more`), compact only: the names counted by `other_files.not_checked` (README, previews, `delivery.json`), capped at 8, sorted. `other_files` is unchanged, so its counts still add up to the full list. These are not defects: `ok` and `problems` never see them.
- `unverified[]` (`what`, `why`, `fix`), only when something is unproven and no problem already says so:
  - `board_preflight`: loose files have no receipt or report; or the package has a report but no `delivery.json` receipt. `board_preflight` stays `"unchecked"`. Nothing relabels a loose export as verified.
  - `export_drc`: the export report says DRC was off.
  - A proven delivery, an unsaved or changed design, an empty folder and a failed preflight add no row, because their own problem or status already explains it.
- `folder_differs` detail now reads "N file(s) in the Gerber folder differ from the export report: changed, missing or extra", and the files are in `problems[].files`.

`ok`, `folder_check`, `zip_check`, `board_preflight`, `export_drc_run`, `drawn_layers`, every check name and every proof are untouched. Preflight, DRC, ZIP, revision, receipt and path confinement code was not edited.

CLI `kelvin fab check PROJECT FOLDER`:

- Confinement is not widened. A refusal prints `FOLDER must be inside the project folder: ...` plus `next: copy the folder into the project folder, for example as vendor-gerbers, then run: kelvin fab check PROJECT vendor-gerbers`, replacing "bad output path (kelvin.fab.check)". It prints no host path (the old link refusals printed one). The exit code stays 3.
- Text output adds `unverified <what>: <why>`, the matching `fix:` line, and `not parsed, not defects: a, b, +N more`. `--json` prints the new fields.
- No `--all-files` flag was added. `contract_the_hand_listed_kelvin_flags_match_the_help_of_their_command` in `crates/ax/src/cli/doc_args_tests.rs` requires `doc_args.rs` to list each `--flag` of the help, and that file is not mine. If you want the flag, add `Arg::flag(&["--all-files"], ...)` there and pass `all_files` through `check_fab_package`.

## Files changed (all in my ownership)

- `crates/plugins/src/export/fab_check.rs`: args, default, contradiction guard, reply assembly. Picture helpers moved out to keep the file under the 1,000-line gate (the edit would have made it 1,011).
- `crates/plugins/src/export/fab_check/anomalies.rs`: `name_files`, `unverified_rows`, `SHOWN_NAMES`; `compact()` also returns the unparsed names.
- `crates/plugins/src/export/fab_check/pictures.rs` (new): `render_gray`, `file_png`, `stacked_pictures`, `picture_folder`, moved verbatim.
- `crates/plugins/src/export/fab_check/receipt.rs`: one added assertion in a test.
- `crates/plugins/src/export/fab_check/tests/agent_reply.rs` (new) and the `mod agent_reply;` line in `fab_check.rs`.
- `crates/ax/src/cli/fab_check.rs`, `crates/cli/tests/fab_check.rs`.

Shared changes: none. `check_fab_package(engine, folder)` keeps its signature. Existing JS callers that omitted `compact` and read `files[].function`, `bbox_mm` and the like now need `all_files: true`. The two in-crate tests that did so were updated. The repo has no other such caller (`delivery.rs` reads only `ok`, `folder_check`, `zip_check`, `problems`).

## Exact edits for the root (docs, d.ts, guides)

1. `crates/plugins/kelvin.d.ts` line 788: replace "With compact:true, files lists only flagged files and other_files counts the rest. Otherwise each row gives..." with "By default files lists only flagged files, other_files counts the rest and not_checked_files names up to 8 files the checks do not parse (not defects). Pass all_files:true (or compact:false) for every row: layer, bounds in mm, drawing counts, drill sizes. Files over 64 MB are marked skipped."
2. Same file, line 789 add: "unverified lists what stays unproven and why (a loose folder or a report without delivery.json cannot prove board_preflight); fix says how to prove it. A problem's files names the files it is flagged on."
3. Same file, line 791: replace "picture defaults to false, compact to false, files to all." with "picture defaults to false, compact to true, all_files to false, files to all."
4. Same file, line 792 example: `return kelvin.fab.check({folder: "fab"})`.
5. Same file, line 794 options: `{ folder?: string; picture?: boolean; files?: string[]; compact?: boolean; all_files?: boolean }`. Return type: add `not_checked_files?: string[]; not_checked_more?: number; unverified?: { what: string; why: string; fix: string }[]`, and change `problems` to `{ check: string; detail: string; fix: string; files?: string[]; files_more?: number }[]`.
6. `crates/ax/src/ax/shell.rs:519`: "`return kelvin.fab.check({folder:"fab"})`. Read `unverified`. For new outputs combine save and deliver."
7. `crates/ax/src/ax/shell.rs:618`: the sentence "Check which layers, ZIP and board preflight were verified." becomes "Read `unverified` for what is unproven. Loose folders never prove board preflight. To check a folder outside the project, copy it into the project first." Drop `compact:true` from the examples.
8. `crates/ax/src/do_tool/text.rs:5` and `crates/cli/src/surface.rs:20`: drop `,compact:true` from the example (it is the default now; saves 13 bytes per response where the text is shown).
9. Guides `kelvin-delivery.md` and `SKILL.md` (generated from `shell.rs`, per the finding) follow items 6 and 7.

## Risk

- Default flip: callers that omit `compact` lose per-file rows. Listed above; `compact:false` restores them.
- Size: for a loose folder the compact reply grows by about 206 B (`unverified`, measured on the JSON text of the row) plus the names. It stays far under the 3.6 KB full reply, and it removes the 2 to 3 follow-up calls the finding observed. I did not measure end-to-end token counts, because nothing could be built.
- `not_checked_files` also lists files that `assembly::coverage` reads (`bom.csv`, `cpl.csv`) and a `delivery.json` that the receipt proof compares byte for byte. The list is kept identical to `other_files.not_checked` on purpose, so the count and the list agree. The field name is the existing one, and the d.ts text says "not parsed".
- Not done on purpose: running board DRC on a loose folder in the same call (`board_drc`). It would label a folder as preflighted when nothing ties those files to that board state. The `unverified.fix` points to delivery, which does tie them. External-folder reads in the CLI (the finding's item 3) stay refused per the brief. `job.run` untouched.

## Proof

Probe of the baseline binary (old behaviour, scratch project from the CLI test board):

- `kelvin fab check . fab --json` on a loose export plus a README: `board_preflight:"unchecked"`, `ok:true`, `other_files:{...,"not_checked":1}`, no name, no reason. The text view said "PASS, not fully verified" with no cause.
- `kelvin fab check . ../elsewhere`: `bad output path (kelvin.fab.check): "../elsewhere" does not stay inside the project folder`, hint `name a path inside the project folder, such as "fab/jlcpcb"`, rc 3.

New tests (written, not yet run) and the one-line mutation that should fail each:

| Test | Mutation that must fail it |
| --- | --- |
| `agent_reply::the_default_reply_is_compact_and_all_files_or_compact_false_returns_every_row` | default `brief` to false; drop the `compact:true` + `all_files:true` refusal |
| `agent_reply::files_the_checks_do_not_parse_are_named_with_a_cap_and_never_fail_the_package` | `SHOWN_NAMES` to 12; push names of non-`other` kinds; count unparsed files as problems |
| `agent_reply::a_problem_names_its_files_and_only_the_compact_reply_caps_them` | pass `None` as the limit; cap the flagged `files` list too; drop `files_more` |
| `agent_reply::a_missing_layer_names_the_expected_file_and_claims_no_file_that_exists` | attach every flagged file to every problem |
| `agent_reply::a_changed_house_gerber_is_named_on_the_folder_problem` | revert the `folder_differs` detail; drop its `flag(...)` call |
| `agent_reply::packages_without_a_receipt_say_why_their_preflight_is_unverified_and_never_pass_it` | omit the row; set `board_preflight` to `"passed"` for loose files |
| `agent_reply::an_unverified_row_is_not_repeated_when_a_problem_already_explains_it` | empty `PREFLIGHT_EXPLAINED_BY` |
| `receipt::plain_and_house_deliveries_report_the_same_proven_preflight` (one new assertion) | drop the `board_preflight == "unchecked"` condition |
| `cli::contract_a_folder_outside_the_project_is_refused_with_a_next_step_that_works` | restore the raw `failure.to_string()`; print the project path |
| `cli::contract_a_loose_folder_names_what_stays_unverified_and_the_files_that_are_not_parsed` | drop the `unverified` or `not parsed` text lines |

Two assertions rest on my reading of the code and may need a fix when first run: that the expected name in `copper_layer_missing` is `t-B_Cu.gbl` (sibling naming), and that `kelvin.fab(... jlcpcb ...)` leaves exactly one changed top-copper member in `fab/gerbers`.

Proof to run (root): `cargo test -p kelvin-plugins fab_check`, `cargo test -p kelvin-plugins receipt`, `cargo test -p kelvin-cli --test fab_check`, `cargo test -p kelvin-ax doc_args` and `cargo xtask comments`, `file-size`, `test-bar`, `dup-fn`. Then apply each mutation above once and see its test fail before keeping it (the repo's test bar).
