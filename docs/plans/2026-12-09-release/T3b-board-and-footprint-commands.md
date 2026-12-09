# T3b Command repairs: board and footprint editors

| | |
| --- | --- |
| Track | Tools and the hand |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group T-C (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Ember 1.1: every row has its guard and its sentence; the arms are written in the same style as the 120 lines already in `enable.rs`. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group T-C (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 |
| Size | S, about 240 changed lines including tests |
| Depends on | T3a (appends to the same `match` in `palette/enable.rs`) |
| Blocks | T3c, T3d |
| Owns | `crates/app/src/shell/palette/enable.rs` (append), `crates/app/src/shell/tools/draw.rs` (three small public predicates), `shell/tools/mod.rs` (re-export `draw_tool` is already there; no change expected), `shell/command_repairs_tests.rs` (append, created by T3a) |
| Shares | `enable.rs` with T3a, T3c, T3d (append only, in that order). |

## Outcome

- The 30 inner-layer switch commands (`Switch to Inner Layer 1` to `30`) are greyed with "The board has no such inner layer." when the board has fewer copper layers, instead of silently doing nothing.
- While a drawing tool runs, the commands that do not apply to its shape say so: arc posture on a line, line width on a dimension or a via, close outline on a line, dimension arrows on a polygon, delete last point on a tool with no points.
- Swap with fewer than two items selected says "Select two or more items first." (KiCad's own rule), in the palette and the menu.
- Highlight Net and Compare Footprint with Library say "Select a footprint or pad first." / "Select a footprint first." when nothing is selected.

## Findings covered

| Id | Class | One line | Anchor in the live tree |
| --- | --- | --- | --- |
| CMD-0110 to CMD-0139 (30 rows) | PARTIAL | Switch to Inner Layer N silently does nothing on a board with fewer layers | `shell/mod.rs:2503` arm `Action::LayerInner(n)` (`if self.doc.active_layer != layer && self.copper().len() >= usize::from(n) + 2`), rows `keymap.rs:951-980` |
| CMD-0574 | PARTIAL | Swap with 0 or 1 item silently does nothing | `shell/mod.rs:2133-2142` arm `Action::Swap`; `enable.rs` has no arm; the `Action::Command("pcbnew.InteractiveEdit.swap")` path already refuses (`shell/kicad_action.rs`, `"pcbnew.InteractiveEdit.swap" if s.shown_selection().len() < 2`) |
| CMD-0660 | PARTIAL | Switch Arc Posture does nothing for non-arc drawing tools | `shell/tools/draw.rs:861-865` |
| CMD-0661, CMD-0662 | PARTIAL | Increase/Decrease Line Width do nothing for fixed-width shapes | `shell/tools/draw.rs:866`, `Kind::fixed_width` at `:115` |
| CMD-0664 | PARTIAL | Close Outline does nothing unless the tool is an outline tool | `shell/tools/draw.rs:849-854`, `Draw::can_close_outline` at `:222` |
| CMD-0665 | PARTIAL | Switch Dimension Arrows does nothing for dimension kinds other than aligned, orthogonal, radial | `shell/tools/draw.rs:855-859` |
| (f) CMD-0013 | always enabled | Highlight Net with nothing selected | `shell/mod.rs` arm `Action::HighlightNetSelection => self.highlight_net_selection()` |
| (f) CMD-0167 | always enabled | Compare Footprint with Library with nothing selected | arm `Action::DiffFootprint => self.diff_selected_footprint()` |

Rows CMD-0595, CMD-0596 and CMD-0597 (sheet drawing posture, delete last point, close outline) are the schematic's; T3c has them.

## How the code works today

`palette/enable.rs::disabled(s, target)` is one long `match action { ... }` of guarded arms (`Action::X if condition => Some("sentence")`, `_ => None` at the end). Menus and the palette call it; the keyboard path does not (a key on a disabled action runs the action, which returns silently). The draw tool's state is `tools::draw_tool(s) -> Option<&draw::Draw>` (`tools/mod.rs:1133`), `Draw.kind: Kind`. The existing arm for the five draw commands only checks that a drawing tool runs at all:

```rust
Action::DrawArcPosture | Action::DrawWidthUp | Action::DrawWidthDown | Action::DrawDeleteLastPoint | Action::DrawCloseOutline | Action::DrawDimensionArrows if !super::super::tools::drawing_tool(s) => Some("Start a drawing tool first."),
```

and `draw::draw_action` (`draw.rs:840-880`) ends each of the five in an empty arm when the shape does not fit (`Action::DrawCloseOutline => {}`, `Action::DrawArcPosture | Action::RouteSwitchPosture => {}`, `Action::DrawWidthUp | Action::DrawWidthDown if d.kind.fixed_width() => {}`).

`State::copper()` returns the board's copper layer list (`mod.rs:2505` uses `self.copper().len()`).

## Work, in order

Append every arm below to the `match` in `enable.rs`, after the arms of T3a and before `Action::Command(id) => ...`. An arm with a guard that overlaps an earlier arm must come after it; the guards below are exclusive of the existing ones.

1. **Inner layers.** `Action::LayerInner(n) if s.ui.view == View::Board && s.copper().len() < usize::from(n) + 2 => Some("The board has no such inner layer.")`. The sentence has no number because the function returns `&'static str`. In the footprint editor the arm in `mod.rs` also reads `copper()`; give the same guard `matches!(s.ui.view, View::Board | View::Footprint)`.
2. **Swap.** `Action::Swap if s.ui.view != View::Symbol && s.shown_selection().len() < 2 => Some("Select two or more items first.")`. The Symbol view's `lib_item.swap` (pin swap) is a different command; leave it. Match the sentence of `kicad_action::disabled` word for word.
3. **Draw tool predicates.** In `tools/draw.rs` add three `pub fn` on `Draw` that wrap what the arms already test: `has_width(&self) -> bool { !self.kind.fixed_width() }`, `has_arrows(&self) -> bool { matches!(self.kind, Kind::DimAligned | Kind::DimOrthogonal | Kind::DimRadial) }`; `is_arc` and `can_close_outline` and `can_undo_point` exist. Use them in `draw_action` where the conditions are repeated (`d.kind.fixed_width()` becomes `!d.has_width()` and so on) so that the enable arm and the handler cannot drift apart. Decision: predicates on `Draw`, not a second copy of the condition in `enable.rs`.
4. **Draw arms** (each after the existing "Start a drawing tool first." arm):
   - `Action::DrawArcPosture if tools::draw_tool(s).is_some_and(|d| !d.is_arc()) => Some("Only the arc tool has a posture.")`
   - `Action::DrawWidthUp | Action::DrawWidthDown if tools::draw_tool(s).is_some_and(|d| !d.has_width()) => Some("This shape has no line width.")`
   - `Action::DrawCloseOutline if tools::draw_tool(s).is_some_and(|d| !d.can_close_outline()) => Some("Only the polygon, zone and rule area tools have an outline to close.")`
   - `Action::DrawDimensionArrows if tools::draw_tool(s).is_some_and(|d| !d.has_arrows()) => Some("This dimension has no arrows to turn.")`
   - `Action::DrawDeleteLastPoint if tools::draw_tool(s).is_some_and(|d| !d.can_undo_point()) => Some("This tool has no point to delete.")`
   Check the sentences against `docs/polish/glossary.md` (sentence case, full stop).
5. **(f) rows.** `Action::HighlightNetSelection if s.shown_selection().is_empty() => Some("Select a footprint, pad, track or via first.")`; `Action::DiffFootprint if s.selected_footprint().is_none() => Some("Select a footprint first.")` (`selected_footprint()` is the helper `enable.rs` already uses for `EditLibFpInFpEditor`). Read the two handlers first (`highlight_net_selection`, `diff_selected_footprint`) and make the sentence name the item kinds they really accept.

No change to the arms in `mod.rs` or `draw.rs` beyond step 3.

## Proof

Append to `shell/command_repairs_tests.rs`. Use `draw_tests` fixtures of `tools/draw.rs` (`s.run(Action::DrawLine)` starts a tool, see lines near 1283-1307 of that file) and the 2-layer board fixture. Break each guard first.

| Test | What it checks | Kind |
| --- | --- | --- |
| `an_inner_layer_command_of_a_two_layer_board_is_disabled_with_a_reason` | `disabled(Command(LayerInner(1)))` is `Some` on the 2-layer fixture, `None` on a 4-layer board; the arm in `mod.rs` still switches layer on the 4-layer board | pins CMD-0110..0139 |
| `swap_of_one_item_is_disabled` | with 0 and 1 items selected `Some("Select two or more items first.")`, with 2 `None` | pins CMD-0574 |
| `a_drawing_tool_reports_the_commands_that_do_not_fit_its_shape` | table-driven: line tool: arc posture `Some`, width `None`, close outline `Some`, arrows `Some`; arc tool: posture `None`; aligned dimension: width `Some`, arrows `None`; polygon: close outline `None`, arrows `Some`; via: width `Some` | pins CMD-0660..0665; table of hand-written expectations |
| `the_predicates_and_the_handler_agree` | for every `Kind`, if `disabled` says `Some` for the posture, width, close and arrows commands, running the action changes `Draw` not at all (clone `Draw` fields compared before and after) | property over all kinds; guards drift |
| `highlight_net_and_footprint_diff_name_what_to_select` | no selection: both `Some`; footprint selected: both `None` | pins (f) |

Commands: `cargo test -p kelvin-app command_repairs`, `cargo test -p kelvin-app draw`, `cargo xtask comments`. By hand with `--snap` of the board palette scene with the line tool running and the query "arc posture": the row is greyed and shows its reason (judge it against `docs/design-bar.md` section 2: the reason is one sentence).

## Out of scope

- The keyboard path of a disabled action (it stays silent); a toast on a key press is a design question for the owner and not part of the audit.
- Schematic drawing commands (T3c), Zoom and 3D (T3a).
- Align and Distribute dialogs (the engine side is T1c).

## Owner decisions

None.

## Dropped

None. The inner-layer rows are 30 instances of one defect and are one change.
