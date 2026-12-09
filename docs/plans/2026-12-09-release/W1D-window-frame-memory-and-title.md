# W1D The window remembers its frame; the title and the edited dot follow the project

| | |
| --- | --- |
| Track | The window |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group W (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5. It adds two small Rune hooks (document edited, represented file) and moves `main` to `run_windows`; a wrong shape affects every launch. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group W (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: orchestrator |
| Size | M, about 480 changed lines (Rune about 90, Kelvin about 240, tests about 150) |
| Depends on | W1A (`frame.rs` exists; the bar shows "Edited") |
| Blocks | W5C (the split and dock layout are saved in the same file) |
| Owns | `crates/app/src/main.rs` (`run_windows`, the saved frame), `crates/app/src/shell/frame.rs` (`SavedFrame`, `load`, `save`, `clamp`), `crates/app/src/shell/leaving.rs` (`left`), `crates/app/src/shell/saving.rs` (`mark_the_window_unsaved_or_saved` only), `vendor/rune/src/el/tx.rs`, `vendor/rune/src/window/shell_requests.rs`, `vendor/rune/KELVIN-CHANGES.md` |
| Shares | `shell/mod.rs` `poll_shell` (a few lines) with W1B, W3A. `kelvin.json` with W3A (this package adds the section `window`, W3A adds `docks`, W5C adds `split`). |

## Outcome

- The window opens where and as large as it was left, maximized or full screen if it was, on a display that still exists.
- The window title is the project name (`"{name} - Kelvin"` on Windows and Linux, where the native frame shows it), "Kelvin" without a project. On macOS the close button shows the "edited" dot while there is unsaved work and Mission Control names the project.

## Findings covered

| Id | Sev | One line | Anchor in the live tree |
| --- | --- | --- | --- |
| SHELL-16 | S2 | Window frame never remembered | `main.rs:147-149` (no `WindowOptions`, no `maximized`), `shell/leaving.rs` `left` |
| SHELL-17 | S3 | Title never follows the project, no edited mark | only `drawing_sheet_editor/mod.rs:471` calls `tx.set_title`; `shell/saving.rs` `mark_the_window_unsaved_or_saved` |

## How the code works today

- `Tx::set_title` (`vendor/rune/src/el/tx.rs:441`) is applied in `window/shell_requests.rs:31`. Rune has no call for the macOS edited dot or the represented file.
- `WindowHandle::placement()` (`window/handle.rs:89`) returns `WindowPlacement { position, content_size, scale, maximized, full_screen, display, .. }`; `WindowOptions { position, physical_size }` and `App::maximized` / `App::full_screen` (`app.rs:245,253`) restore one. `rune::run_windows(factory)` hands the factory `&[Display]` (`tooling.rs:214`).
- `hud::unsaved(s)` (`hud.rs`, last function) is the dirty test the bar already uses for "Edited". `workspace::tabs(s)` gives the active project's title.

## Work, in order

1. **Rune hooks.** `Tx::set_document_edited(bool)` and `Tx::set_represented_file(Option<PathBuf>)` in `vendor/rune/src/el/tx.rs`, applied beside the title in `window/shell_requests.rs:31` through `winit::platform::macos::WindowExtMacOS::set_document_edited` (present in the vendored winit, `platform/macos.rs`) and, for the file, `with_raw_handle` and `NSWindow setRepresentedFilename:` (objc2 is already a Rune dependency); no-ops elsewhere. Record both in `vendor/rune/KELVIN-CHANGES.md` (file, change, reason).
2. **Kelvin side.** In `poll_shell` compute `(title, edited, file)` and call the three setters only when the tuple changed since the last frame (`s.window_title: Option<(String, bool, Option<PathBuf>)>`, a `Window` field). Title: the project name when a project is open (`workspace::tabs(s)` data of the active entry; do not duplicate `title_of`), else `Kelvin`; on Windows and Linux `"{name} - Kelvin"`. `edited` is `hud::unsaved(s)`.
3. **Frame memory.** `kelvin.json` section `window`: `{ "x", "y", "width", "height", "maximized", "full_screen" }` in physical pixels. `frame.rs`: `pub fn load() -> Option<SavedFrame>` and `pub fn save(&SavedFrame)` using the same read-modify-write helper the other sections use (`update_notice.rs:12` `FILE`, `remember_in`). `main` reads it before building the `App` and applies `App::window_options(WindowOptions { position, physical_size, .. })`, `App::maximized`, `App::full_screen`. Pure function `clamp(saved, displays) -> Option<Placement>`: the frame must show at least 120 x 60 physical pixels of its top edge inside one display, else drop the position and keep the size; clamp the size to the display; never below 960 x 640 logical. For the displays, switch `main` from `App::run` to `rune::run_windows(|displays| [WindowSpec::from_app("main", app)])` (verify that this keeps `.compositor`, `.guard_close` and `on_window`; if not, add `rune::displays()` to Rune and say so in `KELVIN-CHANGES.md`). Save when the window is left (`shell::leaving::left`, which gets `WindowHandle::placement()` from a `WindowHandle` stored in `State` by `App::on_window`) and, to survive a crash, from `poll_shell` at most once every 2 s while the placement changed. A first launch uses 1440 x 900 or 90 % of the display, whichever is smaller.
4. **Windows and Linux.** Frame memory is identical (physical pixels). The edited mark and represented file are no-ops; the unsaved state stays visible as "Edited" in the bar and the rail.

## Proof

- SHELL-16: `cargo test -p kelvin-app frame` runs the pure `clamp` tests. By hand on the Mac mini: move and resize the window to a second display, quit, relaunch: same frame; maximize, quit, relaunch: maximized; unplug the display, relaunch: the window opens on screen.
- SHELL-17: by hand: open a project, make an edit: the close button shows the dot and Mission Control names the project; save: the dot goes.
- New tests (each broken once by hand before it is committed):
  - `a_saved_frame_is_clamped_to_the_displays` (hand-computed expectations; kind: logic no gate reaches): off screen, half off screen, on a removed second display, 4K to 1080p. Break: drop the 120 x 60 rule.
  - `the_window_title_follows_the_project` (hand-computed strings for macOS and other platforms; kind: logic). Break: use the project path instead of its name.

## Out of scope

- The bar itself (W1A). Layout memory of the docks and the split (W3A, W5C). Restoring the open projects at launch (not planned).

## Owner decisions

None.

## Dropped

None.
