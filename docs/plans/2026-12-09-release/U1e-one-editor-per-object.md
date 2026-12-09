# U1e A properties dialog and the inspector no longer edit the same object at once

| | |
| --- | --- |
| Track | Screens |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group U-1 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5. It decides which surface edits and wires a lock between two shared mechanisms (the inspector and the dialogs). The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group U-1 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 (opens the pictures) |
| Size | M, about 700 changed lines |
| Depends on | U1a (the dialog subject and frame), W3A (it owns the inspector layout), U0f |
| Blocks | U4c1, U4d, U4f |
| Owns | `crates/app/src/shell/inspector.rs` (a `locked` state of `view`, 381), `crates/app/src/shell/inspector/*.rs` (row builders), `crates/app/src/dialogs/mod.rs` (a hook), the `load` and `closed` functions of the properties dialogs in `dialogs/pcb/*.rs` and `dialogs/sch/*.rs` named in the table |
| Shares | `shell/inspector.rs` with W3A (W3A first: it re-lays the inspector; this package adds a banner and a disabled state to what W3A leaves). `dialogs/pcb/*.rs` `load` with U1a (U1a adds `subject`; this package adds the lock call next to it). |

## Outcome

- While a properties dialog for an object is open, the inspector shows that object read-only with one line on top: "Editing in Footprint Properties". The two surfaces never accept edits at once and the values shown never disagree with the committed values.
- When the dialog closes (OK or Cancel) the inspector reflects the result and is editable again.
- The dialogs stay: `E` (and double-click, T2c) opens the dialog a KiCad hand expects; the inspector stays the place to edit one value fast.
- The locked inspector is the reference part itself (its label and field rows, `docs/design-bar.md` section 8 (U0f)); the dialogs it hands over to use `parts::field_row`.

## Findings covered

| Id | Sev | Finding | Scene anchor | Theme |
| --- | --- | --- | --- | --- |
| UI-b0-37 | S2 | Inspector and modal dialog edit the same object at once | `scene_table.rs:220` `zone-properties` | UIT-19 |
| UI-b1-26 | S2 | Text Item Properties duplicates the inspector and clips Position Y | `scene_table.rs:562` `text-item-properties` | UIT-19 |
| UI-b2-43 | S2 | Table Properties dialog duplicates the inspector behind it and edits the header row as if it were data | `scene_table.rs:909` `table-properties` | UIT-19 |
| UI-b2-46 | S2 | Image Properties: dialog Scale 0.5 contradicts inspector Scale 1; greyscale offered twice with two capitalisations | `scene_table.rs:911` `image-properties` | UIT-19 |
| UI-b3-27 | S2 | Pad dialogs duplicate the inspector and disable fields silently | `scene_table.rs:1240` `pad-properties` | UIT-19 |
| UI-b3-30 | ? | (merged into UI-b3-27) | `ui/findings` scene field (no entry of that name in `scene_table.rs`) | UIT-19 |
| UI-b3-32 | S2 | Two editors for one object: inspector vs properties dialog | `scene_table.rs:1275` `track-properties` | UIT-19 |
| UI-b4-23 | S2 | Table Properties repeats the inspector and says Ctrl on macOS | `scene_table.rs:1512` `sch-table-properties` | UIT-19 |

### Screens this package must lift

| Scene | Grade | Rank in the fifty worst | What the screen is for | Other packages that lift it |
| --- | --- | --- | --- | --- |
| `board-footprint-properties` | D | 1 | Edit footprint properties | U1a |
| `table-properties` | C | 45 | edit cell contents and borders | U1a, U3d |
| `table-properties-empty` | C | 46 | fill empty table cells | U1a |

## How the code works today

- The inspector is `shell/inspector.rs:381` `view(s, sel, rows)` with rows built per entry (`entry_row`) and editable cells that write through engine commands. The dialogs are engine forms (`dialogs/pcb/footprint_properties.rs:58` `FOOTPRINT_PROPERTIES`, `board_footprint_properties.rs`, `pad_properties.rs`, `zone_properties.rs`, `rule_area_properties.rs`, `table_properties.rs`, `track_via_properties.rs`, `group_properties.rs`, `design_block_properties.rs`, ...) opened with `selection: true`/`false` and `load: fn(&State, &mut Form)`, closing through `closed: fn(&mut State, &Values)`. A modal dialog scrim covers the right column, but both stay in the tree and the inspector refreshes as the engine state changes.
- Pictures opened by this plan's writer: `board-footprint-properties`: the dialog's Position X 110.49 / Y 78.867 / Orientation 180 / Locked Off, and the inspector behind it showing Position X 110.4900 mm, Y 78.8670 mm, Orientation 180°, Locked: two renderings of the same values with different precision (UIT-40, U2f) and no sign that one is dead. `update-schematic-from-pcb` shows the same engine-form style.
- The examiners' disagreeing values: UI-b2-46 (`image-properties`: dialog Scale 0.5, inspector Scale 1; greyscale offered twice). Whether the two scales are different quantities (a dialog ratio against a pixel scale) or one is wrong is not verified: step 4.
- The examiners' proposals were to delete the duplicate dialogs (UI-b3-32, UI-b2-43, UI-b3-27). They conflict with the design bar's "KiCad's dialogs are the function list" and with `E`/double-click habits (T2c). This package keeps the dialogs.

## Work, in order

1. **The lock.** Add `State.editing: Option<(ItemRef, &'static str /* dialog title */)>` set by the dialog open path when the dialog has a `selection` of exactly one item (the object ids are in `Form.ids`), and cleared by `close`. Reason: the form already knows its ids; no new coupling.
2. **The inspector reads it.** In `inspector::view` (after W3A), when `s.editing` names an object that is in `sel`, draw the rows with `disabled(true)` (the existing disabled state of the rows; U2b gives it its final look) and a one-line banner above them: "Editing in {title}". The banner is `c.ink_muted` on `c.well`, 28 pt. Do not hide the inspector: the user can still read what is selected.
3. **After the dialog.** On OK the engine applies and the inspector reloads as for any edit; on Cancel nothing changed; clear `editing` in both.
4. **Disagreeing values** (UI-b2-46). Open `image-properties` after the change. If the inspector's "Scale" and the dialog's "Scale" are one quantity shown differently, show the same number in both with the same formatting (U2f's formatter); if the dialog is wrong against KiCad (`pcbnew/dialogs/dialog_image_properties.cpp`, `m_scale`), make it right and write the correction into `docs/deviations.md` only if Kelvin differs on purpose. The duplicate greyscale control (UI-b2-46): keep one (the dialog's, because it previews).
5. **Table Properties.** The dialog opens over its own table in the inspector (UI-b2-43, UI-b4-23): the lock covers it. The complaint that the first row is a "header row edited as data": check KiCad's `dialog_table_properties.cpp` (the grid edits cell texts of every row; a table has no header row in the data): if so, drop that part of the finding.
6. **Pad and via dialogs** (UI-b3-27): disabled groups get one hint line saying what enables them (for example "Drill is zero on a surface mount pad"), written next to the group, from the condition the dialog already tests (`shown` in `Dialog`). Do not delete the duplicate dialogs.

## Proof

- Before: `board-footprint-properties`, `zone-properties`, `zone-properties-hatched`, `rule-area-properties`, `table-properties`, `text-item-properties`, `image-properties`, `pad-properties`, `via-properties`: both the dialog and the inspector show editable fields. After: the inspector shows the banner "Editing in ..." and is read-only in each; the values agree.
- Open each of these at `extra dark` once: the banner and the disabled rows are legible.
- Test: `editing_is_set_for_one_selected_object_and_cleared_on_close` (kind 3: a contract between two surfaces). Mutation check: skip the clear on Cancel; the test fails.

## Out of scope

- Deleting the duplicate dialogs (the examiners' long-term proposal): not planned; see the decision below. The inspector's own layout, width and docking: W3A. Number formatting: U2f. The dialog frame: U1a.

## Owner decisions

1. Keep the properties dialogs, lock the inspector (this plan) or delete the dialogs for the objects that the inspector fully covers (the examiners' proposal UI-b3-32)? Recommendation: keep and lock, because `E` and double-click open these dialogs in KiCad and the owner's goal is that a KiCad hand finds everything. Default if no answer: keep and lock.

## Dropped

_None._
