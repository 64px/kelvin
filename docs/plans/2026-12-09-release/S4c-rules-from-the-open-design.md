# S4c Design rules from the open design, and `near` placement

| | |
| --- | --- |
| Track | Safety of the user's work |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group S-2 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5: one mechanism (a rules source on `Design`) that the router, the via check, autoplace, tuning and the courtyard cache all consume; cache keys must change with it. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group S-2 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: orchestrator |
| Size | M, about 700 changed lines (rules source 80, router and DRC plumbing 250, six call sites 150, `near` fixes 80, tests 250) |
| Depends on | none |
| Blocks | S4b (it edits `pcb_courtyard_conflicts.rs:219`, `pcb_generators.rs`, `pcb_autoroute.rs`, `pcb_route*.rs` after this package), S4d (`pcb_autoplace.rs`) |
| Owns | `crates/engine/src/core/{pcb_route,pcb_route_spec,pcb_route_tune,pcb_via,pcb_autoplace,pcb_generators,pcb_courtyard_conflicts,pcb_place_near,design}.rs`, `crates/engine/src/router/router_tool.rs` and `router/pns_kicad_iface/rules.rs` (the rules parameter only), `crates/engine/src/core/pcb_create.rs` (`move_near`, `nanometres` callers) |
| Shares | `pcb_autoplace.rs` with S4d (this package edits `:48` to `:57`; S4d edits `:154` to `:177`; this package first). `pcb_courtyard_conflicts.rs`, `pcb_generators.rs`, `pcb_autoroute.rs` with S4b (this package first). |

## Outcome

- The router, the via placer, autoplace, length tuning, courtyard conflicts and `board.place_footprint near` use the same rules text that DRC uses: the text of the open design, including an unsaved `drc_rules.set`. The same command gives the same answer before and after a save.
- `board.place_footprint near` says in its output when it did not check the board edge, and takes one unit rule for `near` points.

## Findings covered

| Id | Sev | One line | Anchor in the live tree |
| --- | --- | --- | --- |
| ENG2-01 | S2 | Router, via DRC, autoplace, tuning and courtyard conflicts read `<board>.kicad_dru` from disk | `pcb_route.rs:157` `RouterInputs::of`, `:172` `rules_path`, `:187`; `pcb_via.rs:295`; `pcb_autoplace.rs:48`, `:57`; `pcb_generators.rs:116`; `pcb_route_tune.rs:190` `measure`, `:93`, `:145`, `:346`, `:403`; `pcb_route_spec.rs:394`; `pcb_courtyard_conflicts.rs:89`, `:162`, `:193`, `:236`, `:252` |
| ENGE-05 | S2 | Placement near a target reads the rules file from disk | `pcb_place_near.rs:390` `spot` (the lines `let rules = design.file(DocId::Board).with_extension("kicad_dru"); let (drc, _) = DrcEngine::new(&expr, rules.is_file().then_some(rules.as_path()));` at `:390` and `:391`) |
| ROUTE-14 | S3 | Unsaved custom rules ignored by the router and the checks | same as ENG2-01, `pcb_route.rs:156` `RouterInputs::of` |
| ENGE-13 | S3 | `place_footprint near` with an open outline silently skips edge checks | `pcb_place_near.rs:428` (`closed: closed && outline.outline_count() > 0`), `:271` `closed`, `:292` `fits`; output built in `pcb_create.rs:132` `move_near` |
| ENGE-07 | S3 | `near` coordinates are millimetres when small and nanometres when large | `pcb_place_near.rs:96` `nanometres` (`LARGEST_MM = 10_000.0` at `:38`), `:105` `target`; argument text in `pcb_create.rs` `PLACE_FOOTPRINT` |

## How the code works today

**One engine, two sources of rules.** `Design.drc_rules: Option<String>` (`design.rs:57`) is the rules text of the open board. It is set from the file at open (`engine_open.rs:140`: `design.drc_rules = design.drc_rules_file().and_then(|file| std::fs::read_to_string(file).ok())`), and replaced by `drc_rules.set` and by the Custom Rules page (`setup/rules.rs:54`) without touching the file; saving writes the file. `design.drc_rules_file()` (`design.rs:156`) is the file's path. The DRC path uses the text: `core/checks.rs:324` builds `DrcInput { rules: design.drc_rules.clone(), rules_file: design.drc_rules_file()... }` and runs `DrcEngine::with_rules_text(&expr, rules.as_deref(), &rules_file)` (`checks.rs:361`, `:492`, `:555`, `:569`, `:600`). `DrcEngine::new(expr, path)` (`pcb/drc/engine.rs:125`) reads the file and calls `with_rules_text`.

**The seven sites that read the file instead.** Each computes `design.file(DocId::Board).with_extension("kicad_dru")` and passes `path.is_file().then_some(path)`:

- `pcb_route.rs:157` `RouterInputs::of` stores `rules: Option<(PathBuf, Option<SystemTime>, u64)>` (path, mtime, length) as the cache stamp, and `rules_path()` (`:172`) hands the path to `RouterTool::new(board, project_file, self.rules_path(), ...)` (`:187`), whose `BoardRules::new(board, project, rules_path: Option<&Path>)` (`router/pns_kicad_iface/rules.rs:90`) builds a `DrcEngine`.
- `pcb_via.rs:295` passes the path to `violates_drc(board, project, rules_path, via)`.
- `pcb_autoplace.rs:48` `pad_clearances` builds `DrcEngine::new(&expr, path)` (`:57`).
- `pcb_generators.rs:116` `router_settings`.
- `pcb_route_tune.rs:190` `measure` builds `Sheet { rules: Option<&Path> }`, used at `:93` and `:145` in `DrcEngine::new(&expr, self.rules)`; `:346`, `:403` pass `inputs.rules_path()`.
- `pcb_route_spec.rs:394` reads `file.with_extension("kicad_dru")` for the length windows.
- `pcb_courtyard_conflicts.rs:236` and `:252` build a cache keyed by `rules_stamp(&path)` (mtime and length of the file, `:162`), and `fresh(..)` (`:183`) calls `DrcEngine::new(&expr, path)` at `:193`.
- `pcb_place_near.rs:390` as in the table.

So an unsaved rule changes DRC and not these. After a save they change too. Also found, not in the audit: `pcb/zone_fill/mod.rs:161` reads `path.with_extension("kicad_dru")` and `pcb/drc/job.rs:298` and `pcb/plot/gerber_jobfile.rs:178` do the same; the job and plot paths are file jobs (the CLI runs on a file), so they stay; the zone fill is reached from the engine with the open design: see step 5.

## Work, in order

1. **A rules source on `Design`.** In `design.rs` add `pub struct RulesSource<'a> { pub text: Option<&'a str>, pub name: String }` with `Design::rules_source(&self) -> RulesSource<'_>` returning `text: self.drc_rules.as_deref()` and `name: self.drc_rules_file().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default()`, and `RulesSource::stamp(&self) -> u64` (a 64-bit hash of the text, of the name, and of whether the text is present; use `std::hash::DefaultHasher`, it only keys in-memory caches). No file is read: `design.drc_rules` already holds the text of the open design. Reason: one definition of "the rules of this design" that the checks already use; the seven sites stop having their own.

2. **The router.** `BoardRules::new(board, project, rules: Option<&RulesText>)` where `RulesText { text: Option<String>, name: String }` is an owned form (the router thread outlives the borrow of `Design`), built from `RulesSource` by `to_owned()`. Inside, replace `DrcEngine::new(&expr, path)` by `DrcEngine::with_rules_text(&expr, text.as_deref(), &name)`. `RouterTool::new` passes it through. `RouterInputs` stores `rules: Option<RulesText>` and compares by `stamp`: in `PartialEq` (`pcb_route.rs:181`) compare the stamps, not the paths and mtimes. `rules_path()` becomes `rules()`. Trap: `RouterInputs` is the cache key of the router's long-lived `BoardRules`; a stale cache after `drc_rules.set` is exactly the bug, so the test below sets rules between two routes. Any other caller of `BoardRules::new` or `RouterTool::new` that has only a file (the `kelvin pcb route` job, if there is one; `rg 'BoardRules::new|RouterTool::new' crates`) keeps a path-based constructor `BoardRules::from_file` that reads the file into a `RulesText`.

3. **Via, autoplace, generators, tuning, spec.** Change `violates_drc`, `pad_clearances`, `router_settings`, `Sheet.rules`, `measure` and `pcb_route_spec.rs:394` to take `&RulesSource` or `RulesText` and call `DrcEngine::with_rules_text`. `Sheet { file, project, rules }` keeps `file` for the project name only. In `pcb_route_tune.rs:403` the line `inputs.rules_path().map_or_else(|| PathBuf::from("untitled.kicad_pcb"), |rules| rules.with_extension("kicad_pcb"))` derives the board file from the rules path; replace it by the board file from `Design` (`design.file(DocId::Board)`), which the caller has.

4. **Courtyard cache.** `rules_stamp(path)` becomes `rules.stamp()`. `Request` (`pcb_courtyard_conflicts.rs:89`) carries a `RulesText` instead of `rules_path`. `fresh(..)` calls `with_rules_text`. The cache `serves(revision, stamp)` already compares the stamp, so a changed text rebuilds. `moving_conflicts_if_built` (`:252`) computes the stamp from `engine.design().rules_source().stamp()`.

5. **Zone fill.** `fill_board_zones_with_progress(board, &self.path, progress)` reads rules by path (`zone_fill/mod.rs:161`). If its rules parameter can become `Option<&str>` text with a few lines at its callers, do it with `Design::rules_source()`; if it needs more than about 60 lines, do not change it, and list it in the progress file as "ENG2-01 residual: zone fill reads the saved rules file" with the call chain, for the orchestrator. Say which.

6. **`near` unit rule (ENGE-07).** In `pcb_place_near.rs:96` `nanometres`: a JSON number is nanometres, always, and must be an integer; remove `LARGEST_MM`. A non-integer number, or a number whose absolute value is between 1 and 999, is refused: `wrong("{value} is not a coordinate: numbers are whole nanometres, and a number this small looks like millimetres; write 50 mm as \"50mm\" or 50000000")`. A string keeps going through `crate::ax::nm_of(text)` (units). Update the argument description of `PLACE_FOOTPRINT` (`pcb_create.rs`) and the `docs/ax` text. This is the same rule as `zonesAt` in S4b (see its Owner decisions); the two must say the same thing. The `target()` function (`:105`) also accepts a reference designator or a pad (`"U2"`, `"U2.3"`); unchanged.

7. **Edge not checked (ENGE-13).** `Search.closed` (`:428`) stays; carry it to the result: `Spot` gets `edge_checked: bool` (`= self.closed`), and `move_near` (`pcb_create.rs:132`) adds to the `output` JSON `"edge_checked": false` and `"warning": "the board outline is not a closed loop, so the placement did not check the board edge"` when it is false (use "the board has no outline" when `outline_count() == 0`). Do not refuse: agents place parts before the outline exists. The description of `board.place_footprint` (`PLACE_FOOTPRINT`) says the placement is "inside the board outline"; add "when the outline is closed".

## Proof

Commands: `blaze test -p kelvin-engine core::pcb_route core::pcb_place_near core::pcb_via core::pcb_courtyard_conflicts`. Each test is broken once to see it fail. Gate: the router's own gate and benchmarks must not slow down: run `cargo xtask` router oracle if the lane has it, else say "not run"; the change is plumbing only, and the router's `BoardRules` build is cached by `RouterInputs`.

| Finding | Reproduction before, after |
| --- | --- |
| ENG2-01, ROUTE-14 | `an_unsaved_rule_is_used_by_the_router_and_the_via_check` (pins the bug): board file on disk with no `.kicad_dru`; `drc_rules.set` with `(rule "no_front" (constraint track_width (min 10mm)) (condition "A.Layer == 'F.Cu'"))` or a clearance rule `(constraint clearance (min 2mm))`; no save. Then `via.place` next to another net's track at 1 mm must be refused as a DRC violation; `board.route` must keep off F.Cu (the audit's check). Before: placed, and `drc.markers` then reports it. Then `drc_rules.set` with other text and route again: the router result changes (the cache key moved). |
| ENG2-01, tuning and courtyard | `a_length_rule_set_without_saving_is_the_tuning_target` and `courtyard_conflicts_follow_an_unsaved_clearance_rule` (pins the bug). |
| ENGE-05 | `place_near_honours_an_unsaved_courtyard_clearance_rule`: `drc_rules.set` forbidding less than 5 mm courtyard clearance, then `board.place_footprint near U2`; the footprint is placed at least 5 mm from U2's courtyard, and `drc.markers` has no courtyard violation for it. |
| ENGE-07 | `near_takes_nanometres_only` (guards a contract: the agent surface): `near:[50000000, 30000000]` places at the spot of the string `["50mm","30mm"]`; `near:[50, 30]` and `near:[12000.5, 1]` are argument errors naming the rule; `near:[0,0]` is accepted. |
| ENGE-13 | `place_near_on_an_open_outline_says_the_edge_was_not_checked` (pins the bug): board with a 1 nm gap in Edge.Cuts; the output has `edge_checked: false` and the warning; a closed outline gives `edge_checked: true`. |

## Out of scope

- The `as i32` casts in `pcb_courtyard_conflicts.rs:219`, `pcb_autoroute.rs:130`, `pcb_generators.rs`: S4b.
- Autoplace staleness and locked footprints: S4d.
- Reloading `design.drc_rules` when the file changes on disk behind Kelvin's back: not in the audit; the engine's changed-elsewhere handling owns files.

## Owner decisions

1. The unit rule for `near` (and `zonesAt`): numbers are nanometres, small numbers refused. Recommendation and default: as in S4b, Owner decision 1. Both packages implement the same rule; if the owner answers differently, both change.

## Dropped

None. ENGE-13's title mentions "an unsaved or absent rules file", but its text is only about the open outline; the rules-file half is the same fault as ENGE-05 and is closed in steps 1 to 3.
