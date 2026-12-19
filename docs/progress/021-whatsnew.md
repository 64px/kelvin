# Lane 021-whatsnew: the in-app What's new

Branch `021-whatsnew`, PC seat `seat-app2`. Owner approved the design on 2026-12-19. Pictures, logs and the critique pack: `~/kelvin-build/021/whatsnew/` (`README.md` there says what to judge). Round 1 head `797cc7953`; round 2 answers `review/critique-1.md` (Astra: does not meet the bar).

## The user's task, before the code

Who: a person who updates Kelvin and opens it the next day, about once per release. They want to know what they can now do, in under ten seconds, and then get to work. A new person gets the tour instead. Shortest path: read one line in the opening row, press See what's new once, read seven titles, press Try it on one, or ignore the line and start working (the line leaves by itself). Later: Help > What's new, or Search "what's new", in any editor and in the project manager.

## Done (round 2 state)

- Source: `docs/release/whats-new/0.2.1.toml` (7 items, Astra's copy and targets, optional `focus` field) and its `README.md`. `RELEASES` in `whats_new/mod.rs` embeds each file; a test fails when a file of the folder is not listed.
- The rule: `whats_new.seen` in `kelvin.json`. Fresh install (`ledger.sessions <= 1`, no record): record, show nothing. Update: show. Same version or downgrade: nothing. `claim(dir, version)` is a compare-and-set under the `kelvin_json::update` lock; it is made when the line is presented (and when the list is opened first), and a write error means nothing is shown. Two windows that both owe the line show it once.
- The pending line keeps its start context (`Origin {view, tab, revision, nonce}`): `Pending -> Armed` once the editor is ready (cancelled when work already began), `Armed -> Shown` only when quiet and the claim is won, `Armed|Shown -> Idle` on the first edit, tool, check run, tab or view change. It never inserts a row into an active gesture (`tools.active` counts as work).
- The line (`view.rs::line`): 36 pt row between the title bar and the canvas, `fill(c.ground)` so the dark row matches the canvas, `Updated to 0.2.1 · 7 new things`, See what's new, a × with the accessible name "Dismiss update notice".
- Blocker 1, the board stays still (`shell/dock/viewport.rs::keeping_still`, a `pub(crate)` piece): `keeping_still(s, |s| change)` records the `Frame`, runs the change and runs `preserve`, so the camera compensates window-space geometry. `whats_new::settle` uses it with `tx.instant()` whenever the row appears or goes. Pinned by `the_pad_stays_where_it_was_in_the_window_when_the_line_comes_and_goes` (a pad's window position, at 1440x900 and 960x640: on appearing, by pointer Dismiss, by keyboard Dismiss, and when an edit withdraws it, which must end where the same edit ends without any line).
  - Found on the way: `poll` took the state out of `s.whats_new` before `settle` compared it, so a withdrawal by edit never compensated (the pad moved 36 pt). `poll` now borrows the state.
  - **For the tour**: call `dock::keeping_still(s, |s| <set the state that adds or removes the row>)` and `tx.instant()` where the row appears or leaves. Nothing on the tour branch is touched.
- The list is a nonmodal card (`view.rs::list`, key `whats-new-card`), 420 wide, pinned under the title bar at the left of the canvas; nothing dims the board, canvas keys still work, Esc and the close button close it. It shows "What's new in 0.2.1 · 7 new things", scrolls its body (`max_h` above the tool palette, edge fade as the sign of more), and opens from the line with the line's own release.
- Help and Search: `Action::WhatsNew` (a shell action like About, `Scope::Everywhere`, no PCB command eligibility). Removed from `kicad_action`. Tested in the project manager, Board, Schematic, Symbol, Footprint, Gerber and 3D.
- Try it (`view.rs::try_it`, `unavailable`): checked before anything closes. Unavailable (wrong editor, nothing selected, AI off, command disabled) shows as a disabled button with the reason under the sentence ("Select something first.", "The board editor does this.", "AI is off. Turn it on first."); pressing it changes nothing. Available: closes the card, runs the keymap action, opens the engine form (not marked as from Search, so Cancel returns to the canvas) or the plugin panel, then focuses `item.focus`. "Straight pad exits" opens the router settings at the pad-entry option; "Trusted agent mode" runs the new `kelvin.Agent.mode` (`Action::AgentMode`), which opens the agent mode menu and focuses Trusted; it never changes a setting.
- No fallback to another release: a version without a file shows the card "Kelvin <version> has no list of changes."
- Deviation entry updated: `docs/deviations.md` "Help has a What's New entry...".
- Version: the workspace is 0.2.0 and this lane does not bump it. The scenes (`whats-new-*`) inject 0.2.1; tests use `begin(.., "0.2.1", ..)` and `open_list_of(.., "0.2.1")`.
- Size: `keymap.rs` 1446 of 1471; `shell/mod.rs` edits are on existing lines; `python3 ~/kelvin-build/021-size-check.py`: 0 over.

## For the merge with the tour (the orchestrator unifies)

| Part | Tour | What's new | At merge |
| --- | --- | --- | --- |
| Row height | `tour::entry::ROW = 36` | `whats_new::ROW = 36` | one `frame::ENTRY_ROW` |
| Frame | `Frame.entry` from `s.tour_entry_row()` | the same, from `s.whats_new_row()` (`Frame.window` is now `pub`) | `entry: s.tour_entry_row().max(s.whats_new_row())` |
| Pin | `pin(Some(frame.sidebar + MARGIN_LEFT), Some(BAR_H), Some(frame.inspector + MARGIN_LEFT), None)` | `pin(Some(frame.sidebar), Some(BAR_H), Some(frame.inspector), None)` with `.px(24)` and `.fill(c.ground)`: the row covers the full canvas width so the ground shows under it | one `Frame::entry_pin` |
| Camera | `settle` glide, compensation by hand | `dock::keeping_still` + `tx.instant()` | the tour adopts `keeping_still` |
| Quiet check | `safe_for_invitation` | `whats_new_quiet` | one `State::quiet_for_entry()` |
| Work check | `Origin {project, tab, revision, nonce}` | `Origin {view, tab, revision, nonce}` | one origin with `view` and `project` |
| Exclusion | none | none | `whats_new_quiet` needs `self.tour.is_none() && self.tour_entry.is_none()`; the tour's invitation must not arm while `whats_new` is not `Idle` |

Conflicts to expect: `Frame`, `shell/mod.rs` (field, init, poll line, layout line, dispatch line, `mod`), the `about-license` line of `scene_table.rs`.

## Evidence (seat-app2, debug)

- `cargo test -p kelvin-app --bin kelvin-app -- shell::whats_new`: 15 passed, 0 failed.
- Seen failing first (round 2, each by one changed line, restored, test passes again): `keeping_still` removed from `settle` -> `the_pad_stays_where_it_was...`; the claim made unconditional -> `two_windows_that_both_owe_the_line_show_it_once`; the Armed/Shown withdrawal disabled -> `work_that_happens_before_the_line_is_due_cancels_it...`; the availability check removed -> `an_item_that_cannot_run_is_greyed...`; the body `max_h` removed -> `the_card_fits_above_the_palette...`; `Action::WhatsNew` made a no-op -> `help_and_search_find_the_command_in_every_editor_and_the_project_manager`; the `item.focus` call removed -> `try_it_does_what_the_item_says...`; the card opened with the wrong release -> `see_whats_new_opens_a_card_beside_the_board...`; the optimize form marked as from a list -> `an_optimize_form_opened_from_the_list_returns_to_the_canvas_when_cancelled`. Before the `poll` fix the pad test failed on the edit case by 36 pt.
- Module filters: `shell::keymap shell::palette shell::dock shell::layout shell::native_menu shell::view_action support:: shell::scene shell::frame shell::agentbar ai_switch shell::whats_new`: 136 passed, 0 failed, 5 ignored.
- Snapshots (`~/kelvin-build/021/whatsnew/snaps/`, `kelvin-app --scene NAME --size WxH --theme T --scale 1 --at 2 --snap`): `whats-new-row`, `whats-new-list`, `whats-new-help` (the real Help menu opened from Menu), `whats-new-search`, `whats-new-unavailable`, each at 1440x900 and 960x640, light and dark (40 files in total with round 1 in `snaps/round1/`).

## Grades (screen-grades.md; images judged by eye)

| Picture | Grade | Note |
| --- | --- | --- |
| `whats-new-row` 1440x900, 960x640, light and dark | A | one line, nothing covered; the dark row matches the canvas ground |
| `whats-new-list` 1440x900 light, dark | A | nonmodal card beside the board, seven items, first Try it greyed with its reason |
| `whats-new-list` 960x640 light, dark | A | card ends above the tool palette, the sixth item fades to show more |
| `whats-new-help` | A | the real Help menu, What's new listed |
| `whats-new-search` | A | one hit, "Help > What's new" |
| `whats-new-unavailable` | B | plain note card for a version without a list |

Interaction grade rests on the tests above (pad position, keyboard path, availability, Help and Search in every view); a real window and screen reader were not run.

Not tested: the line at 960 wide with Checks open; macOS and Linux windows; reduced motion. A black sliver at the bottom right of 960x640 snapshots is in the baseline too (`baseline-default-960x640.png`).

## Known limits

- The headless test runtime has no live viewport, so the tests set each canvas viewport from `Frame::free()` after installing a board; the live app does that in its layout.
- Not done: a manual page line about What's new (generated pages carry a staleness test; the orchestrator owns that), and a CLI or MCP surface for the list (not asked).
