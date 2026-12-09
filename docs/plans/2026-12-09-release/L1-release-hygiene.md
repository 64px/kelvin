# L1 Release hygiene: small fixes and document corrections from the known-open ledger

| | |
| --- | --- |
| Track | Launch ledger |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group O-L (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Ember 1.1: every row is a small, located change with its own check. Walk the table in order. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group O-L (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 |
| Size | M, about 450 changed lines, mostly text |
| Depends on | none (O3b takes KNOWN-32 and the first-run packages take KNOWN-72 and KNOWN-73) |
| Blocks | none |
| Owns | the files named in each row |
| Shares | `README.md` has uncommitted edits by the orchestrator (the 650 to 670 change): start from the working tree, do not reset it. `crates/app/src/shell/import_sheet.rs` `dropped_file`: the shell package (SHELL-07, project drop) edits the same match; land that first, then add row 3's arm. `crates/engine/src/core/pcb_route_auto_job.rs` and `pcb_route_auto.rs`: the router packages of another writer edit these files; row 1 is six lines and must rebase onto them. |

## Outcome

- The README, the release notes and the parity ledger state numbers and states that match the code.
- A project folder copied through a Mac archive opens; a dropped file that Kelvin cannot use says so; an app autoroute no longer leaves a pour showing the fill from before the new copper.
- The ledger rows that the live tree has already closed are marked closed, with the commit or the code line.

## Findings covered

Every row below is a row of `docs/audit/2026-12-09/known-open.md` (110 rows). L1 holds the rows that are small fixes or document corrections, plus the rows the live tree shows closed. The other rows are in L2 (needs a person or a machine) or L3 (release gate and accepted limits). Together L1, L2 and L3 hold all 110 rows exactly once; O3b holds KNOWN-32 and KNOWN-72, O2a holds KNOWN-73 and O1 holds KNOWN-136's library-table part.

| id | severity | one line | current anchor (live tree, `v02`, `fbc72a129`) |
| --- | --- | --- | --- |
| KNOWN-01 | S1 | App background autoroute does not refill zones | `crates/engine/src/core/pcb_route_auto_job.rs:75` `merge_autorouted` is `take_pending_autoroute` + `keep`; `pcb_route_auto.rs:474` `autoroute` computes `stale` and calls `zone_fill`. Verified open. |
| KNOWN-60 | S2 | `._name.kicad_pro` is picked from a folder copied through a Mac archive | `crates/app/src/shell/open.rs:65` `project_file`; same filter in `project_manager/welcome.rs:123` `demo_in`, `crates/ax/src/ax/shell.rs:356` `find_project`, `crates/engine/src/vcs/*`. Verified open. |
| KNOWN-61 | S2 | A dropped file that is not understood is ignored without a word | `crates/app/src/shell/import_sheet.rs:21` `dropped_file`, final arm `_ => {}`. Verified open. |
| KNOWN-140 | S2 | README tool count and package size disagree with the release notes | `README.md:23,33,137` say 670 tools (working tree), notes say 4 tools by default; `README.md:69` says 354 MB, notes and `docs/release/0.2.0.md:134` say 700 MB (735 MB, 701 MiB). Verified open (the 650 to 670 edit is the orchestrator's, uncommitted). |
| KNOWN-141 | S3 | Notes say "about 650 (637 KB)" for 0.1 against the bench's 670 | `docs/release/0.2.0-notes.md:46`. |
| KNOWN-126 | S2 | The print-plan parity rows say `done` for code with no caller | `crates/engine/src/print/board.rs:140` `board_print_plan`, `print/sch.rs` `sch_print_plan`, `print/printer_list.rs:41` `PanelPrinterList`: no non-test caller (re-checked by grep: only their own tests). `docs/parity/11-dialogs.md:252`, `docs/parity/14-unassigned.md:205`. Verified open. |
| KNOWN-127 | S3 | The parity ledger and the handoff list built features as open | `docs/parity/14-unassigned.md` (327 lines match `partial`, `in progress` or `not started`), `docs/handoff.md` section 3. Verified open. |
| KNOWN-10 | S2 | `board.route_diff_pair` still refuses on the seeded StickHub board | `crates/engine/src/core/pcb_route_pair.rs:88` `route_diff_pair`; pair mode of the autorouter passes the bench. Refusal text only. |
| KNOWN-47 | S3 | Tool descriptions say nothing about trusted Python plugins | the `plugin` tool description in `crates/ax/src/` (grep `"plugin"` in `crates/ax/src/ax/` and the MCP tool table). Not located; row 8 starts with the search. |
| KNOWN-144 | S3 | Three refusals leave out the names the agent needs | `board.place_footprints` ("each entry names a footprint id"), `wire.connect` refusal; `render {view:"schematic"}` margins and `find({kind:'symbol'})` power symbols are not text (L3 limits). |
| KNOWN-117 | S2 | Draft follow-ups of p002: one part left here | `crates/engine/src/core/revision_cache.rs:20` (background warm-up skipped after an aborted draft). The panic-in-`look` part (`draft.rs:197`) is in package S2a (panic containment); the third part is fixed (`crates/engine/src/ax/check.rs:372`). |
| KNOWN-120 | S1 | Autosave same-second fix: two follow-up gaps never closed in writing | `5b453a445` in history; gaps named in `docs/progress/v02-orchestrator.md:218-219`. |
| KNOWN-70 | S3 | Produce PCB scene prints raw `%s` | grep of `crates/app/src` for `%s` literals finds none in user text; probably closed. |
| 2.2 #5, #6, #7, #9, #10 | S3 | Five progress or polish documents claim `done`, "nothing remains" or "the app has only the dark theme" against later notes | `docs/polish/ranked.md:95`; `docs/progress/v02-walk.md:157`; `docs/progress/v02-p011.md:52`, `v02-p012.md:84`; `docs/plans/README.md` does not exist in the repository (ledger row refers to `~/kelvin-build/plans/README.md`, outside the repo). |
| KNOWN-42, 118, 119, 142, 146 | S2/S3 | Closed in code (KNOWN-42 mostly) | see Dropped |

## How the code works today

Each row is local. The shared mechanisms are: `Commit` commands of the engine (`crates/engine/src/core/`, `commit.take_pending_autoroute`, `zone_fill(commit, args)`); the app's drop path (`shell/stage.rs:638` `.on_drop_files(...)` calls `State::dropped_files`, which calls `dropped_file` per file); the project-folder pickers; and the release documents.

## Work, in order

Run engine tests with the command of your lane brief (`cargo te <filter>`; app tests `cargo test -p kelvin-app <filter>`; rule 6 of `docs/briefs/lanes.md`). For each code row: write the check first, watch it fail, make the change, watch it pass, and under the bar of `AGENTS.md` "Verification" keep the test only if it is of one of the three kinds (each row says which).

1. **KNOWN-01, the background autoroute refills the zones.** In `merge_autorouted` (`pcb_route_auto_job.rs:75`) compute `stale` the way `autoroute` does (`!routed.changes.is_empty()` and the board before the merge has a filled zone that is not a rule area: take the board from `commit.design().pcb()` before `keep`), call `keep(commit, routed)?`, then `return zone_fill(commit, args)` when `stale`. `merge_autorouted` has `_args: &Args`: rename it `args` and pass it; check that `zone_fill` reads no key that the empty `MERGE_AUTOROUTED.args` lacks (read `zone_fill`'s argument use; if it reads `args.bool("...")` with a key not declared, declare the key or call the refill with defaults). Keep one undo step: the merge and the refill must be one `Commit`. Test, kind: pins a bug (the ledger names it): in `crates/engine/src/core/route_command_tests.rs` near line 228 add `merging_a_background_autoroute_refills_a_filled_zone`: a board with a filled GND zone and one unconnected pair, run the autoroute job, hand over, merge, assert the zone's fill no longer overlaps the new track by clearance (use the zone's `filled_polygons` against the track's clearance box). Break: remove the `zone_fill` call and see it fail. Then run `cargo te route` and `cargo xtask pcb-roundtrip` is not needed (no file format change).
2. **KNOWN-60, skip AppleDouble files.** Add `pub fn is_project_file(path: &Path) -> bool` next to `project_file` in `shell/open.rs`: extension `kicad_pro` and a file name that does not start with `._`. Use it in the four places named in the table (read each: `project_file`, `demo_in`, `find_project`, the `vcs` readers; each has its own `extension == "kicad_pro"` test; replace those tests, add nothing else). Also skip `.DS_Store` siblings if any of them is matched by an extension test (they are not today). Test, kind: pins a bug that happened (seen after a tar copy from the Mac): `project_file_ignores_appledouble_siblings` with a scratch folder holding `._x.kicad_pro` and `x.kicad_pro`; it must return `x.kicad_pro`. Break: drop the `._` test.
3. **KNOWN-61, say when a dropped file is not used.** In `dropped_file` replace the final `_ => {}` with a toast: **Kelvin cannot use this file here.** / **{name} is not a file that this view can import. Open a project with Open Project.** (`self.toast(title, detail, false)`); a file with no extension also gets it (the early `else { return }` at the top becomes the same toast). A `.kicad_pro` dropped on a window with a project open stays the shell package's decision (SHELL-07); the toast covers everything left. Do not toast for a drop that an arm handles. Test, kind: guards a contract (no silent ignore): `dropping_an_unsupported_file_raises_a_toast`. Break: restore `_ => {}`.
4. **KNOWN-140 and KNOWN-141, the numbers.** README: line 33 and line 137 say `kelvin mcp` serves 670 tools. The notes (`docs/release/0.2.0-notes.md:46`) say the default list is 4 tools and `--full-tools` brings the long list. Confirm the live counts first: `kelvin mcp --help` or the tool table (`crates/ax/src/mcp*`) and `kelvin mcp --full-tools` list length; write the confirmed numbers. Replace the sentences: line 33 "`kelvin mcp` serves four tools to Claude Code, Codex, Cursor or any MCP client; `--full-tools` lists all {N}." and line 137 likewise. Line 23 ("and 670 tools that let an agent design the board") becomes "and a four-tool agent interface (and {N} commands behind it)". Line 69: replace `354 MB` by the Windows unpacked size of `docs/release/0.2.0.md:134` after the demos of O2b are in (about 735 MB; write the figure the release packaging package measured, not a guess). Notes line 46: "about 650 (637 KB)" to "about {N} ({size})" with the measured number. Also fix `docs/progress/v02-orchestrator.md:640`'s list? No: that is a log, leave it. Do not touch the speed numbers: they are L3's.
5. **KNOWN-126, the print-plan rows.** Rows that say `done` for `board_print_plan`, `sch_print_plan` and `PanelPrinterList` become `unverified: not shown in the app` (the gardening decision of 2026-12-08 in `~/kelvin-build/gardening/decisions.md`). Search every file in `docs/parity/` for the three names and for rows whose only evidence is a test of these functions; change only the status text and keep the history text. `docs/parity/11-dialogs.md:252` and `14-unassigned.md:205` are the known two.
6. **KNOWN-127, the stale ledger.** In `docs/parity/14-unassigned.md` set to `done` the rows whose feature exists, with the evidence in the row: "jobset run runner" (`crates/ax/src/cli/jobset_run.rs`), Find Next Marker, Net Navigator (`shell/keymap.rs` rows near lines 752, 1078, 1142 and their handlers in `shell/mod.rs`), New Jobset and Open Jobset. For each, read the handler before changing the row. `docs/handoff.md` section 3 (rows 75 to 140): strike the open rows whose code exists (`crates/engine/src/import/kicad_legacy/schematic_write.rs`; `crates/api/python/pcbnew/_table.py`, `_netclass.py`, `_plotter_object.py`, `_step_model.py`) and add the line "verified against the tree on 2026-12-09". Do not re-judge other rows: say so in the PR text.
7. **KNOWN-10, the refusal names the way out.** In `pcb_route_pair.rs:88` `route_diff_pair`, where it refuses on the seeded board, change the text to end with "Route the pair with `board.autoroute` and `pairs: true`." (confirm the argument name in `pcb_route_auto.rs` `Plan::read`, `args.bool("pairs")`). Test, kind: guards a contract of the agent interface: the refusal text contains `pairs`.
8. **KNOWN-47, KNOWN-144, text of tools.** Find the description of the `plugin` tool (grep in `crates/ax/src/` for the MCP tool table). Add: "Python plugins run with the user's permissions and are not sandboxed; only trusted plugins run." Find the two refusals of `board.place_footprints` and `wire.connect` (`grep -rn "names a footprint id" crates`; `grep -rn "wire.connect" crates/engine/src/core`) and make each name the argument that was wrong and an example: "Each entry names a footprint id, for example `{\"footprint\": \"<id>\", ...}`; references such as U1 go in `reference`" (check the real argument names first), and `wire.connect` "needs `from` and `to`". Do not change behaviour.
9. **KNOWN-117, KNOWN-120, close what the tree shows closed.** KNOWN-117: the panic-in-`look` part belongs to S2a (read its "Dropped" and step list; do not touch `draft.rs`). The part left here: read `revision_cache.rs:20` (is the background warm-up skipped after an aborted draft?). If it is, write a test of the third kind (guards a contract: the cache is warmed after an aborted draft) that fails first, and fix it; if it is not, record the evidence line in the PR. KNOWN-120: confirm with `git log --oneline 5b453a445~1..HEAD -- crates/app/src/autosave.rs crates/app/src/autosave` that the two gaps (changes before the first autosave; time-only changes hiding the offer) have a closing commit; if none, report them as an S1 open item in the PR text and do not fix.
10. **KNOWN-70, close or open.** Render the `produce-pcb` scene (list the scenes with `~/kelvin-build/audit/ui/scenes.txt`) and look for `%s`, `%d` or `%.2f`; if none, mark closed in the ledger.
11. **Documents (2.2 #5 to #10).** `docs/polish/ranked.md:95`: delete the line about "only the dark one" (the release notes and the first screen already offer light, dark and system). `docs/progress/v02-walk.md:157`: "Every step of the brief is walked" becomes "Every step of the brief is walked headless; no live behaviour (system menus, drag and drop, native file dialogs, the Gerber drop target) was seen." `docs/progress/v02-p011.md:52` and `v02-p012.md:84`: "Remaining: nothing" gets "except the keyboard trap in the inspector (KNOWN-62), found and not touched". `docs/polish/ranked.md` waves 4 to 6 headed "done": under each heading add the partials named in `docs/polish/try-by-hand.md` and `ranked.md`'s own lines (via ring one frame late; hover cost 1 to 3 ms; dialogs that do not block: partial; arrow-key stepping in the Checks list). Change text only.

## Proof

- Row 1: the new test fails before and passes after; and a manual check that the picture also changes: scene or window run is L2 row 9 (it needs the background autoroute, which a headless scene does not run).
- Row 2: the test of step 2; and `ls` of a scratch folder with `._x.kicad_pro` and `x.kicad_pro` through `kelvin pcb drc <folder>` (the `ax` shell path) opens `x`.
- Row 3: the test of step 3.
- Rows 4 to 6, 11: `git diff --stat` shows only the files named; `grep -n "354 MB\|650" README.md docs/release/*.md` returns nothing stale; `grep -c "not started\|in progress" docs/parity/14-unassigned.md` is lower than 327 by the rows you changed.
- Row 7, 8: the refusal tests; `cargo te core::pcb_route` and the ax tests of the crate you edited.
- Rows 9, 10: the PR text lists each part as fixed, closed or open with its evidence line.

Reviewer checks: no behaviour changed outside rows 1 to 3; the README diff keeps the orchestrator's edits; each ledger status change has evidence.

## Out of scope

Anything that needs a window or another machine (L2). The speed claims, the clean-machine benchmarks and the accepted limits (L3). Router quality (the router packages). The project-drop behaviour on the welcome screen and Finder opens (the shell package). Agent surface faults beyond the three refusal texts (the AX packages). KNOWN-32 (O3b), KNOWN-72 (O3b), KNOWN-73 (O2a).

## Owner decisions

none.

## Dropped

Rows the live tree shows closed (no work; the ledger text should say so):
- KNOWN-118 (rewind then abort marks the document unsaved): fixed, rv-fix2 B4 `9953b93ff`.
- KNOWN-119 (state size over its limit): fixed, `8370442a4` and `9d47b297f`.
- KNOWN-142 (agent benchmark): largely fixed by ax-eff and ax-place; the held-out target miss is an accepted limit in L3.
- KNOWN-146 (render over the attach port): fixed, `crates/app/src/shell/attach.rs:799,964`.
- KNOWN-42 (attached edit reads outside the project): fixed mostly (`1b4748eee`); the `..` over-refusal is in L3.
- The ledger row 2.2 #5 refers to `plans/README.md`, which is not in the repository; it is a file of the orchestrator's folder `~/kelvin-build/plans/`. Not part of this package.

Not verified: I read the code at the anchors of rows 1 to 3 and the README, notes and parity files. I did not run any test or build. Rows 7 to 10 name the places by grep and need the executor to read them before changing anything.
