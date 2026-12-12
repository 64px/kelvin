# U4g Gerber viewer

Engineers check layer alignment and clearances on each fabrication export. Pick a layer, measure two points and read the distance on the drawing. Reload in place after a revision. If files moved, locate each one while the last complete drawing stays visible.

U-3 owns before and after pictures, builds and judgment. No grades assigned here.

## Implementation

| Finding | Commit | What U-3 must see |
| --- | --- | --- |
| UI-b4-30 | 5cbd25b8e | Midpoint length follows the unit and camera. The rail shows ΔX and ΔY until Esc. |
| UI-b4-31 | 5cbd25b8e | A failed reload keeps the complete drawing and offers Locate… for each missing basename. |
| UI-b4-34 | 5cbd25b8e | The crosshair stops at the canvas edges, including in diagonal mode. |
| UI-b5-04 | 14b201ba7 | Sketch-all draws the active outlines at 2 pt and other visible layers at 25% opacity. Hidden layers stay hidden. |
| UI-b5-07 | 5cbd25b8e | Undo reveals and flashes the restored row for 1.2 s without a toast. |
| UI-b5-07x | 5cbd25b8e | Undo after Clear All shows the actual file count in the rail for 3 s. |
| UI-b5-11 | 14b201ba7 | A4 and A3 have a border and a paper label. The title block is gone. |
| UI-b5-17 | 14b201ba7 | The persistent Layer colors chip returns the viewer to Kelvin colors. |
| UI-b5-19 | 14b201ba7 | Page choices show dimensions and a check. The disabled reason wraps. The test command is absent. |

## Evidence and remaining work

All 12 scene names resolve in `crates/app/src/shell/scene_table.rs:1588–1742`. No snapshots seen or grades assigned. U-3 records each before and after judgment here and any misses in [below-a.md](u4g/below-a.md).

The headless fixture drops its temporary plots in `gerbview/own_files.rs` after loading. That makes the reload scene exercise real missing paths. The new regression test changes one file and renames another before retrying with the replacement.

The viewer uses the dimensions in `crates/engine/src/drawing_sheet/page_info.rs:58–66`. ANSI A is 8.5×11 in and ANSI B is 11×17 in. The brief's example assigns B's dimensions to A.

U2c supplies scrolling and print controls. U2g supplies mode names. U3c supplies the file failure explanation. No incoming changes were merged. See the [package record](../plans/2026-12-09-release/done/U4g.md) for the shared palette hunk and batch checks.
