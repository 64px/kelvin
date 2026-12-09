# W5C Split view: keys between halves, a split that is remembered per project, selection that travels

| | |
| --- | --- |
| Track | The window (split view) |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group W (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5. It moves the split into per-project state (a classification change guarded by `tab_state_tests.rs`) and widens cross-probing to every pair. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group W (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: orchestrator |
| Size | M, about 850 changed lines (about 450 code, 400 tests) |
| Depends on | W5A, W5B, W1D (the `kelvin.json` write helper and the `window` section), W3A (the `docks` section) |
| Blocks | W5D |
| Owns | `crates/app/src/shell/workspace/split.rs` (`follow`, new `memory` functions), new `crates/app/src/shell/workspace/split_memory.rs`, `crates/app/src/shell/keymap.rs` (two rows), `crates/app/src/shell/workspace/mod.rs` (`run`, the `split` field move), `crates/app/src/shell/mod.rs` (the `split` field and its class), `crates/app/src/shell/workspace/tab_state_tests.rs`, `crates/app/src/shell/cross_probing_tests.rs`, `crates/app/src/shell/dock.rs` (persisting the `split` layout entry), `crates/app/src/viewer3d/mod.rs` (`pick_3d`: one line) |
| Shares | `workspace/split.rs` with W5A, W5B (done). `shell/mod.rs` field block with W3A, W1D. `kelvin.json` with W1D (`window`), W3A (`docks`): this package adds `splits`. |

## Outcome

- Two keys move the focus between the halves without the mouse: `Cmd+Alt+Left` and `Cmd+Alt+Right` (`Ctrl+Alt+..` elsewhere), and a third key swaps the sides. Moving focus never changes the selection, and ends the active tool as `set_view` does today.
- A project remembers its split: open a project that was last left split as Schematic | Board and it opens split, with the same share and the same sides. Two open projects have two independent splits (today one flag is shared by all open projects).
- Selecting in either half selects the matching items in the other and centres them as the KiCad cross-probing settings of the receiving editor say, for every pair; picking a footprint in the 3D half does the same for the board and schematic halves; the other half's camera never steals the focus.

## Findings covered

| Id | Sev | One line | Anchor in the live tree |
| --- | --- | --- | --- |
| (referenced) VET-06 | S2 | Counted in W5A. Cross-probe between editors | `workspace/split.rs:242` `follow` (Schematic \| Board only) |
| (owner ruling 2026-12-09) | | keyboard moves between halves; remembered split per project | `workspace/mod.rs:429-432` |
| (found in the read) | S3 | The split is one flag for the whole window: with two projects open, the split of one governs the other | `shell/mod.rs:665` `Window pub workspace` (holds `split`) |

## How the code works today

- `Workspace` (`workspace/mod.rs:19`) holds `split: split::Split` and is `Window`-class, so tab switches (`hand_tab_to`) keep it (`workspace/mod.rs:102`). `tab_state_tests.rs` (61 lines) is the gate for classification changes.
- `follow` (`split.rs:242`): runs every frame from `workspace::poll`; needs `sheet_beside` and `probe_other`; honours `s.cross_probing()` of the *focused* editor for `cross_probing_on_selection` (`split.rs:247`) and the receiver's `params.cross_probing_center_on_items` / `..zoom_to_fit` (`split.rs:253-255`); calls `go_to_selected_sheet` when the receiver is the schematic; `probe_in(other, lo, hi, false, zoom)`.
- `set_view` (`mod.rs:1699`) also probes when `probe_other` is set at a focus change (`:1709-1722`): `marked`, `probe`, `go_to_selected_sheet`, `cross_probe(false)`; with `marked && !probe` it clears the ids.
- `pick_3d` (`viewer3d/mod.rs:581`) sets the selection from the item under the pointer and does not set `probe_other`.
- `viewer3d::highlighted_footprints(built, selected)` (`viewer3d/mod.rs:398`, used at `viewer3d/gpu.rs:90`) highlights the shared selection in the 3D half.
- Persistence helpers: `update_notice.rs:12` `FILE`, `remember_in`; W1D uses them for `window`, W3A for `docks`.
- Keymap: `Row(Action::SplitView, "kelvin.Workspace.splitView", .., "mod+shift+backslash")`, `FullWidthPane` `mod+alt+backslash` (`keymap.rs:1066-1068`).

## Work, in order

1. **Move the split to the project.** `workspace.split` becomes a `State` field `split: workspace::split::Split` classified `Tab` in the `classified!` block (`mod.rs:665` region), so `hand_tab_to` swaps it with the project and each open project keeps its own. `Workspace` keeps `bom`, `circuit`, `written`, `tabs`. Update `workspace/split.rs` readers (`s.workspace.split` to `s.split`) and `tab_state_tests.rs`: add a case that a `split` set in tab 1 is not seen in tab 2 and that `bom` still follows the window. Trap: `scenes.rs` and `workspace/tests.rs` read the old path.
2. **Keys.** Two `Action`s, `FocusLeftHalf` and `FocusRightHalf`, rows in `keymap.rs` next to `SplitView` (`"kelvin.Workspace.focusLeftHalf"`, label "Move focus to the left editor", group "View", scope Everywhere, chords `mod+alt+left` and `mod+alt+right`). `SwapSplitSides` (W5A) gets `mod+alt+shift+backslash`. Run each through the keymap conflict test and the Mac reserved list of W1B (`MAC_RESERVED`); on a collision take the next free `ctrl+alt+` chord and say which. Handlers in `workspace::run` (`workspace/mod.rs:429`): `FocusLeftHalf` calls `split::focus(s, split.left)` when active, else does nothing and says nothing (a chord with no effect in a single view must not toast). Keyboard focus moves are instant (`Via::Key`). A focus move that lands on the 3D half also gives the keyboard to the 3D viewer's keymap (`s.area()` follows `ui.view`, `mod.rs:1682`).
3. **Selection across halves, every pair.** Generalise `follow` (`split.rs:242`): after a selection set `probe_other`, for each half other than the one that made the selection: Schematic receiver: `go_to_selected_sheet`, then `probe_in` as today; Board receiver: `probe_in`; 3D receiver: no camera move (the selection highlight already follows `s.selected`) unless the user has turned on KiCad's "centre on items" for 3D, which Kelvin does not model: so none. The source's settings (`cross_probing_on_selection`) gate the whole thing as today; the receiver's `center_on_items` and `zoom_to_fit` shape it as today. In `pick_3d` set `self.probe_other = true` when `split::showing_both(self)` so a footprint picked in the 3D half centres the board or schematic half; do not do this in the single 3D view (nothing else is shown). `State::cross_probing()` (`stage.rs:338`) answers the PCB editor's settings only when `ui.view == Board` and the schematic's otherwise, which is wrong for a focused 3D half: make Board and Board3d answer `pcbnew`. Never move the focus: `follow` writes only the other half's camera and the cross flash. Trap: `set_view`'s own probe at a focus change (`mod.rs:1709-1722`) must not repeat the centring that `follow` already did: test below.
4. **Remember the split.** New `workspace/split_memory.rs`: `kelvin.json` section `splits`: a map from the canonical project path (the `.kicad_pro` path after `std::fs::canonicalize`; fall back to the path as given) to `{ "on": bool, "left": "board", "right": "3d", "share": 0.5 }`, at most 50 entries, least recently written dropped first. `save(&State)` is called when the split changes (open, close, swap, partner change) and when a divider drag ends, not per frame; `restore(&mut State)` is called at the end of project open (`State::install`, `mod.rs:1012` region) and applies the record only when both views are `available` (W5A), else ignores it. Decision: the record is in Kelvin's own settings file, keyed by path, never in the project's `.kicad_prl`: KiCad writes that file and the round-trip gate (`cargo xtask roundtrip`) requires byte-identical output. The dock layout entry `docks.split` (W5B) is saved by W3A's `docks` writer with the other layouts; this package only makes sure it is written when the split layout changes.
5. **First-run default.** No record: the split is off (a single view is the default, as the owner said "by default u can split screen or work on that mainly"). The first press of `SplitView` opens the canonical pair for the focused editor (W5A step 2).
6. **Windows and Linux.** Identical; `Ctrl+Alt+Arrow` is taken by some Linux desktops for workspace switching: the keymap row is the default and the user can rebind it (Preferences); record in the report if a collision is seen on the PC.

## Proof

- Keys: by hand on the Mac mini in Schematic | Board: `Cmd+Alt+Right` moves the focus to the board (the accent mark, the strip, the sidebar content change; the sidebar and inspector do not resize); `Cmd+Alt+Left` back; with a footprint selected, the selection is still there after each move. By test below.
- Memory: open `pic_programmer`, split Board | 3D, drag the share to 0.3, quit, relaunch: the project opens split, 0.3, Board | 3D. Open a second project (single): its view is single; switch tabs: each keeps its own.
- Probing: in Schematic | Board select U3's symbol: the board half selects the footprint U3, centres on it and flashes it; in Board | 3D click a footprint in the 3D half: the board half selects and centres it; in Schematic | 3D select U3: the 3D half highlights the footprint (no camera move).
- Tests (each broken once by hand before it is committed):
  - `a_selection_in_one_half_selects_and_centres_the_other_without_moving_focus` (kind: logic, hand-computed: U3's symbol maps to its footprint in `pic_programmer`; the board half's camera centre is within 1 pt of the footprint's bounds centre): two pairs, Schematic | Board and Board | 3D. Break: remove the `follow` generalisation for the Board receiver.
  - `a_pick_in_the_3d_half_probes_the_other_half` (pins "pick_3d does not set probe_other"): Break: remove the line.
  - `moving_focus_does_not_repeat_the_probe_or_lose_the_selection` (pins the `set_view` trap): select, move focus, the receiver's camera is unchanged by the focus move and `s.selected` is equal before and after. Break: let `set_view` probe again.
  - `each_open_project_keeps_its_own_split` (extends `tab_state_tests.rs`; kind: bug that happened, the shared flag): Break: classify `split` as `Window`.
  - `the_remembered_split_round_trips_and_is_ignored_when_a_view_is_missing` (guards a file Kelvin writes; hand-computed JSON): write, read, restore; a record for Schematic | Board on a project with no schematic restores nothing and leaves the file as it was; unknown keys are kept. Break: restore without the availability check.
  - `a_chord_for_a_half_that_does_not_exist_does_nothing_quietly` (hand-computed): single view, `FocusRightHalf`: no toast, no state change.

## Out of scope

- A split of Gerber, Footprint or Symbol. Remembering which docks were open per split beyond W5B's `docks.split`. Restoring the camera of each half (cameras are not saved for single views either). A second window: W5D.

## Owner decisions

- **Chords for moving between halves.** Recommendation: `Cmd+Alt+Left` and `Cmd+Alt+Right`. Default if no answer: these, after the conflict test.

## Dropped

None.
