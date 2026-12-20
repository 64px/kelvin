# 021 tour: guided tour inside onboarding

Lane `tour` of Kelvin 0.2.1. Branch `021-tour`. PC seat `seat-app1` since 22:12 GMT (`seat-app2` belongs to `021-attach-live`). Review packages: `~/kelvin-build/021/tour/review-<N>/`.

## Handoff to the owner (2026-12-19, 12:30 GMT)

The orchestrator stopped the lane after checkpoint 6 work: the owner takes the tour over and there is no further Astra review. This commit is unfinished and nothing in it is lost. Do not push or merge it as it is without reading this section.

**What checkpoint 6 changed** (details in "Status" below): the practice board makes no first-save backup (`entry::open_scratch`); attach connections are refused and the origin's sessions are held during practice; a refused async open runs no teardown; the invitation, preparation and failure are one unboxed row (`Frame::free` inset `entry::ROW` = 36 pt) with the copy "Route one track on a temporary board. Your project stays open."; outcomes persist after restoration (`Tour.outcomes`, `entry::record_outcomes`); wrong-pad recovery (`Tour.slip`, ring from `tools::route::tour_rim`), Prove reopens Checks (`Tour.proving`), the sidebar cannot hide the teaching line or save a setting (`set_global_ratsnest` inert, six disclosures given back), the teaching ratsnest is trimmed at both rims, the rim follows the route head for pointer and keyboard and the crosshair is hidden over a practice pad, `Origin.nonce`, empty Search teaches "Search finds commands, parts and nets.", the origin witness reads every file of every origin folder. Two defects found by my own checks: keyboard focus after Leave (now the canvas, `State::tour_leaves`) and Checks not opening after the reveal until the next input (`tour::poll` wakes at the end of the reveal; margin of 10 ms because a float edge kept the reveal flag set).

**Critique 5 (`~/kelvin-build/021/tour/review-5/critique.md`) item by item**
- Blockers 1 to 5: done, each with a real-path test that I saw fail when I broke the line.
- Scope ("Review an example" deferred, AI off clean): done, see "Deferred".
- Major display isolation (#3): done (child-process test on the real settings sink, disclosures restored).
- Major preview precision (#6): done by trimming the line at the rims, a rim for both inputs and no crosshair over a pad; I did not layer labels above all lines.
- Major reveal strips through the settled dock (#7): done. The dock opens after the reveal without an input (test, plus a before and after frame pair), and the four final reveal strips in `review-6/reveal-*.png` show the reveal and then the dock opening (`reveal-before-fix-*` show the dock never opening).
- Major nonce (#8): done. Major delayed preview and single-frame responsiveness (#9): half done (the async router tests pass; the cost per frame is not measured).
- Major empty Search (#11), wrong pad, closing Checks: done.
- Major restoration evidence: half done. The witness covers schematics and panics on a read error, the close test commits a repair, the native-window tests check practice and foreground (`#[ignore]`, not run in session 0). Not done: drafts, split-pane focus orders, the 684 px crosshair after Back at 1440 (cause not found, not reproduced in a real runtime).
- Nit 4 (stale Checks tooltip after the Search handover): not started beyond finding that Rune has no call to dismiss a tooltip after a layout change; not fixed. Nit 5 (borrow in `route/overlay.rs`): done.

**Does the tree build, which tests passed last.** It builds on the PC (`cargo build --bin kelvin-app`, exit 0, in the run that started at 12:09 GMT; the final capture run used that build). Last full run on the final tree (seat-app1, same run): `shell::`, `project_manager`, `kelvin_json`, `ledger`, `dialogs::` **1111 passed, 0 failed, 85 ignored**; render keyline test 1 passed; `kelvin-engine first_save` 4 passed; `shell::tour::` plus `shell::leaving` 56 passed. 19 one-line breaks, all caught (two only after I strengthened the test). `python3 ~/kelvin-build/021-size-check.py`: 0 over. Nothing was run on the Mac.

**Where the captures are.** `~/kelvin-build/021/tour/review-6/` (grade, entry, keyboard, restore and reveal sheets, logs; README with the finding table, grade table, mutation table, restoration diffs, keyboard path, not-run and still-open lists), raw frames in `~/kelvin-build/021/tour/raw/cap7` (first full set, build of 11:17), `raw/cap8` (restoration, escape, keyboard and reveal frames and the final test logs from the final tree), `raw/capE` (entry states), `raw/reveal-diag` (dock never opens before the fix). The scene scripts are `tools/motion/tour/*.json`.

**Shared viewport fix of the what's-new lane (021-whatsnew).** The tour's row does not use it yet. When that fix lands, the tour should route its row through it instead of its own inset: `Frame.entry` and `Frame::free` in `shell/frame.rs`, `State::tour_entry_row` and `entry::ROW` in `shell/tour/entry.rs`, and the layout test `the_invitation_is_a_row_of_its_own_between_the_bar_and_the_canvas_and_the_camera_stays_as_it_was` (1440 and 960).

## Status (2026-12-19, 12:30 GMT): checkpoint 6, handed to the owner

Checkpoint 5 was judged "DOES NOT MEET BAR, but close" (5 blockers, majors, 2 nits). Checkpoint 6 package: `~/kelvin-build/021/tour/review-6/` (README there has the finding table, the grade table at 1440 and 960 light and dark, the mutation table, the restoration diffs and the keyboard path).

## Deferred

"Review an example" (a consent-gated review of a practice board by an agent) leaves 0.2.1 by the orchestrator's decision after checkpoint 5. Nothing in the tour claims agent review; with AI off the tour is clean: the sparkle and the agent bar are hidden in practice, the IPC host and the attach listener refuse connections in practice, and the tour copy names no agent.

Blockers:
1. The practice board is opened through `entry::open_scratch`, which ends the first-save stage (`FirstSave::skip`, `Engine::skip_first_save_backup`) before the tour can install it, so neither backup format (incremental, zip) writes into the person's settings tree. The test runs both formats against a private settings tree in a child process and checks that an ordinary project still makes its backup.
2. Agent attach: the listener refuses a greeting while `Token::refuse_new` is set (`agents_practice`), the origin's sessions are held (`Agents::hold_for_return`) and answered with a practice message, a session that connected during practice is remembered in `Token::turned_away` and rejected on return (`refuse_unknown`), and a disconnect during practice reaches its owner's cleanup. The test uses the real TCP listener across Leave.
3. A late async open: `open_prepared` begins with the `tour_closed()` guard again, so no teardown (save prompt, cancel, view settings, autosave) runs. The test completes an open during a running check and after a committed repair.
4. The invitation, preparation and failure are one unboxed row allocated in the layout (`Frame::free` starts `ROW` = 36 pt lower while it shows, the camera is not touched), copy "Route one track on a temporary board. Your project stays open." with "Finish a circuit" and "Not now"; preparation and failure use the same slot.
5. Outcomes are carried in `Tour.outcomes` and recorded once after restoration (`entry::record_outcomes`), so `kelvin_json` writes them (the practice flag is off by then). A child-process test reopens the real private settings and checks `invitation_wanted` on the next launch.

Majors: wrong pad (`Tour.slip` names the mistaken pad, a ring marks the right pad through `tour_rim`, `Note::RightClickR1`, the Locate sentence teaches right-click then Route); Prove reopens Checks (`Tour.proving`); `set_global_ratsnest` is inert in a tour and the six window disclosures are given back (`Restore.disclosed`); the teaching ratsnest line is trimmed at both pad rims (`Pcb.ratsnest_trim`), the rim follows the route head for both inputs and the crosshair is hidden over a practice pad; `Origin.nonce`; Search is empty without a preselected answer and teaches "Search finds commands, parts and nets."; restoration witness covers every file of every origin folder (no read error becomes empty bytes); the close test commits a repair; the native-window tests verify practice and foreground before sending keys.

Found by my own checks in this round: (a) after Leave the keyboard focus was lost (a real-runtime test returned no focused element); `State::tour_leaves` now hands it to the board or sheet canvas through `focus_when_shown` from the Leave button, "Back to projects" and Escape (the same landing as Escape from any panel); (b) after "Show on board" with the reveal, Checks did not open until the next input event: the window draws nothing at rest, so no poll ran after the reveal ended (and a float edge kept the reveal flag set); `tour::poll` now asks for a wake at the end of the reveal and the dock opens in the poll that ends it (`the_dock_opens_in_the_poll_that_ends_the_reveal_and_not_while_it_plays`; before and after frames in the review package).

Nits: the borrow in `route/overlay.rs` (no clone outside practice) is done; the Search handover tooltip (rune shows the tooltip of whatever help element the resting pointer lands on after the layout changed; the runtime has no way to dismiss it from the app) is not fixed.

## Status before (2026-12-19, 10:07 GMT): checkpoint 5

Checkpoint 4 was judged "DOES NOT MEET BAR, but closer" (6 blockers, 6 majors, 3 nits). Checkpoint 5 package: `~/kelvin-build/021/tour/review-5/` (README there has the finding table, the grade table at 1440 and 960 light and dark, the mutation table and the restoration diffs).

Blockers:
1. A refused open leaves the practice and the original tabs alone: `tour_closed()` guards `project_manager::open`, `open_in_place`, `State::switch_project`, `workspace::open_project`. Mutations showed the guards in `os_open::open_from_os` and `open_prepared` were redundant and they were deleted.
2. IPC: the callback thread of `ApiHost` answers every request with a bad-request reply while `practice` is set (`api_practice(true)` in `enter_tour`, `false` in `give_back`, set again when the server starts inside a tour), and `take_api` answers queued requests without running the server bookkeeping that prunes sessions. The test asks through the origin session and through a new connection while the app does not poll, then drops the connection, leaves, and ends the original commit.
3. The practice runs on default `pcbnew` and `eeschema` settings (taken in `enter_tour`, put back in `give_back`), `toggle_ratsnest` is inert, and the thread-local `dialogs::practice()` gates `save_app_settings`, `kelvin_json::update` and every colour theme writer. A child-process test proves that the colour theme sink writes nothing in the tour and writes after it.
4. `tour_finding` reads the unfiltered DRC markers of the check, not the Checks list.
5. The invitation is an in-flow line (`entry::line`) pinned at the top left of the focused canvas: lead sentence, optional detail from 1100 wide, primary "Finish a circuit", secondary "Not now". Preparation ("Opening the practice board...", Cancel after 100 ms) and failure ("Try again", "Not now") use the same line. Welcome has "Try a practice board".
6. Preview chains stop at the pad rims (`trim_into`), the snapped pad has an accent rim ring, the crosshair is interrupted inside the target pad and hidden while the keyboard owns the head.

Majors: 7 settled board opens Checks once the reveal ends, Search sentence "This line needs copper. Search for `drc`.", `Pcb.dim_to` keeps copper contrast; 8 `Origin` (document, tab, revision) withdraws a preparation on switch, replace and edit; 9 `workspace::retire` replaces `settle` on leave, so Leave never waits for a router thread; 10 "Start at R1, pad 2." and no idle crosshair while the keyboard owns the head; 11 Search allows `@` parts and `#` nets in the practice (`tour_inspect_part`, `tour_inspect_net`: select only, no flash, no net change); 12 ledger lifecycle (`tour` acted on entry, `tour-skipped` on Not now or an early leave, `tour-completed` once at Done), three sightings at most.

Nits: narrow 136 pt menu and R1 placement only when the menu has the Route pad row (`tour_routes_from_pad`); "Previous check" above the chips when the result is stale in a tour; the mutation count of the README is stated once.

Evidence: 1096 tests of `shell::`, `project_manager`, `kelvin_json`, `ledger` and `dialogs::` pass (85 ignored), 1 render test passes. 37 distinct one-line breaks: 33 caught, 3 of them only after the test was strengthened (part search flash, pad disc radius, missing-project prompt); 3 uncaught breaks showed redundant code that was deleted or reverted (`open_prepared` and `open_from_os` guards, an `open_project` return flip); 1 (origin tab) not caught and kept. The interactive test `tour_window_tests::interactive_closing_the_window_during_the_tour_ends_the_program_and_changes_no_board_or_schematic_file` compiles on the PC and was not run (session 0). `python3 ~/kelvin-build/021-size-check.py`: 0 over.

Restore diffs: Escape, Leave button and pointer moves 0 at 1440 and 960, both themes. After a completed repair and Back the diff is 0 at 960 and 684 pixels at 1440 (the crosshair under the pointer appears one pointer move later; cause not found). Worst grade C: the invitation, preparation and failure line is flush against the board and covers a few pixels of a mounting ring at 960.

Open (last): the board fit does not leave room for the entry line; the crosshair after Back at 1440; "Review an example" (consent-gated local review): it needs the agent session, a consent surface and a fixture, more than a few hours, so everything else was built first; first-run does not offer the tour itself (the invitation waits until first run is closed).

## Status before (2026-12-19, 08:20 GMT): checkpoint 4

Checkpoint 3 was judged "DOES NOT MEET BAR, but much closer" (5 blockers, 5 majors, 1 minor). Checkpoint 4 package: `~/kelvin-build/021/tour/review-4/` (README there has the finding table, the grade table at 1440 and 960 light and dark, the restoration diffs and the mutation table).

Blockers:
1. Close and quit during the tour: `leaving::ask` and `leaving::left` start with `tour_give_up()` (origin returned before the unsaved-work question or the recovery copy); `holds` includes `tour_holds()`. Tests loop Cancel, No, Yes over three dirty tabs, with and without a route running on the practice board; a quit that does not ask still returns the original project.
2. A native async route start is no longer lost: `route::advance` returns after `begin` while `starting` is set, so the start waits for the router's answer. A test with a real waker drives both entrances (menu pick and button).
3. Practice leaks: no idle highlight (`tour_highlight` needs `tour.is_some()`), `park_for_tour` no longer settles the origin and `park_and_add` settles again, `Pick::Grid` refused in the tour, plugin and IPC dispatch (`run_app_request`, `stage_api_call`) refused through `tour_closed()`. Ordinary-project poll test.
4. Completion evidence: `expected` (the finding is the unconnected-items rule with both anchor pads in `ids`), `seen` (the repair is at a newer revision than the finding), `copper_joins` (track endpoints reach D1 pad 2 from R1 pad 2 through same-net segments), a fresh zero/zero check, `Phase::Unexpected` with a recovery line, a late DRC after Leave ignored.
5. Way in (`tour/entry.rs`): Help "Take the tour" and Search "Take the tour" with and without a project; a quiet one-time invitation toast ("Finish a circuit" / "Not now") armed after a project is installed and withdrawn when the person edits or checks; asynchronous preparation on a loader thread with the origin visible, "Opening the practice board..." and Cancel after 100 ms, recoverable failure ("Take the tour again to retry"), a cancelled preparation drops its late result.

Majors: 6 keyboard start owns the head at R1 until a real pointer movement (`tour_keyboard_holds`, `tour_pointer_takes_over`); 7 restored pane viewports (origin viewports kept when the window is unchanged; `Restore.window`), stationary-pointer diff 0 at 1440 and 960, both themes; 8 R1 and D1 reference designators keep full emphasis (`Pcb.kept`, `keep_references_of`), pad numerals get a keyline of the opposite ink (`ItemClass::PadKeyline`, `DisplayOptions.pad_keyline`, only in a tour); 9 the global dark plated-hole colour is reverted; 10 the reveal plays once and only when the board canvas is warm.
Minor 11: Search placeholder "Search tour commands", 136 pt menu and R1 anchor only for the route action, shared primaries 32 pt, clear corrections.

Found while capturing: `tour::poll` returned `connected` and dropped `entered`, so the frame that entered the tour requested no UI rebuild and the old chrome stayed until the pointer moved; fixed with a test.

Evidence: 35 tour, quit and route-worker tests pass (1 release test ignored), 1 render test passes. Mutations: 13 one-line breaks in batch 1 each failed their test; batch 2 broke the plugin and IPC guards and the rebuild flag (each caught) and the copper-join call (not caught until `a_net_the_engine_calls_joined_is_not_the_repair_...` was added; then caught). `python3 ~/kelvin-build/021-size-check.py`: 0 over.

Open: ledger outcome (done or skipped) after the invitation, "Review an example" (AI), preview track and crosshair still draw over pad numerals, native menu and console entry points beyond the dispatch guards, real operating-system reduced-motion setting, native window, release timing.

## Status before (checkpoint 3, 2026-12-19, 00:20 GMT)

Checkpoint 2 was judged "DOES NOT MEET BAR" (11 findings). Checkpoint 3 package: `~/kelvin-build/021/tour/review-3/` (README there has the finding-by-finding table and the grade table at 1440 and 960, light and dark).

Changed for the findings:
- Agent controls: `ai_switch::on` hides the sparkle and the agent bar in a tour without touching the persisted setting; dispatch guards (`State::tour_closed`) on plugin run and open, drops, paste, project open, new tab, agent toggle; Search keeps no `@ # !` scopes in a tour; palette and menu picks outside the allowlist are refused.
- Restoration: entry is refused while a tool, an open dialog, a field edit, a pending proposal or any busy reason holds the tab (`tour_entry_refusal`); `park_for_tour` no longer settles the origin; `unpark_from_tour` hands the tab back with `hand_tab_over` (no split refit; `split::settle` refits a fitted canvas and moved the origin's camera) and `dock::reflect` after the docks are restored. Test seen failing against the old path.
- Facts: `Link{Unknown,Open,Joined}` read by the pure `link_of` (hand-written JSON test); a failed query is Unknown and shows "Try again"; routing is refused unless the gap is open and the last DRC is fresh with errors.
- Keyboard and exit: autofocus per phase (Show on board, Search, Route from R1, Preview to D1, Connect to D1, Run DRC, Back), Connect enabled only with a snapped preview, pad names on the buttons, Escape closes a context menu or the palette first and then leaves, also during DRC; an overlay copy of Leave sits above the palette.
- First seconds: the practice net is highlighted with the native net treatment from the first frame (`tour_highlight`), the ratsnest is at least 2 px, Search is the single primary action after the reveal and shows its key cap; the dark plated hole is lighter so pad numerals read.
- 960: the navigator is collapsed from the first frame, so the free slot's left edge does not move when Checks opens (test asserts it); pads stay in place.
- Routing HUD: a 136 x 24 card above the segment with layer and length only; the highlight chip is hidden in a tour.
- Right-click: pads win over tracks; a wrong target keeps the selection and says "Start at R1, pad 2."; the menu is 136 wide, one 28 pt row, placed above R1 with 12 pt clearance; a refused Route says why on the instruction line.
- Reveal: each grid is clipped with its drawing; the reveal is cut on input, resize, view change, a frame gap over 100 ms and reduced motion.
- Ending: one primary action per phase, Undo after the commit and after completion, zero counts neutral, "No errors or warnings" on the baseline of the former finding, Checks count width reserved (Search does not move).

Added after the first pass of the round:
- "Leave tour" has a help text. Without one, Rune recorded no box for it, so the Checks tooltip of the origin popped up under the pointer after the click.
- Below 1100 wide the action buttons sit side by side in one row (a stacked "Cancel route" touched the board outline at 960).
- Dark plated holes in `crates/render/src/pcb/kelvin.rs` are lighter (oklch lightness 0.17 to 0.8) so that pad numerals read. This is visible outside the tour: every dark board.

Evidence of this round (README in `~/kelvin-build/021/tour/review-3/`):
- `cargo test -p kelvin-app tour::tests`: 7 passed. Five one-line breaks applied together made the five targeted tests fail (docks not restored, tool refusal removed, navigator collapse off, a failed ratsnest query read as no gap, reduced motion ignored); the split-restoration test was also seen failing against the old `hand_tab_to` path. The drift test is unrelated and passed.
- Restoration pixel diff (origin: dirty tab 3 of 3, split view, selection, undo history, Checks open): Escape 0 at 1440 and 960, light and dark. Leave button with the pointer moved to the canvas 0 in all four, against a baseline with the same pointer move. With the pointer left on the Leave spot: 0 at 960; at 1440 3,424 (light) and 3,420 (dark) grid-dot pixels differ (dots 8.5 pt off, board drawing identical) until the pointer moves. Cause not found.
- Ratsnest contrast 6.38:1 light, 6.55:1 dark; 5 px at 1440 and 4 px at 960 in the 2x image.
- Grade table: worst grade B (dark pad numerals about 3.3:1; at 960 the board sits left of centre before Checks opens). No C, D or X.
- `python3 ~/kelvin-build/021-size-check.py`: 0 over.
- Not run in session 0: the real operating system reduced-motion setting, a native window, release-build timing.

Open: the 1440 grid-dot phase above; entry and invitation, Help and Search "Take the tour", ledger outcome, "Review an example", asynchronous preparation, run-id stamping of a DRC that ends after Leave, native menu items and console or IPC entry points beyond the dispatch guards.

## Status before (2026-12-18, 23:00 GMT)

Checkpoint 2 is packaged at `~/kelvin-build/021/tour/review-2/` (README there). Every frame and snapshot was judged on seat-app1 at 1440x900 light and dark and 960x640 light.

Found and fixed while judging the checkpoint:
- `dock::free_with_checks(.., true)` ignored the Checks dock (the inspector content flag read the stored layout), so the fit targeted the closed slot and D1 slid under Checks. Fixed in `dock.rs`; the new test measures the extent inside the open slot.
- `dock/viewport.rs::preserve` re-anchored the pinned practice canvases in window space and dropped their pin, so at 960 wide the board kept its window position while the navigator closed and half of it landed under Checks. Pinned canvases now only take the new viewport (the pin keeps pad positions slot-relative). The test `opening_checks_through_the_dock_keeps_the_extent_in_the_free_slot_and_at_1440_the_pads_in_place` failed before this change (extent 338..866 outside slot 0..640 at 960) and passes after.
- The pad right-click menu was KiCad's full footprint menu (Cut, Delete, Properties). In the tour it is one row, "Route" (disabled with its reason on any other pad or before the first check); no other board context menu opens.
- Footprint property fields in the navigator (typing into the practice board) are not shown in the tour; Checks marker menus and the Checks options button are off.
- Escape leaves the tour from a focused tour button; the route crosshair is not drawn over the margin.

## Done

- Prep: motion capture tool, facts, Rune note, Lamp check (sections below).
- Lamp embedded under `crates/app/assets/tour/lamp/`, extracted per run to an owner-only temp folder, opened as a real project.
- One camera pose for Board and Schematic (`shell/tour/align.rs`, `Canvas::pin_to`): endpoints share one screen position, the pin follows viewport changes in the same frame; Fit zooms re-run the layout (`tour_refit`), a resized window too.
- Reveal: one moving clip edge, 320 ms `TOUR_REVEAL`, cut when keys or reduced motion drive it.
- Title bar in tour: "Tour . Lamp", "Temporary copy", Search with key caps, Leave tour at the trailing edge.
- Margin sentence and action per fact (`tour/facts.rs`, `tour/view.rs`): drawing, search, gap, locate, armed, routing (mouse and keyboard wording), prove, remaining, done; transient notes ("Check the board first...", "Start at R1, pad 2.", "Finish at D1, pad 2.") clear when the facts change.
- Practice Search (`tour/search.rs`): "Tour commands" group, help line, Try "drc" chip; the palette lists only allowed actions.
- Action guard (`tour/guard.rs`): `State::run` refuses every action outside an allowlist with "Leave the tour to {action}."; Fit zooms refit the pair.
- Route gating (`tools/route.rs`): press and release must land on the pad the tour expects (R1 pad 2 to start, D1 pad 2 to finish); double click never finishes; track drag is off; the route tool ends itself when the gap closes.
- Quiet board: fabrication and courtyard layers hidden, pad net text off, for the tour board only.
- Agent requests get a busy reply while the tour runs; autosave and recovery are off; Escape at the tour root leaves; Lamp is exempt from FirstBoard, FirstCheck, the old-format prompt and the 90 s agent offer (the practice board is installed without `receipt::installed`).
- Route inspector in the navigator got its missing horizontal padding (`tools/route/inspector.rs`; it clipped its labels at the sidebar edge in every route).
- Tests (`shell/tour/tests.rs`, each seen failing once against a broken line): endpoint drift at 1, 1.5 and 2 times scale, docked and undocked, at 1440x900 and 960x640 (worst 0.000000000 physical pixels over the 12 poses); opening Checks through the real dock keeps the extent inside the free slot and, at 1440, the pads in place; Leave returns the open board, view and docks.

## Decisions

- Isolation reuses the tab-swap machinery without adding a workspace tab: `State.tour: Option<Box<Tour>>`, the origin `State` is held by the tour, `workspace::park_for_tour` and `unpark_from_tour`. Leave takes `self.tour` before swapping back.
- Key caps come from `s.keymap.caps(action)`.
- Practice Search lists only `RunDrc`, `ViewBoard`, `ViewSchematic`, `ToggleChecks`, `RouteSingleTrack`, `Undo`, `Redo`; the palette runnables are filtered while a tour runs.
- A click on the board is accepted as a route start or finish when it lands within 0.8 mm of the pad centre (`TOUR_PAD_REACH`); the preview and the fix still use the router's own snap.

## Blocked

- 19:10 GMT: `pc-sh` exit 75 (drive C 5.5 GB free, floor 10 GB). At 19:23 GMT drive C showed 26.8 GB free.
- 20:14 GMT: `pc-sh` exit 75 again (C 9.5 GB, then 9.1 GB; at 20:18 GMT 6.2 GB). At 20:22 GMT C showed 31 GB and builds went on.
- 20:41 GMT on: `pc-sh` exit 76, lane `021-attach-live` holds seat-app2 with a cargo build in the same checkout and target folder; I retry in the background and write code meanwhile.
- 21:28 to 22:12 GMT: seat-app2 starved by `021-attach-live` chaining calls; the orchestrator moved me to seat-app1 (builds 16 on, tests green, drift 0.000000000 px).
- 22:28 GMT: `pc-sh` exit 75 on seat-app1 (drive C 2.9 GB free of 975 GB, floor 10 GB; the seat's target folder is 8.7 GB). The batch written after 22:25 (tour pad menu, hidden selection details in tour, marker menus off in tour, Escape from a focused tour button, an extent-in-open-slot test) is written and not built; I retry every few minutes.

## Remaining

Capture package (review-2), then: native menu items and file drops outside `run`, plugin, console and IPC entry points, clipboard, entry (invitation), Help and Search "Take the tour", ledger outcome, asynchronous preparation ("Opening the practice board..."), run-id stamping of async results (a DRC that ends after Leave), `Review an example` fork, a11y names for the two pads, focus on Run DRC at the last step, cancel during DRC and Leave during a route captures, a window run for real frame timing, a release-build timing on a clean machine.

## Prep for the new concept (2026-12-18, 19:45 GMT)

Evidence files: `~/kelvin-build/021/tour/prep/` (strips, reports, scripts). All runs use the installed Kelvin 0.2.0 app headless on the Mac (`KELVIN_OFFLINE=1`, ecc83 private copy, 1440x900 at 1x, light). No `cargo` ran on the Mac. The branch build on seat-app2 was not needed for any of this.

### 1. Deterministic motion capture

`tools/motion/capture.py` (commit `b60778a4b`). It copies the project to a scratch folder, runs `kelvin-app --scene S --script J --start T --frames N --fps F --every K --cols C --strip PNG --trace JSONL` twice, requires the two strips to be byte-identical, writes `LABEL.png` (the filmstrip), `LABEL.json` (the report) and the run logs. Window and tile count are given as `--start`, `--duration`, `--tiles`; `--fps 120` is the default; `--crop KEY|x,y,w,h` crops every tile.

```
python3 tools/motion/capture.py --app /Applications/Kelvin.app/Contents/MacOS/kelvin-app \
  --project ecc83-pp.kicad_pro --scene default --script dock.json \
  --start 0.45 --duration 0.8 --tiles 12 --out OUT --label dock-open
```

The scripted input is Rune's script JSON (`{"t":0.5,"key":"checks","type":"tap"}` taps an element by key; `x`/`y`, `type: key|shortcut|drag|wheel` also work). The clock is virtual, so the same scene, script and window give the same pixels: two runs gave the same strip SHA-256 in all three proofs.

Timing is the per-frame `cpu_ms` of the trace, run through a model of a display that shows a frame on the first vblank after its CPU work ends (drawing starts at the later of the vblank and the end of the previous frame). It reports CPU p50, p95 and max, missed deadlines (frames over 8.333 ms at 120 Hz), the worst gap between modelled presents, gaps over one vblank, and the three slowest frames.

| transition (ecc83, 0.8 s window, 120 Hz) | frames | cpu p50 | cpu p95 | cpu max | missed 8.33 ms | worst modelled gap | strip |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Checks dock opens (tap `checks`) | 96 | 0.42 ms | 0.82 ms | 2.91 ms | 0 | 8.33 ms | `prep/dock-open.png` |
| Search palette opens (tap `search`) | 96 | 0.66 ms | 1.37 ms | 6.98 ms | 0 | 8.33 ms | `prep/palette-open.png` |
| Split view toggled (tap `view-split-toggle`) | 96 | 0.56 ms | 0.92 ms | 5.32 ms | 0 | 8.33 ms | `prep/split-open.png` |

What it does not measure. Headless frame cost is CPU only; the GPU side shows in the run log (`canvas: scene gpu` p95 0.95 ms in the dock run). Real presented-frame intervals need a window: `kelvin-app --native --trace` records `present_dt_ms` from the macOS present-time source (`vendor/rune/src/tooling/trace.rs:70`, `record_presents`). That needs the Mac mini screen, not this MacBook, and was not run. The dock strip also shows the first tile before the tap, so a strip starts a little before the input: use `--start` just under the script time.

### 2. Facts for the concept

**2a. Why ecc83 shows "Edited" and "40 board updates from the schematic".** Separate copies of each demo, one run each, `default` scene plus a script (tap Checks, tap Run DRC), read from the accessibility tree at 4 s and 9 s:

| action | title | update pill | DRC result |
| --- | --- | --- | --- |
| open, idle (0.5 s and 4 s) | clean | none | not run |
| DRC with "Refill all zones before performing DRC" on (the default) | Edited at once | "40 board updates from the schematic" after the 0.35 s settle | 0 errors, 2 warnings |
| the same with the option off (Checks, options menu) | clean | none | 0 errors, 2 warnings |

Cause. `run_drc` refills the zones by default (`shell/checks/run.rs:487-519`); `keep_filled_zones` (`shell/zone_fill.rs:105`) hands the filled board to the engine and sends `zone.merge_filled`, which is a real edit: the revision moves and the title says Edited. The board-versus-schematic check (`shell/workspace/sync.rs:234`, `poll`) runs again whenever the revision moves and `baseline` (212) only covers the open itself, so the first refill makes the pill appear. The 40 is real, not a bug in the check: `kelvin pcb update ecc83-pp.kicad_pcb --dry-run` lists 46 rows (15 unit metadata, 15 sheet name, 6 footprint changes to library footprints, 6 fabrication attributes added, 4 removed) that the app groups to 40. The ecc83 board was last saved by KiCad 9.0 and its metadata is behind its schematic.

The same holds for every demo I tried, with refill on: pic_programmer (Edited, 0 updates, no pill), stickhub (Edited, 196), video (Edited, 0), interf_u (Edited, 90), sonde xilinx (Edited, 75), ecc83 (Edited, 40). With refill off none is Edited and none shows a pill. A tour that runs the check on a scratch tab must turn refill off on that tab (`State.checks.refill_zones`, `Checks::default` has it on) or it will show Edited and a pill for every board. Not measured: revision and undo depth (no readout in a headless run on the Mac; needs a probe on the PC).

**2b. Which board.** Findings by board, refill on and off, from the same runs:

| board | footprints | DRC (refill on) | refill off | schematic loads (pill shows it) | packaged today | size |
| --- | --- | --- | --- | --- | --- | --- |
| pic_programmer | 63 | 0 / 0 | 0 / 0 | not read (0 updates, so no pill) | yes | 1.3 MB |
| stickhub | 94 | 0 / 0 | 0 / 0 | yes (196 updates after refill) | yes | 2.9 MB |
| video | 189 | 0 / 0 | 0 / 0 | not read (0 updates) | no | not measured |
| ecc83 | 15 | 0 errors, 2 warnings | same | yes (40 updates) | no | 876 KB |
| sonde xilinx | 25 | 0 errors, 1 warning | same | yes (75) | no | 688 KB |
| interf_u | 25 | 2 errors | 3 errors (stale fills) | yes (90) | no | 1.5 MB |

Findings in words. ecc83: two warnings on P4, "Segment on" at (142.9220, 136.5250) and (153.1620, 136.5250) mm, silkscreen cut by the board edge. Easy to explain, easy to see, and fixing it is a nudge. sonde xilinx: "Footprint doesn't match copy in library: J2", a library parity warning, not geometry. interf_u: zone errors ("Zone [GND] · U5: 1 of 2 minimum", "U9: Thermal relief connection to zone incomplete"), real but they need zone vocabulary. The shipped pair has no finding to explain: a tour that shows a finding on pic_programmer or stickhub must make the finding itself (the `checks-drc` scene deletes four tracks of pic_programmer in memory; that is a fixture, not content). Cross-probe on ecc83 is real (selecting U1 on the board puts the schematic on U1C, seen in the 0.2.0 renders of checkpoint 1).

**2c. What packaging ecc83 as a third demo takes.** `xtask/src/package.rs`: `DEMO_BOARDS` (line 11, `[&str; 2]`) becomes three; `stage_demos` (192) copies the folder minus `.history`, caches and locks (876 KB); `demos_run` (552-568) loops the names through `demo_project_in`, then opens the packaged pic_programmer and prints "both demo boards found". `docs/credits/kicad-demos.md` says "two unmodified projects" and lists the authors; ecc83 needs a line (KiCad's `LICENSE.README` covers the demos under CC BY-SA 4.0, the packaged `LICENSE.CC-BY-SA-4.0` already ships). Surprise: ecc83 holds two projects (`ecc83-pp.kicad_pro` and `ecc83-pp_v2.kicad_pro`, each with a board and schematic) and `demo_project_in` (`crates/engine/src/project/paths.rs:153`) takes the first one `read_dir` returns, so the tour must name `ecc83-pp.kicad_pro` itself. The first-run board list (`first_run/mod.rs:247`) and the welcome demo list (`project_manager/welcome.rs:32`) are separate and need no change for a tour-only board. The cost is about ten lines plus a package run on the PC; no engine change.

**2d. A clean scratch copy and the way back (`shell/workspace`).**
- Opening goes through `workspace::open_project` (`mod.rs:330`): it refuses while the origin tab is busy (`why_busy`, 225-245: plugin, running command, saving, zone fill, running check, autoplace, library load, opening, an open dialog or confirm, the Python console) with a bell and a "Not now" toast, and `tab_of` dedups by path. A tour that starts while a check runs, or whose tab is busy when it ends, cannot open or close the scratch tab. The tour has to test `workspace::busy` before it starts and decide what to do on the way out.
- `park_and_add` (305) appends the new tab at the end. `remove_active` (365) returns to `closing + 1`, else `closing - 1`. Tabs A, B, C with the tour started from A: closing the tour tab lands on C. The way back must be `activate(origin)` by identity (the origin `engine_nonce` or path), then close the scratch tab; tab indices can move if the user closes tabs during the tour, so close of other tabs must be refused or tracked.
- `open_in_place` (`project_manager/mod.rs:305`) claims a lock file in the project folder, adds the file to the recents (`remember`, 269) and, when the tab closes, `close_current` writes a local-history backup. A scratch copy in a temp folder pollutes the recent list unless the tour opens it by another path.
- `receipt::installed` (`receipt.rs:68`, called from `shell/mod.rs:1303`) runs on every open: it writes ledger `FirstBoard` with `own: !demo::is_copy(project)`; `is_copy` only knows the "Kelvin demos" folder (`project_manager/demo.rs:15`), so a scratch copy elsewhere counts as the person's own board, arms the agent offer (90 s, when AI is on and no offer was made yet) and shows the old-format prompt (ecc83 is a KiCad 9 file, `version 20241229`, so `major_of` says "KiCad 9"). A tour tab must be exempt from all three. `check_finished` only writes `FirstCheck` and the toast when the first-open timer is set, so it stays quiet for a later open.
- A dirty scratch tab: `workspace::holds` and `ask_before_quit` ask to save parked unsaved tabs when the app quits; autosave (`autosave.rs`) snapshots dirty documents for the recovery offer. Keeping the tab clean (refill off, no edits) avoids both; the person trying a tool on the scratch board (route, move) makes it dirty, so the tour needs an exempt flag on the tab or a discard on leave. Not verified in code: what autosave does for a tab with a scratch path.

### 3. What Rune animates today

Source: `vendor/rune/src/el/motion.rs`, `el/visuals.rs`, `flight.rs`, `el/tx.rs`; app side `theme/motion.rs`, `canvas/mod.rs`, `shell/stage.rs`, `shell/ghost_diff.rs`. Measured rows come from the table in section 1.

Can do, and how:
- **Layout position and size on a spring.** `El::motion(Spring)` (inherited) springs layout and colour changes caused by an input (`motion.rs:89`). Pin and size changes of keyed, laid-out elements glide with no per-frame code. The dock opening and the split toggle are this (rows above: 0.8 ms and 0.9 ms CPU p95, no layout jump). `hold_landing_width` (`motion.rs`, end) lays text out once at the landing width so a panel that widens does not rewrap on each frame. `lead`/`width_leads` make the leading edge move first.
- **Opacity.** Enter and exit run on `Transition` (default 0.2 s in, 0.15 s out); `opacity_motion` sets a curve and a delay on the element's own opacity. Theme helpers: `fade`, `enter_only`, `drawer_aside`, `rise`, `flip`, `hand_over` in `theme/motion.rs`.
- **Transforms.** `offset`, `scale` and `rotate`, each with its own `*_motion` curve (`motion.rs:113`, `visuals.rs:364`, `:381`). Layout keeps the unscaled box, hit testing follows the transform, text re-rasterizes at rest. `live_offset`/`live_scale` bind to a live value for gesture-following motion.
- **Shared-element flights.** `El::matched(id)` moves an element that disappears in one place and appears in another along one straight path with its velocity, radius, fill and opacity, drawn above the window (`Tx::unclipped_flights` lifts the clip); `Tx::fly_text` and `Tx::launch` fly text from one keyed field to another (`flight.rs`). The sent-message and tab-to-sidebar cases are the model.
- **Blur, backdrop blur, cutouts, soft clips, shadows.** `blur_motion`, `backdrop_blur`, `cutout_circle` (a round hole punched through a subtree, such as a spotlight), `clip_fade` (`visuals.rs:248`, `:477`; `el/backdrop.rs:34`). Each draws an isolated layer, so measure before using on a large subtree.
- **Canvas camera moves.** `Canvas::fly_to((center, points_per_nm), Curve)` flies on a spring or tween with centre linear and zoom in log space, and settles exactly (`canvas/mod.rs:213`, `fly` at 358). `State::fit`, `probe_to`, `go_to` call it with `motion::SLOW`; `panel_insets` keeps the target clear of docks (`shell/stage.rs:391-500`). A user drag, wheel or key cancels the flight. The `calm` and `smooth` flags fall back to a jump.
- **Overlays on the canvas.** Two routes. (1) A Rune `Shape` (lines, dashed lines, circles) built in `view()` from board coordinates through `ghost_diff::to_screen` (`shell/ghost_diff.rs:372`), which reads the current camera every frame; this is how the agent's ghost and the DRC markers sit on the board and it follows a camera flight exactly. (2) A keyed `El` over the canvas, positioned from `Cx::layout(key)` of a real element (`runtime/layout_read.rs:239`, `rune::memo::layout`) and `.inert()` so it never takes input. Route 1 is the one for anything that must stick to a footprint during a pan or fly.
- **Input and timing hooks.** `Tx::wake_at(t)` schedules a wake; `Tx::animated()` makes a commit play its motion; `Tx::instant()` and `settle()` land it at once (`el/tx.rs:380`, `:702`, `:713`, `:741`). `Cx::is_reduced_motion()` (`runtime/cx.rs:298`) and `theme::motion::reduced()` give the reduced path.

Cannot do, or traps to design around:
- **Motion needs a cause.** An entrance, exit or layout spring plays only in a commit an input in the window caused. A timer or poll commit (a tour step that advances itself, a result from a thread) lands at once, with text whole and no fade, unless the handler calls `tx.animated()` (`motion.rs`, `transition` doc). Any self-advancing step must go through `Tx::animated`.
- **Reduced motion.** `offset`, `scale`, `rotate` land at once, `matched` flights do not run (old exits, new enters, in place), the canvas `fly_to` jumps. The reduced path of any concept is a crossfade by construction; test it with `--script` under the reduced setting.
- **No spring on a world-anchored overlay.** A ring or label tied to a footprint cannot "glide" with the layout spring while the camera also flies: the target moves every frame. Draw it as a `Shape` from board coordinates (route 1) or accept a separate gliding element and measure the lag; checkpoint 1's pin-spring plan was never measured and stays dropped.
- **Layer cost.** Rotate, blur, cutout, backdrop blur and partial group opacity render the subtree in its own layer. Fine for a card, expensive for the whole canvas.
- **The canvas is one surface.** Elements cannot be inserted between board items; everything the tour adds sits over the board or in the Rune chrome, with `raise()` or `paint_order` for stacking.
- **120 Hz is a target, not a measurement here.** Headless gives CPU per frame only (above). `Spring::new(duration, bounce)` is critically damped at bounce 0 and about 98.6 % settled at `duration`; theme `SLOW` is 0.17 s, `MODERATE` 0.16 s, `FAST` 0.08 s (`theme/motion.rs:6-19`). A tour move longer than that needs its own authored spring, and the design bar's rule for frequency applies: first-time, rare motion may be slower, keyboard-started actions have none.

### 4. Lamp check (2026-12-18, 19:48 GMT)

Astra's concept (`~/kelvin-build/021/tour/concept/concept.md`, "The last trace") arrived at 19:47. A private copy of `concept/lamp` run through the same script (tap Checks, Run DRC) on the installed 0.2.0 app: 1 error, 0 warnings, "Missing connection between items: R1 · D1", with refill on and with refill off. The title stays clean and no update pill appears either way (no zones, so no refill merge). Lamp is 36 KB, three files, KiCad 10 format (`version 20260206`), so the old-format prompt does not apply. Not packaged: it would join `DEMO_BOARDS` (section 2c). Not read in this run: the "5 ignored" count and the ratsnest-only top edge.

## Build plan (2026-12-18, 19:56 GMT)

Where the code goes: `crates/app/src/shell/tour/{mod,lamp,align,reveal,view,scenes}.rs`, assets in `crates/app/assets/tour/lamp/`.

Decisions taken from reading the code (not in the concept):
- The Rune canvases already render as separate effect slots (`CANVAS_MARK + index`, `canvas/compositor.rs`); `stage::view` shows one per view, `workspace/split.rs` shows two side by side. The reveal mounts the `SHEET` slot full size and the `BOARD` slot above it inside a width-limited clip, both with explicit full size. No renderer change.
- Sheet canvas world units are schematic internal units (100 nm), board canvas units are nm. Equal physical scale means `points_per_nm(sheet) = 100 * points_per_nm(board)`. The sheet is shifted by the measured difference at R1 pad 2 and the D1 residual is checked to be zero before the reveal is enabled.
- Start and leave reuse the tab swap machinery (`workspace::hand_tab_to`, which moves the Tab fields and leaves Window and Carried fields with the window) but never add a workspace tab: the origin `Box<State>` is held by the tour owner (`State.tour`, a Window field) and swapped back by identity. `park_and_add`, `remove_active` and the neighbour rule are not used.
- Sheet pin lookup is `State::pin_of("R1", "2")` and `focus_position`; board pad lookup is `board.footprints[].pads[]` by reference and number, as `tools/route.rs::route_from_pad` does. Route starts through `route_from_pad` with the real pad id.

Order: (1) Lamp assets, extraction, fixture check; (2) `tour-drawing` scene, aligned cameras, instruction line, Leave; (3) reveal composition and tween, reduced-motion cut; (4) Search to drc to finding to route to stale to DRC zero with the existing tools, guarded; (5) isolation gaps and Leave; (6) checkpoint 2 captures. Entry points (invitation, Help item) stay scene-only until after checkpoint 2.
