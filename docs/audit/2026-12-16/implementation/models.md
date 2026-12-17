# S-OP-01..04: model queries, model migration, IPC-2581 BOM

Source: `docs/audit/2026-12-16/supplement/recommendations.json`. Nothing here was built or run. `rustc` has not seen these edits, and no test has passed or failed.

## What changed

| Id | State | Change |
| --- | --- | --- |
| S-OP-01 | implemented | `board.model3d` returns a summary by default. New args: `layers` and `detail`. |
| S-OP-02 | implemented | Both migrate commands add `changes: [{reference, old, new}]` to their output, one row for each rewritten model reference. |
| S-OP-03 | implemented | `project.set_ipc2581_bom` is a partial edit. A left-out argument keeps its key, and `""` clears it. |
| S-OP-04 | query kept | `board.unresolved_wrl_references` stays, because the app's load notice calls it (`crates/app/src/dialogs/pcb/migrate_3d_models.rs:76`). Its description now sends agents to `board.migrate_3d_models_missing`. |

### `board.model3d`

- Summary: `units`, `layers` (`layer`, `shapes`, `triangles`, `bbox`, `materials` with `diffuse` and `transparency`, rounded to 4 decimals), `models_total`, `model_files` (`filename`, `count`, first 12 `references`), `model_files_omitted`, `warnings_total`, `warnings` (first 3, 200 characters each).
- `model_files` stops at 2000 bytes. Placement is in the `detail: true` form only. The recommendation asked for placement in the summary, but about 60 footprints of placement would not fit under 6 KB.
- `detail: true` returns the former shape (`units`, `layers[].shapes`, `models`, `warnings`). `layers` filters its layers, not `models`.
- An unknown layer name is an argument error.
- A caller of the old full form must now pass `detail: true`. A search of `crates` and `xtask` found one such caller, the engine test, which is updated. The app does not call this query.
- Example, in `invocation.rs`: `kelvin.query("board.model3d", {detail: true, layers: ["TopCopper"]})`.

### Compatibility

- UI: no file in `crates/app` changed. Its IPC-2581 dialog passes all six arguments, so the project file it writes is the same as before. The app reads no migrate output key.
- `replaced`, `names` and `rewritten` keep their meaning. `changes` is new.
- A direct caller of `project.set_ipc2581_bom` that relied on a left-out argument to clear a key must now pass `""`.
- A left-out key that the project file never had is no longer written as `""`.

Return types are updated in `query_returns.rs` and `change_returns.rs`. No operation was added or removed, so the registry count is the same.

## Tests for the parent to run (PC, `kelvin-engine`)

| Test | Guards |
| --- | --- |
| `the_default_scene_summarizes_each_layer_and_detail_returns_only_the_named_layers` (new) | summary numbers, layer filter in both forms, bad layer name |
| `the_default_scene_stays_under_the_script_reply_cap_on_a_board_with_many_model_files` (new) | under 6144 bytes with 151 model files; listed plus omitted is 151 |
| `the_board_scene_is_in_mm_centred_with_one_shape_set_per_layer` | full form, now with `detail: true` |
| `pcb_migrate_3d_tests` (two tests extended) | exact output with `changes`; the existing undo assertions |
| `a_partial_ipc2581_bom_edit_keeps_the_left_out_columns_and_an_empty_text_clears_one` (rewritten) | partial edit and explicit clear |

Also run the whole `ax::reference` module (invocation, return shapes, search needs). Four descriptions changed, and search ranking reads them, so a search-need test can move.

Per the test rule in `AGENTS.md`, break each new behavior once and see its test fail: return the full form by default, drop the `SUMMARY_MODEL_BYTES` break, skip the `changes.push`, and restore `unwrap_or_default()` in the BOM loop.

## Limits and open proof

- `pic_programmer` was not queried. The 6 KB bound rests on the synthetic test and on arithmetic (at most 10 layers, 2000 bytes of files, 3 warnings), measured as compact JSON.
- The scene is still built in full for the summary, so the reply is smaller but not faster.
- `detail: true` has no size bound. A script should reduce it before returning.
- `do {preview}` of a migrate command lists the footprints that would change, not the old and new names: preview omits command output. For names before the change, use `board.migrate_3d_models_missing`. It lists candidates, which can differ from what `auto_migrate` picks.
- S-OP-04's verify line (no caller left, registry count down by one) is not met. It needs a GUI edit, which was out of scope.
