# W5D Pop an editor out into its own window (optional, not in the first release)

| | |
| --- | --- |
| Track | The window (split view) |
| Executor | Sonnet 5.5, if it is ever built. It splits the 300-field `State` into document data and window data. |
| Reviewer | orchestrator |
| Size | XL, about 2,300 changed lines in two packages (W5D1 shared document, about 1,500; W5D2 the pop-out, about 800). Not one lane. |
| Depends on | W5C |
| Blocks | none |
| Owns | to be set when it is split into W5D1 and W5D2: `shell/windows.rs` (new), `shell/project_host.rs` (new), `shell/classified.rs`, `shell/app.rs` (new), `main.rs`, `shell/workspace/mod.rs`, `shell/engine_away.rs` |
| Shares | everything that adds a `State` field |

This file is a costed sketch, not a ready package. It is marked **not in the first release** unless the owner asks for it: it is not nearly free.

## What the owner gets

The owner said: "you can have a way to pop it out, but by default u can split screen or work on that mainly." A pop-out is a menu row or a drag that moves one editor (Schematic, Board or 3D) into its own native window, for the user with two displays, while the project window keeps its other editor. Every window of the project stays live: an edit in one shows in the other, and selection and cross-probing travel between them.

## What it needs

1. **A second window.** Rune can open one: `rune::open_window(WindowSpec<S>)` (`vendor/rune/src/window/spec.rs:330`, UI thread only), `WindowSpec::from_app(key, App)`, `WindowHandle::{place, focus, close, placement}`, `rune::run_windows(factory)` giving the displays at start. Headless runs open nothing (`spec.rs:327`), so the window itself cannot be tested headless. Not verified: whether the displays can be listed after start (the list from `run_windows` at launch is enough for placement at open time).
2. **A shared document.** Today one window is one `State` with about 300 fields in four classes (`Window`, `Carried`, `Handed`, `Tab`: `shell/classified.rs`, the `classified!` blocks at `shell/mod.rs:467,517`). The engine lives in `State::engine`. A second window of the same project must not hold a second engine (the memory figure is Kelvin's headline number; `workspace/tab_strip.rs` shows it per project today). The design that was costed: replace `Tab` by two classes, `Document` (engine, results, history, save, API host, agent session; about 35 fields) and `View` (selection, tools, dialogs, cameras, current editor, panels), keep the document in a hidden holder `State` in a thread local and swap its fields into the running window's `State` at every turn with Rune's `App::turn_scope(enter, leave)` (`vendor/rune/src/app.rs:452`; the windows of one loop never run at once). `workspace/tab_state_tests.rs` is the gate. App-level fields (settings, theme, keymap, recent projects, background jobs) take the same swap one level up. This is the 1,300 to 1,500 lines.
3. **Revision fan-out.** A window whose `seen_revision` is older than the engine's rebuilds its scene from the document's last diffs; the 3D window throttles to 250 ms. Engine-away work (`engine_away.rs`) must hold every window of the project and wake them all when it returns.
4. **Probing across windows** through a `probe` slot in the document (the split's `follow`, W5C, moved to the holder), without raising the other window.
5. **Save and close rules.** One save for the project; closing a window never asks while another window of the project is open; closing the last asks once. One undo history per project (the engine has one stack: `crates/engine/src/core/engine_apply.rs:113`), so `Cmd+Z` in the schematic window can undo a board step; the rail names it (W3D).
6. **The UI.** "Pop Out" in the split control's menu and the View menu (`Open Schematic in New Window`, and so on), the window title "<project> - <Editor>", frame memory per editor kind (W1D's helper), placement on the display that does not hold the key window.

## Cost, honestly

- About 2,300 lines in two lanes, one of them (the document split) on a mechanism that every later feature sits on, and a by-hand proof on two displays. It cannot be proved headless.
- The risk is the `Document` and `View` classification: a field in the wrong class shows a stale value in one window or makes two windows fight. The compiler forces every new field to choose a class, which is also a permanent tax on the team.
- A cheaper variant, **a read-only 3D window** that holds its own built scene and refreshes from saved revisions, avoids the document split. Not verified: whether the board design is cheap to hand to a second window (an `Arc` of the design) and whether `Viewer3dGpu` can be created per window (`main.rs` `ShellCompositor`). It would be about 700 lines and gives the two-display user the one pop-out they most want, the 3D view. Worth a one-day spike before the owner decides.

## Work, in order (only if the owner asks)

1. Spike (one day, no merge): the read-only 3D window on a second `WindowSpec` with a copy of the built scene; report the memory and the refresh path.
2. Decide: the cheap variant or W5D1 and W5D2.
3. W5D1: `Document` and `View` classes, the holder, `turn_scope`, engine-away fan-out; proof is `tab_state_tests.rs` rewritten and byte-equal scene pictures before and after.
4. W5D2: the windows registry, the commands, titles, frames, probing across windows, save and close rules; proof by hand on two displays.

## Proof

Not written for a sketch. When it becomes a package it takes the proof of the old plan: equivalence (the scene pictures and `cargo test -p kelvin-app workspace tab_state engine_away checks sheets saving` unchanged), RSS for one project in one window and in two (a second window may add the scene and the compositor, not the engine; report the difference), and the two-display table by hand.

## Out of scope

A project in its own window (the earlier W2A: a second project opens in a second window). It was dropped with the owner's ruling for one main window; the project menu (W1A) is the way to switch projects. Restoring the set of open windows at launch. A floating Checks window.

## Owner decisions

- **Build it at all.** Recommendation: not in the first release; spike the read-only 3D window after release if two-display users ask. Default if no answer: not built.

## Dropped

None.
