# Lane 021-whatsnew: the in-app What's new

Branch `021-whatsnew`, PC seat `seat-app2`. Owner approved the design on 2026-12-19. Pictures, logs and the critique pack: `~/kelvin-build/021/whatsnew/` (`README.md` there says what to judge).

## The user's task, before the code

Who: a person who updates Kelvin and opens it the next day, about once per release. They want to know what they can now do, in under ten seconds, and then get to work. A new person gets the tour instead. Shortest path: read one line in the opening row, press See what's new once, read seven titles, press Try it on one, or ignore the line and start working (the line leaves by itself). Later: Help > What's new, or Search "what's new".

## Done

- Source: `docs/release/whats-new/0.2.1.toml` (7 items, only merged work) and `docs/release/whats-new/README.md` (format, what an `action` may be, how to add a release). `RELEASES` in `crates/app/src/shell/whats_new/mod.rs` embeds each file with `include_str!`; a test fails when a file of the folder is not listed.
- The rule (`whats_new/mod.rs`, `decide` and `begin`): kept in the `whats_new.seen` field of `kelvin.json` (own file of Kelvin, through `update_notice::remember_in`, never in a file KiCad reads). Fresh install (no record and `ledger.sessions <= 1`): record the running version, show nothing. Update (no record from a used install, or the record is older): show. Same version or a downgrade: nothing, and a downgrade keeps the newer record. A version with no file: recorded silently. Recorded at the moment the line is on screen, so a start that never reaches the editor owes it again.
- The line (`whats_new/view.rs::line`): a row of its own between the title bar and the canvas (`Frame.entry`, 36 pt), text `Updated to 0.2.1 · 7 new things`, a Secondary button See what's new, an icon button Dismiss. It waits for a quiet editor (project open, no toast, no dialog, no palette, no first run, no intro). It leaves on the first edit, tool, check run, tab or project change, or view change.
- The list (`view.rs::list`): a dialog (the About dialog's shell) titled `What's new in Kelvin 0.2.1`; each row has the title, one sentence, the live shortcut as key caps from the keymap, and Try it; Close at the foot, Esc closes. Opened by the line, by Help > What's new and by `Action::Command("kelvin.Shell.whatsNew")` (so also by Search).
- Try it (`view.rs::try_it`): the item's `action` resolves to a keymap command (runs it), an engine command (opens its form) or a built-in plugin (opens its panel); a refused state says why through the palette's own `disabled` reasons.
- Help menu: `HELP` moved to `palette/menubar/help.rs` (size limit) and gained `What's new`. Keymap row added; `Scope`, `Area`, `Preset` moved to `keymap/scope.rs` (size limit; `keymap.rs` 1471 -> 1441).
- Deviation entry: `docs/deviations.md`, "Help has a What's new entry and the editor shows a line after an update".
- Engine: `update_check::is_later(version, than)` (3 lines, reuses the private `Version` parse).
- Dependency: `toml = "0.8"` in `kelvin-app` (already in the lock through `kelvin-plugins` and `xtask`; one line added to `Cargo.lock` by hand, the PC build did not change it).

## For the merge with the tour (the orchestrator unifies)

The tour's receipt row (`shell/tour/entry.rs`, branch `021-tour`) and this line are the same part. They must never show at once (tour: fresh installs and anyone with an open invitation; this: updates). What the two share, and where they differ:

| Part | Tour | What's new | At merge |
| --- | --- | --- | --- |
| Row height | `tour::entry::ROW = 36` | `whats_new::ROW = 36` | one `frame::ENTRY_ROW` |
| Frame | `Frame.entry` from `s.tour_entry_row()`; `free()` and `board_slot()` subtract it | the same three edits, from `s.whats_new_row()` | one field: `entry: s.tour_entry_row().max(s.whats_new_row())` |
| Pin | `strip.pin(Some(frame.sidebar + MARGIN_LEFT), Some(BAR_H), Some(frame.inspector + MARGIN_LEFT), None)`, `MARGIN_LEFT = 24` | identical | one `Frame::entry_pin(strip)` |
| Anatomy | sentence `ty::BODY` ink, `.min_w(0).shrink().truncate().help_when_truncated`, buttons `chrome::button(..).h(28.0)`, `tx.instant()` | identical | one `chrome::entry_line(s, key, words, buttons)` |
| Quiet check | `safe_for_invitation` (adds `receipt::settled`) | `whats_new_quiet` (no `receipt`; the file is not on this branch) | one `State::quiet_for_entry()`; both call it |
| Work check | `Origin {project, tab, revision, nonce}` and `work_began` | `Origin {view, tab, revision, nonce}` and `whats_new_work_began` | one origin with `view` and `project` |
| Layout hook | `.children(tour::margin(s, &frame))` | `.children(whats_new::line(s, &frame))` on the `history::popover` line of `shell/mod.rs` | both stay; the exclusion below keeps one |
| Exclusion | none | none | `whats_new_quiet` also needs `self.tour.is_none() && self.tour_entry.is_none()`; the tour's `arm_invitation` must not arm while `whats_new` is not `Idle` |
| Test | `the_invitation_is_a_row_of_its_own...` | `the_line_records_itself_when_it_shows_takes_a_row...` | one test over both |

Conflicts to expect in the merge: `Frame` (three edits, identical in meaning), `shell/mod.rs` (State field, init, poll line, layout line, `mod`), the `about-license` line of `scene_table.rs`.

## Evidence (seat-app2, debug)

- `cargo test -p kelvin-app whats_new`: 8 passed, 0 failed (keyboard test included).
- Seen failing first, each by one changed line (line restored, test passes again): fresh install shows (`sessions <= 1` to `<= 0`): `the_line_is_owed_after_an_update...`; downgrade shows (`is_later` to `!=`): the same test; line not recorded when shown (the `remember` call removed): `the_line_records_itself...`; work does not withdraw (`origin != *origin` to `false`): `the_line_records_itself...`; Try it keeps the list open (`palette::dismiss` removed): `try_it_closes_the_list...`; a renamed command (`rotateByAngel` in the toml): `every_item_action_names_a_command_the_app_has`; the Tab stop removed from See what's new (`focusable(false)`): `the_row_and_the_list_work_from_the_keyboard_alone`.
- Module filters I touched: `shell::keymap`, `shell::palette`, `shell::dock`, `shell::layout`, `shell::native_menu`, `shell::view_action`, `support::`, `shell::scene`, `shell::frame`: 100 passed, 0 failed, 3 ignored. Engine `cargo te update_check`: 3 passed.
- `python3 ~/kelvin-build/021-size-check.py`: 0 over.
- Snapshots (`~/kelvin-build/021/whatsnew/snaps/`, from `kelvin-app --scene NAME --size WxH --theme T --scale 1 --at 2 --snap`): `whats-new-row`, `whats-new-list`, `whats-new-help` (`/what's new`: Help > What's new in the menus scope), `whats-new-search` (`whats new`), each at 1440x900 and 960x640, light and dark (16 files).

## Grades (screen-grades.md; images judged by eye)

| Picture | Grade | Note |
| --- | --- | --- |
| `whats-new-row` 1440x900 light, dark | A | one line, nothing covered, the board starts under it |
| `whats-new-row` 960x640 light, dark | A | line and both buttons fit with Checks closed |
| `whats-new-list` 1440x900 light, dark | A | seven items, key caps and Try it aligned, Close in the footer |
| `whats-new-list` 960x640 light, dark | B | the list scrolls; the seventh item is below the fold |
| `whats-new-help`, `whats-new-search` | A | one hit, the category named |

Not graded or not tested: the line at 960 wide with Checks open (the text truncates with a tooltip, by construction, not photographed); a real window on macOS and Linux; reduced motion (the row has no motion of its own). A black sliver at the bottom right of every 960x640 snapshot is in the baseline `default` scene too (`baseline-default-960x640.png`): not this lane's.

## Known limits, left for the orchestrator

- When the line leaves (first edit or tool) the canvas rectangle glides up 36 pt over about 0.4 s and the board follows by half of that, 18 pt, because the camera keeps its centre. The tour's row does the same, and so do the docks. Measured in `the_line_records_itself...` (canvas top 58.4 to 52.0 in 8 frames of 50 ms). A fix belongs in the shared `Frame`/camera code, once for both rows: hold the world point under the canvas top left while `Frame.entry` changes.
- Not done: a manual page line about What's new (the manual pages are generated for the site and carry a staleness test; the orchestrator owns that), and a CLI or MCP surface for the list (not asked).
