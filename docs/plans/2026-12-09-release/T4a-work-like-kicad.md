# T4a "Work like KiCad": keys, scroll and motion as one switch

| | |
| --- | --- |
| Track | Tools and the hand |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group T-C (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5: it joins three persistent settings from three other packages behind one command and one hook in the first-run flow; the order of writes decides what the user sees on the next start. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group T-C (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: orchestrator |
| Size | S, about 260 changed lines including tests |
| Depends on | O1 (`save_preset`), O2a (the first-run result handler), O3a (`Action::ComingFromKicad`), T2b (`DIFFERENCES`), T2c (`Habits`) |
| Blocks | none |
| Owns | `crates/app/src/shell/habits.rs` (additions only: two functions), new `Action` rows in `crates/app/src/shell/keymap.rs` (`WorkLikeKicad`, `WorkLikeKelvin`), the arms in `shell/mod.rs`, one call in `crates/app/src/first_run/` (the result handler that calls `save_preset`), new test file `shell/work_like_tests.rs` |
| Shares | `shell/keymap.rs` with O2a and O3a (each appends rows; append, do not reorder). `shell/mod.rs` with O2a (its wizard fields). `first_run/` with O2a, O2b: one call added after O2a's keymap write. |

## Outcome

- One palette command, "Work like KiCad", switches keys to KiCad's (with the user's own `user.hotkeys`), makes a plain scroll zoom, and turns the pan coast and the zoom flight off. "Work like Kelvin" puts all three back. Both are in the palette and in Preferences > Mouse and Touchpad.
- A user who brings their KiCad keys over on the first screen gets the whole set without being asked a second time; the receipt toast says so and offers "See what differs".
- The command tells the user what changed and how to undo it, in one toast: "Keys, scroll and motion now follow KiCad. Work like Kelvin undoes it." with the action "See what differs".

## Findings covered

| Id | Class | One line | Anchor in the live tree |
| --- | --- | --- | --- |
| Veteran "offer" 1 | feature | A "KiCad classic" profile chosen at first run: KiCad keys, scroll zooms, no coasting, one switch, remembered | `docs/audit/2026-12-09/kicad-veteran.md` section "What Kelvin could offer" item 1 and 9 |
| VET-01, 04, 13 (join) | S1/S3 | The three settings exist (O1, T2c) but are three places | `shell/keymap.rs` (`saved_preset`, O1), `shell/habits.rs` (T2c) |

Break 1 (the first thing a veteran meets) is fixed by O1 and T2a; breaks 2 and 19 by T2c. This package is the one switch over them. The items 5 to 7 of the report's offer list (a native menu bar, a KiCad dock layout, "KiCad dialogs" for double-click) are W1B, W3A and T2c's Owner decision 1; they are not part of the switch.

### Where the 25 breaks of the report are handled

| Break | Package |
| --- | --- |
| 1 starts in Kelvin keys, `user.hotkeys` ignored | O1 (persistence, import), T2a (default rule), this package (the switch) |
| 2 plain scroll pans | T2c |
| 3 menus behind one icon, no macOS menu bar | W1B |
| 4 `E` and `Delete` do nothing on the hovered item | T2c |
| 5 Zoom to Fit is `Shift+1` | T2b |
| 6 double-click opens a panel | T2c |
| 7 `Insert` missing on a MacBook | T2b |
| 8 one window | W5A to W5C answer it on one screen (any two of the board, the schematic and 3D side by side, a split that is remembered); a second window per editor for two displays is W5D, optional, not in the first release |
| 9 `<` keys dead in KiCad keys | T2a |
| 10 `Cmd+H` hides the app | W1B (T2b lists it) |
| 11 Refresh is `F5` | T2b |
| 12 line width on `[` `]` | T2b |
| 13 Gerber Viewer on `Cmd+3` | T2b |
| 14 selection filter hidden | T4b |
| 15 Checks panel replaces the DRC and ERC dialogs | W3A, W3B (the Checks tab of the bottom dock, opened by the Checks button in the bar); T3d's word table leads "DRC dialog" to the entry |
| 16 Find is an inline bar | not changed: `Cmd+F` is KiCad's key and opens the bar; the bar finds as the dialog does; replace is schematic-only in KiCad too (action `common.Interactive.findAndReplace`, menu entry in the schematic only; not re-read in KiCad's source) |
| 17 Assign Footprints keys | already work (`footprint_assignment/view.rs:113-124`); dropped in T2b |
| 18 hover halo selects nothing | T2c |
| 19 pan coasts, zoom flies | T2c |
| 20 Cycle Arc Mode on `Ctrl+Space` | W1B remaps, T2b lists |
| 21 no Unselect All key on the board | T2b lists it (KiCad has the same clash) |
| 22 strip instead of toolbars | T4b (Dropped, findability through O3a) |
| 23 Option tap opens the menu | W1B |
| 24 simulator keys | T2b |
| 25 key conflicts look like a bug | T2b ("Also:" note) |

The other sections of the report:

- Section 3 (where the 60 actions are): 55 of 60 are found by their KiCad path or word; the five a veteran cannot find without help are the zoom-fit key (T2b), the Gerber Viewer key (T2b), the selection filter (T4b), the Hierarchy key (W1B moves it, T2b lists it) and the keymap switch (this package and O3a). The hamburger costs one extra step on 40 rows (W1B removes it on macOS).
- Section 5 (vocabulary): KiCad's name stays everywhere; the words people say reach the command through O3a's table and T3d's aliases and coverage test. The one disagreement between the glossary and a menu ("Layers" panel against KiCad's "Appearance" entry) is closed by the saying `layers` -> `Appearance` (T3d step 7); no rename.
- Section 6 (dialogs a veteran relies on): 12 of 16 are present; Checks replaces the DRC and ERC dialogs (W3B), Find is a bar (not changed, above), Assign Footprints is a dialog in the window (works, keys verified), and the schematic Symbol, Label, Text and Line Properties dialogs are not built (T2c Owner decision 1).
- Section 7 (speed of hand): one row differs per key (`E`, F-keys); `E` and `Delete` are T2c, `F1` Repeat Item is T2b, `F5` Refresh is T2b.

## How the code works today

- Keys: O1 step 6 adds `Preset::{key, from_key}`, `saved_preset()` and `save_preset(Preset)` in `shell/keymap.rs`; `State.keymap = Keymap::new(preset)` rebuilds the bindings and reads `user.hotkeys` when the preset is KiCad.
- Scroll and motion: T2c adds `Habits { two_finger_pans, smooth_motion }` in `shell/habits.rs`, stored in `kelvin.json` section `"habits"`, read into `s.ui.habits` at `State::init`, applied by `stage::scroll(s)` (field `touchpad_pans`) and `Canvas::set_smooth`. Two rows in Preferences > Mouse and Touchpad bind to them.
- The first-run screen (O2a) writes the keymap choice after the import (`save_preset(Preset::KiCad)` when Keys came over) and raises a receipt toast through `toast_with_action` (`shell/mod.rs:~1629`, an action is a `(label, Action)` pair).
- O3a adds `Action::ComingFromKicad`, which opens the Hotkey List with the "Differs from KiCad" filter.

## Work, in order

1. **Two functions in `habits.rs`.** `impl Habits { pub const KICAD: Habits = Habits { two_finger_pans: false, smooth_motion: false }; pub const KELVIN: Habits = Habits { two_finger_pans: true, smooth_motion: true }; }` (the Kelvin values are the product defaults on a fresh install; if T2c's `load` default for `two_finger_pans` is `!kicad_common.json exists`, `KELVIN` still means "pan", the explicit choice). The profile is the data; the command applies it.
2. **`State::work_like(&mut self, kicad: bool)`** in `shell/mod.rs` next to `set_view`: choose `Preset::KiCad` or `Preset::Kelvin` and `Habits::KICAD` or `Habits::KELVIN`; `save_preset(preset)`; `self.keymap = Keymap::new(preset)`; `self.ui.habits = habits`; save the habits through T2c's `Habits::save` unless `session_only()`; call `Canvas::set_smooth` on every canvas; raise `toast_with_action("Keymap, scroll and motion", "Keys, scroll and motion now follow KiCad. Work like Kelvin undoes it.", false, ("See what differs", Action::ComingFromKicad))` (read the real signature at `shell/mod.rs` `toast_with_action`; for the Kelvin direction the toast has no action and says "Keys, scroll and motion are Kelvin's again."). Decision: one function and one toast so the two directions cannot drift; the command does not touch other settings.
3. **Two actions.** In `keymap.rs` add `Action::WorkLikeKicad` and `Action::WorkLikeKelvin` with rows `Row(Action::WorkLikeKicad, "kelvin.Shell.workLikeKicad", "Work like KiCad", "Preferences", Scope::Everywhere, "")` (and the Kelvin one), empty keys, as O2a adds its palette commands. Arms in `State::run_unflashed`: `Action::WorkLikeKicad => self.work_like(true)`, `Action::WorkLikeKelvin => self.work_like(false)`. Enable: `WorkLikeKicad` disabled with "Already on." when `keymap.preset == KiCad && habits == KICAD`; the mirror for Kelvin. Trap: `kelvin.Shell.*` ids exist for Kelvin-only rows (`kelvin.Shell.clearSelection` is one); copy the id style of the neighbours.
4. **Preferences.** On the Mouse and Touchpad page (T2c's rows) add one `Row::Habit`-style line at the top, a button-like row "Work like KiCad / Work like Kelvin" that runs the action. Read `preferences/pages.rs` for how T2c bound its rows and use the same variant; if a button row needs a new `Row` kind, add it, with the label and the current state ("On" or "Off") as the other rows show.
5. **First run.** In `first_run/` find the call `save_preset(Preset::KiCad)` that O2a puts in the result handler. Replace that keymap write and the following `s.keymap = Keymap::new(..)` by `s.work_like(true)` when Keys came over; when Keys did not come over leave the handler as O2a wrote it. Reason: the first screen already told the user "keys" came; the switch then also fixes scroll and motion without a second question. The receipt toast of O2a stays the one toast: pass `work_like` a `quiet: bool` (add the parameter) and let O2a's own toast carry the "See what differs" action. Trap: do not ask a question on the first screen; O2a's screen is final.

No comments in code.

## Proof

New `shell/work_like_tests.rs` (one `mod` line in `shell/mod.rs`). Break each line first.

| Test | What it checks | Kind |
| --- | --- | --- |
| `work_like_kicad_sets_keys_scroll_and_motion_and_work_like_kelvin_restores_them` | on a temp settings folder: after `work_like(true)` `keymap.preset == KiCad`, `habits == KICAD`, the files `kelvin.json` hold `keymap.preset = "kicad"` and `habits.two_finger_pans = false`; after `work_like(false)` all three are back; `kicad_common.json` is untouched byte for byte | guards the user's settings files (contract) |
| `the_two_commands_are_disabled_when_nothing_would_change` | `disabled(WorkLikeKicad)` after `work_like(true)` is `Some("Already on.")` | pins step 3 |
| `a_precise_scroll_zooms_after_work_like_kicad` | `stage::scroll(&s).gestures(precise wheel dy=10)` is `Zoom(30)` after, `Pan` before (macOS-only assertion gated by `cfg!`) | pins the join with T2c |
| `the_first_run_import_with_keys_applies_the_whole_switch` | drive O2a's result handler fixture with Keys on: `habits == KICAD` | pins step 5 |

By hand: the palette scene with the query "work like" shows both commands; the Preferences scene (Mouse and Touchpad) shows the row. `--snap` both and judge against `docs/design-bar.md` (one primary control per surface; the row must not look like a destructive button). Commands: `cargo test -p kelvin-app work_like`, `cargo test -p kelvin-app habits`, `cargo xtask comments`.

## Out of scope

- A KiCad-like dock layout (W3A), a native menu bar (W1B), modal item dialogs (T2c, Owner decision 1).
- The first-run screen's copy and layout (O2a, O2b).

## Owner decisions

None beyond T2c's two. The profile's contents are the three settings that T2a, T2c and O1 define; adding a fourth (for example the Properties dialog on double-click, if the owner answers yes in T2c) is one more line in `Habits::KICAD`.

## Dropped

None.
