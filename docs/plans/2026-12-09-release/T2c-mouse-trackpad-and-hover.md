# T2c The hand: scroll that zooms, keys that act on the hovered item, double-click that opens the item

| | |
| --- | --- |
| Track | Tools and the hand |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group T-C (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5: a new persistent settings group read by the canvas, the wheel controller and the shell dispatcher. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group T-C (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: orchestrator |
| Size | M, about 480 changed lines including tests |
| Depends on | T1b (it edits `select.rs::double_click` after T1b) |
| Blocks | T4a |
| Owns | new `crates/app/src/shell/habits.rs`, `crates/app/src/canvas/wheel.rs`, `crates/app/src/canvas/mod.rs` (`fly_to`, `coast`, `released`, one setter), `shell/stage.rs:499` `scroll`, `shell/tools/edit_keys.rs` (one new `pub(in crate::shell)` function), `shell/tools/select.rs` (`double_click` only), `shell/mod.rs` (arms `Properties`, `Delete`, `Copy`, `Cut`; `init`; one field `habits` in `Ui`), `preferences/pages.rs` and `preferences/adapter.rs` (the Mouse and Touchpad page rows) |
| Shares | `shell/mod.rs` with T1a, T2a (one-line edits each; no function overlap). `tools/select.rs` with T1b (T1b first). `preferences/pages.rs` with T4a (T2c first). |

## Outcome

- A Magic Mouse or trackpad zooms with a plain scroll when the user wants it. A switch "Two-finger scroll pans" in Preferences > Mouse and Touchpad turns the pan off. Its default is off (scroll zooms, as in KiCad) when the settings folder holds KiCad's `kicad_common.json`, on otherwise. The default for everyone else stays as today.
- A switch "Smooth panning and zoom" (default on) turns off the coast after a pan and the spring flight of zoom-to-fit. Off, the view stops dead and jumps, as in KiCad.
- `E`, `Delete`, `Cmd+C` and `Cmd+X` on an item under the pointer with nothing selected select that item and act on it, as in KiCad.
- Double-click on any item opens exactly what `E` opens for it: the properties dialog for a footprint, track, via, zone, pad, text box, table and image; the focused Properties panel for the other items.

## Findings covered

| Id | Sev | One line | Anchor in the live tree |
| --- | --- | --- | --- |
| VET-04 | S1 | A precise scroll (trackpad, Magic Mouse) can never zoom | `canvas/wheel.rs:108` `Scroll::gestures` (`let touchpad = cfg!(target_os = "macos") && e.precise && self.zoom_modifier == 0;` then the early return with `Gesture::Pan`); built at `shell/stage.rs:499` `scroll` |
| VET-07 | S1 | `E` and `Delete` do nothing on an item under the pointer when nothing is selected | `shell/mod.rs:2053` arm `Action::Properties`; `shell/mod.rs:2357` arm `Action::Delete` (reads `shown_selection()` only); `Copy`/`Cut` at `mod.rs:2345,2348`; contrast `shell/tools/edit_keys.rs:30` `ids` |
| VET-08 | S2 | Double-click opens the side panel, not the dialog; `E` differs | `shell/tools/select.rs:~422` `double_click` (last arm `None if !shown.is_empty() => s.ui.inspector_open = true`); `shell/model.rs:87` `ItemAction::is_properties_dialog` |
| VET-13 | S3 | Panning coasts and zoom flies, with no switch | `canvas/mod.rs:319` `Canvas::coast`, `:205` `fly_to`, `:335` `released`; constants at lines 20-23 |
| Report section 2 | S3 | Mouse and trackpad table: only the rows above differ | `kicad-veteran.md` section 2 |

All hold in the live tree (read at `7ea6faf8f`). `Properties` in the schematic Symbol view has its own earlier arm (`mod.rs:2048`, pin and library shape dialogs); it stays.

## How the code works today

**Scroll.** `canvas::Scroll` (`wheel.rs:78`) holds the Preferences values (`zoom_modifier`, `pan_horizontal_modifier`, `reverse_*`, `horizontal_pan`, `middle_drag`, `right_drag`) and is rebuilt from the KiCad common settings by `stage.rs::scroll(s)` for each wheel event. `Scroll::gestures(&WheelEvent) -> Vec<Gesture>` returns `Zoom(rotation)` or `Pan(dx, dy)`. The precise-scroll branch:

```rust
let touchpad = cfg!(target_os = "macos") && e.precise && self.zoom_modifier == 0;
if touchpad && modifiers == 0 {
    if e.dx != 0.0 || e.dy != 0.0 { gestures.push(Gesture::Pan(f64::from(e.dx), dy)); }
    return gestures;
}
```

and below it `gestures.push(if modifier == if touchpad { CONTROL } else { self.zoom_modifier } { Zoom } ...)`. Pinch zooms in `on_magnify`. The settings of Preferences > Mouse and Touchpad are KiCad's `input.*` keys in `kicad_common.json`; Kelvin must not add keys of its own to that file (roundtrip gate: no file that Kelvin writes may differ from KiCad's). Kelvin's own settings live in `kelvin.json` in the same folder (`update_notice::section`/`remember_in`, `crate::dialogs::session_only()` guard, see T2a).

**Coast and flight.** `Canvas::coast` (`canvas/mod.rs:319`) slides the centre after a pan release by an exponential decay from the release velocity (`released`, line 335, zeroes it under `COAST_START_POINTS_PER_SECOND`). `fly_to(target, spring)` (line 205) animates zoom and centre; key-driven zoom already uses `jump_to` (`ui.by_key`).

**Hover rule.** `edit_keys::ids` (`edit_keys.rs:30`) does `if s.shown_selection().is_empty() && let Some(point) = s.ui.pointer { select::select_point(s, point, Modifiers::default()) }` and is used by Rotate, Flip, Pack and the other edit keys. The arms `Properties`, `Delete`, `Copy` and `Cut` read `shown_selection()` directly and end silently when it is empty. KiCad reference (from the report, not re-read): `PCB_SELECTION_TOOL::RequestSelection` and its schematic twin select the item under the cursor when nothing is selected, run the command, and unselect that item afterwards if it was selected only for the command (`m_selection.IsHover()`). Kelvin keeps the item selected afterwards; the Properties panel then shows it. This is the one difference and it is harmless.

**Double-click.** `select::primary`'s Up arm calls `double_click(s, [d.x, d.y], mods)` for `d.clicks >= 2`. `double_click` enters a group, opens a field dialog (`field_properties`) for a lone field or a point on a field, enters a sheet, and otherwise (`None if !shown.is_empty()`) only sets `s.ui.inspector_open = true`. `Action::Properties` (`mod.rs:2053`) finds the first `ItemAction` of the selection for which `is_properties_dialog()` holds and calls `self.item_action(action)`; otherwise it opens the inspector and sets `ui.focus_properties = true`.

## Work, in order

1. **`shell/habits.rs`.** `#[derive(Clone, Copy, Debug, PartialEq)] pub struct Habits { pub two_finger_pans: bool, pub smooth_motion: bool }`, `impl Habits { pub fn load(dir: Option<&Path>) -> Habits; pub fn save(&self, dir: &Path) }`, stored in `kelvin.json` section `"habits"` with keys `"two_finger_pans"` and `"smooth_motion"`. `load` defaults: `smooth_motion: true`; `two_finger_pans: !dir.join("kicad_common.json").exists()`. Reason for the second default: a settings folder that holds KiCad's file belongs to a KiCad user, whose hands expect scroll to zoom; everyone else keeps Kelvin's choice. Add `habits: Habits` to the `Ui` struct and `s.ui.habits = Habits::load(user_settings_dir().as_deref())` in `State::init` next to `s.ui.common = ...` (`mod.rs:~708`). T4a extends this module; keep it small and free of UI. Use `update_notice::section`/`remember_in` for the file work and the `session_only()` guard for the write.
2. **Wheel.** Add `pub touchpad_pans: bool` to `Scroll` (`Scroll::MOUSE` is the notched-wheel constant used by tests; give it `touchpad_pans: false` so its tests keep their meaning). In `gestures`: `let touchpad = cfg!(target_os = "macos") && e.precise && self.touchpad_pans && self.zoom_modifier == 0;`. When `touchpad_pans` is false a precise scroll takes the ordinary branch, so `Zoom(round(dy * ROTATION_PER_POINT))`, and `Ctrl`+scroll pans horizontally as in KiCad. `stage.rs::scroll` sets `touchpad_pans: s.ui.habits.two_finger_pans`. Compile errors in the other `Scroll { .. }` literals (tests in `wheel.rs`) mark the places to add the field.
3. **Preferences rows.** The Mouse and Touchpad page (`preferences/pages.rs`, near line 200, rows bound to `input.*` keys) gets two rows, "Two-finger scroll pans" and "Smooth panning and zoom", bound to `Habits` instead of the common settings. `preferences/adapter.rs` binds rows to `kicad_common.json` by key path: read it first. Add a `Row::Habit(label, key)` variant whose get and set go through `s.ui.habits` and `Habits::save`, with an `Apply` on OK like the neighbours. Do not write the two keys into `kicad_common.json` under any condition. Trap: the page's rows also feed the Preferences search and the page reset ("Reset to Defaults"); give the new rows the defaults of step 1.
4. **Motion.** `Canvas` gets `pub fn set_smooth(&mut self, on: bool)`. `fly_to` calls `jump_to(target)` when not smooth; `released` returns `[0.0; 2]` when not smooth (pass the flag in; `released` is a free function called from the drag release in `canvas/mod.rs`). `State` calls `set_smooth` for every canvas in `init` and in the Preferences apply of step 3. Unchanged: `jump_to`, key zoom.
5. **Hover rule.** In `edit_keys.rs` add `pub(in crate::shell) fn target(s: &mut State) -> bool`: if `shown_selection()` is empty and `s.ui.pointer` is `Some`, call `select::select_point(s, point, Modifiers::default())`; return `!s.shown_selection().is_empty()`. Make `ids` use it. Call it at the head of the `Properties` arm (after the Symbol-view arm, which stays first), the `Delete` arm, `Copy` and `Cut`, each only for views `Board | Footprint | Schematic | Symbol` where selection exists (they already are, the arms test `view`). `Duplicate` goes through `kicad_action.rs` (`"common.Interactive.duplicate" => tools::duplicate(self)` at about line 240): add the same call before it. Trap: `select_point` on the Board runs `pick`-style async stages in `select::pick_since`; `select_point` (not `pick`) is the synchronous one `edit_keys` already uses, so use `select_point`. Trap: do nothing when a text field or the palette has focus; `Delete` and `Cmd+C` never reach this arm then (`on_key` hands them to the field first); confirm by reading `shell/mod.rs:2881` `on_key` before the arms are edited. When nothing is selected and nothing is under the pointer the key stays silent, as in KiCad.
6. **Double-click.** In `select::double_click` replace the last arm `None if !shown.is_empty() => s.ui.inspector_open = true` by `None if !shown.is_empty() => s.run(Action::Properties)` (import `Action`). `Properties` then opens the dialog for the six kinds and the focused panel for the rest, the same as `E`. The first arms of the function (group, lone field, field at point, sheet) stay in front.

Code rules: no comments, no new trait or abstraction; `Habits` is a plain struct.

## Proof

| Test | What it checks | Kind |
| --- | --- | --- |
| `wheel.rs`: `a_precise_scroll_zooms_when_the_pan_switch_is_off` | a precise `WheelEvent` with `dy = 10`, no modifier, `touchpad_pans: false` yields `[Gesture::Zoom(30)]` (30 = 10 x 3, hand value); with `true` yields `Pan` (`cfg!(macos)` only: gate the macOS assertion with `#[cfg(target_os = "macos")]`) | pins VET-04 |
| `habits.rs`: `the_default_of_two_finger_pans_follows_the_presence_of_kicad_common_json` | temp folder with and without `kicad_common.json` | guards the settings default |
| `habits.rs`: `habits_are_stored_in_their_own_section_and_the_rest_of_kelvin_json_stays` | save then load; the `appearance` section is intact; `kicad_common.json` is untouched byte for byte | guards the user's files |
| `canvas`: `a_pan_release_does_not_coast_when_smooth_motion_is_off` | `Canvas::drag` release at speed with `set_smooth(false)`: `velocity == [0, 0]`; with `true` it is not | pins VET-13 |
| `canvas`: `zoom_to_fit_jumps_when_smooth_motion_is_off` | `fly_to` then `step`: centre equals target at once | pins VET-13 |
| `shell/select_hover_tests.rs`: `properties_on_the_hovered_footprint_opens_its_dialog` | pointer over C1 on the test board, no selection, `s.run(Action::Properties)`: the footprint properties dialog is open | pins VET-07 |
| same file: `delete_on_the_hovered_track_deletes_it_and_undo_restores_it` | | pins VET-07 |
| same file: `copy_on_the_hovered_item_puts_it_on_the_clipboard` | | pins VET-07 |
| same file: `double_click_on_a_footprint_opens_what_e_opens` | `select::click(s, point, true)` on C1: dialog open; on a schematic symbol: `ui.inspector_open` and `ui.focus_properties` | pins VET-08 |

Break each (revert the one line) and see the test fail. Use the fixtures of `shell/click_tests.rs` and `shell/footprint_properties_tests.rs`. Commands: `cargo test -p kelvin-app wheel`, `cargo test -p kelvin-app select_hover`, `cargo test -p kelvin-app habits`, `cargo test -p kelvin-app canvas`, `cargo xtask comments`, and `cargo xtask roundtrip` is not needed (no KiCad-written file is touched; run `cargo xtask oracle` is also not needed). By hand: the Mouse and Touchpad page with `--snap` of the scene that shows Preferences (find it in `preferences/scenes.rs`): the two new rows sit under the zoom rows, same control style as the neighbours, the page does not grow a scrollbar it did not have; the reviewer judges the picture against `docs/design-bar.md`.

## Out of scope

- Which keys open the menu bar; Option-tap (window track).
- Schematic Symbol, Label, Text and Line Properties as modal dialogs (see Owner decisions; T4a records the answer).
- The long-press flyouts of the toolbar strip (not verified in the audit; no finding).
- 3D viewer mouse navigation (`viewer3d/*`, not audited).
- The KiCad-classic bundle that sets these switches in one click (T4a).

## Owner decisions

1. Should a double-click on a schematic symbol, label, text or line open a modal Symbol/Label/Text/Line Properties dialog as in KiCad? Recommendation: no. `docs/design-bar.md` section 2 says "Inline comes before modal. Properties change in the inspector". This package makes `E` and double-click open the same focused panel, so the veteran's hand works and the edits are live. Cost of yes: four new dialogs (L, one package each). Default if no answer: no dialogs; the "what differs from KiCad" list (T2b) gets one line.
2. Default of the scroll switch for a fresh user with no KiCad settings. Recommendation: keep today's (two-finger pans). Default if no answer: that.

## Dropped

None.
