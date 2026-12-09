# C3 Checks that stay current: say so when files go out on an unchecked board, and three rows the sheet lacks

| | |
| --- | --- |
| Track | Convenience: the work the software takes over |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group T-C (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5: it changes what the app tells the user after an export and when the DRC result counts as current, a shared mechanism with the Checks panel; the rows are plain. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group T-C (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: orchestrator (reads the notice wording and the zone-default ruling) |
| Size | M, about 850 changed lines (about 400 code, 450 tests) |
| Depends on | C1 (same sheet and `checks.rs`, first), W3C (stable `Checks`, reset after Revert), W3B (the Checks tab header and the bar button it extends) |
| Blocks | C2 (the `mask_web` limit it adds), C6 (`bundle.rs` after this package) |
| Owns | `crates/app/src/shell/checks.rs` (the `ran_at` stamp and `stale` only), `crates/app/src/shell/checks/run.rs` (stamp at the end of a run), `crates/app/src/shell/job_run.rs` (the notice), `crates/engine/src/fab/checks.rs` (`board_checks`, a new `produced_checks`), `crates/engine/src/fab/house.rs` (`Limits.mask_web`, `sources`), `crates/engine/src/fab/preflight.rs` (a drill count helper only) |
| Shares | `crates/app/src/shell/checks.rs` and `checks/run.rs` with W3C (first) and W3B (first); `crates/engine/src/fab/checks.rs` and `bundle.rs` with C1 (first) and C6 (later); `crates/app/src/shell/plot_board.rs` and `board_files.rs` only if the owner answers "tick it" (one default each) |

## Outcome

- After the Plot, Gerber, drill, position or STEP dialog writes files, one line says what the checks know: "DRC has not run on this board yet", "DRC has not run since your last edit", or "DRC shows 3 errors". It names the way to run DRC. When DRC ran after the last edit and found no error, nothing is said. No dialog, nothing blocks, nothing is changed.
- The Checks tab shows "out of date" after any edit since the last DRC run, and "Not checked" after Revert or reload (W3C), so the number on it is never an old number over a new board.
- The preflight sheet and the report gain two rows: "Mask web" (the board's minimum solder-mask web against the house's published minimum) and "Drill holes" (holes counted in the produced drill files against the holes on the board). Both Warn at most.
- Where the house's mask minimum cannot be read from its published page, no "Mask web" row is shown and the sheet says nothing about it.

## Findings covered

| Id | Score | One line | Live anchor |
| --- | --- | --- | --- |
| FRIC-02 | 100 | Exports other than the fab bundle go out with stale zones or an unrun DRC and nothing says so | `crates/app/src/shell/plot_board.rs:60` and `board_files.rs:87` `check_zones` default `"false"`; `shell/job_run.rs:27` `finish` ends a job with no check state; no revision stamp in `shell/checks.rs` (`rg -n revision crates/app/src/shell/checks.rs` finds none); the bundle does refill and run DRC (`fab/bundle.rs:103` `design_rules`, `fab/checks.rs:235` `drc_checks`) |
| FRIC-37 | 45 | The fab's mask-web minimum is not set or checked | `fab/house.rs:75` `Limits` has no mask field; `board.design.solder_mask_min_width` exists (`core/setup/board_rules.rs:502` `mask_paste.set`; `ax/region.rs:332` reads it) |
| FRIC-18 | 60 | Compare the plotted result with the board | `fab/preflight.rs:71` `read` renders the produced files; no count compares them with the board. Its other two comparisons are an outline check (done, `checks.rs:102` `board_checks`) and reference text on the silkscreen (C6) |
| FRIC-17 | 60 | Walk hundreds of DRC markers | already done in the part that matters: `crates/app/src/shell/checks/edit.rs:146` `marker_menu` has "Exclude every 'rule' violation", "Exclude with comment", multi-select exclude; grouping by rule in the list belongs to W3B |

## How the code works today

The fab bundle is the only export that gates itself: `bundle::build` refills zones on a clone (`design_rules`, `fab/bundle.rs:94`), runs DRC under the project's rules and the house's (`fab/checks.rs:235` `drc_checks`) and returns the rows; the CLI exits 5 on a Fail. The ordinary export dialogs build their forms from `ArgDef` lists (`plot_board.rs`, `board_files.rs`, `fab_board.rs`) and run through `Runner::Worker`, then `job_run::finish(outcome, directory, started, file)` (`job_run.rs:27`) reports the files written. Their `check_zones` argument defaults to `"false"`, as KiCad's job parameter does. Nothing in the app records when DRC last ran against which state of the design: the panel (`shell/checks.rs`, `shell/checks/run.rs` `run_drc`) holds the markers only. `Engine::revision()` (`crates/engine/src/core/mod.rs:844`) is a counter that every committed edit raises (the Assembly view already compares it: `plugins/assembly.rs` `reread_assembly`).

`Limits` (`fab/house.rs:75`) holds the house's published numbers with their sources in `House::sources()` (`house.rs:225`); `jlc_limits`, `pcbway_limits`, `oshpark_limits` fill it. `board_checks` (`checks.rs:102`) turns `Limits` into rows. `board.design.solder_mask_min_width` is KiCad's "Solder mask minimum web width"; KiCad uses it when plotting the mask (read `D:/kelvin/ref/kicad/pcbnew/` for `m_SolderMaskMinWidth` before you word the row: the row must say what the setting does in the plot, not what you assume).

## Work, in order

1. **Stamp the DRC run.** In `Checks` add `ran_at: Option<u64>` (the engine revision when the DRC run started, taken before the run, not after, so an edit during the run leaves it stale, as the fills are in `checks/run_tests.rs:140`). Set it where `run_drc` stores its markers; set it to `None` wherever W3C sets "Not checked yet" (Revert, external reload, a new project). Add `fn stale(&self, revision: u64) -> bool { self.ran_at.is_some_and(|ran| ran != revision) }` and `fn never_ran(&self) -> bool`. Decision: any edit makes the result stale, schematic or board, because parity reads both and the counter is the one number that exists. Trap: ERC has its own run; this stamp is DRC only, the notice below is about the board.
2. **The notice after a fab export.** In `job_run::finish` (or the one caller each of the plot, drill, position and STEP dialogs share; find with `rg -n "job_run::finish" crates/app/src`), when the job name is one of `pcb.gerbers`, `pcb.drill`, `pcb.pos`, `pcb.step` (read the names off the `JobSpec`s; do not guess), and the job succeeded, pick the text:
   - `Checks::never_ran`: "Files written. DRC has not run on this board yet. Run DRC from the Inspect menu."
   - `stale`: "Files written. DRC has not run since your last edit. Run DRC from the Inspect menu."
   - fresh and `errors > 0`: "Files written. DRC shows {n} errors." (`n` is the count the panel already shows; use `Checks`'s own count)
   - fresh and no error: no notice.
   Show it with `State::toast_with_action(title, detail, ("Run DRC", Action::RunDrc))` (`shell/mod.rs:1629`; `Action::RunDrc` is `shell/keymap.rs:145`) for the first three texts, and `State::toast` (`shell/mod.rs:1625`) for the error count text; find the DRC action with `rg -n "Drc" crates/app/src/shell/keymap.rs`. Not a dialog, no wait. The fab bundle's own result already carries the DRC rows, so the plugin path does not call this. Decision: after, not before: running DRC and refill first costs seconds on a big board and the report's own sources (KiCad forum 7885) ask for a quiet check over a blocking one. A run-first form is Later.
3. **Owner decision on the dialogs' zone default** (below). If the owner says tick it: change the two `ArgDef` defaults to `"true"` in the app dialogs only (`plot_board.rs:60`, `board_files.rs:87`) and add the entry to `docs/deviations.md` (a deviation of the dialog default, because a plot with stale zones loses the user's copper; the CLI's `--check-zones` default is untouched). If no answer: leave both and ship step 2 only.
4. **The tab says out of date.** After W3B and W3C have landed, find the stamp text in the Checks dock header (W3B `checks::dock_header`: "Completed in 0.20 s", "Not checked yet") and the tooltip of the Checks button in the title bar (W1A `titlebar::checks_button`) (`rg -n "Not checked" crates/app/src/shell`) and append " · out of date" to the stamp, and "Out of date" to the tooltip, when `Checks::stale(engine.revision())`. Do not add a third place that shows the state.
5. **Mask web.** Open the capability page named in `House::Jlcpcb.sources()` (`https://jlcpcb.com/capabilities/pcb-capabilities`) and find its minimum solder-mask bridge (dam) width. If the page gives a number, add `pub mask_web: Option<i32>` to `Limits` (nanometres), `Some(um(..))` in `jlc_limits` and `None` in the other two unless their pages (also in `sources()`) give one, and write the figure with its page in the PR. If the page cannot be read or gives no figure, do not add the field: skip this step and step 6, say so in the PR. The report's only figure is a vendor blog's "3 mil" (0.0762 mm) and is not enough. In `board_checks` add, when `limits.mask_web` is `Some(web)`: `Check::new(Level::Pass, "Mask web", ...)` when `board.design.solder_mask_min_width >= web`, else `Level::Warn` with `"the board's minimum mask web is {x} mm, under {house}'s {y} mm: the plotted mask can keep slivers that the fab cannot make. Set it in Board Setup > Solder Mask/Paste"` (C2 sets it for a new board). Never a Fail.
6. **Drill holes.** In `fab/preflight.rs` add `pub fn drill_hits(produced: &[Produced]) -> usize` over the produced Excellon files (`read_excellon` is already used at `preflight.rs:79`; count hits and slots as one each; read the `Geo` type to see how a hit is stored). In `checks.rs` add `produced_checks(board: &Board, produced: &[Produced]) -> Vec<Check>` with one row "Drill holes": `Pass` `"{n} holes in the files, {n} on the board"` or `Warn` `"{a} holes in the files, {b} on the board"`. The board's count: every pad with a drill (`PadAttrib` Pth and Npth, a slot counts once), every via, per footprint instance, excluding items on layers that the drill job does not write (blind and buried vias are in the same job in KiCad's combined mode; check `house.combined_drill()` at `house.rs:308`). Call it from `bundle.rs` after `preflight::read`. Decision: Warn only. If on the corpus (below) more than one demo board warns where the files are right, delete the row and say which boards, instead of loosening it.
7. **Tests under the bar.** `a_mask_web_under_the_house_minimum_warns` (hand-computed: web 0, minimum 0.1 mm; break: invert the comparison). `the_drill_count_matches_a_board_with_a_slot_and_a_via` (hand-counted: three round pads, one slot, two vias = 6; break: count slots twice). `stale_after_an_edit_and_never_after_a_run_of_the_same_revision` in the app (pins the stamp; break: take the revision after the run). `no_notice_when_the_run_is_fresh_and_clean` (guards the "nothing is said" contract). The notice text itself is not asserted as a string in more than one test.

## Proof

Environment as in C1.

- FRIC-02 before: in the app, open a copy of a demo board, edit one track, run File > Plot > Gerbers: no word about DRC (record with `--snap` of the toast area or the toast text through the app's test hook). After: the toast reads "Files written. DRC has not run on this board yet." Then run DRC and plot again: no notice. Edit once more and plot: "...since your last edit". Quote the three texts.
- Scenes: render the Checks panel in the stale state; the scene list is W3B's (`shell/scene_table.rs`); add one `checks_stale` row. The reviewer must see the stamp text with "out of date" and no other change in the panel.
- FRIC-37, FRIC-18: `kelvin pcb fab <copy>.kicad_pcb --preset jlcpcb -o <scratch>/out`, read `-report.json`: the "Mask web" and "Drill holes" rows exist (the first only when step 5 found a figure). Make the board's web 0.2 mm and see Pass; 0 and see Warn.
- Corpus for step 6: run the bundle on at least 10 demo boards from `D:/kelvin/ref/kicad/demos` and list the "Drill holes" row of each; every Warn is explained by hand or the row goes.
- Gates: `cargo xtask test-bar`, `dead-pub`, `file-size`, `swallow`, `comments`.

## Out of scope

Running the checks before the write (Later). The `${COMMIT}` stamp and the release folder (Later). Blocking any export. Reference text on silkscreen and the advice rows (C6). The status-bar chip's layout and the grouping of markers (W3B). Changing the CLI's `--check-zones` default.

## Owner decisions

1. Tick "Check zone fills before plotting" by default in the Plot, Gerber and Drill dialogs of the app? KiCad leaves it unticked; a stale zone is the most expensive mistake in the report's sources (the forum story: hours cutting tracks with a scalpel; OSH Park does not refill uploaded boards). Recommendation: tick it, with a `docs/deviations.md` entry, because plotting unfilled copper loses the user's work; the orchestrator rules on new deviations (rule 37 of `docs/briefs/lanes.md`). Default if no answer: leave unticked, ship the notice only.

## Dropped

Nothing. Correction to the report: KiCad 10.0.8 has no ERC or DRC "fix actions" in its source (`rg -n -i "fix_action|FixAction" include/rc_item.h common/rc_item.cpp eeschema/erc pcbnew/drc` under `~/kelvin-ref/kicad` finds nothing); the forum post it cites describes a later branch. Kelvin's marker actions are additions in Kelvin's own panel, not ports. Not verified: the job names of the four exports; how `solder_mask_min_width` is used at plot time (step 5 says to read it).
