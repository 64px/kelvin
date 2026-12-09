# U2j Motion: the approved table, as tokens, applied to every part

| | |
| --- | --- |
| Track | Screens |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group U-2 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5 (tokens and the five shared behaviours); Ember 1.1 for the call-site sweep. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group U-2 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: Sonnet 5.5 (records the screen at frame steps and reads the numbers; orchestrator judges feel) |
| Size | M, about 500 changed lines (tokens 60, five behaviours 250, sweep 150, check 40) |
| Depends on | U0f, U2b |
| Blocks | U2h (menus and tool strip use the tokens), U4a |
| Owns | `crates/app/src/theme/motion.rs` (extend), `shell/chrome.rs` (`glide` 108, button and icon button press, tooltip look), `vendor/rune/src/runtime/input/help.rs` (read only: the tooltip delay and skip delay), `shell/dock.rs` and `shell/frame.rs` (the panel open and close, with W3A), `xtask/src/theme_scan.rs` (budget `motion_literals`) |
| Shares | `shell/dock.rs` and `shell/frame.rs` with W3A (W3A builds the dock; this package gives its open and close the motion); `theme/motion.rs` with nobody else: any package that needs a motion token adds it here. |

## Outcome

- The motion table that the owner approved in the mockup is in the app, expressed in the tokens of `theme/motion.rs` (extended, no second system):

| Event | Motion | Token |
| --- | --- | --- |
| A panel opened or closed with the pointer | the panel and the board refit move together, about 240 ms, on the drawer curve (0.32, 0.72, 0, 1) | `PANEL` (new) |
| The same action from the keyboard | instant | `AT_ONCE` |
| A layer or tool switch | instant | `AT_ONCE` |
| List hover | one highlight that glides row to row in 80 ms | `FAST` (exists) |
| Segmented control thumb | slides in 160 ms | `MODERATE` (exists) |
| Any pressable thing | scales to 0.97 while pressed | `PRESS_SCALE` (exists, 0.97) |
| First tooltip | waits 450 ms; neighbours in the same group show at once | `TIP_DELAY` (new), skip delay of Rune |
| Jump to a violation | one short ring (260 ms), no loop | `RING` (new; the existing `breathe` loop is not used for it) |
| Reduced motion | opacity changes stay, movement goes | one switch in the tokens |

- Every pressable part (button, icon button, row, segmented button, tab) takes its press scale and its hover from the same helpers, so no screen has a control that does not press.

## Findings covered

_No finding is assigned to this package alone (see the note below)._

## How the code works today

- Tokens today (`theme/motion.rs`): springs `AT_ONCE`, `FAST` (0.08), `MODERATE` (0.16), `SLOW` (0.17); `PRESS_SCALE` 0.97 and `CARD_PRESS_SCALE` 0.985; `TIP_ENTER` 0.08 and `TIP_SCALE` 0.97; `DISABLED_OPACITY` 0.4 (four uses); exits `FAST_EXIT` 0.06, `MODERATE_EXIT` 0.12; `HAND_OVER` 0.32; `breathe(rest, dim)` is a 1.6 s opacity loop used for busy text (`viewer3d/stage.rs:185`, `shell/stage.rs:571`, `shell/agent.rs:26`). Springs are in seconds of settle time; there is no named curve for the drawer. `Curve::tween(duration, Easing)` exists (`exit_tween`).
- The glide highlight exists: `shell/chrome.rs:108 glide(id, hovered, row_h, count, rows, c)` pins a `hover`-filled element at the hovered row and gives it `motion::FAST` with a fade transition; the project manager lists use it.
- Tooltips. Rune's help machine (`vendor/rune/src/runtime/input/help.rs`) mirrors Kobalte's open and skip delays; `Cx::help_look` (`runtime/cx.rs:187`) sets the look. The executor reads the two delays there before setting `TIP_DELAY`.
- Panel open and close: W3A gives the docks; before it, panels appear and disappear without motion. The board refit with the panel (the stage resizes) is a stage rect change (`shell/stage.rs`), which has to animate with the panel, not after it.
- Keyboard against pointer. The shell knows whether an action came from a key (`State` input source in `shell/keyboard_tests.rs` paths; the executor finds the flag that the palette uses, `grep -rn "from_key\|via_key" crates/app/src/shell`), because `docs/design-bar.md` section 1 already says that an action the keyboard starts has no animation.

## Work, in order

1. **Tokens.** Add to `motion.rs`: `PANEL` (a tween of 0.24 s with the drawer easing; if Rune's `Easing` has no cubic-bezier constructor, add one to `vendor/rune` in the smallest edit and say so), `TIP_DELAY` (0.45 s, applied through Rune's help machine if it exposes the delay, else through `help_look`), `RING` (a 0.26 s tween on a ring element's scale and opacity, no loop), `reduced() -> bool` reading the system setting once, and make `fade`, `rise`, `enter_only` and the new `PANEL` honour it (opacity kept, offset dropped).
2. **Panel and refit.** The dock open and close (W3A's `dock::left`, `right`, `bottom`) take the `PANEL` transition on their offset; the stage rect and the board refit read the same animated value, so the board moves with the panel. A toggle from the keyboard sets the transition to `AT_ONCE`.
3. **Press and hover.** One `pressable(el)` helper in `chrome.rs` that adds hover fill, pressed fill and the 0.97 scale with `FAST`; buttons, icon buttons, tabs, segmented buttons and rows use it (the sweep lists the hand-built ones: `grep -rn "\.press_scale\|PRESS_SCALE" crates/app/src`).
4. **Segmented thumb.** The sliding thumb exists in Rune's kit (`vendor/rune-kit/src/segmented.rs`); where the app draws its own selected pill (`gerbview`, `viewer3d`, `simulator` tabs), replace it by the kit component with `MODERATE`.
5. **Tooltips.** `TIP_DELAY` 0.45 s first, neighbours at once (Rune's skip delay), ink fill, 26 high, radius 6, 12 pt (the look of section 8 of `docs/design-bar.md`).
6. **Violation jump.** The checks panel's "go to" (W3B) calls `ring(at)`: one ring, 34 pt, warning colour at 12 percent fill, 260 ms, scale 1.7 to 1, opacity 0 to 1; the existing pulses that loop are removed from that path.
7. **Sweep and check.** `theme_scan.rs` budget `motion_literals`: a `Spring::new(` or `Curve::tween(` outside `theme/motion.rs` (today's count, shrink only). The executor migrates the sites it finds to tokens.

## Proof

- Frame-step record. The runner records a short sequence (the scene gate's `--frames` option if U0a has it; else `--at` with a time offset the executor adds as a small flag) of: the left panel opening from the pointer (frames at 0, 60, 120, 240, 300 ms: the board offset and the panel offset move together and settle at 240), the same from the keyboard (one frame), a list hover moving between two rows (80 ms), a segmented thumb (160 ms), a press (scale 0.97), the first tooltip (appears at 450 ms), the ring (260 ms, then gone). The reviewer reads the numbers from the frames and writes them in the report; the orchestrator opens the frames.
- Test (a contract): with reduced motion on, `fade`, `rise` and `PANEL` produce no offset and keep opacity (hand-written expectation); mutation: ignore the flag; the test fails.
- `cargo xtask theme-check`: `motion_literals` lower than at the start.

## Out of scope

- Page and scene transitions of the first run (onboarding, the orchestrator).
- Canvas motion (inertia, zoom): section 4 of the bar, not a screen motion.
- The 3D viewer's own animation (spinner, transitions of the model): unchanged.

## Owner decisions

_None._

## Dropped

_None._
