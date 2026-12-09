# T2a KiCad's shifted-symbol keys work, and a veteran's first launch uses their keys

| | |
| --- | --- |
| Track | Tools and the hand |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group T-C (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Ember 1.1: one table fix with a property test, and one small rule on a function that O1 writes. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group T-C (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 |
| Size | S, about 140 changed lines including tests |
| Depends on | O1 (it writes `saved_preset` and `save_preset` in `shell/keymap.rs`; VET-01 is O1's finding, see Dropped) |
| Blocks | T2b, T4a |
| Owns | `crates/app/src/shell/keymap.rs`: `kicad_chord` and, after O1, the body of `saved_preset` |
| Shares | `shell/keymap.rs` with O1 (O1 first), W1B (W1B edits `ROWS` and `with_hotkeys`; no overlap with `kicad_chord`; either order, but rebase on the other), T2b (T2b last). |

## Outcome

- In KiCad keys, `<`, `Alt+<` and `Cmd+<` work: Select Layer and Place Through Via, Blind/Buried Via, Interactive Router Settings.
- A user key on any shifted symbol in `user.hotkeys` (`<`, `>`, `?`, `"`, `:`, `|`, `_`, `!` and the other digit-row symbols) is bound, not dropped.
- A user who has KiCad's `user.hotkeys` in the settings folder and has never chosen a keymap starts in KiCad keys on the first launch after this package. Everyone else starts as O1 decides.

## Findings covered

| Id | Sev | One line | Anchor in the live tree |
| --- | --- | --- | --- |
| VET-02 | S1 | The three `<` via bindings silently lose their key in KiCad keys | `crates/app/src/shell/keymap.rs:1451` `kicad_chord` (no arm for `<`; `_ => return None`); `keymap.rs:1568` `Keymap::with_hotkeys` (`let spec = if chords.is_empty() { "none"..`) |
| VET-01 (second half) | S1 | The veteran's own `user.hotkeys` is ignored by default | only the default rule: `saved_preset`, written by O1 step 6 |

VET-02 holds in the live tree (read at `7ea6faf8f`).

## How the code works today

`Keymap::with_hotkeys(preset, user)` (`keymap.rs:1568`) builds one `Binding` per row of `ROWS`. In `Preset::KiCad` each row's key spec is the chord string of KiCad's primary and alternate key codes, produced by `kicad_chord(code: i32) -> Option<String>` (line 1451). A code that `kicad_chord` cannot convert drops out, and a row left with no chord is bound to `"none"`. The character arms end:

```rust
'{' => "shift+bracketleft".to_owned(), '}' => "shift+bracketright".to_owned(),
'~' => "shift+backquote".to_owned(),
_ => return None,
```

so `<` (wx code 60), used by `pcbnew.InteractiveRouter.SelLayerAndPlaceVia` (`<`), `.SelLayerAndPlaceBlindVia` (`Alt+<`) and `.SettingsDialog` (`Cmd+<`), converts to `None`. The hotkey editor's capture side already writes `<` correctly: `keymap/editor.rs:52` `keycode_of` makes `Key::Text("<")` into code 60 with no shift flag, which is how KiCad stores it. Only the conversion to a chord is missing; do not add a reverse mapping.

Chords name US physical keys (`shift+comma` is `Shift+,`), as Kelvin's own preset does.

O1 step 6 (`O1-find-and-carry-over-kicad.md`) adds `saved_preset() -> Preset`, which reads the saved choice from `kelvin.json` and returns `Preset::Kelvin` when nothing is saved, in a session-only run, or on a bad value, and `State::blank` starts from it.

## Work, in order

1. **Chord map.** In `kicad_chord` add arms in the character `match`: `'<' => "shift+comma"`, `'>' => "shift+period"`, `'?' => "shift+slash"`, `'"' => "shift+quote"`, `':' => "shift+semicolon"`, `'|' => "shift+backslash"`, `'_' => "shift+minus"`, `'!' => "shift+1"`, `'@' => "shift+2"`, `'#' => "shift+3"`, `'$' => "shift+4"`, `'%' => "shift+5"`, `'^' => "shift+6"`, `'&' => "shift+7"`, `'*' => "shift+8"`, `'(' => "shift+9"`, `')' => "shift+0"`. Keep `'+' => "plus"`. The loop below the `match` already prevents a second `shift+` (`name.starts_with(word)`). Trap: `'*'` and `'+'` on a numeric keypad are different keys (`WXK_NUMPAD_*` are not in this match and stay unconverted).
2. **Veteran default.** After O1 has landed, in `saved_preset`, replace the "absent" result by: `Preset::KiCad` when the settings folder (`kelvin_engine::project::user_settings_dir()`) holds a `user.hotkeys`, else `Preset::Kelvin`. The session-only and bad-value cases stay `Preset::Kelvin`. Reason: that folder is shared with KiCad (`engine/src/project/open.rs:110`; `KICAD_CONFIG_HOME` or the platform's KiCad 10 folder), so a `user.hotkeys` there is the user's own file. If O1 is not merged when this package starts, do step 1 only and put step 2 in the progress file as blocked.

No comments in the code.

## Proof

| Test | What it checks | Kind |
| --- | --- | --- |
| `kicad_chord_converts_every_default_key_of_the_action_table` | for every action in `kelvin_engine::action::table::ACTIONS` with a non-zero `default_hotkey` or `default_hotkey_mac`, and every key code in `default_bindings()`, `kicad_chord(code).is_some()` unless the code is a numeric-keypad code; fails today for exactly the three `<` actions | property over many inputs; pins VET-02 |
| `the_via_keys_with_less_than_bind_in_the_kicad_preset` | `Keymap::in_settings_dir(Preset::KiCad, an empty folder)`: the three rows hold `shift+comma`, `alt+shift+comma`, `mod+shift+comma` (hand-written) | pins VET-02 |
| `a_user_key_on_a_shifted_symbol_is_kept` | a folder with `user.hotkeys` binding `pcbnew.Control.zoomRedraw` to `?`: the row holds `shift+slash` | pins VET-02 |
| `a_settings_folder_with_user_hotkeys_starts_in_kicad_keys_when_nothing_is_saved` | temp folder with `user.hotkeys`, no `kelvin.json`: `Preset::KiCad`; with `kelvin.json` saying `"kelvin"`: `Preset::Kelvin`; empty folder: `Preset::Kelvin` | pins step 2 |

Break each first: remove the `<` arm, or make the folder check always false. Commands: `cargo test -p kelvin-app keymap`, `cargo xtask comments`. By hand, with a copy of a settings folder that holds `user.hotkeys` containing `pcbnew.InteractiveRouter.SingleTrack = Q`: start the app, the status chip reads "KiCad keys", `Q` routes. Use the lane's temp-folder rule (name = test name + process id).

## Out of scope

- Persisting the choice, the wizard hook, the chips path (O1 step 6).
- The 21 rows where Kelvin's key differs from KiCad's, the Mac keys, the list of differences (T2b).
- Non-US keyboard layouts: a `<` on a layout where it is its own key will not match `shift+comma`. Not verified, not changed.

## Owner decisions

1. Default keymap when nothing has been chosen and a `user.hotkeys` exists. Recommendation: KiCad keys (step 2); `Alt+K` switches back. If the answer is no, skip step 2. Default if no answer: step 2 is built.

## Dropped

- VET-01 as a whole: another package already owns it. `O1-find-and-carry-over-kicad.md` step 6 persists the preset (`saved_preset`, `save_preset`, the `SwitchKeymap` arm, the Hotkey List chips through one path) and sets it when keys came over. This package adds only the default rule of step 2 on top. Evidence: both files cite `shell/mod.rs:775` and `shell/mod.rs:2613`.
- The reverse mapping of the report's VET-02 fix (see "How the code works today").
