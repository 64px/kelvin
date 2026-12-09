# W4A One feedback system: the table, the router, the surfaces

| | |
| --- | --- |
| Track | The window |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group W (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5. It decides who speaks where for the whole app and writes the mechanism that W4B (Ember) applies to 480 call sites. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group W (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: orchestrator |
| Size | L, about 1,200 changed lines (router and table about 350, toasts and the History slot and popover about 300, hint and the rail's tool slot about 150, xtask check about 120, tests about 280) |
| Depends on | W3A (the free rectangle, the bottom dock), W3B (the bar button and the dock header carry the check results), W3D (the rail and its last-action slot) |
| Blocks | W4B |
| Owns | new `crates/app/src/shell/feedback.rs`, `crates/app/src/shell/toasts.rs`, `crates/app/src/shell/history.rs`, `crates/app/src/shell/status_flash.rs`, `crates/app/src/shell/rail.rs` (the last-action press and flash only; W3D builds the rail), `crates/app/src/shell/words.rs` (the in-place table), `crates/app/src/shell/tools/hint.rs`, `crates/app/src/shell/tools/mod.rs` (`close_cards`, `status`), `crates/app/src/shell/tools/{via_net_card,break_card,via_card}.rs` (`on_key`), `xtask/src/` (new check `feedback`), `docs/polish/principles.md` §4 (replace the prose rule by a pointer to the table), `docs/feedback-allow.txt` |
| Shares | `shell/mod.rs` (`push_toast`, `toast*`, `history_toast`, `toast_applied`, the notices rows of `view()`) with W3A (W3A first). All 480 `toast(` call sites with W4B (this package migrates `shell/mod.rs`, `words.rs`, `history.rs`, `checks/*` only; W4B the rest). |

## Outcome

- One event is announced in one place. A table in the code (`ROUTES` in `shell/feedback.rs`) says where each kind of event speaks (the rail, a chip, toast, inline at the item, dialog report, nowhere) and a compiled `match` makes every kind choose exactly one. The same table is printed in this file.
- A canvas edit (place, draw, route, move, rotate, flip, paste) gets no toast and no History pop-up: the picture is the answer. A result with no place on screen gets one toast with Undo. A refusal says why next to the item, or in one error toast.
- The History pill no longer floats over the work. Its caption is the rail's last-action slot (W3D: label, who did it, the undo keys); clicking the slot opens the scrubber as a popover above the rail, anchored at its right end.
- Toasts show one at a time, are queued, stay inside the free rectangle (never over a dock, the bar or the rail), announce themselves to screen readers, and errors stay until dismissed.
- The pointer hint (first three uses of a tool) and the rail's tool slot never say the same sentence at once; the hint flips away from panels and from the item being worked on.
- A floating card (via net, break track, via layer) never swallows a key after the view changed or the route ended.
- `cargo xtask feedback` fails the merge gate on a new direct `toast(` call outside `shell/feedback.rs`.

## Findings covered

| Id | Sev | One line | Anchor in the live tree |
| --- | --- | --- | --- |
| TOOL-05 | S2 | Floating cards keep state and swallow keys after the view changed or the route ended | `shell/tools/via_net_card.rs:42`, `break_card.rs:33`, `via_card.rs:23` (`on_key`); `shell/tools/mod.rs` `selection_tool`, `shell/mod.rs:1699` `set_view` |
| UI-b0-21 | S3 | Sync feedback duplicated (popover, toast and History) and covers the canvas centre | `shell/workspace/sync.rs`, `shell/mod.rs` `push_toast` (1635), `shell/history.rs:99` `view` |
| UI-b0-23 | S2 | Toast stacks cover the canvas and repeat each other | `shell/toasts.rs:18` `lane`, `shell/mod.rs:1635` `push_toast` (cap 3) |
| UI-b0-45 | S2 | Pointer hints duplicated and clipped by panels | `shell/tools/hint.rs:100` `view`, `shell/hud.rs:105` `status` (right group `tools::status(s)`) |
| UI-b1-02 | S1 | Dialog report and toast contradict each other | `shell/words.rs`/`shell/mod.rs:1863` `toast_applied`, `apply_layout_summary` |
| UI-b1-07 | S2 | Toasts cover the board corner and duplicate canvas feedback; two action styles | `shell/toasts.rs:44` `view` |
| UI-b1-50 | S3 | Route-tool hint pill covers the board and repeats the status bar | `shell/tools/hint.rs`, `shell/tools/route_hud.rs:309` |
| UI-b1-51 | S2 | Measurement and hint pills cover the work and repeat the status bar | same (measurement cards: out of scope, see below) |
| UI-b2-03 | S2 | Toast says the paste is done while the status bar says click to place | `shell/words.rs:22` `ANSWERED_IN_PLACE` (no paste prefix), `shell/tools/edit/carry.rs:215` |
| UI-b2-06 | S3 | Tool hint duplicated: mid-canvas pill repeats the status bar | `shell/tools/hint.rs` |
| UI-b2-53 | S3 | History truncates the name and names the step differently from the toast | `shell/history.rs:92`, `shell/mod.rs:1863` |
| UI-b2-97 | S2 | Double toasts stack over the board corner | `shell/mod.rs:1635` |
| UI-b3-05 | S3 | The History pill covers the canvas it describes | `shell/history.rs:99` |
| UI-b6-39 | S2 | History pill overlaps the window footer | `shell/history.rs` |
| UI-b7-12 | S1 | Footprint Draw shows three conflicting tool hints at once | `shell/tools/hint.rs`, `footprint_editor/mod.rs` |
| UI-b7-13 | S2 | Hint pills cover the pads they place among | `shell/tools/hint.rs:80` `place` |
| UI-b7-15 | S2 | The same result announced two or three times (toast, History, status) | `shell/mod.rs` `toast_applied`, `history::view`, `hud::status` |

## The table (this is `ROUTES` in the code)

Every call to the feedback system names a `Kind`; the table gives its one surface. "Rail" is the 26 pt readout rail under the canvas (W3D); its "last-action slot" is the caption of the newest history step; "chip" is a button in the bar or the rail with a popover; "inline" is text or a mark at the item or field the event is about.

| Kind | Example | Speaks in | Never also |
| --- | --- | --- | --- |
| `CanvasEdit` | place, draw, route, move, rotate, flip, paste, wire, label, text, anything in `ANSWERED_IN_PLACE` | nowhere new (the picture; the rail's last-action slot updates quietly) | toast, pill |
| `HiddenEdit` | annotate, update PCB, assign footprints, fill zones, cleanup, import, delete, autoplace | one toast with Undo (`title` = the command's title, `detail` = counts in the user's words) | the History popover, the rail text |
| `Undo`, `Redo` | Cmd+Z | the rail's last-action slot for 2 s: "Undid: Move footprints" (names the document when it is not the focused editor) | toast |
| `Refusal` | "Not done: the footprint is locked" | inline at the field or item when the event has one (`near: Option<Key>`), else one error toast that stays until dismissed or replaced | both |
| `DialogResult` | a command run from a form or dialog that shows a report | the dialog's own report line | toast, History pop-up |
| `CheckResult` | ERC or DRC finished | the Checks button in the bar (counts) and the dock header's stamp (W3B) | toast |
| `Progress` | zone fill, autoplace, library load, export | the rail's job item (`background_jobs::status_item`) and the panel's own progress | toast "started" |
| `Saved` | Cmd+S | the rail's "Edited"/"Saved" word, with a 1.2 s highlight | toast |
| `SaveFailed`, `LoadFailed` | disk full, unreadable file | one error toast, stays | status line |
| `Mode` | grid, snap, active layer, line mode changed | the rail field flashes (`status_flash`) | toast |
| `ToolInstruction` | "Draw Lines, click the first point" | for the first three uses of a tool: the pointer hint, and the rail's tool slot shows only the tool name; afterwards the slot shows the sentence | both sentences at once |
| `Info` | "Copied 3 items to the clipboard" for an action with no visible result | one toast, 4 s | status line |
| `Agent` | an agent started, finished, proposes | the presence chip in the title bar (W1A) and the proposal card; never a toast | toast |

## How the code works today

- `State::toast(title, detail, undo)`, `toast_with_action(title, detail, (label, Action))` (`shell/mod.rs:1625-1640`) push a `Toast { id, title, detail, undo, action, born, leaving }` onto `s.ui.toasts` (same title replaces; more than 3 drops the oldest). `toasts::view` (`shell/toasts.rs:44`) draws a 320 pt `surface` per toast in a column keyed `notices` pinned bottom-right 44 pt above the window bottom (W3A/W3D move the bottom to the rail); `toasts::expire` ends each after 4 s; `toasts::lane(s)` reserves 110 pt of the right column (W3A removed its uses).
- 482 direct call sites of `.toast(`/`.toast_with_action(` outside tests (top files: `footprint_editor/mod.rs` 22, `symbol_editor/mod.rs` 17, `shell/plugin_runner.rs` 16, `shell/mod.rs` 15, `layers_panel/colors.rs` 10). Wrappers: `toast_applied` (`mod.rs:1863`, consults `words::answers_in_place(command)`), `history_toast` ("Undone"/"Redone"), `toast_save_failed`, `toast_refusal` (`words.rs`). The in-place list `ANSWERED_IN_PLACE` (`words.rs:22`, 21 prefixes) does not name paste, so "Paste, 1 item changed" toasts.
- History: `history::view` (`shell/history.rs:99`) is a `pill` keyed `history`, pinned bottom-centre 28 pt above the window bottom (`shell/mod.rs:3310`), with a scrubber track (`scrub`, `scrub_to`), the last entry's caption (`"{label} · {author}"`, truncated to 220 pt) and the Undo/Redo key caps.
- The status line: `hud::status` (`shell/hud.rs:105`) right group includes `tools::status(s)` (the long tool sentence, e.g. "Draw Lines · click the first point · Esc ends"); `status_flash::transient` shows the mode words.
- Hint: `tools::hint` (`shell/tools/hint.rs`) splits `tools::status` at " \u{b7} " into name and rest and shows the first two clauses of the rest as a pill at the pointer for the first `NEAR_USES = 3` uses of a tool; `place` (line 80) offsets 20/28 points, flips by the first point, clamps to the canvas viewport. `route_hud.rs:309` also prints `hint::shown`.
- Cards: `tools/via_net_card.rs`, `break_card.rs`, `via_card.rs` each handle `on_key` and return true for every key while open; none is closed by `set_view`, `selection_tool` or the end of a route.
- `Tx::announce(text, LiveRegion::{Polite, Assertive})` (`vendor/rune/src/el/tx.rs`) speaks to a screen reader without moving focus; toasts today have only `role("status")`.

## Work, in order

1. **`shell/feedback.rs`.** `pub enum Kind { CanvasEdit, HiddenEdit { undo: bool }, Undo, Redo, Refusal { near: Option<String> }, DialogResult, CheckResult, Progress, Saved, SaveFailed, LoadFailed, Mode, ToolInstruction, Info, Agent }`, `pub enum Surface { Nowhere, ToastOnce, ToastSticky, StatusCaption, Inline, DialogReport, StatusChip, StatusJob, StatusWord, StatusFlash, Hint } (the `Status*` names mean the rail's slots and the bar's Checks button; rename them `Rail*` if that reads better, with the table's text unchanged)`, `const ROUTES: &[(Kind-discriminant, Surface, &str)]` written as an exhaustive `match` in `fn surface(kind: &Kind) -> Surface` (no wildcard arm: adding a kind without choosing is a compile error), and `impl State { pub(crate) fn say(&mut self, kind: Kind, title: impl Into<String>, detail: impl Into<String>) }` that applies the surface. `toast`, `toast_with_action` and `push_toast` become private to this module. Keep thin helpers `say_refusal(title, command, error)` (replaces `toast_refusal`) and `say_applied(commands, applied)` (replaces `toast_applied`: `HiddenEdit` unless `words::answers_in_place(command)` then `CanvasEdit`; the origin is `DialogResult` when `s.palette.form.is_some()` or a dialog is open; this is UI-b1-02). Widen `ANSWERED_IN_PLACE` with the paste, duplicate and carry commands (`item.paste*`, `board.paste*`, `schematic.paste*`, whichever names the engine registry uses: enumerate the registry in a test and list the unclassified commands; the default for an unlisted edit command is `HiddenEdit`). Replace the prose paragraph of `docs/polish/principles.md` §4 line 48 by "See `shell/feedback.rs` `ROUTES`" and a copy of the table above.
2. **Toasts.** `toasts::view`: one visible toast; the others wait in `s.ui.toasts` (max 3 queued, a new toast with the same title replaces; an error replaces any non-error); `LIFETIME` 4 s for `ToastOnce`, none for `ToastSticky` (a close button, `Esc` when the toast has focus; keyboard reachable through the status bar's "Notifications" shortcut is out of scope); hover pauses the timer. Placement: pinned with `Frame::pin_in_free` (W3A) bottom-right of the free rectangle, 12 pt above the rail, so it never covers a dock, the bar or the rail; width 320 as now. (A toast is the one thing that may lie over the canvas; it is brief and in a corner.) One action style: the action is a ghost button (hover fill, `c.accent` label), the same as the Undo text; delete the orange-text variant (UI-b1-07). `Tx::announce(title + ". " + detail, Polite)` when a toast appears, `Assertive` for `ToastSticky` errors (call it from `poll_shell` the frame the toast is born; one announcement per frame). Delete `lane`, `LANE`, `LIFT` uses that W3A left, and the `notices` pin arithmetic in `shell/mod.rs view`.
3. **History becomes the rail's last-action slot.** `history::view` is replaced by `history::slot(s)`: W3D builds the slot in the rail (label, author, undo keys, one line, `max_w(280)`, full text in the tooltip, absent when the history is empty); this package makes it a ghost button, adds a 1.2 s highlight when the caption changes (`status_flash` style), which is the only announcement of a canvas edit, and opens on press (use the existing keymap action for the history, if any; none: no key) a popover anchored above the slot (`palette::menu` popover machinery or a `surface` element pinned with `Frame::pin_in_free` bottom-right, 8 pt above the rail) holding the existing scrubber track, the list of steps (label and author, newest last, the current one marked) and the Undo/Redo key caps. The scrubber keeps its behaviour (`scrub`, `scrub_to`). `history_toast` is deleted: `Undo`/`Redo` set the caption flash with "Undid: <label>" / "Redid: <label>" (and "(board)" or "(schematic)" appended when the step's document is not the focused editor, which matters in a split view (W5B), where two editors are in front; the engine step carries no document id today, `Applied.diff` names the items: derive it from the first changed item's kind, or omit the suffix if that is not cheap). The `history-row` and its `pin` in `view()` go.
4. **The rail's tool slot and the hint.** `rail::view` (W3D): `tools::status(s)` is shown only when `tools::hint::shown(s).is_none()`; while the hint shows, the slot shows the tool name only (`split(s).0`). `hint::place` (line 80): use the free rectangle of the focused half (W5B: the half that has the pointer) for clamping and flip to the other side of the pointer when the pill would overlap a dock edge or the divider, or when it would overlap the hit radius of the item under the pointer (use the pointer's snap candidate rect if the tool exposes it; else the 24 pt box around the pointer). Never show the pill when a measurement card (`route_hud`) is shown (the card owns the pointer area): `route_hud.rs:309` stops printing the hint sentence there; the rail's tool slot carries it. After the third use `hint::shown` returns `None` as today.
5. **Cards (TOOL-05).** `tools::close_cards(s)`: sets `via_nets`, `break_ask`, `via_card` to `None`; call it from `State::set_view`, `tools::selection_tool` and where `Route.routing` turns false (`route.rs` `shown`, `!step.routing`). `via_net_card::on_key` and `break_card::on_key` return `false` when `s.ui.view != View::Board`. `via_card::on_key` returns `false` when no route is active.
6. **The guard.** New xtask check `cargo xtask feedback` (model it on `xtask/src/comments.rs`, which fails on forbidden comment patterns): fail on any `.toast(` or `.toast_with_action(` or `push_toast(` outside `crates/app/src/shell/feedback.rs` and test modules, except the counts recorded per file in `docs/feedback-allow.txt` (generated now from the live tree by `cargo xtask feedback --record`); the check fails when a file's count rises, when a file not in the list appears, or when a listed count is higher than the actual (so W4B must lower it). Add it to the merge gate next to `comments` and `network-check` (find where those are listed: `xtask/src/main.rs` or `docs/briefs/lanes.md` rule 27 area).
7. **Migrate in this package** `shell/mod.rs`, `shell/words.rs`, `shell/history.rs`, `shell/checks/*`, `shell/saving.rs`, `shell/zone_fill.rs` to `say`. Everything else stays on the allowlist for W4B.
8. **Windows and Linux.** All Kelvin-drawn; `Tx::announce` goes to UI Automation and AT-SPI through Rune.

## Proof

- One event, one surface: new test `an_event_is_announced_by_one_surface` (guards the rule; kind: logic as a property over commands): in a headless runtime on `pic_programmer`, run each command of a list (draw a track, paste, delete, autoplace, annotate, fill zones, undo, save) and count the surfaces that carry the command's words: toast elements, History caption, status line, hint pill. Assert at most 1, and the exact surface of the table for that kind. Break once: make `say_applied` also call `toast` for `CanvasEdit`.
- `every_kind_has_a_surface_and_the_table_in_the_docs_matches` (kind: guard): the markdown table in this file is parsed from `docs/polish/principles.md` and compared with `surface(kind)` (names only). Break: change one route.
- `a_toast_is_shown_alone_and_errors_stay` (hand-computed timeline with `toasts::expire`).
- `the_cards_do_not_eat_keys_after_the_view_changes` (pins TOOL-05): open the via-net card, `set_view(Schematic)`, send `Enter` and a digit: both reach the schematic handlers and `s.tools.via_nets` is `None`. Break: remove the `close_cards` call in `set_view`.
- `the_hint_never_repeats_the_status_sentence` (pins UI-b0-45/b2-06): with the Draw Lines tool at its first use, the rail's tool slot text equals the tool name and the hint holds the sentence; at the fourth use the hint is absent and the slot holds the sentence.
- The xtask check: run `cargo xtask feedback` clean on the allowlist, add a `.toast(` to a file, see it fail, remove it.
- Pictures (the reviewer compares before and after): `paste-carry`, `workspace-sync`, `workspace-sync-split`, `drc`, `checks-refill`, `route-tool-idle`, `draw-line`, `footprint-draw`, `move-reference`, `gerber-cleared`, `autoplace-selected`, `update-footprints-report`, `cleanup-graphics` at 1440x900. Each must show at most one announcement surface, no pill over the canvas bottom centre, the History caption in the rail, toasts at the bottom right of the free rectangle (not over a dock), each compared with `window-checks.png`. The History popover: new scene `history-open`.

## Out of scope

- Migrating the 480 call sites and rewording titles (W4B). UI-b4-07 (stale staging toasts) and UI-b5-06 (the internal layer number) belong to W4B; this package only moves the toast out of the board corner. Measurement and head cards that ride on route geometry (UI-b1-51's card half, UI-b2-63, UI-b2-70, UI-b7-12's measurement pill): the tool track. Tools that restart after commit (UI-b2-66). A notification centre or history of toasts.

## Owner decisions

- **The History scrubber moves from a floating pill to the rail's last-action slot with a popover.** The owner's mockup shows the last action in the rail ("Fill all zones  You  Cmd+Z"); the scrubber is what opens from it. Recommendation: yes. The scrubber is the agent-native timeline (`docs/plans/2026-11-16-agent-native-eda.md`), and it should stay one click away, but a pill that is always over the board's lower edge is the most repeated overlap in the audit (UI-b3-05, UI-b6-39). Default if no answer: slot and popover.

## Dropped

None.
