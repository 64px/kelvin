# A2a The `do` tool's session, save gate, hints and check numbers
Lane: A-2 lead thread:delegated-task:command%3Amcp%3Aecd49ecc-e32f-4985-8129-a149e4b0dc7a%3Adelegate-task%3A7e8be061-a575-4f16-ac1d-224b0770659c   Model: Sonnet 5.5   Branch: int/A-2   Commits: the commit that adds this record
Files changed: 19; see `git show --stat` of that commit
Steps done: 1 `Session::for_project`; 2 attached instructions and `do` description without `path`, a sent `path` refused; 3 `Syntax::Do` hints; 4 separate DRC and ERC slots, ERC block says `render: "view: schematic"`; 5 `kelvin.drc()`/`erc()` store their report and number rows, `render {violation}` runs the check on demand; 6 structured refusal with `accept: ["rules","capped","no_check"]`; 7a `unsaved: <files>` replaces `not_written_yet`; 7b measured, no engine change
Steps not done: 7b, the drop of a fill-only `zone` entry from `changes`. The package's two cases do not fit the measurement (see below)
Anchors that had moved or were gone: `INSTRUCTIONS` had moved from `crates/cli/src/surface.rs`; script `kelvin.drc()` does not reach `run_aside`, it ran the `drc.markers` query (`crates/plugins/src/reads.rs`), so step 5(a) changed that function; attached hints are rendered by the app (`crates/app/src/shell/attach.rs`); the audit's `ax-runs` folders are gone
Ran (`~/kelvin-build/mac-seat`):
- test -p kelvin-ax -p kelvin-cli -p kelvin-plugins: "ok. 72 passed" (ax), "ok. 47 passed" and "ok. 4 passed" (cli), "ok. 117 passed" (plugins)
- test -p kelvin-engine --lib -- ax:: : "ok. 71 passed; 0 failed; 41 ignored"
- check -p kelvin-app --all-targets: "Finished"
- file-size, test-bar, dead-pub, comments, swallow, dup-fn: each "0 problems" (comments: "0 forbidden")
- test -p kelvin-engine --lib -- core::checks : `drc_exclusion_with_comment_undoes_and_saves` and `erc_markers_report_and_exclusion` fail, on this change and on a clean checkout of HEAD `9fd199d16` alike
- binary proof on a `pic_programmer` copy, three `do` moves then `open {path}`: before, "the open design has unsaved changes..."; after, "note: this is the open design with its unsaved changes"; each `do` reply 825 B before, 780 B after; `tools/list` 4075 B before, 4299 B after
- step 7b, ten calls each, debug build, wall clock: route 91 to 96 ms with the zone and without it; move 6 ms both; B.Cu track 13 to 14 ms both. No fill runs per edit. `changes` shows `zone: 1` only when the script calls `zone.fill` and the fill really changed (the `do` instructions tell the agent to call it after routing)
Tests added (each seen failing: yes, by breaking one line):
- `a_project_given_on_the_command_line_counts_as_open`: AX-01
- `an_attached_server_does_not_tell_the_agent_to_pass_path`: AX-05
- `every_hint_of_the_default_surface_names_a_tool_of_the_default_surface`: AX-06
- `a_do_that_runs_drc_and_erc_keeps_both_numberings`: AX-07
- `render_of_a_violation_after_a_scripted_drc_names_the_rule_it_drew`: AXT-16
- `a_capped_rule_names_itself_and_can_be_accepted`: AX-08, AXT-10
Scenes rendered and judged: none (no screen changed)
Deviations from the package:
- No `zone` entry is dropped (7b). Dropping it would hide a real change to the board and needs a new field in the engine's `Diff`, which the app reads too. The fix belongs in the instruction text: A5 should say "run zone.fill once, before save"
- The reply shrinks by 45 B (about 11 tokens), not 25 tokens
- The "violation belongs to the other view" error in `picture.rs` is gone: the kind now follows the view, so it could not fire
- `CheckedSave` gained `uncovered`, so that `accept: ["no_check"]` passes the engine's own refusal (`engine/src/ax/saved.rs`, shared with S-a)
- Hints that the surface dropped before (project summary, DRC lists) are still dropped; only the survivors were retargeted
- A capped rule and a new error are now held independently: before, a capped rule could hide a new error from the refusal
Unsure about: in attached mode, `render {violation}` with no stored report runs the full check on the app thread, so a large board blocks one frame (the board-view render could run it inside `BoardDraw::run` instead)
Lead's verdict: built by the lead; the orchestrator reviews
