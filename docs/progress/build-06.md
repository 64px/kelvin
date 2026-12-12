# 06 · Drag selected vias together

The audit recorded zero successful groups in six attempts. Reversing the selection left both vias in place. The old unit test expected only the first via to move.

The manual command checks every UUID before RouterTool clears the first lock. The router dispatches the group to MultiDragger. The snapped start via leads the move. Each joint supplies its traces across the layer stack. A shared trace translates once. Every mode checks the whole branch before one commit. A blocked exit discards the branch. Free-angle groups, mixed item types, locked items, stacked joints with another via or pad, and one-ended arc fanouts are refused. This path does not shove unselected copper. Mode 0 keeps KiCad log replay.

The 71-checkout scan found no overlap. A separate scan found none for core/route_steps.rs, where the lock check must precede dispatch. The two endpoint items and nine via fixture items matched the audit geometry, nets and UUIDs. Rustfmt parsed all six Rust files and git diff --check passed. No Mac build. PC results pending.

On the batch seat run `blaze test -p kelvin-engine --lib drag`. For red, remove `via_group ||` from Router::start_dragging_set and repeat. Restore it. Change `line.line.move_by(delta)` to `line.line.move_by(V2::ZERO)` to break the shared trace. Restore it. Replace the final collision check in ViaGroup::place with `Some(moved)` to expose a blocked exit. Restore it. Remove the group preflight in route_steps::drag to expose the locked-first selection. Restore it and rerun the full drag filter.

Run `python3 docs/audit/2026-12-12/routing.py --kelvin "$KELVIN_BIN"` with the owner’s audit files. Inspect all 18 lines. In each mode the single control must save [20, 22, 20] mm and both orders must save [20, 22, 22] mm. Check the preview, reopened exits, cancellation, one Undo and inner-layer assertions in the Rust cases. App interaction belongs to 16.
