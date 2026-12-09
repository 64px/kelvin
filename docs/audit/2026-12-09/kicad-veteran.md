# KiCad veteran on a Mac: first ten minutes in Kelvin

Scout: VET. Worktree `/Users/hridyaagrawal/Honey/kelvin-wt/audit` (commit `98a8c364c`, branch `v02`), KiCad 10 source `~/kelvin-ref/kicad`. Read-only. No build, no binary started. The findings are traced through code; they were not seen on a screen.

## The state of the port, in five facts

1. The keys, menus, dialogs and mouse rules are a close port of KiCad. Of 255 KiCad actions that have a default key on macOS (and a Kelvin row), 234 carry the same key in Kelvin's own preset ("Kelvin keys"). The menu bar (`palette/menubar.rs`) copies KiCad's File / Edit / View / Place / Route / Inspect / Tools / Preferences / Help, with KiCad's labels. The command palette searches those menu entries by their KiCad names and shows the path ("File › Fabrication Outputs › …"). Vocabulary is the strong part.
2. The weak part is the first ten minutes: Kelvin starts with its own keymap on every launch, hides the menus behind one icon, has no macOS menu bar, has one window, and makes trackpad and Magic Mouse scrolling pan where KiCad zooms.
3. A "KiCad keys" preset exists (`keymap.rs` `Preset::KiCad`, toggle `Alt+K`, or the chips in the Hotkey List). It is not remembered, it loses three bindings, and nothing in the first-run flow turns it on.
4. Earlier agents found `Cmd+Shift+Z` opening Draw Zone instead of redo. Fixed: Redo is `Cmd+Shift+Z` in both presets, and Draw Zone follows KiCad's macOS key `Alt+Z` (`table.rs` `pcbnew.InteractiveDrawing.zone` `default_hotkey_mac: Some(16474)`; KiCad `pcb_actions.cpp:318` `#ifdef __WXOSX_MAC__ MD_ALT + 'Z'`). The test `the_redo_key_redoes_in_every_view` (`keymap/dispatch.rs`) guards it.
5. I did not run Kelvin. Anything marked "likely" or "suspected" needs a look at a screen before an implementer relies on it.

---

## Findings

### VET-01 The KiCad keymap preset is forgotten on every launch, and the KiCad user's own `user.hotkeys` is ignored by default
- Severity: S1
- Confidence: confirmed
- Where: `crates/app/src/shell/mod.rs:775` `State::blank` (`keymap: Keymap::new(Preset::Kelvin)`); `shell/mod.rs:2613` `State::run` arm `Action::SwitchKeymap`; `shell/palette/hotkeys.rs:126` `header` (the "Kelvin keys / KiCad keys" chips); `shell/keymap.rs:1564` `Keymap::in_settings_dir`; `start_wizard/view_kicad.rs:133`
- Trigger: A veteran runs the start wizard, imports their KiCad settings (the wizard says "Kelvin has its own keys and KiCad's set built in. Switch between them at any time."), presses `Alt+K`, works, quits, starts Kelvin again.
- What happens: Kelvin starts in "Kelvin keys" again. The preset lives only in `State.keymap`; nothing writes it to settings and nothing reads it at start. In "Kelvin keys" the custom `user.hotkeys` the veteran has refined for ten years are not read at all (`Keymap::in_settings_dir` reads `user.hotkeys` only `if preset == Preset::KiCad`). The status bar shows a "KiCad keys" chip only while the preset is not Kelvin, so the user never sees that they are on the wrong set. Expected: the choice persists (and the wizard sets it when KiCad settings are imported).
- Cause:
  ```
  keymap: Keymap::new(Preset::Kelvin),                      // mod.rs:775
  Keymap::with_hotkeys(preset, (preset == Preset::KiCad).then(|| kicad_hotkeys(settings_dir)))   // keymap.rs:1565
  let preset = if self.keymap.preset == Preset::Kelvin { Preset::KiCad } else { Preset::Kelvin };   // mod.rs:2613
  ```
- Fix: size S. Store the preset in the common settings Kelvin already writes (the same place as `input_*`), read it in `State::blank`/`init`, set it to KiCad when the wizard imports KiCad settings. Do the same in the Hotkey List chips.
- Check: start the app with a settings dir that holds `user.hotkeys` with `pcbnew.InteractiveRouter.SingleTrack = Q`; switch to KiCad keys; restart; the board must route on `Q`. Today it routes on `X`.

### VET-02 In the KiCad preset, the three `<` via bindings silently lose their key
- Severity: S1
- Confidence: confirmed
- Where: `crates/app/src/shell/keymap.rs:1451` `kicad_chord`; `keymap.rs:1568` `with_hotkeys` (`let spec = if chords.is_empty() { "none"`)
- Trigger: Switch to "KiCad keys", open a board, route, press `<` (Select Layer and Place Through Via), `Alt+<` (blind/buried via) or `Cmd+<` (Interactive Router Settings).
- What happens: nothing. KiCad's default keys for these three actions are `<`, `Alt+<` and `Cmd+<` (`table.rs` `pcbnew.InteractiveRouter.SelLayerAndPlaceVia`, `...BlindVia`, `...SettingsDialog`). `kicad_chord` has no arm for `<` and returns `None`; `with_hotkeys` then binds the row to `"none"`. The Hotkey List shows these actions with an empty key. Any `user.hotkeys` entry on `<`, `>`, `?`, `|` or `:` is lost the same way. In "Kelvin keys" the same actions are `Shift+,` / `Alt+Shift+,` / `Cmd+Shift+,`, so only the preset that exists for veterans is broken.
- Cause:
  ```
  '[' => "bracketleft".to_owned(), ']' => "bracketright".to_owned(),
  '{' => "shift+bracketleft".to_owned(), '}' => "shift+bracketright".to_owned(),
  '~' => "shift+backquote".to_owned(),
  _ => return None,
  ```
- Fix: size S. Add `'<' => "shift+comma"`, `'>' => "shift+period"`, `'?' => "shift+slash"`, `'"' => "shift+quote"`, `':' => "shift+semicolon"`, `'|' => "shift+backslash"`, `'_' => "shift+minus"`, `'!'..` for the digit row, and a reverse mapping in `keymap/editor.rs`.
- Check: unit test over every `default_hotkey` in `ACTIONS`: `kicad_chord(get_default_hot_key())` is `Some` whenever the code is non-zero. It fails today for exactly these three.

### VET-03 On a MacBook, the Kelvin preset binds Repeat Last Item and Create Corner to `Insert`, a key the keyboard does not have
- Severity: S1
- Confidence: confirmed
- Where: `crates/app/src/shell/keymap.rs:1034` (`eeschema.InteractiveEdit.repeatDrawItem` … `"insert"`), `keymap.rs:1425` (`pcbnew.PointEditor.addCorner` … `"insert"`); KiCad `sch_actions.cpp:753-757` (`#ifdef __WXMAC__ WXK_F1`)
- Trigger: In the schematic, place a resistor, press the key that repeats the last item (KiCad: `F1` on macOS, `Insert` elsewhere); on the board, select a zone outline and press the Create Corner key.
- What happens: KiCad's macOS defaults are `F1` for both (`table.rs` `default_hotkey_mac`). Kelvin's default preset uses `Insert`; Apple laptops have no Insert key. In "Kelvin keys" neither action can be started by key on a MacBook; `F1` does nothing. The test `edit_key_tests.rs` `the_default_keys_of_the_board_editor_run_the_edit_actions_on_the_selection` expects `f1` on macOS, but it runs under `Preset::KiCad`, so it does not cover the default preset.
- Cause:
  ```
  Row(Action::RepeatItem, "eeschema.InteractiveEdit.repeatDrawItem", "", "Edit", Scope::Schematic, "insert"),
  Row(Action::Command("pcbnew.PointEditor.addCorner"), "pcbnew.PointEditor.addCorner", "", "Edit", Scope::Board, "insert"),
  ```
- Fix: size S. Give both rows a per-platform spec (`Keybind::on(KeyPlatform::Mac, "f1")`) as `Action::Delete` already does for `backspace`. Also give `common.Control.showContextMenu` (`"menu"`, a key Apple keyboards lack) a Mac key or none, and list every other Kelvin default that needs a key missing from Mac laptops (`end`, `home`, `pageup`, `pagedown`, `shift+delete`) with an Fn-key note in the Hotkey List.
- Check: for every row in `ROWS`, a test on `KeyPlatform::Mac` that rejects `insert`, `menu`, and a bare `delete`.

### VET-04 A trackpad or Magic Mouse can never zoom with a plain scroll
- Severity: S1
- Confidence: confirmed
- Where: `crates/app/src/canvas/wheel.rs:108` `Scroll::gestures`
- Trigger: macOS, a Magic Mouse or trackpad (both deliver "precise" scroll deltas). Open a board and scroll with two fingers, with every Preferences scroll setting left at KiCad's defaults (zoom modifier "none"), or with any other setting.
- What happens: it pans. KiCad's default mouse behavior (scroll zooms, `Ctrl` pans horizontally) is what a veteran with a Magic Mouse expects. Kelvin has a macOS branch: `touchpad = cfg!(macos) && e.precise && self.zoom_modifier == 0`; with no modifier it returns `Pan` and stops. If the user sets a zoom modifier in Preferences, `touchpad` is false, but then an unmodified scroll still pans (`Gesture::Pan(0.0, dy)`) and only the modifier zooms. No setting lets a precise scroll zoom unmodified. `Cmd+scroll` and pinch zoom; pan by two-finger scroll is a deliberate Kelvin choice, but it is the opposite of KiCad's default and has no off switch.
- Cause:
  ```
  let touchpad = cfg!(target_os = "macos") && e.precise && self.zoom_modifier == 0;
  if touchpad && modifiers == 0 {
      if e.dx != 0.0 || e.dy != 0.0 { gestures.push(Gesture::Pan(f64::from(e.dx), dy)); }
      return gestures;
  }
  ```
- Fix: size S. Add a Preferences > Mouse and Touchpad switch "Two-finger scroll pans" (default on for a trackpad, off for KiCad-import users), and let `touchpad` follow it. Detect a Magic Mouse separately if rune exposes the device; otherwise the switch is the only cure.
- Check: `wheel.rs` test: with the switch off, a precise `WheelEvent` of `dy = 10` and no modifier yields `Gesture::Zoom(..)`.

### VET-05 There is no macOS menu bar: every menu hides behind one icon, and the key to open it is a Windows idiom
- Severity: S2
- Confidence: likely
- Where: `crates/app/src/main.rs:149` (`rune::App::new(spec).modifier_keys()…`, no `.standard_menus()` and no menu items); `shell/hud.rs:54` `identity` (the "Menus" icon button, `help_keys(["Alt"])`); `shell/palette/menu.rs:1078` `bar_key` (a lone tap of Alt under 800 ms, or `F10`, opens it); `vendor/rune/src/native_menu/default_macos.rs:70` `add_app_items`
- Trigger: A KiCad user on macOS opens the board and looks at the top of the screen for File, Edit, View, Place, Route, Inspect, Tools, Preferences, Help.
- What happens: the macOS menu bar shows the app menu only (About, Services, Hide, Hide Others, Show All, Quit). The editor menus exist, with KiCad's names and layout, but sit in a pop-over behind a hamburger icon left of the tab strip. Hover opens submenus (120 ms), and `Alt` or `F10` opens the bar. A Mac user is not told this; the tooltip says "Menus (Alt)". On macOS a lone Option tap is not a menu key anywhere else. The palette (`Cmd+K`) finds every menu entry by name, so a user who types finds it, and a user who hunts does not.
- Cause:
  ```
  let app = rune::App::new(spec).modifier_keys().guard_close(...)   // main.rs:149
  ```
- Fix: size L. Publish the bar as a native `NSMenu` per view (rune has `native_menu::MenuItem`); keep the hamburger for Windows and Linux. Cheap first step (S): show the hamburger with its words ("Menu") on first run, and drop the Option-tap trigger on macOS.
- Check: on macOS the screen's top bar lists File, Edit, View, Place, Route, Inspect, Tools, Preferences, Help while a board is open, and `Cmd+P` appears next to File › Print.

### VET-06 One window: schematic on one display and board on the other, or the 3D viewer beside the board, is not possible
- Severity: S2
- Confidence: confirmed
- Where: `crates/app/src/shell/mod.rs:419` `View` (Board, Schematic, Gerber, Board3d, Footprint, Symbol: six views of one window), `shell/workspace/mod.rs:17` `Workspace` (tabs of projects, one visible), `shell/workspace/split.rs:30` `possible` and `shell/hud.rs:76` `split_button` (side by side inside the same window); `vendor/rune/src/window/spec.rs:330` `open_window` exists but `crates/app` never calls it
- Trigger: A two-monitor user drags the schematic to the second display, as in KiCad.
- What happens: they cannot. What works: Split view (schematic and board, or board and 3D model) in the same window, with cross-probing; tabs for several projects, one on screen. What does not: a second OS window for the schematic, the PCB editor, the footprint editor, the symbol editor, or the 3D viewer; two projects visible at once; the project manager as its own window (it is a screen, `s.manager.shown`, switched by `Alt+M`). `Cmd+N` in the editor opens a new project tab, not a new window. Cross-probing between two projects on two displays is therefore moot.
- Cause: `View` is one enum of one `State`; only the `Workspace` multiplies it, as parked tabs.
- Fix: size L. A "Move to new window" command on the tab and the view switch, using `open_window` with its own `State` view and the engine shared. Cheaper (M): let the 3D viewer and the schematic detach as a second window that mirrors selection through the existing `sync_selection`.
- Check: with the board open, "Open schematic in a new window" gives a second window on the second display; selecting a footprint there highlights it in the board window.

### VET-07 `E` and `Delete` do nothing on an item under the pointer when nothing is selected
- Severity: S1
- Confidence: likely (the whole path of `E` and `Delete` read; the pointer hover only highlights)
- Where: `crates/app/src/shell/mod.rs:2053` `State::run` arm `Action::Properties`; `shell/mod.rs:2357` arm `Action::Delete`; contrast `shell/tools/edit_keys.rs:30` `ids` (`select::select_point` when the selection is empty)
- Trigger: Open a board, move the pointer over a footprint, track or zone, press `E` (Properties) or `Delete` without clicking first. KiCad's `RequestSelection` selects the item under the cursor, then edits it; this is the habit that makes a veteran fast.
- What happens: `R`, `F`, `L`, `P` and the other edit keys call `edit_keys::ids`, which selects under the pointer. `Properties` and `Delete` read `shown_selection()` and, if it is empty, end with no message. The user sees a hover halo and a key that does nothing.
- Cause:
  ```
  Action::Properties => {
      let dialog = self.doc.selection.as_ref().and_then(|selection| selection.actions.iter()...is_properties_dialog());
      if let Some(action) = dialog { self.item_action(action); }
      else if !self.shown_selection().is_empty() { self.ui.panels = true; ...
  ```
- Fix: size S. Call `select::select_point(s, pointer, Modifiers::default())` first when `shown_selection()` is empty, for `Properties`, `Delete`, `Cut`, `Copy`, `Duplicate`, `Properties` in the symbol and sheet views. Keep KiCad's order: pick the item, run the action.
- Check: board test: pointer over C1, no selection, press `E`; the footprint properties dialog opens. Same for `Delete`: C1 is gone and Undo brings it back.

### VET-08 Double-click opens the side panel, not the item's properties dialog; `E` opens the dialog for some items and the panel for others
- Severity: S2
- Confidence: confirmed
- Where: `crates/app/src/shell/tools/select.rs:393` `double_click` (ends `None if !shown.is_empty() => s.ui.inspector_open = true`); `shell/model.rs:87` `ItemAction::is_properties_dialog` (zone, footprint, rule area, pad, table, image, track/via only); `shell/mod.rs:2053`
- Trigger: Double-click a symbol, a label, a text item, a line or a footprint.
- What happens: KiCad opens Symbol Properties, Label Properties, Text Properties, Line Properties, Footprint Properties. Kelvin opens (or focuses) the Properties panel on the right for double-click on anything, including a footprint, a track and a zone, although `E` on those three opens KiCad's dialog. In the schematic `E` on a symbol or label goes to the panel only. A veteran who edits a footprint by double-click gets a different surface from the one `E` gives for the same item. The panel edits are live, with no OK or Cancel.
- Cause: `double_click` never calls `item_action(action)` for `is_properties_dialog` items.
- Fix: size S for the board kinds (route double-click through the same `Properties` arm), M for the schematic kinds (the field dialog exists in `dialogs/sch/field_properties.rs`; a Symbol Properties dialog does not).
- Check: double-click a footprint on the pic_programmer board: Footprint Properties opens, same as `E`.

### VET-09 Three keys that macOS keeps for itself are bound, and in the KiCad preset one of them hides the window
- Severity: S2
- Confidence: likely
- Where: `shell/keymap.rs:748` (`showHierarchy` in "Kelvin keys" is `alt+h`; in the KiCad preset it is KiCad's `Cmd+H`, `table.rs` `eeschema.EditorTool.showHierarchy`); `keymap.rs:1383` `cycleArcEditMode` `ctrl+space` (KiCad: `MD_CTRL + ' '` = `Cmd+Space`); `vendor/rune/src/native_menu/default_macos.rs:77-85` (`hide:` has key equivalent `h`)
- Trigger: KiCad keys preset, schematic, press `Cmd+H` (Hierarchy Navigator); or press `Ctrl+Space` / `Cmd+Space` (Cycle Arc Editing Mode) while drawing an arc.
- What happens: `Cmd+H` is the menu key of "Hide Kelvin"; AppKit takes it before the app sees it, so the window disappears. `Cmd+Space` opens Spotlight; `Ctrl+Space` switches the input source on Macs with more than one keyboard layout. KiCad has the same clash on `Cmd+Space`, but the port can fix this one without leaving KiCad's behavior for anyone else. Kelvin's own preset already moved the Hierarchy key to `Alt+H`; the KiCad preset did not follow.
- Cause: keys are copied from `table.rs` with no macOS reserved list.
- Fix: size S. A short `MAC_RESERVED` list (`Cmd+H`, `Cmd+Space`, `Ctrl+Space`, `Cmd+Tab`, `Cmd+Q` unless Quit, `Cmd+Shift+3/4/5`, `Ctrl+Cmd+F`) checked in `with_hotkeys` and in the hotkey editor; both presets fall back to Kelvin's alternative key for those rows and show it in the Hotkey List. Also tell the user that the F-keys need Fn on Mac laptops.
- Check: `Keymap::new(Preset::KiCad)` on `KeyPlatform::Mac` has no chord in the reserved list.

### VET-10 "Kelvin keys" differ from KiCad's macOS keys on 21 default actions, and the differences are not disclosed
- Severity: S2
- Confidence: confirmed (generated by comparing `table.rs` `default_hotkey`/`default_hotkey_mac` with `ROWS` in `keymap.rs`)
- Where: `crates/app/src/shell/keymap.rs:716` `ROWS` (the rows in the table below marked DIFF); the same rows in `crates/engine/src/action/table.rs`
- Trigger: A veteran presses the key they know.
- What happens, the ones a hand hits first:
  - Zoom to Fit: KiCad `Cmd+0` (macOS), Kelvin `Shift+1`.
  - Refresh: KiCad `Cmd+R`, Kelvin `F5` (an Fn key on a MacBook).
  - Increase / Decrease Line Width: KiCad `Cmd++` / `Cmd+-`, Kelvin `]` / `[`.
  - Increase / Decrease Layer Opacity: KiCad `}` / `{`, Kelvin `Shift+]` / `Shift+[` (same physical keys on a US layout).
  - Gerber Viewer (project manager): KiCad `Cmd+G`, Kelvin `Cmd+3`; and `Cmd+G` is the Search panel in Kelvin's editors, as in KiCad's editors.
  - Cycle Arc Editing Mode: KiCad `Cmd+Space`, Kelvin `Ctrl+Space`.
  - Hierarchy Navigator: KiCad `Cmd+H`, Kelvin `Alt+H`.
  - Repeat Last Item, Create Corner: KiCad `F1` on macOS, Kelvin `Insert` (see VET-03).
  - Clear Net Highlighting and the three `<` via keys are the same physical keys written differently; they are only listed for completeness.
  - Simulator: New Analysis Tab, Save Workbook, Save Workbook As have no key in Kelvin; Open Workbook and Run Simulation have no row at all.
  - Kelvin adds 24 keys that KiCad does not have: `Cmd+K` palette, `Cmd+J` agent bar, `Alt+C` Checks, `Alt+F` selection filter, `Alt+B` BOM, `Alt+K` keymap, `Alt+P` layer colors, `Cmd+\`, `Ctrl+Tab`, `Shift+Tab` in the board, tab and split keys. None clashes with a KiCad key in the same view (the test `no_two_rows_of_one_view_share_a_key` covers both presets); `Shift+Tab` is Previous Net Item in the schematic and Viewport Switcher in the board.
- Cause: the `ROWS` keys were chosen for a keymap of Kelvin's own, not generated from `table.rs`.
- Fix: size M. Make "KiCad keys" the default for anyone who imported KiCad settings (VET-01), and print a one-time "N keys differ from KiCad" line that opens the Hotkey List filtered to the differences.
- Check: a test that lists the DIFF set; it must equal the intended Kelvin-only set and nothing else.

### VET-11 The KiCad preset drops KiCad's `Cmd+Shift+A` for Unselect All on the board, and 8 cvpcb and simulator keys have no row
- Severity: S3
- Confidence: confirmed
- Where: `shell/keymap.rs:765-766` (`UnselectAll`: `mod+shift+a` only in `Scope::Schematic`, empty in `Everywhere`); no `ROWS` entry for `cvpcb.*` (6 actions) and `eeschema.Simulation.openWorkbook`, `eeschema.Simulation.runSimulation`
- What happens: on the board `Cmd+Shift+A` draws an arc, as in KiCad (KiCad has the same clash); there is no key for Unselect All on the board, so `Esc` is the only way. `Run Simulation` (`R`) and `Open Workbook` (`Cmd+O`) have no key; the Assign Footprints keys (`Enter`, `Delete`, `Tab`) are not bound in `footprint_assignment/`.
- Fix: size S. Rows for the eight actions; for the board, document the clash in the Hotkey List.
- Check: the Hotkey List of the simulator shows `R` for Run Simulation.

### VET-12 Alt-tap opens the menu bar on macOS, a Windows-only habit
- Severity: S3
- Confidence: confirmed
- Where: `shell/palette/menu.rs:1078` `bar_key`, `ALT_TAP_MS = 800`
- Trigger: On macOS, press and release Option alone, for example while holding Option to type a symbol in the search box or before an Option-click that you abandon.
- What happens: the menu bar pop-over opens. A pointer press clears the arm (`tools/mod.rs:300`), so Option+click is safe; a held Option followed by a scroll or a window switch within 800 ms is not.
- Fix: size S. `cfg!(target_os = "macos")` removes the Alt trigger and keeps `F10`; the Menu button keeps its tooltip.
- Check: a key-event test for `AltLeft` down and up on `KeyPlatform::Mac` leaves `palette.menu` empty.

### VET-13 Panning coasts after release and zoom flies on a spring, with no switch to turn them off
- Severity: S3
- Confidence: confirmed
- Where: `crates/app/src/canvas/mod.rs:319` `Canvas::coast` (constants `COAST_SECONDS`, `COAST_START_POINTS_PER_SECOND`), `canvas/mod.rs:205` `fly_to` and `canvas/mod.rs:292` `step`
- Trigger: Middle-drag a board and let go while moving; press a zoom-fit key.
- What happens: the view keeps sliding after release, and zoom-fit animates, where KiCad stops dead and jumps. A veteran who places by eye sees the board drift under the pointer. No Preferences parameter is read by `coast`. Key-driven zoom jumps (`ui.by_key` selects `jump_to`), so only mouse and menu paths are affected.
- Fix: size S. Add "Smooth panning and zoom" to Mouse and Touchpad (default on), read in `released` and `fly_to`.
- Check: with the switch off, `Canvas::drag` release leaves `velocity == [0, 0]`.

---

## Section 1: hotkeys

### How the table was built
`table.rs` is generated from KiCad's action files (`actions.cpp`, `pcb_actions.cpp`, `sch_actions.cpp`, and the other frames), so its `default_hotkey` and `default_hotkey_mac` are KiCad's. I decoded them (wx codes: `MD_CTRL = 0x2000` = Command on macOS, `MD_ALT = 0x4000`, `MD_SHIFT = 0x1000`) and compared them with the 717 rows of `ROWS` (302 carry a key in "Kelvin keys"). "Kelvin" below is the default preset; the KiCad preset equals KiCad's column except VET-02 (`<` rows).

- Context (same key, two actions in one view): Kelvin copies KiCad's own overlaps and lets the test `no_two_rows_of_one_view_share_a_key` skip ten known groups (`DOUBLE_BOUND` in `keymap.rs`). The ones a veteran meets: `Cmd++` / `Cmd+-` is Increase / Decrease Line Width and Next / Previous Track Layer; `V` is Place Via while routing and Layer Toggle when idle; `Cmd+E` is Continue From End, Explode Pad, Recombine Pad, Edit Footprint in Editor and Edit Table; `F` is Attempt Finish Route and Flip; `Shift+R` is Rotate Clockwise and Cycle Router Mode; `Backspace` is Undo Last Segment, Unroute and Delete Last Point; `Cmd+L` is Place Global Label, Library Tree Search and Length Tuner Settings; `Cmd+N` is New, New Footprint and New Analysis Tab. These are KiCad behavior (`kicad-parity`), kept because the dispatcher picks the first enabled action (`shell/mod.rs:2935` `on_key`).
- A new conflict that Kelvin adds with its own keys: none found in the same view; `Shift+Tab` and `Ctrl+Tab` are used in the board by Kelvin only.
- Keys macOS takes before the app: `Cmd+H` (KiCad Hierarchy, VET-09), `Cmd+Space` (KiCad Cycle Arc Mode), `Ctrl+Space` (Kelvin's replacement), `Cmd+Q` (Quit, correct), `Cmd+M` (Minimize: Kelvin has no Window menu, so it reaches the app; KiCad's Move Individually keeps working), `Cmd+Tab`, `Cmd+Shift+3/4/5` (unbound). F1 to F12 need Fn on a MacBook; KiCad has the same rule; `F1` (Repeat Item on macOS) and `F8` (Update PCB from Schematic) are bound in both.
- Keys MacBooks do not have: `Insert` (VET-03), `Menu`, forward `Delete` (Kelvin maps Delete to `Backspace` on macOS in `with_hotkeys`, as KiCad), `Home`, `End`, `PageUp`, `PageDown` (Fn+arrows; KiCad uses the same).

### KiCad actions that have a default key, with Kelvin's key (263 actions, macOS)
Prefixes: P = pcbnew, S = eeschema, C = common, G = gerbview, M = kicad (project manager), 3D = 3DViewer, cv = cvpcb, PL = plEditor. "Kelvin" = the default preset. Counts: 234 same, 21 DIFF, 8 NO ROW.

| Action | Id | KiCad (macOS) | Kelvin | Verdict |
| --- | --- | --- | --- | --- |
| Show 3D Models marked DNP | `3D.Control.attribute_dnp` | D | D | same |
| Show 3D Models not in POS File | `3D.Control.attribute_not_in_posfile` | P | P | same |
| Show Unspecified 3D Models | `3D.Control.attributesOther` | V | V | same |
| Show SMD 3D Models | `3D.Control.attributesSMD` | S | S | same |
| Show Through Hole 3D Models | `3D.Control.attributesTHT` | T | T | same |
| Flip Board | `3D.Control.flipView` | F | F | same |
| Home View | `3D.Control.homeView` | home | home | same |
| Move Board Down | `3D.Control.moveDown` | down | down | same |
| Move Board Left | `3D.Control.moveLeft` | left | left | same |
| Move Board Right | `3D.Control.moveRight` | right | right | same |
| Move Board Up | `3D.Control.moveUp` | up | up | same |
| Set Pivot | `3D.Control.pivotCenter` | space | space | same |
| Rotate Z Clockwise | `3D.Control.rotateZclockwise` | Shift+R | Shift+R | same |
| Rotate Z Counterclockwise | `3D.Control.rotateZcounterclockwise` | R | R | same |
| View Back | `3D.Control.viewBack` | Shift+Y | Shift+Y | same |
| View Bottom | `3D.Control.viewBottom` | Shift+Z | Shift+Z | same |
| View Front | `3D.Control.viewFront` | Y | Y | same |
| View Left | `3D.Control.viewLeft` | Shift+X | Shift+X | same |
| View Right | `3D.Control.viewRight` | X | X | same |
| View Top | `3D.Control.viewTop` | Z | Z | same |
| Click | `C.Control.cursorClick` | enter | enter | same |
| Double-click | `C.Control.cursorDblClick` | end | end | same |
| Cursor Down | `C.Control.cursorDown` | down | down | same |
| Cursor Down Fast | `C.Control.cursorDownFast` | Cmd+down | Cmd+down | same |
| Cursor Left | `C.Control.cursorLeft` | left | left | same |
| Cursor Left Fast | `C.Control.cursorLeftFast` | Cmd+left | Cmd+left | same |
| Cursor Right | `C.Control.cursorRight` | right | right | same |
| Cursor Right Fast | `C.Control.cursorRightFast` | Cmd+right | Cmd+right | same |
| Cursor Up | `C.Control.cursorUp` | up | up | same |
| Cursor Up Fast | `C.Control.cursorUpFast` | Cmd+up | Cmd+up | same |
| Switch to Fast Grid 1 | `C.Control.gridFast1` | Alt+1 | Alt+1 | same |
| Switch to Fast Grid 2 | `C.Control.gridFast2` | Alt+2 | Alt+2 | same |
| Cycle Fast Grid | `C.Control.gridFastCycle` | Alt+4 | Alt+4 | same |
| Switch to Next Grid | `C.Control.gridNext` | N | N | same |
| Switch to Previous Grid | `C.Control.gridPrev` | Shift+N | Shift+N | same |
| Inactive Layer View Mode (3-state) | `C.Control.highContrastModeCycle` | H | H | same |
| Focus Library Tree Search Field | `C.Control.libraryTreeSearch` | Cmd+L | Cmd+L | same |
| Toggle Snapping Between Active and All Layers | `C.Control.magneticSnapToggle` | Shift+S | Shift+S | same |
| New... | `C.Control.new` | Cmd+N | Cmd+N | same |
| Open... | `C.Control.open` | Cmd+O | Cmd+O | same |
| Pan Down | `C.Control.panDown` | Shift+down | Shift+down | same |
| Pan Left | `C.Control.panLeft` | Shift+left | Shift+left | same |
| Pan Right | `C.Control.panRight` | Shift+right | Shift+right | same |
| Pan Up | `C.Control.panUp` | Shift+up | Shift+up | same |
| Print... | `C.Control.print` | Cmd+P | Cmd+P | same |
| Reset Local Coordinates | `C.Control.resetLocalCoords` | space | space | same |
| Save | `C.Control.save` | Cmd+S | Cmd+S | same |
| Save As... | `C.Control.saveAs` | Cmd+Shift+S | Cmd+Shift+S | same |
| 3D Viewer | `C.Control.show3DViewer` | Alt+3 | Alt+3 | same |
| Show Datasheet | `C.Control.showDatasheet` | D | D | same |
| Grid Overrides | `C.Control.toggleGridOverrides` | Cmd+Shift+G | Cmd+Shift+G | same |
| Switch units | `C.Control.toggleUnits` | Cmd+U | Cmd+U | same |
| Update PCB from Schematic... | `C.Control.updatePcbFromSchematic` | f8 | f8 | same |
| Center on Cursor | `C.Control.zoomCenter` | f4 | f4 | same |
| Zoom to All Objects | `C.Control.zoomFitObjects` | Cmd+home | Cmd+home | same |
| Zoom to Fit | `C.Control.zoomFitScreen` | Cmd+0 | Shift+1 | DIFF |
| Zoom In at Cursor | `C.Control.zoomIn` | Cmd++ | Cmd+= | DIFF |
| Zoom Out at Cursor | `C.Control.zoomOut` | Cmd+- | Cmd+- | same |
| Refresh | `C.Control.zoomRedraw` | Cmd+R | f5 | DIFF |
| Zoom to Selection Area | `C.Control.zoomTool` | Cmd+f5 | Cmd+f5 | same |
| Copy | `C.Interactive.copy` | Cmd+C | Cmd+C | same |
| Copy as Text | `C.Interactive.copyAsText` | Cmd+Shift+C | Cmd+Shift+C | same |
| Cut | `C.Interactive.cut` | Cmd+X | Cmd+X | same |
| Cycle Arc Editing Mode | `C.Interactive.cycleArcEditMode` | Cmd+space | Ctrl+space | DIFF |
| Delete | `C.Interactive.delete` | backspace | delete | DIFF |
| Duplicate | `C.Interactive.duplicate` | Cmd+D | Cmd+D | same |
| Find | `C.Interactive.find` | Cmd+F | Cmd+F | same |
| Find and Replace | `C.Interactive.findAndReplace` | Cmd+Alt+F | Cmd+Alt+F | same |
| Find Next | `C.Interactive.findNext` | f3 | f3 | same |
| Find Next Marker | `C.Interactive.findNextMarker` | Cmd+Shift+f3 | Cmd+Shift+f3 | same |
| Find Previous | `C.Interactive.findPrevious` | Shift+f3 | Shift+f3 | same |
| Finish | `C.Interactive.finish` | end | end | same |
| Measure Tool | `C.Interactive.measureTool` | Cmd+Shift+M | Cmd+Shift+M | same |
| Paste | `C.Interactive.paste` | Cmd+V | Cmd+V | same |
| Paste Special... | `C.Interactive.pasteSpecial` | Cmd+Shift+V | Cmd+Shift+V | same |
| Redo | `C.Interactive.redo` | Cmd+Shift+Z | Cmd+Shift+Z | same |
| Search | `C.Interactive.search` | Cmd+G | Cmd+G | same |
| Select All | `C.Interactive.selectAll` | Cmd+A | Cmd+A | same |
| Undo | `C.Interactive.undo` | Cmd+Z | Cmd+Z | same |
| Unselect All | `C.Interactive.unselectAll` | Cmd+Shift+A | Cmd+Shift+A | same |
| List Hotkeys... | `C.SuiteControl.listHotKeys` | Cmd+f1 | Cmd+f1 | same |
| Preferences... | `C.SuiteControl.openPreferences` | Cmd+, | Cmd+, | same |
| Assign Footprint | `cv.Association.Associate` | enter | - | NO ROW |
| Delete Footprint Assignment | `cv.Association.Delete` | delete | - | NO ROW |
| Save to Schematic and File | `cv.Control.SaveAssociationsToFile` | Cmd+S | - | NO ROW |
| Save to Schematic | `cv.Control.SaveAssociationsToSchematic` | Cmd+S | - | NO ROW |
| (no label) | `cv.Control.changeFocusLeft` | Shift+tab | - | NO ROW |
| (no label) | `cv.Control.changeFocusRight` | tab | - | NO ROW |
| Clear Net Highlighting | `S.EditorControl.clearHighlight` | ~ | Shift+` | DIFF |
| Edit Library Symbol... | `S.EditorControl.editLibSymbolWithSymbolEditor` | Cmd+Shift+E | Cmd+Shift+E | same |
| Edit with Symbol Editor | `S.EditorControl.editWithSymbolEditor` | Cmd+E | Cmd+E | same |
| Highlight Net | `S.EditorControl.highlightNet` | ` | ` | same |
| Import Graphics... | `S.EditorControl.importGraphics` | Cmd+Shift+F | Cmd+Shift+F | same |
| Line Mode for Wires and Buses | `S.EditorControl.lineModeNext` | Shift+space | Shift+space | same |
| Next Net Item | `S.EditorControl.nextNetItem` | tab | tab | same |
| Previous Net Item | `S.EditorControl.previousNetItem` | Shift+tab | Shift+tab | same |
| Hierarchy Navigator | `S.EditorTool.showHierarchy` | Cmd+H | Alt+H | DIFF |
| Draw Hierarchical Sheets | `S.InteractiveDrawing.drawSheet` | S | S | same |
| Place Wire to Bus Entries | `S.InteractiveDrawing.placeBusWireEntry` | Z | Z | same |
| Place Design Block | `S.InteractiveDrawing.placeDesignBlock` | Shift+B | Shift+B | same |
| Place Global Labels | `S.InteractiveDrawing.placeGlobalLabel` | Cmd+L | Cmd+L | same |
| Place Hierarchical Labels | `S.InteractiveDrawing.placeHierarchicalLabel` | H | H | same |
| Place Junctions | `S.InteractiveDrawing.placeJunction` | J | J | same |
| Place Net Labels | `S.InteractiveDrawing.placeLabel` | L | L | same |
| Place No Connect Flags | `S.InteractiveDrawing.placeNoConnect` | Q | Q | same |
| Place Power Symbols | `S.InteractiveDrawing.placePowerSymbol` | P | P | same |
| Draw Text | `S.InteractiveDrawing.placeSchematicText` | T | T | same |
| Place Symbols | `S.InteractiveDrawing.placeSymbol` | A | A | same |
| Draw Buses | `S.InteractiveDrawingLineWireBus.drawBuses` | B | B | same |
| Draw Lines | `S.InteractiveDrawingLineWireBus.drawLines` | I | I | same |
| Draw Wires | `S.InteractiveDrawingLineWireBus.drawWires` | W | W | same |
| Switch Segment Posture | `S.InteractiveDrawingLineWireBus.switchPosture` | / | / | same |
| Undo Last Segment | `S.InteractiveDrawingLineWireBus.undoLastSegment` | backspace | backspace | same |
| Unfold from Bus | `S.InteractiveDrawingLineWireBus.unfoldBus` | C | C | same |
| Autoplace Fields | `S.InteractiveEdit.autoplaceFields` | O | O | same |
| Edit Footprint... | `S.InteractiveEdit.editFootprint` | F | F | same |
| Edit Reference Designator... | `S.InteractiveEdit.editReference` | U | U | same |
| Edit Value... | `S.InteractiveEdit.editValue` | V | V | same |
| Mirror Horizontally | `S.InteractiveEdit.mirrorH` | X | X | same |
| Mirror Vertically | `S.InteractiveEdit.mirrorV` | Y | Y | same |
| Properties... | `S.InteractiveEdit.properties` | E | E | same |
| Repeat Last Item | `S.InteractiveEdit.repeatDrawItem` | f1 | insert | DIFF |
| Rotate Counterclockwise | `S.InteractiveEdit.rotateCCW` | R | R | same |
| Rotate Clockwise | `S.InteractiveEdit.rotateCW` | Shift+R | Shift+R | same |
| Swap | `S.InteractiveEdit.swap` | Alt+S | Alt+S | same |
| Drag | `S.InteractiveMove.drag` | G | G | same |
| Move | `S.InteractiveMove.move` | M | M | same |
| Select/Expand Connection | `S.InteractiveSelection.SelectConnection` | Cmd+4 | Cmd+4 | same |
| Select Node | `S.InteractiveSelection.SelectNode` | Alt+3 | Alt+3 | same |
| Navigate Back | `S.NavigateTool.back` | Alt+left | Alt+left | same |
| Navigate Forward | `S.NavigateTool.forward` | Alt+right | Alt+right | same |
| Leave Sheet | `S.NavigateTool.leaveSheet` | Alt+backspace | Alt+backspace | same |
| Next Sheet | `S.NavigateTool.next` | pagedown | pagedown | same |
| Previous Sheet | `S.NavigateTool.previous` | pageup | pageup | same |
| Navigate Up | `S.NavigateTool.up` | Alt+up | Alt+up | same |
| New Analysis Tab... | `S.Simulation.newAnalysisTab` | Cmd+N | (none) | DIFF |
| Open Workbook... | `S.Simulation.openWorkbook` | Cmd+O | - | NO ROW |
| Probe Schematic... | `S.Simulation.probe` | Shift+P | Shift+P | same |
| Run Simulation | `S.Simulation.runSimulation` | R | - | NO ROW |
| Save Workbook | `S.Simulation.saveWorkbook` | Cmd+S | (none) | DIFF |
| Save Workbook As... | `S.Simulation.saveWorkbookAs` | Cmd+Shift+S | (none) | DIFF |
| Add Tuned Value... | `S.Simulation.tune` | Shift+T | Shift+T | same |
| Draw Pins | `S.SymbolDrawing.placeSymbolPin` | P | P | same |
| New Symbol... | `S.SymbolLibraryControl.newSymbol` | Cmd+N | Cmd+N | same |
| Save Library As... | `S.SymbolLibraryControl.saveLibraryAs` | Cmd+Shift+S | Cmd+Shift+S | same |
| Show DCodes | `G.Control.dcodeDisplay` | D | D | same |
| Sketch Flashed Items | `G.Control.flashedDisplayOutlines` | F | F | same |
| Next Layer | `G.Control.layerNext` | pagedown | pagedown | same |
| Previous Layer | `G.Control.layerPrev` | pageup | pageup | same |
| Sketch Lines | `G.Control.linesDisplayOutlines` | L | L | same |
| Move Layer Down | `G.Control.moveLayerDown` | - | - | same |
| Move Layer Up | `G.Control.moveLayerUp` | + | + | same |
| Sketch Polygons | `G.Control.polygonsDisplayOutlines` | P | P | same |
| Image Converter | `M.Control.convertImage` | Cmd+B | Cmd+B | same |
| Drawing Sheet Editor | `M.Control.editDrawingSheet` | Cmd+Y | Cmd+Y | same |
| Footprint Editor | `M.Control.editFootprints` | Cmd+F | Cmd+F | same |
| PCB Editor | `M.Control.editPCB` | Cmd+P | Cmd+P | same |
| Schematic Editor | `M.Control.editSchematic` | Cmd+E | Cmd+E | same |
| Symbol Editor | `M.Control.editSymbols` | Cmd+L | Cmd+L | same |
| New Project... | `M.Control.newProject` | Cmd+N | Cmd+N | same |
| Open Project... | `M.Control.openProject` | Cmd+O | Cmd+O | same |
| Plugin and Content Manager | `M.Control.pluginContentManager` | Cmd+M | Cmd+M | same |
| Gerber Viewer | `M.Control.viewGerbers` | Cmd+G | Cmd+3 | DIFF |
| Create Array... | `P.Array.createArray` | Cmd+T | Cmd+T | same |
| Switch Track to Next Layer | `P.Control.changeTrackLayerNext` | Cmd++ | Cmd++ | same |
| Switch Track to Previous Layer | `P.Control.changeTrackLayerPrev` | Cmd+- | Cmd+- | same |
| Decrease Layer Opacity | `P.Control.layerAlphaDec` | { | Shift+[ | DIFF |
| Increase Layer Opacity | `P.Control.layerAlphaInc` | } | Shift+] | DIFF |
| Switch to Copper (B.Cu) Layer | `P.Control.layerBottom` | pagedown | pagedown | same |
| Switch to Next Layer | `P.Control.layerNext` | + | + | same |
| Cycle Layer Pair Presets | `P.Control.layerPairPresetCycle` | Shift+V | Shift+V | same |
| Switch to Previous Layer | `P.Control.layerPrev` | - | - | same |
| Toggle Layer | `P.Control.layerToggle` | V | V | same |
| Switch to Component (F.Cu) layer | `P.Control.layerTop` | pageup | pageup | same |
| Sketch Tracks | `P.Control.trackDisplayMode` | K | K | same |
| Open in Footprint Editor | `P.EditorControl.EditFpInFpEditor` | Cmd+E | Cmd+E | same |
| Edit Library Footprint... | `P.EditorControl.EditLibFpInFpEditor` | Cmd+Shift+E | Cmd+Shift+E | same |
| Clear Net Highlighting | `P.EditorControl.clearHighlight` | ~ | Shift+` | DIFF |
| Highlight Net | `P.EditorControl.highlightNet` | ` | ` | same |
| Line Modes | `P.EditorControl.lineModeNext` | Shift+space | Shift+space | same |
| Place Footprints | `P.EditorControl.placeFootprint` | A | A | same |
| Toggle Lock | `P.EditorControl.toggleLock` | L | L | same |
| Toggle Net Highlight | `P.EditorControl.toggleNetHighlight` | Alt+` | Alt+` | same |
| Switch Track Width to Previous | `P.EditorControl.trackWidthDec` | Shift+W | Shift+W | same |
| Switch Track Width to Next | `P.EditorControl.trackWidthInc` | W | W | same |
| Decrease Via Size | `P.EditorControl.viaSizeDec` | \ | \ | same |
| Increase Via Size | `P.EditorControl.viaSizeInc` | ' | ' | same |
| Draw Arcs | `P.InteractiveDrawing.arc` | Cmd+Shift+A | Cmd+Shift+A | same |
| Switch Arc Posture | `P.InteractiveDrawing.arcPosture` | / | / | same |
| Draw Bezier Curve | `P.InteractiveDrawing.bezier` | Cmd+Shift+B | Cmd+Shift+B | same |
| Draw Circles | `P.InteractiveDrawing.circle` | Cmd+Shift+C | Cmd+Shift+C | same |
| Decrease Line Width | `P.InteractiveDrawing.decWidth` | Cmd+- | [ | DIFF |
| Delete Last Point | `P.InteractiveDrawing.deleteLastPoint` | backspace | backspace | same |
| Draw Polygons | `P.InteractiveDrawing.graphicPolygon` | Cmd+Shift+P | Cmd+Shift+P | same |
| Increase Line Width | `P.InteractiveDrawing.incWidth` | Cmd++ | ] | DIFF |
| Draw Lines | `P.InteractiveDrawing.line` | Cmd+Shift+L | Cmd+Shift+L | same |
| Draw Orthogonal Dimensions | `P.InteractiveDrawing.orthogonalDimension` | Cmd+Shift+H | Cmd+Shift+H | same |
| Place Design Block | `P.InteractiveDrawing.placeDesignBlock` | Shift+B | Shift+B | same |
| Import Graphics... | `P.InteractiveDrawing.placeImportedGraphics` | Cmd+Shift+F | Cmd+Shift+F | same |
| Draw Rule Areas | `P.InteractiveDrawing.ruleArea` | Cmd+Shift+K | Cmd+Shift+K | same |
| Place the Footprint Anchor | `P.InteractiveDrawing.setAnchor` | Cmd+Shift+N | Cmd+Shift+N | same |
| Add a Similar Zone | `P.InteractiveDrawing.similarZone` | Cmd+Shift+. | Cmd+Shift+. | same |
| Draw Text | `P.InteractiveDrawing.text` | Cmd+Shift+T | Cmd+Shift+T | same |
| Place Vias | `P.InteractiveDrawing.via` | Cmd+Shift+X | Cmd+Shift+X | same |
| Draw Filled Zones | `P.InteractiveDrawing.zone` | Alt+Z | Alt+Z | same |
| Add a Zone Cutout | `P.InteractiveDrawing.zoneCutout` | Shift+C | Shift+C | same |
| Get and Move Footprint | `P.InteractiveEdit.FindMove` | T | T | same |
| Delete Full Track | `P.InteractiveEdit.deleteFull` | Shift+delete | Shift+delete | same |
| Duplicate and Increment | `P.InteractiveEdit.duplicateIncrementPads` | Cmd+Shift+D | Cmd+Shift+D | same |
| Change Side / Flip | `P.InteractiveEdit.flip` | F | F | same |
| Move Exactly... | `P.InteractiveEdit.moveExact` | Shift+M | Shift+M | same |
| Pack and Move Footprints | `P.InteractiveEdit.packAndMoveFootprints` | P | P | same |
| Properties... | `P.InteractiveEdit.properties` | E | E | same |
| Rotate Counterclockwise | `P.InteractiveEdit.rotateCcw` | R | R | same |
| Rotate Clockwise | `P.InteractiveEdit.rotateCw` | Shift+R | Shift+R | same |
| Skip | `P.InteractiveEdit.skip` | tab | tab | same |
| Swap | `P.InteractiveEdit.swap` | Alt+S | Alt+S | same |
| Move | `P.InteractiveMove.move` | M | M | same |
| Move Individually | `P.InteractiveMove.moveIndividually` | Cmd+M | Cmd+M | same |
| Attempt Finish | `P.InteractiveRouter.AttemptFinish` | F | F | same |
| Attempt Finish Selected (Autoroute) | `P.InteractiveRouter.Autoroute` | Shift+F | Shift+F | same |
| Route From Other End | `P.InteractiveRouter.ContinueFromEnd` | Cmd+E | Cmd+E | same |
| Custom Track/Via Size... | `P.InteractiveRouter.CustomTrackViaSize` | Q | Q | same |
| Route Differential Pair | `P.InteractiveRouter.DiffPair` | 6 | 6 | same |
| Drag 45 Degree Mode | `P.InteractiveRouter.Drag45Degree` | D | D | same |
| Drag Free Angle | `P.InteractiveRouter.DragFreeAngle` | G | G | same |
| Place Blind/Buried Via | `P.InteractiveRouter.PlaceBlindVia` | Alt+Shift+V | Alt+Shift+V | same |
| Place Microvia | `P.InteractiveRouter.PlaceMicroVia` | Cmd+V | Cmd+V | same |
| Place Through Via | `P.InteractiveRouter.PlaceVia` | V | V | same |
| Route Selected | `P.InteractiveRouter.RouteSelected` | Shift+X | Shift+X | same |
| Route Selected From Other End | `P.InteractiveRouter.RouteSelectedFromEnd` | Shift+E | Shift+E | same |
| Select Layer and Place Blind/Buried Via... | `P.InteractiveRouter.SelLayerAndPlaceBlindVia` | Alt+< | Alt+Shift+, | DIFF |
| Select Layer and Place Through Via... | `P.InteractiveRouter.SelLayerAndPlaceVia` | < | Shift+, | DIFF |
| Interactive Router Settings... | `P.InteractiveRouter.SettingsDialog` | Cmd+< | Cmd+Shift+, | DIFF |
| Route Single Track | `P.InteractiveRouter.SingleTrack` | X | X | same |
| Switch Track Posture | `P.InteractiveRouter.SwitchPosture` | / | / | same |
| Track Corner Mode 45 | `P.InteractiveRouter.SwitchRounding45` | Cmd+W | Cmd+W | same |
| Track Corner Mode 90 | `P.InteractiveRouter.SwitchRounding90` | Cmd+Alt+W | Cmd+Alt+W | same |
| Track Corner Mode Arc 45 | `P.InteractiveRouter.SwitchRoundingArc45` | Cmd+Shift+W | Cmd+Shift+W | same |
| Track Corner Mode Arc 90 | `P.InteractiveRouter.SwitchRoundingArc90` | Alt+W | Alt+W | same |
| Track Corner Mode Switch | `P.InteractiveRouter.SwitchRoundingToNext` | Cmd+/ | Cmd+/ | same |
| Undo Last Segment | `P.InteractiveRouter.UndoLastSegment` | backspace | backspace | same |
| Grab Nearest Unconnected Footprints | `P.InteractiveSelection.GrabUnconnected` | Shift+O | Shift+O | same |
| Select/Expand Connection | `P.InteractiveSelection.SelectConnection` | U | U | same |
| Select All Unconnected Footprints | `P.InteractiveSelection.SelectUnconnected` | O | O | same |
| Unroute Segment | `P.InteractiveSelection.unrouteSegment` | backspace | backspace | same |
| Length Tuning Settings | `P.LengthTuner.Settings` | Cmd+L | Cmd+L | same |
| Tune Length of a Differential Pair | `P.LengthTuner.TuneDiffPair` | 8 | 8 | same |
| Tune Skew of a Differential Pair | `P.LengthTuner.TuneDiffPairSkew` | 9 | 9 | same |
| Tune Length of a Single Track | `P.LengthTuner.TuneSingleTrack` | 7 | 7 | same |
| New Footprint | `P.ModuleEditor.newFootprint` | Cmd+N | Cmd+N | same |
| Edit Pad as Graphic Shapes | `P.PadTool.explodePad` | Cmd+E | Cmd+E | same |
| Finish Pad Edit | `P.PadTool.recombinePad` | Cmd+E | Cmd+E | same |
| Create Corner | `P.PointEditor.addCorner` | f1 | insert | DIFF |
| Position Relative To... | `P.PositionRelative.positionRelative` | Shift+P | Shift+P | same |
| Edit Table... | `P.TableEditor.editTable` | Cmd+E | Cmd+E | same |
| Fill All Zones | `P.ZoneFiller.zoneFillAll` | B | B | same |
| Unfill All Zones | `P.ZoneFiller.zoneUnfillAll` | Cmd+B | Cmd+B | same |
| Decrease Amplitude | `P.lengthTuner.AmplDecrease` | 4 | 4 | same |
| Increase Amplitude | `P.lengthTuner.AmplIncrease` | 3 | 3 | same |
| Decrease Spacing | `P.lengthTuner.SpacingDecrease` | 2 | 2 | same |
| Increase Spacing | `P.lengthTuner.SpacingIncrease` | 1 | 1 | same |
| Move | `PL.InteractiveMove.move` | M | M | same |

## Section 2: mouse and trackpad

Defaults come from KiCad's `common_settings` (`input.mouse_middle`, `input.mouse_right` = pan, `horizontal_pan` = true). The wheel code is a port of `wx_view_controls.cpp` (`canvas/wheel.rs`), the selection code of `pcb_selection_tool.cpp` and `sch_selection_tool.cpp` (`shell/tools/select.rs`). The preferences that change them are in Preferences > Mouse and Touchpad.

| Gesture | KiCad 10 | Kelvin (code) | Same? |
| --- | --- | --- | --- |
| Pan | Middle drag; right drag (setting); `Ctrl`-scroll pans sideways, `Shift`-scroll pans up and down | `canvas/mod.rs` `slot_scrolling`: middle and secondary drag read `input_mouse_middle` and `input_mouse_right`; `Scroll::gestures` the same modifiers | Same |
| Zoom | Scroll wheel at the pointer; pinch on a trackpad | Notched wheel: same. Precise scroll (trackpad, Magic Mouse): pans (VET-04). Pinch: `on_magnify` zooms about the pointer. `Cmd`+scroll zooms | Differs on trackpad and Magic Mouse |
| Select | Click; `Shift` adds, `Ctrl` toggles (`Cmd` on macOS), `Ctrl+Shift` removes, `Alt` skips the disambiguation | `select.rs:44` `Modifiers::of`: `additive = !ctrl && shift`, `exclusive_or = ctrl && !shift`, `subtractive = ctrl && shift`, `skip_heuristics = !windows && alt`; `ctrl` is `mods.cmd` | Same (`Alt` on macOS is the same as on Linux) |
| Box select | Left to right = items entirely inside; right to left = items touched | `select.rs:609` `touching: rect[2] < rect[0]`; lasso: `touching: !is_clockwise` | Same |
| Drag against move | `drag_left` setting: drag selected or drag any | `drag_setting_tests.rs`, `inline_drag.rs`; setting read | Same |
| Double-click | Opens the item's Properties dialog; on a group it enters the group; on a sheet it enters the sheet | `select.rs:393` `double_click`: group, field dialog, sheet; otherwise the Properties panel (VET-08) | Differs |
| Right click | Context menu, with the selection under the pointer | `tools::secondary_at`; `stage.rs` `menu_on_press`: with right-drag set to pan, the menu opens on release without a drag | Same |
| Middle button | Pan (setting) | Same setting | Same |
| Long click | Long press on a toolbar button shows its flyout | `board_strip.rs` has flyouts (`FLYOUT`, `BOARD_FLYOUT`); the long press is not read here | Suspected: needs a screen test |
| Motion pan modifier | `input.motion_pan_modifier` | `stage.rs` `on_pointer_move_local` reads `input_motion_pan_modifier` | Same |

Habit breaks of this section: VET-04 and VET-08. Kelvin also adds inertia after a pan (`canvas/mod.rs` `coast`, `COAST_SECONDS`) and spring-animated zoom flights (`flight`); KiCad has neither. The coast stops under `COAST_STOP_POINTS_PER_SECOND` and when the pointer re-grabs, but it is motion KiCad users did not ask for. No setting switches it off (confirmed: no `common` parameter is read in `coast`). Severity S3; fix size S (a "Smooth panning" switch in Mouse and Touchpad).

## Section 3: where things are (the 60 actions)

Kelvin's menus mirror KiCad's, so the path is the same except for the container: the hamburger (VET-05). "Steps" counts clicks or keys from an open editor; "Finds it?" is whether a KiCad user finds it without help. `Cmd+K` finds every menu entry by its KiCad name, so any entry marked "yes" also has a typed route of 2 steps.

| # | Task | KiCad path | Kelvin path | Steps (KiCad / Kelvin) | Finds it? |
| --- | --- | --- | --- | --- | --- |
| 1 | New project | Project manager: File > New Project (`Cmd+N`) | Project manager screen; `Cmd+N` = `kicad.Control.newProject` (Everywhere) | 2 / 2 | Yes |
| 2 | Open schematic | Project manager: double-click, or Schematic Editor button | Tab "Schematic" in the identity pill; `Cmd+2`/`Cmd+1` switch | 1 / 1 | Yes |
| 3 | Open board | PCB Editor button; `Cmd+P` in the manager | Tab "Board"; `Cmd+2` | 1 / 1 | Yes |
| 4 | Place symbol | `A`; Place > Add Symbol | `A`; Place > Place Symbols | 1 / 1 | Yes; "Add Symbol" is a palette keyword |
| 5 | Add wire | `W` | `W` | 1 / 1 | Yes |
| 6 | Add label | `L` | `L` | 1 / 1 | Yes |
| 7 | Annotate | Tools > Annotate Schematic | Same menu (`eeschema.EditorControl.annotate`) | 2 / 3 (hamburger first) | Yes |
| 8 | Assign footprints | Tools > Assign Footprints (CvPcb window) | Tools > Assign Footprints; a dialog inside the window (`footprint_assignment/`); no `cvpcb` keys (VET-11) | 2 / 3 | Yes |
| 9 | ERC | Inspect > Electrical Rules Checker | Inspect > ERC; also the Checks panel `Alt+C` | 2 / 3 | Yes (keyword "ERC") |
| 10 | Update PCB from schematic | Tools > Update PCB from Schematic (`F8`) | Same; `F8` in schematic and board | 1 / 1 | Yes |
| 11 | Place footprint | Place > Footprint (`A`) | `A`; "Get and Move Footprint" `T` | 1 / 1 | Yes |
| 12 | Route track | `X` | `X` | 1 / 1 | Yes |
| 13 | Route differential pair | `6` | `6` | 1 / 1 | Yes |
| 14 | Tune length | `7`, `8`, `9` | Same | 1 / 1 | Yes |
| 15 | Add via | `Cmd+Shift+X` when idle, `V` while routing | Same | 1 / 1 | Yes |
| 16 | Add zone | `Cmd+Shift+Z` (`Alt+Z` on macOS) | `Alt+Z` | 1 / 1 | Yes |
| 17 | Fill zones | `B` | `B` (`Cmd+B` unfill) | 1 / 1 | Yes |
| 18 | DRC | Inspect > Design Rules Checker | Inspect > DRC; Checks panel | 2 / 3 | Yes |
| 19 | Board setup | File > Board Setup | Same (`setup/mod.rs`, left tree "Design Rules" etc.) | 2 / 3 | Yes |
| 20 | Design rules | Board Setup > Design Rules > Constraints | `setup/constraints.rs`, `rules.rs`; custom rules editor `setup/rule_editor` | 3 / 4 | Yes |
| 21 | Net classes | Board Setup > Design Rules > Net Classes | `setup/mod.rs:173`, same path | 3 / 4 | Yes |
| 22 | Layer stackup | Board Setup > Board Stackup | `setup/stackup.rs` | 3 / 4 | Yes |
| 23 | Layer visibility | Appearance panel, layer tab; `Alt+L`? (no default in KiCad) | "Layers" panel `Alt+L`; `Alt+L` is a Kelvin key | 1 / 1 | Probably: the panel is called "Appearance" in the menu and "Layers" in the glossary |
| 24 | Appearance presets | Appearance panel, preset list; `Ctrl+Tab` cycles | Layer preset switcher `Ctrl+Tab` | 1 / 1 | Yes |
| 25 | Selection filter | Selection Filter panel (right dock) | `Alt+F` (Kelvin key); panel hidden until asked | 1 / 1 | Suspected no: a veteran looks for the dock |
| 26 | Properties panel | View > Panels > Properties | `Alt+I`; the panel docks on the right; focuses on `E` for items without a dialog | 1 / 1 | Yes |
| 27 | Net inspector | View > Panels > Net Inspector | Same menu; no key in either | 3 / 4 | Yes |
| 28 | Search panel | `Cmd+G` | `Cmd+G` | 1 / 1 | Yes |
| 29 | 3D viewer | `Alt+3` | `Alt+3`; a view of the same window | 1 / 1 | Yes |
| 30 | Plot Gerbers | File > Plot | File > Plot… and File > Fabrication Outputs > Gerbers; `form_export` in the palette | 3 / 4 | Yes |
| 31 | Drill files | File > Fabrication Outputs > Drill Files | Same; dialog titled "Generate Drill Files" (glossary keeps both) | 3 / 4 | Yes |
| 32 | Position files | File > Fabrication Outputs > Component Placement | Same (`generatePosFile`) | 3 / 4 | Yes |
| 33 | BOM | Tools > Generate BOM (schematic) | Same; plus the Kelvin `Alt+B` BOM tab (`workspace/bom.rs`) | 2 / 3 | Yes |
| 34 | Footprint editor | Tools > Footprint Editor | Same; a view | 2 / 3 | Yes |
| 35 | Symbol editor | Tools > Symbol Editor | Same; a view | 2 / 3 | Yes |
| 36 | Library tables | Preferences > Manage Symbol/Footprint Libraries | Same menu | 2 / 3 | Yes |
| 37 | Preferences | `Cmd+,` | `Cmd+,` | 1 / 1 | Yes |
| 38 | Hotkey list | `Cmd+F1` | `Cmd+F1` (Fn on Mac) | 1 / 1 | Yes |
| 39 | Measure | `Cmd+Shift+M` | `Cmd+Shift+M` | 1 / 1 | Yes |
| 40 | Grid settings | Preferences > Grids; `N`, `Shift+N` cycle | Same; `grid_view.rs` | 2 / 3 | Yes |
| 41 | Units switch | `Cmd+U` | `Cmd+U` (and units chooser) | 1 / 1 | Yes |
| 42 | Flip board | View > Flip Board View | Same | 2 / 3 | Yes |
| 43 | Highlight net | `` ` `` | `` ` `` | 1 / 1 | Yes |
| 44 | Cross-probe | Click in one editor | Click; split view shows both; `sync_selection.rs` | 1 / 1 | Yes, only in one window (VET-06) |
| 45 | Paste special | `Cmd+Shift+V` | Same | 1 / 1 | Yes |
| 46 | Undo history | None in KiCad | History panel | n/a | Kelvin extra |
| 47 | Text variables | Schematic Setup > Project > Text Variables | `setup/text_variables.rs` | 3 / 4 | Yes |
| 48 | Rotate / Flip / Mirror | `R`, `F`, `X`/`Y` in the schematic | Same | 1 / 1 | Yes |
| 49 | Edit properties | `E` | `E` (VET-07, VET-08) | 1 / 1 | Partly |
| 50 | Delete | `Delete` (`Backspace` on macOS) | Same, with VET-07 | 1 / 1 | Partly |
| 51 | Zoom fit | `Cmd+0` on macOS (`Home` elsewhere) | `Shift+1` | 1 / 1 | No (VET-10) |
| 52 | Find | `Cmd+F` | `Cmd+F` opens the find bar | 1 / 1 | Yes |
| 53 | Update schematic from PCB | Tools > Update Schematic from PCB | Same | 2 / 3 | Yes |
| 54 | Sheet navigation | Hierarchy Navigator (`Cmd+H`), `Alt+Left/Right/Up` | `Alt+H` | 1 / 1 | `Alt+H` is new |
| 55 | Edit symbol fields table | Tools > Edit Symbol Fields | Same; `fields_table/` | 2 / 3 | Yes |
| 56 | Add junction / no-connect | `J`, `Q` | Same | 1 / 1 | Yes |
| 57 | Draw lines / graphics | `Cmd+Shift+L` (board) / `I` (schematic) | Same | 1 / 1 | Yes |
| 58 | Teardrops | Edit > Teardrops | Same | 2 / 3 | Yes |
| 59 | Gerber viewer | Project manager `Cmd+G` | `Cmd+3` | 1 / 1 | No (VET-10) |
| 60 | Calculator | Tools > Calculator Tools | Same | 2 / 3 | Yes |

The "3 steps" counts include the hamburger. The only entries where a KiCad user cannot find the thing without help are the zoom-fit key, the Gerber Viewer key, the selection filter (hidden), the Hierarchy key, and the keymap switch.

Toolbars: KiCad's left (display options), top (file, zoom, view) and right (tools) toolbars become one floating strip at the top of the canvas (`view_strip.rs` `row_of`, pinned at the top center) with flyouts (`board_strip.rs` `FLYOUT`, `BOARD_FLYOUT`). The strip is read from KiCad's toolbar settings (`toolbar_config.rs`). `docs/parity/toolbar-gaps.md` lists only five missing actions: `zoneDisplayOutlines`, `zoneDisplayTesselation` (also hidden in `hotkey_store.rs`), `toggleBoundingBoxes`, `new`, `open`. Not found by the veteran: no vertical tool column on the right, so "where is route / place" is a search through `GROUPS` (`board_strip.rs:12`: route, draw, zone, text and measure only). `Place footprint`, `Add via`, `Add tuning` live in the flyout "Draw" or the menu. That is a hunt, but the hotkeys are KiCad's.

## Section 4: the window model

| A two-monitor KiCad user wants to | KiCad | Kelvin |
| --- | --- | --- |
| Schematic on screen A, board on screen B | Two windows | No. Split view puts both side by side inside the one window (`workspace/split.rs`, `hud.rs:76`) |
| Cross-probe from schematic to board | Yes, across windows | Yes, inside split view; `sync_selection.rs` |
| 3D viewer beside the board | Separate window | Split with "model" (`SplitViewModel`, board plus 3D) in one window, or the 3D tab (`View::Board3d`) |
| Footprint editor open while the board stays visible | Separate window | A view of the one window; `Footprint` replaces the canvas |
| Two projects at once | Two Project Manager windows | Tabs; one visible (`workspace/mod.rs`, parked `State` per tab) |
| Project manager next to an editor | Separate window | A screen (`s.manager.shown`); `Alt+M` swaps |
| Drag a file onto the app | Opens it | `stage.rs:638` `on_drop_files` opens it |
| Open a file from Finder, "Open With Kelvin" | KiCad installer registers types | Not checked (packaging, `rune::extra_args` reads launch arguments) |

See VET-06 for the finding. Kelvin has the tab strip as its answer; the cost is on the power users who have two displays.

## Section 5: vocabulary

`docs/polish/glossary.md` fixes one rule: KiCad's name stays and Kelvin adds a keyword or tooltip. The code agrees: menu labels come from `find_action(name).get_menu_label()` (`menubar.rs` `label_of`), the palette searches the whole menu tree with its path, and the actions of `ROWS` take `get_friendly_name()` for display. Differences, and whether the KiCad word still finds them in the palette:

| Kelvin term | KiCad term | Palette finds the KiCad word? |
| --- | --- | --- |
| Checks (panel, `Alt+C`) | Design Rules Checker, Electrical Rules Checker (separate dialogs) | Yes: `KEYWORDS` has `ERC` and `DRC`; menu entries "Design Rules Checker" and "Electrical Rules Checker" are in the Inspect menu |
| Layers panel (glossary and the panel title) | Appearance panel | Menu entry is KiCad's "Appearance" (`pcbnew.Control.showLayersManager`); the word "Layers" is not in that label, so the glossary and the menu disagree |
| Search or run a command | none | Kelvin only |
| Split view, Full width pane, New tab, Copy/Paste Circuit | none | Kelvin only; no KiCad word to find |
| Studio look, Classic look, Porcelain, Dark lab, Warm desk, Capture still, Turntable | 3D viewer settings | Kelvin only |
| Kelvin keys / KiCad keys | none | Menu: Hotkey List; palette: "Switch keymap" |
| Agent bar, Accept/Reject proposal | none | Kelvin only |
| Board, Schematic (tabs) | PCB Editor, Schematic Editor | Tooltips use the KiCad names; "PCB Editor" typed in the palette: the menu tree has no entry named that, only "Switch to PCB Editor" in the schematic Tools menu, which is found |
| Generate Drill Files / Drill Files (.drl) | Generate Drill Files | Both stay, per the glossary |
| Keywords | 4 only: `ERC`, `DRC`, `Add Symbol`, `Rotate` (`palette.rs:37` `KEYWORDS`) | Missing: "Gerber"/"Gerbers" for Plot, "Fill zones" vs "Fill All Zones", "BOM", "Netlist", "Footprint Editor" (found by name), "Library manager". The KiCad names themselves are searchable; only the words people say are not |

Conclusion: no habit break from vocabulary. A cheap win is a longer keyword list (S).

## Section 6: dialogs a KiCad user relies on

Dialogs live in `crates/app/src/dialogs/{pcb,sch}/`, `setup/`, `preferences/`, the footprint assignment window and others. Names follow KiCad.

| Dialog | Present? | Notes |
| --- | --- | --- |
| Board Setup | Yes | `setup/mod.rs`, tree with KiCad's page names |
| Schematic Setup | Yes | `setup/mod.rs:186` with `Project` pages |
| Track and Via Properties | Yes | `dialogs/pcb/track_via_properties.rs`; `E` opens it, double-click does not (VET-08) |
| Footprint Properties | Yes | `footprint_properties.rs`, `board_footprint_properties.rs`; same |
| Zone Properties | Yes | `zone_properties.rs` |
| Edit Text and Graphics Properties | Yes | `dialogs/pcb/edit_text_and_graphics.rs` (global edit); single item edits go to the Properties panel, not a dialog (VET-08) |
| Net Classes | Yes | `setup/net_classes.rs`; schematic and board both |
| DRC / ERC | Changed | A Checks panel (`checks.rs`, `Alt+C`) plus marker navigation (`F8`, `Shift+F8`); no modal DRC Control dialog; the results list is the panel |
| Plot | Yes | `plot.rs`, `plot_board.rs`, `form_export.rs` |
| Find / Find and Replace | Changed | An inline find bar (`find_bar.rs`) rather than the modal dialog; `Cmd+Alt+F` replace in the schematic |
| Annotate | Yes | `dialogs/sch/annotate.rs` |
| Symbol Fields Table | Yes | `fields_table/` |
| Assign Footprints | Changed | A dialog in the one window, not the CvPcb program; no CvPcb keys (VET-11) |
| Update PCB from Schematic | Yes | `dialogs/pcb/update_pcb.rs` |
| Preferences | Yes | `preferences/`; Hotkeys page is an editor, mouse pages exist |
| Symbol / Label / Text / Line Properties (schematic) | Missing as dialogs | The Properties panel only; fields via `field_properties.rs` (VET-08) |

## Section 7: speed of hand

| Key | KiCad | Kelvin (default preset) | Verdict |
| --- | --- | --- | --- |
| A tool key (`X`, `W`, `A`, `M`) | Starts the tool at the pointer | `tools::start_move` and `route::start` read `s.ui.pointer`; `tools::prime` honors "immediate actions" (`input_immediate_actions`) | Same, if the pointer is on the canvas |
| `Esc` | Cancels the tool; second press clears selection | `kelvin.Shell.clearSelection` runs `tools::cancel` | Same |
| `E` | Properties of the item under the pointer | Of the selection only | VET-07 |
| `M` | Move | Same; picks under pointer (`edit::start`) | Same |
| `G` | Drag (schematic and router) | Same | Same |
| `R`, `Shift+R` | Rotate | `R` ccw, `Shift+R` cw; `edit_keys::ids` picks under pointer | Same |
| `F` | Flip (board); Attempt Finish while routing | Same | Same |
| `X`, `V`, `U`, `I` | Route, Via, Select Connection (board `U`), Draw Lines (schematic `I`) | Same | Same |
| `` ` `` | Highlight net | Same | Same |
| `/` | Switch posture | Same | Same |
| `+`, `-` | Next / Previous layer | `P.Control.layerNext|plus` | Same |
| `PageUp`, `PageDown` | Top / bottom layer | Same (Fn on Mac) | Same |
| `D` | Drag 45 (board), Show datasheet | Same | Same |
| `Cmd+Shift+V` | Paste special | Same | Same |
| `F1`..`F12` | `F1` repeat item (Mac); `F3` find next; `F5` refresh (not Mac); `F8` update PCB | `F1` repeat is `Insert` (VET-03); `F5` refresh differs (VET-10) | Differs |
| Unit, grid, coordinates | Status bar bottom: coordinates, grid, zoom, units | `hud.rs:150` `status`: grid, zoom, layer, cursor `X ... Y ...  mil`, "dx dy" with local origin, polar; the unit shows in the cursor text (not confirmed on screen); `Cmd+U` toggles | Same place; the unit switch is a key and a Preferences setting, not a status-bar button as in KiCad |
| Preferences "Immediate actions" | On | `input_immediate_actions` read in `tools::prime` | Same |
| Hotkey list | `Cmd+F1`, with a printed list | `palette/hotkeys.rs`; editable, with preset chips | Same, better |

---

## The 25 breaks that make a KiCad veteran close the app in the first ten minutes, ranked

Ranking: how early the veteran hits it, how often, whether the cause is a habit with no reason, and whether there is a way around it.

1. Every launch starts in "Kelvin keys"; the veteran's own `user.hotkeys` are not read, and the choice of "KiCad keys" is lost on quit (VET-01).
2. Plain two-finger or Magic Mouse scroll pans; no setting makes it zoom (VET-04).
3. The menus are behind one hamburger icon; the macOS menu bar holds only the app menu (VET-05).
4. `E` and `Delete` do nothing on the item under the pointer unless it was clicked first (VET-07).
5. Zoom to Fit is `Shift+1`, not `Cmd+0` (VET-10); the first key the hand tries after opening a board.
6. Double-click on a footprint, track or symbol opens a side panel, not the Properties dialog (VET-08).
7. Repeat Last Item and Create Corner need `Insert`, which a MacBook does not have (VET-03).
8. One window: no schematic on display A and board on display B; 3D, footprint editor and symbol editor are not separate windows (VET-06).
9. In "KiCad keys" the via keys `<`, `Alt+<`, `Cmd+<` are dead (VET-02).
10. `Cmd+H` in the KiCad preset hides the whole app instead of the Hierarchy Navigator (VET-09).
11. Refresh is `F5` instead of `Cmd+R`; F-keys need Fn on a MacBook (VET-10).
12. Line width is `[` and `]` instead of `Cmd+-` and `Cmd++` (VET-10).
13. Gerber Viewer is `Cmd+3`, not `Cmd+G` (VET-10).
14. The selection filter is reached by `Alt+F` and may not be a docked panel; the veteran looks for it in the right dock (suspected, Section 3, row 25).
15. A "Checks" panel replaces the DRC and ERC dialogs; the veteran searches for the Run DRC button and finds a panel (Section 6).
16. Find is an inline bar, not the Find dialog; Find and Replace needs `Cmd+Alt+F` and is schematic only (Section 6).
17. Assign Footprints is a dialog in the window, not CvPcb; none of CvPcb's keys work (VET-11).
18. Hovering shows a halo but selects nothing; the first click then selects, then a second action is needed (VET-07 aftermath).
19. A pan keeps sliding after release and zoom-fit animates (VET-13).
20. Cycle Arc Editing Mode lands on `Ctrl+Space`, which macOS takes for input source switching (VET-09).
21. Unselect All has no key on the board (VET-11); only `Esc` clears.
22. The floating top strip replaces the left and right toolbars; "where is Route / Place Via" is a flyout hunt (Section 3).
23. Tapping Option alone opens the menu pop-over (VET-12).
24. Simulator keys (`R` run, `Cmd+O` open workbook) are not bound (VET-11).
25. Hotkey conflicts that KiCad also has (`Cmd+E` with five actions) have no warning in the Hotkey List; the veteran assumes a bug (Section 1).

## What Kelvin could offer to remove the switch cost

1. A "KiCad classic" profile chosen at first run when KiCad settings are imported: KiCad keys, KiCad scroll behavior (scroll zooms, two-finger scroll off), no coasting, KiCad dialogs for double-click and `E`, and a default window of the project manager plus editor. One switch, remembered (VET-01, 04, 08, 13).
2. A "KiCad keys" preset with a Mac fix list: every default that macOS or the keyboard blocks (VET-03, VET-09) maps to one stated alternative, shown in the Hotkey List with a "replaces KiCad's `Cmd+H`" note.
3. A "Where is X" answer in the palette: type KiCad's own words ("Fill All Zones", "Plot", "Assign Footprints", "Gerber", "Design Rules Checker") and the result shows the KiCad menu path and, in KiCad preset, the KiCad key. Extend `KEYWORDS` (4 entries today) from KiCad's menu text and the docs index; show `Menu › Entry` and the key on every hit (the path already exists as `menubar::STEP`).
4. A native macOS menu bar built from the same `Menu` tables (VET-05).
5. "Move to new window" for schematic, board, 3D viewer and the footprint and symbol editors (VET-06), keeping one engine.
6. A layout preset "KiCad classic": left toolbar of display options, right toolbar of tools, top toolbar, the Appearance and Properties panels docked right, Selection Filter docked under them. The pieces exist as separate panels (`layers_panel`, `inspector`, and the selection filter); only the dock arrangement and the toolbar placement differ.
7. A "KiCad dialogs" setting: double-click and `E` open Footprint, Symbol, Label, Text and Line Properties as modal dialogs with OK and Cancel; the Properties panel stays as the Kelvin way.
8. A one-time "N keys differ from KiCad" notice that lists the DIFF rows, with "Use KiCad's" per row.
9. The first-run wizard asks "Do you use KiCad today?" once and sets 1, 4 and 8 together, instead of a paragraph that says keys can be switched.

## Counts by severity

| Severity | Count | Ids |
| --- | --- | --- |
| S0 | 0 | |
| S1 | 5 | VET-01, VET-02, VET-03, VET-04, VET-07 |
| S2 | 5 | VET-05, VET-06, VET-08, VET-09, VET-10 |
| S3 | 3 | VET-11, VET-12, VET-13 |

## The ten findings to fix first

1. VET-01 Persist the keymap preset and read `user.hotkeys` at start; set the preset when KiCad settings are imported.
2. VET-04 A scroll mode switch so a Magic Mouse or trackpad can zoom with plain scroll.
3. VET-07 Select under the pointer for `E`, `Delete`, `Cut`, `Copy`, `Duplicate`.
4. VET-03 Mac keys for Repeat Item and Create Corner (F1); no `Insert`, no `Menu` defaults on macOS.
5. VET-02 Map `<`, `>`, `?`, `"`, `:`, `|` and `_` in `kicad_chord` and its inverse.
6. VET-10 Decide the Kelvin-only set; restore `Cmd+0`, `Cmd+R`, `Cmd+G` and `Cmd+-`/`Cmd++` where nothing else needs them.
7. VET-08 Double-click opens the same dialog as `E` for footprint, track, via, zone, pad.
8. VET-05 A first-run hint plus drop the Option-tap trigger on macOS; then the native menu bar.
9. VET-09 A macOS reserved-key list in the keymap and the hotkey editor.
10. VET-06 A second window for the schematic and the 3D viewer.

## Not covered

- Every `shell/tools/*` handler beyond `select.rs`, `edit_keys.rs`, `route.rs` (start only), `mod.rs` (`start_move`, `prime`, `on_tool_key`); `draw.rs`, `sheet_draw.rs`, `symbol_draw.rs`, `footprint_place.rs`, `pad_tool.rs`, `meander.rs`, `measure.rs`.
- `shell/keymap/editor.rs` (the reverse map from keys to `user.hotkeys`, and how it saves).
- `shell/palette/hotkeys.rs` beyond `header` and the preset note; `shell/palette.rs` fuzzy ranking, so how high the KiCad word ranks is not measured.
- `shell/palette/menu.rs` canvas context menus beyond `toggle_bar` and `bar_key`; their entries and order versus KiCad's.
- `shell/toolbar_config.rs`, `shell/board_strip.rs` (lines 90 to 275), `shell/sheet_strip.rs`, `preferences/toolbars.rs`: the default strip content per editor and what the veteran sees first.
- `shell/workspace/*` beyond the struct and `split.rs:30-55`; how a tab handles unsaved work.
- `shell/layers_panel`, `shell/inspector`, `selection filter` panel placement.
- The project manager (`project_manager/*`) and the start wizard beyond `view_kicad.rs:127-139`.
- `viewer3d/*` navigation (orbit, pan, zoom with the mouse); the 3D viewer's own gestures, and the `V3d*` keys.
- `gerbview/*`, `drawing_sheet_editor/*`, `symbol_editor/*`, `footprint_editor/*`.
- Dialog behavior (OK, Cancel, Enter, Esc, tab order) in `dialogs/*`, `setup/*`, `preferences/*`.
- `vendor/rune` key event construction for dead keys on non-US layouts (`input/chord.rs:202` read; `window/keys.rs` not read).
- Long-press flyouts of the toolbar strip, hover timing of menus (120 ms open, 300 ms close), the touch handler `Touch::*`.
- Whether Finder file association and "Open With" are set in the app bundle (packaging not in the worktree).
- Everything in the KiCad source that is not an action table, the wheel controller, or the selection tools: `hotkeys_basic.cpp` (macOS key naming) and `wx_view_controls.cpp` were read through their Kelvin ports and not diffed line by line.
