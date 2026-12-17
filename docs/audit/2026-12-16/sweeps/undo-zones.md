# Stale pours after a zero move and after undo

State: implemented in the shared v02 tree. Not built, not tested. `rustfmt` parses the edited files; nothing has type-checked them.

## The failure

`an_agent_opens_changes_undoes_and_saves_a_demo_project`, line 162: `item_move` with `dx: 0` on a `complex_hierarchy` footprint, then `save`, is refused with `DRC used stale copper`.

Reproduced with a copy of `target-tokens16/debug/kelvin` (built before this change) over MCP, `KELVIN_OFFLINE=1`, scratch `HOME`, on a copy of the demo:

1. The zero move's diff lists the footprint as modified, one teardrop zone removed and one added. Saving is refused.
2. Both moves, both undos, the title change and the title undo ran. The last two saves were still refused as stale.

Two causes:

- The move records the footprint as changed although it is equal. The teardrop rebuild replaces a stored `+12V` teardrop with one of another uuid. Its `item` text has the same net, layer, outline and settings; only the fill differs (KiCad's stored fill has rounded corners, inset about 5 um; the rebuilt fill is the outline). Both were counted as damage to the pours.
- `undo` and `redo` never touched the dirty set.

## Change

| File | Change |
| --- | --- |
| `core/pcb_zone_damage.rs` | A changed item equal to its old self marks nothing. A deleted and a new teardrop zone that are equal apart from uuid and fill mark nothing. |
| `core/runs.rs` | Each undo step holds `Dirty { restore, expect }`. `Entry` moved here from `mod.rs`, which was at 1001 lines before this change. |
| `core/engine_apply.rs` | Apply records the set before and after. Undo and redo restore it. A fill's marks are settled only after the file operations cannot refuse any more. |
| `core/draft.rs` | A commit gives each checkpoint segment its own sets. |
| `core/engine_route.rs` | The interactive route step passes the unchanged set. |

Undo restores the recorded set only when the current set is the one the step left. Otherwise (a fill without its own undo step) it takes the union of the current set, the recorded set and the damage of the undone items. It never drops a mark in that case.

This also closes a hole: undoing a `zone.fill` used to leave the pour marked fresh with the old fill back.

Save, DRC, approval and unsaved-state code are unchanged. `mcp.rs` is unchanged. A zero move still records an undo step and still marks the board unsaved.

## To verify

1. `cargo test -p kelvin-cli --test mcp an_agent_opens_changes_undoes_and_saves_a_demo_project`
2. Engine tests `pcb_zone_damage`, `pcb_zone_tools`, `draft`, `runs_tests`; `kelvin-plugins` refill tests; the `kelvin` `replay` gate tests.

Mutants, one at a time:

| Break | Must fail |
| --- | --- |
| `rebuilt_teardrops` returns an empty set | the MCP test at line 162 |
| Remove the `same_copper(was, now)` skip in `mark` | `undo_and_redo_never_call_a_pour_fresh_...`, "a zero move changes no copper" |
| `restore` leaves `dirty_zones` alone | the same test, "the undone fill leaves the pour stale again" |
| `restore` always takes the recorded set | the same test, last assert |
| `commit_draft` never updates `after` | `each_undo_step_of_a_checkpointed_run_...` |

## Caveats

- The teardrop match compares a parsed zone with a rebuilt one field by field. The parser starts from `Zone::new()` as the teardrop builder does, and the printed text matches, but only the MCP test proves it.
- Deviation from KiCad's `propagateDamage`: KiCad also marks unchanged items and re-created teardrops. The difference shows in which zones `zone.fill_dirty` refills. `docs/deviations.md` has no entry; the orchestrator decides.
- Not changed, seen while reading: a zero move on this board rewrites that teardrop's uuid and fill in the saved file. The interactive route commit (`engine_route.rs`) marks no zone stale.
- `apply_without_undo` of a board edit that is not a fill could leave an older step's `expect` matching. Only the footprint editor calls it, on library footprints.
- `refill.md` lists an undo false positive and false negative under Limits. Both are covered by this change.
