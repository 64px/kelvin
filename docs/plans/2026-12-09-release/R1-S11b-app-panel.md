# R1-S11b The app shows what the router understood, draws the clean part while it runs, and lets the user fix and keep

| | |
| --- | --- |
| Track | Autorouter, the new core. Stage B |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group R-1 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Ember 1.1: the work is rows, cards and wiring that the text below specifies to the control, as R0c is. Sonnet 5.5 reviews step 1, which reads engine data. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group R-1 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: Sonnet 5.5 for code; the orchestrator judges the snapshots against `docs/design-bar.md` |
| Size | L, about 1,500 changed lines (app 1,150, tests 350) |
| Depends on | R0c (the Setup, running and review cards; this package adds to them), R1-S11a (the argument names), R1-S4a and R1-S4b (the intent data), R1-S10a (keep and region), R1-S10b (`moved`), R1-S10c (fix text), R1-S3b (`Job::latest()` for the live preview), T1a (app files) |
| Blocks | R1-gate (the interactive rows and the sign-off pictures) |
| Owns | new `crates/app/src/shell/tools/autoroute_intent.rs`, `autoroute_keep.rs`, `autoroute_repair.rs`; edits in `autoroute_panel.rs`, `autoroute_review.rs`, `autoroute_options.rs` (R0c's files), `tools/route/scenes.rs`, `shell/scene_table.rs` (rows), `shell/keymap.rs` (two rows) |
| Shares | R0c's files (R0c first); `tools/route/autoroute.rs` with T1a, R0b, R0e, R0c (all first) |

## Outcome

- The Setup state of the Autoroute tab (R0c, placed in the bottom dock by W3A; the mockup `window-autoroute.png` shows this section as the table that fills the tab's left cell: columns Net, Kelvin reads it as, So it will, Sure?) has a section "What the router read" that lists the nets that are not plain signals, each with its role, a confidence word, a Hard or Soft tag and the evidence in a line, and lets the user change a role, demote it to soft, protect the net, or skip it, before anything runs. A net that may carry mains stops the run with a banner and a Confirm button.
- While the router runs, the part of the result that has passed the check is drawn on the board as it grows (first copper within the spec's times), the running card says what it is doing, and Stop keeps what has been checked.
- A failure row says what blocks it, by how much and what to do, and has a button "Route again with {w} mm" for a width fix (for this run only; the net class in the file is not changed). Keeping works by net (R0c) and by a box drawn on the board; "Keep and route the rest" writes the kept part and starts the next run on the others with the kept part protected.
- After a footprint is moved, the toast offers "Repair around {ref}", which runs the local repair and draws the new copper at once.
- Closes: R2 (user half), R22 (user half), R25 (user half), D12 (app half), R21 (user half).
- Rows that turn green: the interactive rows of the harness on the app path (R1-S2a: `first_copper_ms` on `pic_programmer`, `sonde`: 150 ms and 300 ms of spec 10.6 for T1, and T2 as measured), the pictures of Proof judged against the design bar, and the app tests of Proof.
- Risk experiment: none.

## Findings covered

| Id | Sev | One line | Current anchor |
| --- | --- | --- | --- |
| D12 (app) | S2 | The router's understanding is never shown; no Stop-and-keep with a visible partial; no keep by region; no way to repair after a move | `crates/app/src/shell/tools/route/autoroute.rs`, `tools/autoroute_card.rs` (before R0c); spec 7.1 |

## How the code works today

After R0c, `autoroute_panel.rs` holds the Setup card (scope, "What the router found", options, favour, limit, after), `autoroute_review.rs` the review card with ticked nets and ghost marks (`ghost_diff::Mark::{Stroke, Disc}`), and `autoroute_options.rs` maps the choices to the arguments of `board.autoroute`. The worker runs `AutorouteInput::run(job)` off the frame thread; the frame reads `job.phase()`, `job.progress()`. R1-S3b adds `Job::latest() -> Option<Arc<Checkpoint>>`, the last clean prefix of the log. The engine's `board.autoroute_intent` is a query the app can call with `engine.query(..)` as `describe` is called.

## Work, in order

1. **Engine reads for the card (Sonnet reviews).** In `autoroute_options.rs` add `fn intent_arguments(&self) -> Value` (the `board.autoroute_intent` arguments for the current scope; `only_non_signal: true`, `limit: 40`) and a struct `IntentRow { net, role, confidence: f32, hard: bool, evidence: Vec<String>, voltage: Option<f64>, blocking: bool }` parsed from the reply (R1-S4a's JSON). The call runs off the frame thread together with `describe` (R0c step 1), and the `intent_rev` it returns is kept in the panel state and sent with the run. Overrides the user makes are kept as `Vec<Override { net, role: Option<String>, min_width_mm: Option<f64>, protect: bool, skip: bool, soft: bool }>` in the panel state and sent as `intent_overrides`.
2. **The "What the router read" section** (`autoroute_intent.rs`), placed between "What the router found" and "Options" of the Setup state, collapsed to a one-line summary by default ("14 nets with a purpose: 1 ground, 4 power, 2 pairs, 2 clocks, 5 others") with a disclosure; open it and the list scrolls (max 8 rows visible). In the bottom dock of 2026-12-09 (see R0c step 4) this list is the net table of the tab's left cell and is open by default when the dock is at its 248 pt height; the one-line summary is the collapsed form when the dock is shorter. Row strings, exact:
   - Net name in mono; the role word ("Ground", "Power", "Pair", "Clock", "Bus", "Analog", "Switch node", "High voltage", "RF", "Reset"); the confidence word ("High" at 0.85 and over, "Medium" at 0.60 to 0.84, "Low" below, the number in the help text); the tag "Hard" or "Soft" (a small tag in the muted style, not a colour carrying the meaning alone); the voltage when known ("5.0 V").
   - A second muted line: the evidence in words, joined with " · ": "power symbol +5V", "pin type power in", "pair name and the same chip", "crystal Y1", "net class POWER", "rule in the board's rules". At most one line, truncated with an ellipsis; the full evidence in the row's help text.
   - Controls on the row, shown on hover and on keyboard focus (a menu button "…" always present for the keyboard): "Change role" (a select of the roles), "Make soft" (a check; a hard role becomes a preference that is relaxed when it blocks), "Protect existing copper" (a check, default on), "Skip this net" (a check). Each change updates the overrides and marks the row "Changed" in the muted style; a "Reset" text button on the section header drops all.
   - The decoupling pairs are not rows (they are not nets); the summary line counts them ("6 capacitors placed first").
   - Board-only inference (R1-S4a): a muted line at the top of the section "No schematic: roles are guessed from the board alone. Only the surest are hard."
3. **The blocking banner** (R1-S4b policy): when any row has `blocking`, the card shows above the Route button a warning-coloured row "Check before routing: {net} may carry 230 V" with the buttons "It does" (sets `confirm_hv`, hard creepage), "It does not" (sets the role to Signal by override). The Route button is disabled until each blocking net is answered, with the status text "Answer the question above." Never route past it.
4. **Live preview while running** (`autoroute_review.rs` shares the marks function). In the frame loop, while `autoroute_run` is set: read `job.latest()`; when its `clean_len` changes, rebuild the ghost marks from its `changes` (the function `marks`) and draw them as the preview colour; the first draw happens at the first checkpoint (R1-S3b publishes the first at 2 s or at the first clean connection, whichever is first: **Open for Neon** if the first copper time should be earlier on T1; the spec's 150 ms is the stage C fast-emit figure and is reported, not gated). The running card line reads "{n} of {total} routed and checked" next to "{routed} laid" so that the two numbers are never confused. Stop (first press) keeps the checked part (R0b); the card then goes to the review card with what was kept. Frame cost: the marks are rebuilt only when the checkpoint changes, at most twice a second.
5. **Failure rows** (extending R0c's "Not routed" section, `autoroute_review.rs`): below the pad names and the reason, a muted second line with the blocker and the gap: "{blocker} leaves {gap} mm, needs {need} mm" (from R1-S10c's fields, `gap_um` and `need_um` in mm with two decimals), and a third line, the `fix` text. When the fix is a width ("Allow 0.40 mm track width at JP1.2"), a text button "Route again with 0.40 mm" adds the override `{ net, width_mm }` (a track width for this net for this run: it beats the intent's width and the class width, and the board's minimum track width rule still applies; R1-S4a lists `width_mm` among the override keys, step 6 there), re-runs that net only (`nets: [net]`, `keep_nets` for the rest) and on success adds the result to the kept set. The net class in the file is not touched. Press on the row flies to the neck point (R0c's `reach`).
6. **Keep by region** (`autoroute_keep.rs`). In the review card, a text button "Keep area…" arms a box tool (use the existing rubber-band selection tool of the board editor: read how the checks panel or the select tool draws a box, `tools/select*.rs`; no new gesture): the box in mm becomes `keep_regions_mm`; entries whose copper all lies in it are ticked, the others unticked, and the button "Keep and route the rest" replaces Keep: it calls `board.autoroute_accept { mode: "keep_and_reroute", run_id, keep_nets, keep_regions_mm }` (R1-S10a), then starts the next run with `nets` = the returned `reroute_nets`, `keep_nets` = the kept nets and the same options, and opens the running card. The board lock of R0e covers the whole sequence; if the accept is refused (stale run) the card says "The board changed. Run again." and nothing is written.
7. **Repair prompt** (`autoroute_repair.rs`). After a move or a rotation of one footprint by the move tools commits (find the commit hook that fires the toast of the move tool; one hook, do not poll), if the footprint has at least one pad on a net with copper touching it and the move is at least 0.05 mm, show a toast "{ref} moved. Repair around it", with a button "Repair" and the usual dismiss; it is not shown for a part with no copper attached, and is never shown while a run or review is open. Pressing it runs `board.autoroute {moved: [ref]}` through the same run machinery (running card; the checkpoint is drawn at once; on finish the review card is skipped: the repair is kept as one undo step, with a toast "Repaired {n} connections around {ref}" and Undo; failures open the review card's "Not routed" section). **Open for the owner**: whether the repair should keep without a review (recommendation: yes, because a repair is local and one undo step undoes it; the first run of a whole board keeps the review).
8. **Presets** (`autoroute_options.rs`): a three-way segmented control "Fast", "Balanced", "Thorough" at the top of Options, default Balanced, with the help text of R1-S11a's table; it replaces R0c's "Favour" row? **No**: the two are different things (via preference versus effort). Keep both; the control is above the limit row. The arguments are `preset` and, when the user touched Favour or Limit, the explicit values (which beat the preset).
9. **Scenes** (real engine, not invented data, as R0c's): `route-autoroute-intent` (Setup with the section open, `pic_programmer`: ground, power, a clock, the pair-free board), `route-autoroute-intent-changed` (one row changed), `route-autoroute-hv-banner` (the `synth_hv_creepage` board), `route-autoroute-running-preview` (a run stopped at a checkpoint so that ghost copper and the two counts show), `route-autoroute-review-fix` (a failure with its blocker, gap and "Route again with" button: `pic_programmer` JP1.2 case after R0a), `route-autoroute-keep-area` (a box drawn, two nets ticked, the button "Keep and route the rest"), `route-autoroute-repair-toast`.

## Proof

Run `--snap` for each scene on the light theme, open every PNG, and write what you see against `docs/design-bar.md` in the progress file (the reviewer reads the pictures). The reviewer must see: the intent section collapsed and open with real values; the tags readable without colour; the banner blocking the Route button; a preview that is the router's real checkpoint; the fix text fitting the card at 1440x900 without clipping; the keep box and its ticks.

Tests (each under the bar of AGENTS.md "Verification"; each author breaks the code line first):

- App, kind "guards a contract" (the user's choice must reach the engine): `an_override_in_the_intent_section_is_sent_as_an_intent_override`: change a role and tick Protect; the arguments contain the entry with exactly those keys. Mutation: drop the entry; fails.
- App, kind "guards a contract" (a safety stop): `the_route_button_stays_disabled_until_a_blocking_net_is_answered`. Mutation: ignore `blocking`; fails.
- App, kind "guards a contract": `keep_and_route_the_rest_writes_only_the_kept_part_and_starts_a_run_on_the_others`: on `pic_programmer` with a dozen tracks removed; run, draw a box around two nets' copper, press the button; the board has exactly those nets' tracks plus nothing else and the new run's arguments hold `nets` = the others and `keep_nets` = the kept. Mutation: write all entries; fails.
- App, kind "guards a contract" (no stale write): `a_stale_accept_writes_nothing_and_says_so`: edit the board between run and accept; the board text is unchanged and the card shows the line. Mutation: ignore the stamp; fails.
- App, kind "guards a contract": `the_repair_toast_is_shown_for_a_moved_part_with_copper_and_not_for_one_without`. Mutation: show always; fails.
- Engine data and the byte-cap tests are R1-S11a's; no test here restates them.

Neon is not asked to review this package; the orchestrator is, with the pictures.

## Out of scope

- Steering guides, layer bias selector, placement advice jump-to-part, keep-out drawing: stage C.
- Changing the net class or the design rules from the card (the fix is a run-local override).
- A separate intent editing window or a table with every net: the section lists the non-signal nets only; "Show all nets" is not added.
- The 3D or schematic cross-probe of a role: not in the release.

## Owner decisions

1. **Repair without a review** (step 7). Recommendation: keep it as one undo step with a toast; default without an answer: as recommended.

## Dropped

The spec's `[Hard]` / `[Soft]` as coloured chips: a small tag with the words, so that the meaning does not depend on colour (design bar).
