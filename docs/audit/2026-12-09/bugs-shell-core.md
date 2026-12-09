# Shell core audit (window and document lifecycle): bugs-shell-core

Scout area: app shell core. Prefix `SHELL`. Code read in the frozen worktree `/Users/hridyaagrawal/Honey/kelvin-wt/audit` (commit `98a8c364c`). Rune framework code (`vendor/rune`) was read only where the shell's behaviour depends on it.

STATUS: complete for the traced areas; see "Not covered" at the end for what was not read. Nothing was run (no build, no app); the macOS title-bar findings come from the code and Rune's published geometry, not from a screenshot.

## Window model as built

What the code does today, so the owner can see the gap to a normal multi-window Mac app.

**One OS window per process, one `State` per window.** `crates/app/src/main.rs` `main()` builds one `rune::AppSpec` and one `rune::App`, then `.run()`. It never calls `App::window(WindowSpec)` (the Rune API for more windows exists, `vendor/rune/src/app.rs:366`). Nothing in `crates/app/src` creates a second native window. There is no `Cmd+N`/"New Window", no Window menu, no window list.

**"Open another project" is a tab inside the one window.** `shell/workspace/mod.rs` `Workspace { tabs: Vec<Tab>, active }`. Every tab is a whole parked `State` (`Tab.parked: Option<Box<State>>`), including its own `Engine`, canvases, autosave, agents. Activating a tab swaps the two `State` values with `std::mem::swap` (`activate`, `park_and_add`, `remove_active`) after `hand_tab_to` has moved the "window-level" fields across. Every field of `State` is classified `Window`, `Tab`, `Carried` or `Handed` in the `classified!` block (`shell/mod.rs` around line 520-690). Only the active tab is polled for most jobs (`poll_shell`); parked tabs get only `autosave_tick`, `agent_events`, `agentbar::poll` (`workspace/mod.rs` `poll`). A tab refuses to switch while a plugin, engine command, save or dialog is running (`why_busy`), but not while zone fill, ERC/DRC, autoplace, library load or an open are running.

**Every editor is a mode of that window, not a window.** Schematic, board, symbol editor, footprint editor, 3D viewer and Gerber viewer are `View` variants of one `State` (`s.ui.view`), switched in place. The simulator, footprint assignment, footprint/symbol viewers, image converter, preferences, setup, etc. are modal overlays drawn into the same window (`shell/mod.rs` `view()` children list; `modal_open()` lists them). The drawing sheet editor replaces the whole view (`if s.ds.is_some() { return drawing_sheet_editor::view }`). So a user cannot have the schematic and the symbol editor of one project side by side in two windows, nor two projects side by side. The only side-by-side is the in-window schematic/board split (`workspace/split.rs`).

**Other "windows" are other processes.** The drawing sheet editor ("Edit drawing sheet" in the project manager) and the standalone calculator and Gerber set start a new process of the same binary through `std::env::current_exe()` with flags (`project_manager/files.rs` `drawing_sheet_editor_command`, `start_drawing_sheet_editor`; `shell/mod.rs` `init()` reads `--new-drawing-sheet`, `--calculator`, gerber paths). Those processes share the user settings folder and `kelvin.json` with the first one and have no single-instance link to it (no `rune::single_instance`, no `on_open_url`, no `on_reopen` in `main.rs`).

**Close, quit.** `main.rs`: `.guard_close(leaving::holds, leaving::asked).on_close(leaving::left).on_quit(leaving::left)`. The red traffic light, `Cmd+Q` and the Dock "Quit" all go through the same guard; closing the only window quits the app (Rune: last window closing quits). `Cmd+W` is not bound to anything global (see SHELL-05). `leaving::ask` walks every tab, activating each one with unsaved work and asking "Save changes to X before closing?" (`workspace::ask_before_quit` / `ask_next`).

**macOS chrome.** `main.rs` never sets `Chrome`, `titlebar` or `window_options`, so Rune's `Chrome::DEFAULT` applies: full-size content under a transparent title bar, traffic lights left at AppKit's default place (x=7, y=6, 14 pt, 23 pt pitch; `vendor/rune/src/tooling.rs` `Chrome::traffic_light_rects`). The top bar ("identity" pill, `hud::identity`) is `pill()` = 36 pt tall (`space::CONTROL`), pinned at `top = space::EDGE = 12` and `left = max(12, cx.titlebar_inset() + 8)` (`shell/mod.rs` `view()`: `let lead = e.max(cx.titlebar_inset() + 8.0)`). `titlebar_inset` is the right edge of the zoom button (about 67 pt). The pill is therefore pushed right of the lights but not aligned with them: lights centre at y=13, pill centre at y=30. Only `shell/mod.rs` and `vcs/compare/view.rs` read `titlebar_inset`. The macOS menu bar is Rune's default: an app menu only (About, Services, Hide, Hide Others, Show All, Quit). `App::standard_menus()` is never called, so there is no File, Edit, View, Window or Help menu; every command lives in the in-window "Menus" button (`palette::menubar`) and the command palette.

**Min size and scale.** `AppSpec::min_size = (960, 640)`, default `(1440, 900)`. No window-state restore code exists in `crates/app` (no saved frame, no `NSWindow` autosave name); Rune's own behaviour is not overridden.

**Files in from the OS.** CLI arguments only (`init()` reads `rune::extra_args()`, uses the first path). The bundle declares `CFBundleDocumentTypes` for `.pro`/`.kicad_pro` (`xtask/src/package.rs`), but the app has no handler for the macOS open-document event (see SHELL-04). Drag and drop is handled only on the editor stage element (`shell/stage.rs` `on_drop_files`) and the Gerber/image-converter panes.

**Engine hand-over.** Board edits can run on a worker thread with the `Engine` moved out of `State` (`shell/engine_away.rs` `send_away`, `Away`, `take_engine_back`). While `s.away` is set, Rune's `AppSpec::hold` (`engine_away::holds`) stops all handlers and view rebuilds; `poll_shell` returns early (`if s.engine_running() { ... return s.show_first_sheet(); }`).

---

## Findings

### SHELL-01 Kelvin has exactly one window; a second project, editor or viewer can never be opened side by side
- Severity: S1
- Confidence: confirmed
- Where: `crates/app/src/main.rs:119` `main` (one `AppSpec`/`App`, no `App::window`); `shell/workspace/mod.rs` `new_tab`, `park_and_add`, `open_project`; `project_manager/files.rs` `start_drawing_sheet_editor`
- Trigger: macOS, `Cmd+N` or File > New in a second project, "Open" while a project is open, "Edit Drawing Sheet", open the Gerber viewer, simulator, 3D viewer, symbol or footprint editor while editing the board.
- What happens: `Cmd+N` is bound to `New project` in the project-manager scope and `New` (file) in the editors (`keymap.rs` rows `Action::NewProject "mod+n"`, `Action::New "mod+n"`); the tab command is `mod+alt+t` (`Action::NewTab`). A second project becomes a parked tab of the same window; every editor is a mode of the one window (`s.ui.view`); the drawing sheet editor and calculator are separate processes that share the settings folder with no link to the first process. There is no Window menu, no way to open the schematic and the symbol editor in separate windows, no `Cmd+``. A normal Mac app (and KiCad, whose editors are separate windows) expects one window per document and one per editor.
- Cause: the shell keeps one `State` per Rune window and implements documents as swapped sub-states:
  ```
  pub fn activate(s: &mut State, index: usize) -> bool {
      ...
      hand_tab_to(s, &mut incoming);
      std::mem::swap(s, &mut *incoming);
  ```
- Fix: size L. Either (a) model each project tab as its own Rune window with its own `AppHandle<State>` using `App::window(WindowSpec)` and move `workspace::Workspace` tab logic to a window registry (per-window `State`, shared `Window`-class fields behind a shared handle), or (b) at minimum add `Cmd+N` = new window that spawns a fresh process of the same app via the process mechanism with `rune::single_instance`, so each project gets its own window and macOS app switcher entry. Decide the model first (this is a product call); every other window-related finding below assumes the one-window model stays until then.
- Check: open two projects; both must be visible at once in two native windows, each closable and with its own title/unsaved dot; `Cmd+`` cycles between them.

### SHELL-02 Top bar sits at a different height than the macOS traffic lights
- Severity: S1
- Confidence: confirmed (code and Rune geometry), not seen on screen
- Where: `shell/mod.rs` `view` (`let lead = e.max(cx.titlebar_inset() + 8.0)` and `.pin(Some(lead), Some(e), None, None)`), `shell/hud.rs` `identity`, `shell/chrome.rs` `pill`, `main.rs` `main` (no `.chrome(...)`/`.titlebar(...)`)
- Trigger: launch on macOS (any version), look at the top-left.
- What happens: the three lights are drawn by AppKit centred about y=13 (default origin (7, 6), 14 pt), the "navbar" pill is 36 pt tall at top 12, so its centre is y=30: a 17 pt vertical offset, and the pill's top edge sits level with the lights' lower edge. Horizontally the code clears the lights (`titlebar_inset + 8`) but the two never read as one bar. The search trigger on the right is pinned at the same `top=12`. A window narrower than the content wants (min 960 wide) has nothing that keeps the tab strip from running under the search trigger.
- Cause:
  ```
  let lead = e.max(cx.titlebar_inset() + 8.0);
  ...
  .child(chrome_stop(hud::identity(s), 1).pin(Some(lead), Some(e), None, None))
  ```
  and `main.rs` builds `AppSpec::new("Kelvin", ...)` with no `Chrome { traffic_lights: Some((x, y)), .. }`, so `Chrome::DEFAULT.traffic_lights == None`.
- Fix: size S. In `main.rs` add `.chrome(rune::Chrome { traffic_lights: Some((x, (EDGE + CONTROL/2) - 7.0)), ..Chrome::DEFAULT })` so the lights centre on the pill (y centre 30, so top-left y = 23), or lower the pill to the lights' centre line; keep `lead` as is. Re-derive `lead` after the change because `titlebar_inset` follows the lights' new x.
- Check: `--snap` PNG on macOS at 1440x900 and 960x640 with the lights visible; lights and pill share a centre line; add a headless check with `Chrome::traffic_light_rects` against the pill rect.

### SHELL-03 Drawing sheet editor's top bar is drawn under the traffic lights
- Severity: S1
- Confidence: confirmed
- Where: `drawing_sheet_editor/mod.rs:587` `view` (`panel::identity(s).pin(Some(e), Some(e), None, None)`)
- Trigger: macOS, open the drawing sheet editor (project manager > Edit Drawing Sheet, or `kelvin-app --new-drawing-sheet`).
- What happens: the identity pill is pinned at x=12, y=12 with `e = space::EDGE`; it never reads `cx.titlebar_inset()` (the main shell and the compare view do). The lights occupy x 7..67, y 6..20, so the pill's left 55 pt, its icon and the file name's start overlap the lights, and the lights draw over it.
- Cause: the early-return branch `if s.ds.is_some() { return drawing_sheet_editor::view(s, cx); }` in `shell/mod.rs view` bypasses `lead`; the editor's own view has no `lead`.
- Fix: size S. Add `let lead = e.max(cx.titlebar_inset() + 8.0);` in `drawing_sheet_editor::view` and use it for the identity pill and for the tools row (`ds-tools-row` is centred, check narrow widths).
- Check: `--snap` of the drawing sheet editor on macOS; no overlap; add a test that the pill's left edge >= `Chrome::DEFAULT.titlebar_inset()`.

### SHELL-04 Finder double-click, Dock drop and `open -a Kelvin file.kicad_pro` never open the file
- Severity: S1
- Confidence: likely (framework path read; not run)
- Where: `main.rs` `main` (no `on_open_url`, no `on_reopen`, no file-open hook); `xtask/src/package.rs:80` (Info.plist declares `CFBundleDocumentTypes` for `pro`/`kicad_pro`, `LSHandlerRank Owner`); `vendor/rune/src/open_url/incoming.rs` header ("winit 0.30 doesn't forward them"); `shell/mod.rs` `init` (only `rune::extra_args()`).
- Trigger: set Kelvin as the handler of `.kicad_pro` and double-click a project in Finder, or drop a project folder/file on the Dock icon, or `open -a Kelvin.app some.kicad_pro`.
- What happens: macOS delivers the file through the `application:openFiles:` / `odoc` Apple event, not through `argv`. winit 0.30's delegate has no `openFiles`; Rune installs only a get-URL handler (`kInternetEventClass/kAEGetURL`) and only for apps that set `App::on_open_url`. Kelvin sets none. So Kelvin opens on the welcome screen (or does nothing if already running) and the file is ignored; macOS can also report "cannot open the document". The bundle advertises ownership of `.kicad_pro`, so this is the main way a Mac user opens a project.
- Cause: `main.rs` builds `rune::App::new(spec).modifier_keys().guard_close(...).on_close(...).on_quit(...)` and nothing else; the only input path is `rune::extra_args()` in `init`.
- Fix: size M. Add an open-file Apple event handler to Rune's vendored copy (`vendor/rune`, `open_url/incoming.rs` style, `kAEOpenDocuments`/`NSApplicationDelegate application:openFiles:`), expose `App::on_open_file(fn(&mut S, &Path, &mut Tx))`, and in Kelvin route it to `crate::project_manager::open` (which already handles "already open in a tab", "locked", "dirty current project"). Also handle the launch-time event (before the first frame) by queuing it like `s.pending`.
- Check: build the bundle, `open -a Kelvin.app project.kicad_pro` while the app is not running and while it runs with another project: the project opens (new tab if one is open).

### SHELL-05 `Cmd+W`, `Cmd+M`, `Cmd+`` and the standard Mac menus do not exist; `Cmd+W` is "route corner 45°" on the board
- Severity: S2
- Confidence: confirmed
- Where: `shell/keymap.rs:883` (`Row(Action::RouteCorner45, ..., Scope::Board, "mod+w")`), `:1088` and `:1095` (`mod+m` for Plugin Content Manager in the manager and Move Individually on the board), `:1073` (`QuitEditor` has no key), `main.rs` (no `standard_menus`)
- Trigger: macOS, press `Cmd+W` in the board editor, schematic, symbol editor, project manager; `Cmd+M`.
- What happens: on the board `Cmd+W` switches the router corner mode; elsewhere it does nothing. Nothing closes a tab or window with `Cmd+W`; the tab "x" button is the only way (`workspace/tab_strip.rs` `close_tab`). The macOS menu bar has only the application menu (Rune default). `Cmd+M` (minimize) is shadowed by "Move Individually" on the board (and Cmd+H hide works only because the system menu owns it). The system's `Cmd+`` / Window menu entries are absent.
- Cause: KiCad's key table (where `Ctrl+W` is router corner and `Ctrl+M` is move) is mapped 1:1 with `mod` = Cmd on macOS (`kicad_chord`: `MD_CTRL` -> `mod+`), and no Kelvin-level shortcut owns Close/Minimize.
- Fix: size M. Call `App::standard_menus()` (Window menu with Minimize, Zoom, Close) and bind `Close` to `Cmd+W` = `workspace::close_active` (closing the last tab = close window, via the existing guard); on macOS move Route Corner 45 and Move Individually to non-colliding chords or keep KiCad's keys only on the Windows/Linux platform tables (`Keybind::on(KeyPlatform::Mac, ..)`), and record the deviation in `docs/deviations.md`.
- Check: on macOS `Cmd+W` closes the active tab (asks to save if dirty); `Cmd+M` minimizes; the Window menu lists the window.

### SHELL-06 The red close button and `Cmd+Q` refuse while any modal is open, including the first-run wizard
- Severity: S2
- Confidence: confirmed
- Where: `shell/leaving.rs` `a_dialog_is_open`, `ask`, `holds`; `shell/mod.rs:3681` `modal_open`
- Trigger: macOS, open Preferences (or Setup, Board Setup, the start wizard, a Check/Render job window, the project manager's "locked" prompt) and press `Cmd+Q` or click the red button.
- What happens: `ask()` rings the bell and shows a toast "Close the open dialog first, then quit / Kelvin is still open." The quit is refused, and (with Preferences or the wizard filling the window) the toast may sit under the modal. A Mac user expects `Cmd+Q` to quit from anywhere; unsaved work is guarded separately by the unsaved-changes prompt.
- Cause:
  ```
  if a_dialog_is_open(s) {
      bell::ring();
      s.toast("Close the open dialog first, then quit", "Kelvin is still open.", false);
      return;
  }
  ```
- Fix: size S. Close (or cancel) the open settings dialogs before asking about unsaved work; keep refusing only for `confirm` dialogs that have unsaved-changes semantics. Dialogs holding edits (`fields_table`, `rule_editor`) must apply or discard through their own cancel path first.
- Check: open Preferences, `Cmd+Q`: the app quits (or asks to save), no toast.

### SHELL-07 Dropping a project or schematic file on the window, or on the welcome and manager screens, does nothing; dropping a `.kicad_pcb` on an open board silently appends it
- Severity: S2
- Confidence: confirmed
- Where: `shell/stage.rs:638` (`on_drop_files(|s, files, _| s.dropped_files(files))` is on the stage only), `shell/mod.rs` `view` (`children((!s.manager.shown).then(|| stage::view(s, stage_area)))`), `shell/import_sheet.rs` `dropped_file` (`_ => {}`, `(View::Board, "kicad_pcb") => self.append_board_file(file)`)
- Trigger: drag `foo.kicad_pro` / `foo.kicad_sch` onto the window (a) from the welcome screen, (b) onto the board canvas; drag a different `.kicad_pcb` onto the board canvas.
- What happens: (a) the stage is not built while `manager.shown` is true, so no drop target exists; nothing happens, no toast. (b) `.kicad_pro` and `.kicad_sch` on the board stage fall into `_ => {}`: ignored silently. `.kicad_pcb` on the board runs `board.append_board`, merges the other board's items into the current board and starts a move (KiCad's "append board" semantics, but a drop of a board file is by far most likely meant to open it).
- Cause: drop handling is element-level and only for editing imports; there is no window-level "open this file" drop.
- Fix: size M. Add a window-level drop (outermost `shell` element) that opens `.kicad_pro`/`.kicad_pcb`/`.kicad_sch` folders through `project_manager::open` (same path as the open dialog), and keep append-board for an explicit modifier or the menu command only.
- Check: with the welcome screen shown, drop a `.kicad_pro`: it opens. With a board open, drop another `.kicad_pcb`: asks "Open or append?" or opens a tab.

### SHELL-08 An engine command that panics on the worker thread kills the whole app and loses the in-memory document
- Severity: S1
- Confidence: likely
- Where: `shell/engine_away.rs` `take_engine_back` (`running.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic))`), `send_away`
- Trigger: any board command that runs away (`send_call_away`, `engine_send`, `send_history_away`, plugin steps) and panics inside the engine (an `unwrap`, index or overflow on unusual input).
- What happens: `send_away` moves the `Engine` into the `kelvin-engine-command` thread (`self.engine.take()`). A panic there drops the engine with the thread; `take_engine_back` re-raises it on the UI thread with `resume_unwind`, which aborts the app (there is no `catch_unwind`/panic hook anywhere on this path; the only `catch_unwind` in the app is in the router worker and navlib). The unsaved edits since the last autosave tick are gone and no recovery is written at that moment. The same re-raise also fires from `leaving::left`, `finish_saving`, `once_back`, so a panic in the thread is raised at quit time too.
- Cause:
  ```
  let (engine, returned, ran_ms, back) = running.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic));
  ```
- Fix: size M. Run the command inside `catch_unwind` on the thread, keep the engine (it is `&mut` borrowed, so it is still valid after the unwind in all paths that do not poison invariants) and return a `Returned::Failed(String)` that shows an error toast and runs `engine.undo()` if the command had pushed history; at minimum write an immediate autosave snapshot of the pre-command state before the command starts when `modified()` is non-empty.
- Check: inject a panicking command into `EngineCommand::run` under a test hook; the app shows "Not done" and the document stays editable.

### SHELL-09 A quit that is cancelled on a later tab has already deleted the recovery copy of an earlier tab the user chose "Discard" for
- Severity: S2
- Confidence: likely
- Where: `shell/leaving.rs` `before_dropping_the_project` (`leave` closure: `s.close_autosave(false)` before `then(s)`), `shell/workspace/mod.rs` `ask_before_quit`/`ask_next`; `autosave.rs` `close_autosave`
- Trigger: two tabs with unsaved changes. `Cmd+Q`. Tab A: "Discard Changes". Tab B: "Cancel".
- What happens: Tab A's autosave files were removed (`remove_autosave_files_of`) and its history closed while its edits still sit in memory and the tab is still dirty. The quit is cancelled, the user keeps working in A without any autosave protection (`done_at_revision` is not reset, so no new autosave until A changes again) and a crash loses the work they just chose to keep. Discarding is only meant to apply if the whole quit goes ahead.
- Cause:
  ```
  let leave = move |s: &mut State| {
      s.forget_work_beside_the_frame();
      s.close_autosave(false);
      then(s);
  };
  ```
  `then` is `ask_next`, which may be abandoned by a Cancel on a later tab.
- Fix: size S. In `ask_next` do not call `close_autosave(false)` per tab; mark the tab `discard = true` and apply all discards in the final `quit(s)` closure (the app's `left` already uses `tab.asked` and `s.leaving.discarded`). Also reset `autosave.done_at_revision = None` when an autosave is closed without the project closing.
- Check: two dirty tabs, discard A, cancel B: A still has its autosave file after the cancel; A autosaves again within the interval.

### SHELL-10 Tab switching is allowed while zone fill, ERC/DRC, autoplace, library load or a project open is running; the parked tab's jobs are never collected or shown correctly
- Severity: S2
- Confidence: likely
- Where: `shell/workspace/mod.rs` `why_busy` (lists plugin, engine, saving, dialog only), `poll` (parked tabs: only `autosave_tick`, `agent_events`, `agentbar::poll`); `shell/zone_fill.rs` `fill_all_zones`/`take_zone_fill`; `shell/mod.rs` `classified!` (`checks`, `autoplace_run`, `library_load`, `rebuilding`, `connecting`, `opening` are `Tab`; `background_jobs` is `Window`)
- Trigger: start "Fill all zones" (or ERC/DRC, autoplace) on tab A, switch to tab B.
- What happens: the job thread runs; its result channel lives in A's parked `State`. Nothing polls it until the user returns to A, so the job entry in the shared `background_jobs` list (a `Window` field) stays "running" forever from B's point of view and its Cancel button works but its result is not applied. `forget_work_beside_the_frame` later tells "The project was left, so the running fill was stopped." even for a mere switch. If A's board is saved/closed from B's quit flow (`ask_before_quit` activates A) the fill result is finally applied at an unexpected time.
- Cause: parked tabs are only partially polled and `why_busy` ignores `s.checks.fill`, `s.checks.running`, `s.autoplace_run`, `s.library_load`.
- Fix: size M. Add those to `why_busy` ("A fill still runs in this tab") or poll the job-result receivers of parked tabs in `workspace::poll`.
- Check: start a long fill, switch tab: either refused with a toast or the result applies on A while B is shown.

### SHELL-11 Hard-coded "Ctrl"/"Alt" labels shown to macOS users
- Severity: S3
- Confidence: confirmed
- Where: `shell/hud.rs:61` `identity` (`.help_keys(["Alt"])` on the Menus button), `shell/palette/form_table.rs:141` (text "Ctrl+Enter breaks the line"), `fields_table/view.rs:231` (`.shortcut("Ctrl+Z")`), `preferences/pages.rs:230` ("Ctrl: Highlight net"), `syntax_help/rules/panel_setup_rules_help_6notes.md:11` ("Use Ctrl+/"). (The "Grid 1 (Alt+1)" labels in `preferences/pages.rs` are replaced from the keymap at `preferences/view.rs:118` and are fine.)
- Trigger: macOS, hover the Menus button, open a table-edit form, open the Fields table, open Preferences > Mouse.
- What happens: macOS shows "Alt"/"Ctrl" where every other label in the keymap shows the Mac key caps (`keycaps_on(platform)`); "Ctrl+Z" in the fields table is actually Cmd+Z on macOS (Rune maps `cmd`). KiCad parity: wx's "Ctrl" is Cmd on macOS, so "Ctrl: Highlight net" means Cmd there (and `canvas/wheel.rs` `modifier_held` treats `CONTROL` as ctrl or cmd), but the label says Ctrl.
- Fix: size S. Build these strings with `KeyPlatform::current()` the way `keymap::caps` does (the editor test uses `const CMD: &str = if MAC { "Cmd+" } else { "Ctrl+" }` already).
- Check: grep for `"Ctrl+` and `"Alt"` in non-test code returns only test fixtures.

### SHELL-12 Renaming a file in the project tree overwrites an existing file silently (KiCad refuses)
- Severity: S1
- Confidence: confirmed
- Where: `project_manager/tree_ops.rs:140` `rename` (`std::fs::rename(path, &new)`; fn at :129), `commit_name` (:107)
- Trigger: project manager file tree, select `fab.pdf` (or any file kind that `can_change` allows: gerbers, reports, text files, jobsets, zip), Rename, type the name of another file that already exists in the same folder, Enter.
- What happens: the other file is replaced with no prompt and no undo (`rename` replaces an existing destination on macOS/Linux and on Windows). KiCad's `PROJECT_TREE_ITEM::Rename` calls `wxRenameFile(old, new, false)` and reports failure if the target exists. A name with `/` or `..` (`dir.join(name)`) also moves the file into or out of the folder.
- Cause:
  ```
  let new = path.parent().map_or_else(|| PathBuf::from(name), |dir| dir.join(name));
  ...
  std::fs::rename(path, &new).map_err(|error| format!("Unable to rename file: {error}."))
  ```
- Fix: size S. Refuse when `new.exists()` ("A file with this name already exists."), and refuse names that contain a path separator or are `.`/`..`.
- Check: create `a.txt` and `b.txt`, rename `a.txt` to `b.txt`: the dialog shows the error, both files keep their content.

### SHELL-13 API and Python-console requests are answered against whichever tab is in front, not the tab that started them
- Severity: S1
- Confidence: likely
- Where: `shell/api_host.rs` `take_api` (`let engine = self.engine.as_mut().unwrap_or(&mut idle);`), `ApiHost::server_for`; `shell/mod.rs` `classified!` (`api` is `Window`, `console` is `Tab`); `shell/console.rs` `start` (passes `self.api_socket()`)
- Trigger: tab A: open the scripting console (or start an external `kipy` script on the API socket). Switch to tab B (project B). Run a command that edits the board in the console or the script.
- What happens: there is one API socket per window (`Window pub api`). Tab switching is not refused while a console or an external client is connected (`why_busy` only knows plugin runs started by Kelvin). `take_api` runs every request on `self.engine`, which is now B's engine, and `server_for` rebuilds the `ApiServer` when the board path differs, dropping the client's staged commits and its item handles. A script written for A edits project B, and an agent or script cannot tell.
- Cause: the socket and `ApiServer` are window-level; the engine they act on is whatever `self.engine` holds after `mem::swap` in `workspace::activate`.
- Fix: size M. Bind each API session to the tab that opened it: record the tab id at connect time and answer other tabs' sessions with an error ("the project of this session is not in front") or route the request to the parked state's engine; refuse tab switching while a console process or API client session is alive in the tab (`why_busy`).
- Check: with two tabs, connect a client in A, switch to B, `GetBoard().GetFileName()` must either keep returning A's file or fail; a delete in the client must not change B.

### SHELL-14 "Save As" (and "Save a Copy") in the schematic view writes a copy and keeps editing the old file; the board's Save As switches to the new file
- Severity: S2
- Confidence: confirmed
- Where: `shell/board_save.rs:44` `take_save_board` (schematic branch ignores `copy`), `save_schematic_to` -> `engine.save_schematic_copy` (`engine/src/core/sch_save_as.rs:20`), versus `write_board_to` (opens the new project)
- Trigger: schematic view, `Cmd+Shift+S`, choose a new name.
- What happens: the toast says "Saved a copy", the open document stays the old file and keeps its unsaved dot, and the next `Cmd+S` writes the old file. In the board view, the same command writes the board and reopens the new project (`open_in_place`). KiCad's schematic Save As switches the open schematic to the new file.
- Cause:
  ```
  if schematic { s.save_schematic_to(&path); } else { s.save_board_to(&path, copy); }
  ```
- Fix: size M. After a successful non-copy schematic save-as, reopen the new root sheet like `write_board_to` does (including the project file the copy writes), and keep `save_schematic_to` for "Save a Copy" only.
- Check: schematic view, Save As to `x.kicad_sch`; the tab title becomes `x`, the old file is untouched, `Cmd+S` writes `x`.

### SHELL-15 "Cancel Open" in the auto-save recovery dialog leaves no project and an instruction for the command line
- Severity: S2
- Confidence: confirmed
- Where: `autosave.rs:601` `open_project` / `check_autosave_files` (`then(s, answer.reply == Reply::Cancel)`), `project_manager/mod.rs` `open_in_place` (closes the old project first: `close_current`, `switch_project`), `shell/stage.rs:651` (`Opening::Empty` text)
- Trigger: project A is open. Open project B from Recent/Open, which has auto-saved copies newer than the saved files, and answer "Cancel Open".
- What happens: A was already closed (the user confirmed saving it), `switch_project` has replaced the state with a blank one, the manager is hidden, and the stage reads "No project is open / Start Kelvin with a project: kelvin-app path/to/project.kicad_pro". Same on launch with a project argument and Cancel (`Opening::Empty`, `manager.shown = false`). The user has to find the Menus button to get back.
- Cause:
  ```
  if !cancelled {
      s.opening = open::spawn(path, s.look(), waker);
  }
  ```
  nothing restores the welcome/manager screen in the cancelled branch.
- Fix: size S. In the cancelled branch call `crate::project_manager::start(s)` (or `welcome::open`), and replace the `Opening::Empty` text with a GUI sentence ("No project is open. Open one with ⌘O.") using the keymap caps.
- Check: open project with a stale `_autosave-*.kicad_pcb`, choose Cancel Open: the welcome screen shows.

### SHELL-16 Window size, position and state are never remembered
- Severity: S2
- Confidence: likely
- Where: `main.rs` `main` (`AppSpec::new("Kelvin", (1440.0, 900.0), ...)`, `min_size: Some((960.0, 640.0))`); `vendor/rune/src/window/create.rs:14-16` `try_create` (fixed `size`, no stored frame, no `FrameAutosaveName`); `crates/app/src` has no window-frame persistence
- Trigger: resize/move the window to a second display or maximize it, quit, relaunch.
- What happens: the window always opens at 1440x900 logical points at the system's default place, not maximized, on the main display. A user with a 13 inch screen (1440x900 or 1470x956 logical) gets a window as large as the screen minus the Dock and menu bar, one with an ultrawide or second display always has to move it. Full-screen state is not restored either.
- Fix: size M. Save size, origin, maximized/full-screen (and the display) in `kelvin.json` on `on_quit`, and restore them via `WindowOptions`/`App::window_options` (add a Rune hook for the saved frame if there is none), clamping to the visible frame of an existing display.
- Check: move and resize, quit, relaunch: same frame; disconnect the display it was on: the window still opens on screen.

### SHELL-17 The window title never follows the project; no "edited" mark in the title bar or Dock
- Severity: S3
- Confidence: confirmed
- Where: `crates/app/src` (only `drawing_sheet_editor/mod.rs:471` calls `tx.set_title`); `shell/saving.rs` `mark_the_window_unsaved_or_saved` sets only `doc.dirty`
- Trigger: macOS, any project, look at Mission Control, the app switcher thumbnail title, VoiceOver's window name, or the Dock menu.
- What happens: every window is called "Kelvin" regardless of project or tab; unsaved work shows only as a dot on the in-window tab. macOS apps show the document name and use the "edited" dot in the close button.
- Fix: size S. `tx.set_title(format!("{} - Kelvin"))` from `poll_shell` when the active tab's title or dirty state changes (`workspace::tabs(s)` has both); set the AppKit document-edited flag through `WindowHandle::with_raw_handle` if Rune lacks a call.
- Check: open a project; Mission Control shows its name; edit; the name shows the edited state.

### SHELL-18 External changes to the project files are never noticed; Save overwrites them (KiCad parity)
- Severity: S2
- Confidence: confirmed (no watcher or mtime check anywhere in the app or engine save path)
- Where: `shell/workspace/shared.rs` (tracks only saves by another Kelvin tab of the same process), `shell/saving.rs` `save_without_waiting`, `engine/src/core/save.rs` `write_modified`
- Trigger: open a project, change `board.kicad_pcb` outside Kelvin (git checkout, an agent's `kelvin` CLI job in another process, the KiCad GUI, a sync tool, or delete the folder), then save in Kelvin.
- What happens: no prompt; the other writer's changes are overwritten, or (folder deleted) the save fails with the generic save error. Tabs of the same project are protected only against each other (`holds_back_save`, "changed in another tab"). `kicad-parity`: KiCad 10 does not check either (`pcbnew/files.cpp` has no timestamp test), but Kelvin is built to be driven by agents running outside the window, which makes it likely.
- Cause: the engine remembers no modification time or hash of the files it loaded (`note_disk` records written files only).
- Fix: size M. Record size+mtime (or a hash) of each loaded document; on window focus and before each save compare; offer "Reload" / "Keep mine" like `shared::ask`.
- Check: edit a file under Kelvin's feet, press Save: a prompt names the file.

### SHELL-19 macOS shortcuts that collide with the system or do the wrong thing
- Severity: S3
- Confidence: confirmed (keymap rows), system conflicts from macOS defaults
- Where: `shell/keymap.rs:1383` `ctrl+space` (`CycleArcEditMode`), `:768` `mod+f5` (`ZoomTool`), `:883` `mod+w`, `:1088`/`:1095` `mod+m`, `:1073` (`QuitEditor`, no key), `:1016` `mod+f1` (`Hotkeys`)
- Trigger: macOS, any window.
- What happens: `Ctrl+Space` is the system's input-source switch (when more than one input source is enabled) and never reaches the app; `Cmd+F5` toggles VoiceOver; `Cmd+W` is Route corner 45 on the board and nothing elsewhere (SHELL-05); `Cmd+M` is Move Individually and never Minimize; `Cmd+F1` opens the Hotkeys list but is the display-mirroring toggle on some keyboards. No shortcut closes the tab or the window. The Kelvin preset has no Mac-specific key table (only `Delete` -> Backspace).
- Fix: size S. Add a `Keybind::on(KeyPlatform::Mac, ...)` override per row, record deviations in `docs/deviations.md`; extend the keymap test to take a list of reserved Mac chords.
- Check: the keymap test fails if a row uses a reserved macOS chord.

### SHELL-20 Spawned helper processes count as app starts and race on `kelvin.json`
- Severity: S3
- Confidence: likely
- Where: `shell/mod.rs:972` `setup` (`s.count_start_for_support()`, `update_notice::start`), `support.rs` `count_start`, `update_notice.rs` `remember_in` (read-modify-write of `kelvin.json` without a lock)
- Trigger: use "Edit Drawing Sheet" or the Gerber/calculator launchers five times.
- What happens: each helper process runs `setup` too, increments the "opens" counter (the "Enjoying Kelvin?" card is due after the fifth open) and checks for updates; two processes writing `kelvin.json` at the same moment lose one of the changes (`update`, `support`, appearance sections live in the same file).
- Fix: size S. Skip both for helper launches (`--new-drawing-sheet`, `--calculator`, gerber set) and write the file under an advisory lock or by section files.
- Check: start the drawing sheet editor 6 times; the counter stays at 1.

---

## Counts by severity

| Severity | Count | Findings |
| --- | --- | --- |
| S0 | 0 | |
| S1 | 7 | SHELL-01, 02, 03, 04, 08, 12, 13 |
| S2 | 9 | SHELL-05, 06, 07, 09, 10, 14, 15, 16, 18 |
| S3 | 4 | SHELL-11, 17, 19, 20 |
| Total | 20 | |

## The ten to fix first

1. SHELL-02 and SHELL-03: top bar vs traffic lights (S, one-day fix; the owner's first complaint; the drawing sheet editor is worse).
2. SHELL-01: decide the window model (one window with tabs today). Everything the owner calls "multi-window does not work" starts here; L.
3. SHELL-04: Finder double-click / Dock drop / `open -a` never opens a project (M, needs a Rune hook).
4. SHELL-12: rename in the project tree overwrites another file silently (S, data loss).
5. SHELL-13: API/console/kipy requests act on the front tab, not the tab that started them (M, wrong-document edits).
6. SHELL-08: a panic in a worker-thread engine command takes the app and the open document down (M).
7. SHELL-05 with SHELL-19: `Cmd+W`, Window menu, `Cmd+M`; no standard Mac menus (M).
8. SHELL-07: file drop on welcome/manager does nothing; dropping a board silently appends (M).
9. SHELL-14: schematic "Save As" keeps editing the old file (M).
10. SHELL-16: window frame and full-screen state are never restored (M).

## Not covered

Not read, or only skimmed (named so nobody assumes they were checked):

- `crates/app/src/shell/mod.rs`: read `classified!` fields, `init`, `setup`, `install`, `reopen`, `take_opened`, `take_connected`, `poll`/`poll_shell`, `view`, `on_key`, `modal_open`, `switch_project`, `revert`/`quit_editor` heads. Not read: lines 780-970 (`blank`), 1130-1235, 1310-1920, 1990-2790 (action dispatch `run`/`run_deferred`, view switching, selection), the scene helpers after 3385.
- `shell/stage.rs` lines 200-600 (hit testing, canvas slots); `shell/sheets.rs` and `shell/sheets/visited.rs`; `shell/pcb.rs` and `shell/pcb/{jobs,tables}.rs` (grepped for panics only: test-only `unwrap`); `shell/model.rs`; `shell/sheet_sync.rs`; `shell/console.rs` lines 200-378 (view, key handling).
- `shell/workspace/{bom,circuit,scenes}.rs` and `workspace/sync.rs` from line 200; `workspace/split.rs` was read, `tab_strip.rs`, `shared.rs`, `memory.rs`, `mod.rs` were read in full.
- `shell/keymap.rs`: `ROWS` skimmed by grep for macOS chords, not every row; `shell/keymap/editor.rs` (hotkey editor) not read; `keymap/dispatch.rs` read.
- `shell/confirm.rs`: dialog model, `show`, `answer`, `on_key`, `handle_unsaved_changes` read; the list/reorder/HTML views (lines 527-886) not read.
- `shell/saving.rs`, `shell/engine_away.rs`, `shell/leaving.rs`, `shell/zone_fill.rs`, `shell/export.rs`, `autosave.rs`, `intro.rs`, `update_notice.rs`, `support.rs` (lines 1-120): read in full except test modules.
- `project_manager/`: `mod.rs`, `tree_ops.rs`, `new.rs` read; `repository.rs` lines 1-150 only; `files.rs` lines 150-200 only; not read: `view.rs`, `welcome.rs` (beyond the first 80 lines and the view function), `plate.rs`, `jobset*.rs`, `jobs.rs`, `template_list.rs`.
- `canvas/`: `compositor.rs` and `wheel.rs` (first 120 lines) read; not read: `mod.rs`, `auto_pan.rs`, `guides.rs`, `picture.rs`, `timer.rs`.
- Rune framework behaviour (`vendor/rune`) beyond the quit, titlebar, chrome, open-url and key-mapping paths: not read; macOS facts about AppKit (open-document events, `constrainFrameRect`, Cmd+F5, Ctrl+Space) are from general knowledge, not from this repository.
- Nothing was executed: no binary, no snapshot, no test.
