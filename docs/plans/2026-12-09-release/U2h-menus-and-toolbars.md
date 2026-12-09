# U2h Menus that open where they should, and toolbars that name their tools

| | |
| --- | --- |
| Track | Screens |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group U-2 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5 (design of the grouping and the chip); Ember 1.1 for the strips. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group U-2 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 (opens the pictures) |
| Size | M, about 600 changed lines (placement 100, context grouping 200, strip names 150, popovers 100, tests 50) |
| Depends on | U2b, U0f |
| Blocks | U4a, U4c1 to U4c3, U4d |
| Owns | `crates/app/src/shell/palette/menu.rs:1311 view` and `placement`, `shell/keymap.rs` and `shell/kicad_menu_source.rs` (the groups only, not the items), `shell/board_strip.rs`, `gerbview/strip.rs`, `viewer3d/strip.rs`, `shell/sheet_strip.rs`, `symbol_editor::tool_strip`, `shell/chrome.rs:175 icon_button`, `shell/sheet_pin.rs`, `shell/chooser.rs` popovers |
| Shares | `shell/chrome.rs` with U2a, U2b. |

## Ruling of 2026-12-09: words changed by the window revision

This package was written before the window track was revised to the approved layout. Read it with these changes; nothing else in it changes.

- "Status bar" means the readout rail (W3D): 26 pt, at the bottom of the window between the side panels.
- "Checks card" and "Checks panel" mean the Checks tab of the bottom dock (W3B).
- The History pill is on the rail (W4A).
- A mode chip sits on the rail, left of the last action (W3D).
- The footprint editor's toolbar is docked in the title bar band like the board's tool strip, not in a row of its own (W1A).
- Scene names of the split view are those that W5A registers; the old names stay as aliases.
- There is no second window per editor (W2A to W2C are deleted); a scene that showed one is replaced by a split-view scene.

## Outcome

- A menu opens beside its trigger or the click, never covers the object it acts on, flips at the window edge and scrolls when taller than the window.
- A toolbar names the active tool in a chip, groups its tools with separators, and its overflow menu lists names with icons. A disabled item states why.
- A context menu is KiCad's menu (same items, same order) with separators between task groups, marks on the current values and the reasons for disabled rows; zoom and grid sit in one submenu each.
- Shared part: menus and popovers are lists of the 28 pt row with one gliding hover and 6 pt radius, floating with the shadow of `docs/design-bar.md` section 8 (U0f); the tool strip is the 36 pt strip with its tooltips (ink fill, 26 pt, 450 ms first delay, U2j).

## Findings covered

| Id | Sev | Finding | Scene anchor | Theme |
| --- | --- | --- | --- | --- |
| UI-b0-12 | S1 | Grid menu opens off the bottom of the window | `scene_table.rs:161` `grid-menu` | UIT-24 |
| UI-b0-46 | S3 | Toolbar icons are tiny, unlabelled, and inconsistent in size/family | `scene_table.rs:251` `toolbar-icons-large` | UIT-22 |
| UI-b2-22 | S3 | Footprint libraries panel: unexplained count and icon-only controls | `scene_table.rs:815` `footprint-dimensions` | UIT-22 |
| UI-b2-48 | S1 | Footprint context menu is taller than the window; its last items are clipped off-screen | `scene_table.rs:913` `footprint-context-menu` | UIT-24 |
| UI-b2-50 | S2 | The whole menu bar is hidden behind a "…" overflow button in the floating toolbar | `scene_table.rs:920` `footprint-tools-menu` | UIT-22 |
| UI-b2-57 | S2 | Select Net popover is a bare numbered list floating far from the click, with no search or highlight | `scene_table.rs:939` `draw-via-nets` | UIT-24 |
| UI-b2-124 | S2 | Context menus anchored at the right edge cover the inspector and clip at the status bar; cascades overflow the window | `scene_table.rs:1070` `show-context-menu` | UIT-24 |
| UI-b2-125 | S3 | Zoom submenu lists bare factors (0.13…300.00) with no current-value mark and no % explanation | `scene_table.rs:1071` `context-zoom` | UIT-46 |
| UI-b2-127 | S2 | Symbol Attributes submenu hides the inspector toggle states it duplicates — one orange toggle's label is fully covered | `scene_table.rs:1077` `context-symbol` | UIT-24 |
| UI-b3-02 | S2 | Icon-only toolbars and overflow menus hide the task list | `scene_table.rs:1081` `probe-pin` | UIT-22 |
| UI-b3-06 | S2 | Context menus are 30-item dumps with no search or grouping payoff | `scene_table.rs:1084` `symbol-context-menu` | UIT-46 |
| UI-b3-08 | S2 | The same tool choice exists in the toolbar and again in a menu | `scene_table.rs:1083` `wire-tool-menu` | UIT-46 |
| UI-b3-09 | S2 | Zoom and grid are buried in fixed, unlabelled lists | `scene_table.rs:1085` `symbol-context-zoom` | UIT-46 |
| UI-b4-02 | S2 | Icon-only toolbars force memorisation | `scene_table.rs:1448` `sheet-plain` | UIT-22 |
| UI-b4-20 | S2 | Pin popovers appear far from the pin they edit | `scene_table.rs:1503` `sheet-pin-form` | UIT-24 |
| UI-b6-70 | S2 | Net selector dropdown covers its own label, truncates net names, and disagrees with the field value | `scene_table.rs:2100` `rule-editor-net-selector` | UIT-24 |

### Screens this package must lift

| Scene | Grade | Rank in the fifty worst | What the screen is for | Other packages that lift it |
| --- | --- | --- | --- | --- |
| `footprint-context-menu` | C | 10 | choose footprint context action | U2a |
| `grid-menu` | D | - | Pick a grid size | - |

## How the code works today

- Placement. `shell/palette/menu.rs:1311 view(s, window, anchor)` already clamps the menu into the window (`x = at[0].min(window[0] - menu_width - EDGE).max(EDGE)`, the same for y) and caps the row height to `window[1] - 2*EDGE` (`row_h(&menu.rows, room)`); with an anchor it places at the trigger's bottom edge (+6) and flips left or right by half the window. It does not flip upward and it does not know the selection, so a context menu at the click covers the clicked item; popovers in `shell/sheet_pin.rs` and `chooser.rs` have their own placement. The audit's fault list (`grid-menu`, `footprint-context-menu`, `checks-menu`, `draw-via-nets`) matches this.
- Toolbars. The strips use `icon_button` (`chrome.rs:175`) with `.help(name)` only; the active tool has no label. The "…" overflow is Rune's; its rows show the same icon-only buttons.
- Context menus. `kicad_menu_source.rs` ports KiCad's context menu definitions item for item; the 30-item length is KiCad's. Kelvin cannot drop an item (porting rules).

## Work, in order

1. **One placement function.** `place_popup(anchor: Rect, size: [f32;2], avoid: Option<Rect>, window: [f32;2]) -> [f32;2]`: below the anchor, else above, else beside; moved off `avoid` (the selected object's screen bounds, passed by context menus). `menu.rs` and the two popover files call it. Test with hand-computed rectangles (anchor near the bottom edge, a menu taller than the window: it scrolls).
2. **Grouping, not deleting.** In the menu builder insert separators between the groups KiCad's source already has by action category, and give each of zoom and grid one submenu with a check on the current value. Items stay; order stays. Rows that are disabled call `reason_for_action` (U2b) and show it as a second line.
3. **Names for tools.** `tool_chip(name)` next to the strip's active tool (the chip text is the tool's menu name); separators between groups; the overflow menu shows icon plus name. The strips of the five files get the same helper.
4. **Toolbar duplicates.** Where a context menu repeats a toolbar choice (the audit's UIT-46) the item is kept (KiCad parity); the decision below.
5. **Scenes.** `context-zoom`, `context-footprint-editor-zoom`, `symbol-context-menu`, `symbol-actions-flyout`, `wire-tool-menu`, `draw-menu`, `route-menu`, `via-menu`, `tune-menu`, `route-menu-corners`, `draw-zone*` re-rendered.

## Proof

- Test of `place_popup` (hand-computed): anchor at the bottom edge flips above; a menu taller than the window returns y = EDGE and caps its height; an `avoid` rectangle under the default place moves the menu to its side. Mutation: remove the flip; the first case fails.
- Pictures: `grid-menu`, `footprint-context-menu`, `context-menu`, `show-context-menu`, `context-select`, `draw-via-nets`, `checks-menu`, `toolbar-icons-large`, `board-tools-flyout`, `schematic-tools-flyout`, `plugins-toolbar`, `route-menu`, `symbol-context-menu`. The reviewer sees a menu that does not cover the clicked item, a named active tool, separators between groups, and a reason on disabled rows.

## Out of scope

- Changing which items a KiCad context menu contains (porting rule).
- Toolbar customisation (UI-b5-30x is U4l).
- Keyboard shortcuts text in menus: U3d.

## Owner decisions

1. Drop toolbar duplicates from context menus? Recommendation: no. KiCad users find actions by habit in both places; separators and marks fix the length problem without removing an item.

## Dropped

_None._
