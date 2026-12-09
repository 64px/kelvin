# T2b Keys a KiCad hand knows, no key a MacBook lacks, and the list of what differs

| | |
| --- | --- |
| Track | Tools and the hand |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group T-C (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Ember 1.1: every row of the key table has its decision written below; the work is table edits plus three small mechanisms with named tests. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group T-C (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 |
| Size | M, about 450 changed lines including tests |
| Depends on | O3a (it adds the "Differs from KiCad" filter chip and the "Coming from KiCad" command; this package gives that filter its reasons), T2a (`kicad_chord` must convert all keys first), W1B (it remaps macOS-reserved keys in `keymap.rs` and owns `MAC_RESERVED`; the list of differences below includes its remaps, so this package goes after it) |
| Blocks | T4a |
| Owns | `crates/app/src/shell/keymap.rs` (the `ROWS` rows named below), new `shell/keymap/differs.rs`, `shell/keymap/editor.rs` (key display), `shell/palette/hotkeys.rs` (list filter and the "also" note), `crates/app/src/simulator/` key handling (`view.rs` key hook) |
| Shares | `shell/keymap.rs` with O1 (persistence), T2a (`kicad_chord`) and W1B (`MAC_RESERVED`, remaps): order O1, T2a, W1B, O3a, T2b. `palette/hotkeys.rs` with O1 and O3a (chips and filter): this package adds the reason text and the "Also" note, nothing to the chips. |

## Outcome

- Every key a KiCad veteran presses in the first ten minutes works on a MacBook: Zoom to Fit on `Cmd+0`, Refresh on `Cmd+R`, Line Width on `Cmd+-` and `Cmd++` while drawing, Repeat Last Item and Create Corner on `F1`, Gerber Viewer on `Cmd+G`, Run Simulation on `R`.
- No default key needs a key a MacBook does not have (`Insert`, `Menu`). (Keys that macOS keeps for itself are W1B's: its `MAC_RESERVED` list and remaps.)
- The "Differs from KiCad" filter of the Hotkey List (built by O3a) lists the few rows whose key is not KiCad's, each with the reason in one sentence under the row. Every row of KiCad's 263 default keys is either the same, added as a second chord, listed there with its reason, or dropped with evidence (section Dropped).
- A key that two actions share in one editor, as in KiCad (`Cmd+E`, `F`, `Backspace`), shows "Also: ..." in the Hotkey List instead of looking like a bug.
- The Hotkey List and the reserved-key message show `⌘ ⌥ ⇧ ⌃` on macOS, not `Ctrl+`.

## Findings covered

| Id | Sev | One line | Anchor in the live tree |
| --- | --- | --- | --- |
| VET-03 | S1 | Repeat Last Item and Create Corner bound to `Insert`, missing on a MacBook | `keymap.rs:1034` `Row(Action::RepeatItem, "eeschema.InteractiveEdit.repeatDrawItem", .., "insert")`; `keymap.rs:1425` `Row(Action::Command("pcbnew.PointEditor.addCorner"), .., "insert")`; `common.Control.showContextMenu` row (`"menu"`) |
| VET-10 | S2 | Kelvin keys differ from KiCad's macOS keys on 21 rows, undisclosed | `keymap.rs:716` `ROWS`; see the decision table below (21 listed rows reduce to a handful of real differences) |
| VET-11 | S3 | Unselect All has no board key; 8 cvpcb and simulator keys without row | `keymap.rs:765` `UnselectAll`; `Row`s absent for `eeschema.Simulation.runSimulation`, `.openWorkbook` |
| (c) | S3 | Hotkey display on macOS: `Ctrl+`/`Alt+` text in the Hotkey editor and its messages | `keymap/editor.rs:142,151,169` (`key_name_from_key_code`, `RESERVED` at 37) |
| (d) | S3 | Two commands with one key in one scope give no hint | `palette/hotkeys.rs` row view; groups of `DOUBLE_BOUND` in `keymap.rs:1664` |
| Break 25 | S3 | Conflicts KiCad also has look like a bug in the Hotkey List | same as (d) |

## How the code works today

`ROWS: &[Row]` (`keymap.rs:716`, `Row(Action, id, label, group, Scope, spec)`) is the one table of bindings. `spec` is a comma-separated list of chords (`"mod+shift+z"`, `"mod+r, f5"`). `mod` is Cmd on macOS and Control elsewhere. A row can differ per platform: `Keybind::new(spec).on(KeyPlatform::Mac, "backspace")` (see the `Action::Delete` arm in `with_hotkeys`, line 1572). The spec `"none"` means no key. In `Preset::KiCad`, `with_hotkeys` replaces every spec by KiCad's own chords (`kicad_chord`, T2a). The dispatcher (`keymap/dispatch.rs`, `shell/mod.rs:2881` `on_key`) takes the first *enabled* action among the rows whose chord matches, rows of the current scope first; `palette/enable.rs` decides enabled. The test `no_two_rows_of_one_view_share_a_key` (`keymap.rs:1662`) forbids two rows of one view on one key except the pairs of `DOUBLE_BOUND` (`keymap.rs:1664`), which are KiCad's own overlaps.

KiCad's keys: `kelvin_engine::action::table::ACTIONS[..].default_hotkey` and `.default_hotkey_mac` (wx key codes; `MD_CTRL = 0x2000` is Cmd on macOS, `MD_ALT = 0x4000`, `MD_SHIFT = 0x1000`). The table is generated from KiCad's source (for example `pcb_actions.cpp:318` `#ifdef __WXOSX_MAC__ MD_ALT + 'Z'` for Draw Zone; `sch_actions.cpp:753` `#ifdef __WXMAC__ WXK_F1` for Repeat Item). The audit compared the 263 actions that have a macOS default key (report `kicad-veteran.md`, section 1; 234 same, 21 listed DIFF, 8 without row).

The Hotkey List is `palette/hotkeys.rs`; the editor is `keymap/editor.rs`, which shows keys with the engine's `key_name_from_key_code` (`engine/src/action/hotkeys_basic.rs:189`, text `Ctrl+`, `Alt+`, `Win` on every platform). The main caps path draws the macOS glyphs with rune's `keycaps_on` (`Keymap::caps`, `keymap.rs:1598`).

The simulator is not a `View`; its keys do not go through `ROWS`' scopes. `footprint_assignment/view.rs:113-124` is the model for a window with its own keys (`Key::Enter`, `Key::Delete`, `Key::Tab`, `Key::Command('s')` handled in an `.on_key` hook).

## Work, in order

**1. The decision table for the 21 DIFF and 8 NO ROW rows of the report.** Apply each row as written. "Add" means: put KiCad's chord first and keep the old Kelvin chord after it in the `spec` (`"mod+0, shift+1"`), so the hand's key works and nothing Kelvin had is lost. After each edit run `cargo test -p kelvin-app keymap`; if `no_two_rows_of_one_view_share_a_key` fails for a new chord, stop on that row, keep the old key, and record the clash in `docs/progress/` (do not extend `DOUBLE_BOUND` unless KiCad itself binds the same two actions to that key).

| KiCad action id | KiCad key (macOS) | Kelvin today | Decision | Reason (also the text for the list) |
| --- | --- | --- | --- | --- |
| `common.Control.zoomFitScreen` | `Cmd+0` | `Shift+1` | Add `mod+0` | the first key a hand tries after opening a board |
| `common.Control.zoomIn` | `Cmd++` | `Cmd+=` | Add `mod+plus` | same physical keys on a US layout, but `Cmd++` must be a named chord |
| `common.Control.zoomRedraw` | `Cmd+R` | `F5` | Add `mod+r`; keep `f5` | F-keys need Fn on a MacBook |
| `pcbnew.InteractiveDrawing.incWidth` | `Cmd++` | `]` | Add `mod+plus` | enabled only while a drawing tool runs (`enable.rs` `DrawWidthUp`), so it does not clash with zoom |
| `pcbnew.InteractiveDrawing.decWidth` | `Cmd+-` | `[` | Add `mod+minus` | same |
| `eeschema.InteractiveEdit.repeatDrawItem` | `F1` | `Insert` | `Keybind::new("insert").on(Mac, "f1")` | MacBooks have no Insert key |
| `pcbnew.PointEditor.addCorner` | `F1` | `Insert` | same | same |
| `common.Control.showContextMenu` | none on macOS | `Menu` | `.on(Mac, "none")` | no Menu key; right click and Ctrl+click open it |
| `kicad.Control.viewGerbers` | `Cmd+G` | `Cmd+3` | Add `mod+g` in `Scope::Manager` | `Cmd+G` is the Search panel only inside editors |
| `eeschema.EditorTool.showHierarchy` | `Cmd+H` | `Alt+H` | Keep `alt+h`; W1B makes KiCad keys fall back to it; listed as differing | `Cmd+H` hides the app on macOS |
| `common.Interactive.cycleArcEditMode` | `Cmd+Space` | `Ctrl+Space` | W1B remaps it (`alt+shift+space`); this package only lists it as differing | `Cmd+Space` is Spotlight and `Ctrl+Space` switches the input source on Macs with two layouts |
| `eeschema.Simulation.runSimulation` | `R` | none | Simulator key hook (step 5) | no row today |
| `eeschema.Simulation.openWorkbook` | `Cmd+O` | none | same | |
| `eeschema.Simulation.newAnalysisTab` | `Cmd+N` | none | same | |
| `eeschema.Simulation.saveWorkbook` | `Cmd+S` | none | same | |
| `eeschema.Simulation.saveWorkbookAs` | `Cmd+Shift+S` | none | same | |
| `common.Interactive.unselectAll` on the board | `Cmd+Shift+A` is Draw Arc on the board in KiCad too | none | Leave; listed as differing: "Esc clears the selection" | KiCad has the same clash |



**2. Rows W1B remaps.** W1B (`W1B-native-menu-bar.md` step 6) remaps Route Corner 45 (`Cmd+W`), Move Individually and Plugin Content Manager (`Cmd+M`), Cycle Arc Edit Mode, and removes the Mac chords of Zoom Tool (`Cmd+F5`) and Hotkeys (`Cmd+F1`). Those remaps are deviations from KiCad's macOS keys, so they belong in the list of step 4. Do not edit those rows here; read them after W1B has landed.

**3. Rows that need a key a MacBook lacks.** Test over `ROWS` on `KeyPlatform::Mac` (no change of keys beyond step 1): no chord is `insert` or `menu`. `home`, `end`, `pageup`, `pagedown` and `shift+delete` stay: they are KiCad's own keys and work with Fn. The Hotkey List shows "Fn" in the tooltip of such a row on macOS ("needs the Fn key on a MacBook"). Implement as a function `needs_fn(chord) -> bool` in `keymap.rs` and the string in `palette/hotkeys.rs`.

**4. `keymap/differs.rs`.** `pub const DIFFERENCES: &[(&str, &str)]`: (KiCad action id, one-sentence reason) for every row whose macOS key in `Preset::Kelvin` is not KiCad's: `eeschema.EditorTool.showHierarchy` ("Cmd+H hides the app on macOS."), `common.Interactive.cycleArcEditMode` ("Cmd+Space opens Spotlight."), `pcbnew.InteractiveRouter.SwitchRounding45` ("Cmd+W closes the project on macOS."), `pcbnew.InteractiveMove.moveIndividually` and `kicad.Control.pluginContentManager` ("Cmd+M minimizes the window on macOS."), `common.Control.zoomTool` and `common.Control.listHotKeys` ("Cmd+F5 and Cmd+F1 need the Fn key and the system takes them; use the palette."), and the board row of Unselect All ("Cmd+Shift+A draws an arc on the board, as in KiCad; Esc clears the selection."). Re-derive the set from the keymap after W1B has landed; the test below enforces that it is complete. Sentence case with a full stop, per `docs/polish/glossary.md`. The chip itself and the "Coming from KiCad" command are O3a's (`O3a-kicad-words-in-the-palette.md` step 4: the filter lists rows whose Kelvin key differs from `kicad_caps`). This package makes that filter read its rows and its reason text from `DIFFERENCES`, and shows the reason under the row; if O3a's filter computes the difference its own way, replace that computation by `DIFFERENCES` so there is one source. The list must fit on one screen.

**5. Simulator keys.** In the simulator's key hook (find the `.on_key` of the simulator root in `crates/app/src/simulator/view.rs`; if none exists add one on the root element as `footprint_assignment/view.rs:219` does), bind `R` (run), `Cmd+O`, `Cmd+N`, `Cmd+S`, `Cmd+Shift+S`, calling the same functions the toolbar buttons call (`simulator_save_workbook`, `SimSaveWorkbookAs`'s `save_as_requested`, the new-tab and run handlers in `simulator/mod.rs`; read `Action::SimNewTab`, `Action::SimSaveWorkbook` in `shell/mod.rs:2605` for the call). These keys must not reach `ROWS`: with `Scope::Sheet` they would take `Cmd+S` from the schematic. They must be ignored while a text field in the simulator has focus (`R` types an r). List them in the Hotkey List under a read-only group "Simulator" (a small const table in `simulator/`, rendered by `palette/hotkeys.rs` after the rows). The `cvpcb` keys already work (see Dropped).

**6. Display on macOS.** In `keymap/editor.rs` replace the display of a key code by the keycaps of the platform: turn the wx code into a chord with `kicad_chord` and print `chord.keycaps_on(KeyPlatform::current())`; keep `key_name_from_key_code` as the fallback when `kicad_chord` returns `None`. Apply it to the list, the capture box, the conflict message (`editor.rs:169`) and the reserved message (`editor.rs:151`, `RESERVED` at line 37; the message keeps KiCad's sentence and names the key as the platform does). The other hard-coded "Ctrl" labels (`form_table.rs:141`, `fields_table/view.rs:231`, `preferences/pages.rs:230`) are SHELL-11 and belong to W1B step 7.

**7. The "Also" note.** In the Hotkey List row, when another row of the same scope-set binds the same chord (compute once per list build from `s.keymap.binds`: group by `(chord, area)`), print "Also: <name>, <name>" in the muted style the row already uses for the group. No change to dispatch.

No comments in code; the reason strings are data, not comments.

## Proof

Tests in `keymap.rs` tests and `keymap/differs.rs`. Break each first (remove the added chord or the guard) and see the test fail.

| Test | What it checks | Kind |
| --- | --- | --- |
| `a_kicad_veteran_key_works_in_kelvin_keys` | for every row of step 1 with an Add decision, `Keymap::new(Preset::Kelvin)` on `KeyPlatform::Mac` has KiCad's chord among the row's chords (expected chords hand-written in the test, not read from the table) | pins VET-10 |
| `no_default_key_on_a_macbook_needs_insert_or_menu` | over `ROWS` on Mac, both presets | property over rows; pins VET-03 |
| `the_rows_that_differ_from_kicad_are_exactly_the_documented_ones` | for every action with a mac default, `kicad_chord` of its code is among the Kelvin-preset chords on Mac, or the id is in `DIFFERENCES`, and every id in `DIFFERENCES` really differs | property over rows; guards the list against drift |
| `the_hotkey_editor_shows_mac_glyphs` | caps text for `Cmd+0` on Mac is `⌘0`, not `Ctrl+0` | pins (c) |
| `the_simulator_runs_on_r_and_ignores_r_in_a_text_field` | simulator hook: `R` calls run; with a focused field it does not | pins VET-11 |

By hand: open the Hotkey List, press the "Differs from KiCad" chip and the list shows three rows with reasons; filter by `Cmd+E` and see "Also:" under each. `--snap` of the Hotkey List scene (find it in `shell/palette/scenes` or `scene_table.rs`: `rg "hotkeys" crates/app/src/shell/scene_table.rs`) in both presets; the reviewer checks that the chip row does not wrap at 1440 px and that rows with "Also:" keep the row height steady. `cargo test -p kelvin-app keymap`, `cargo test -p kelvin-app hotkeys`, `cargo xtask comments`.

## Out of scope

- Persisting the preset, `<` mapping (T2a).
- Window and menu-bar keys (`F10`, Alt tap) and the keys macOS keeps (VET-05, VET-09, VET-12, SHELL-19): W1B.
- A key-chooser for non-US layouts.

## Owner decisions

None. The taste call in the table (keep both KiCad's key and Kelvin's) follows the owner's test that nothing the hands know is lost and is cheap to reverse.

## Dropped

| Row | Evidence |
| --- | --- |
| `common.Interactive.delete` listed as DIFF (`backspace` against `delete`) | `with_hotkeys` already maps Delete to `backspace` on macOS (`keymap.rs:1572-1574`); the report compared the unadjusted `ROWS` spec |
| Clear Net Highlighting `~` against `` Shift+` `` (two rows) | `kicad_chord('~')` is `shift+backquote`; same physical key (the report says so) |
| Increase and Decrease Layer Opacity `{` `}` against `Shift+[` `Shift+]` | same physical keys; `kicad_chord('{')` is `shift+bracketleft` |
| `<` rows `Shift+,`, `Alt+Shift+,`, `Cmd+Shift+,` | same physical keys in Kelvin keys; the fault is in KiCad keys (T2a) |
| `cv.Association.Associate`, `.Delete`, `cv.Control.SaveAssociationsTo*`, `cv.Control.changeFocus*` (VET-11 "NO ROW", break 17) | the keys work: `footprint_assignment/view.rs:113-124` handles `Tab`, `Down`/`Up`, `Enter` (assign), `Delete` (clear), `Cmd+S`, `Cmd+Z`, and `:221` handles `Shift+Tab`. Only the Hotkey List does not name them; step 5's read-only group may list them too if the executor has room, otherwise leave |
| (c) "Repeat Layout... first row keys empty" | the line lists keys of 19 unrelated rows; KiCad has no default key for `pcbnew.Multichannel.repeatLayout`; nothing to fix |
| The 24 Kelvin-only keys | no clash found in the same view; the test `no_two_rows_of_one_view_share_a_key` covers both presets |
