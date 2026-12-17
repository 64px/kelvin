# Board operation arguments: the 66 operations of `access-1216/board.jsonl`

## State

All 66 operations are edited in the shared `v02` checkout, uncommitted. Only `ArgDef` tables, their text constants, and command and query descriptions changed, in `crates/engine/src/core`. No handler, default, `.values()` list or persisted format changed. One table entry was removed: the second copy of `protection` on `board.edit_tracks_and_vias`.

Checked on the Mac, from source only:

| Check | Result |
| --- | --- |
| `opus/extract_ops.py` and the argument rules of `opus/op_signals.py` (unit, enum prose, JSON shape, omission, UI wording), one argument at a time | 0 findings on the 598 arguments of the 66 operations |
| `rustfmt --check` parse of each edited file (formatting differences ignored) | no syntax errors |
| Build, tests, gates | not run; the parent runs them on Windows |

`opus/op_signals.py` reports one finding for each rule and operation, so the run above feeds it each argument alone. Its non-argument signals (examples in `reference.rs`, output schemas, search needs) are outside this group.

## Exceptions

| ID | Argument | Why it stays without an enum or schema |
| --- | --- | --- |
| `OP:board.import_graphics` | `units` | The handler matches `Inches`, `Feet`, `Millimeters`, `Centimeter`, `Mils` with `eq_ignore_ascii_case` (`pcb_import_graphics.rs`, `dxf_units`) and reads it for DXF only. `.values()` is case-sensitive and would refuse accepted calls. The text now says the match ignores case. |
| All `ArgKind::Json` arguments of these operations | `files`, `models`, `near`, `nets`, `intent_overrides`, `region_mm`, `keep_regions_mm`, `unlock_regions_mm`, `hatch_offsets`, `private_layers`, `custom_layers`, `net_tie_pad_groups`, `jumper_pad_groups`, `filter`, `layers`, `construction`, `pads`, `package`, the nullable overrides | The published schema is still `{}`. The shape is stated in the description only; a typed schema needs a new `ArgKind`, which is outside this group. |

## Wrong or missing statements found beyond the audit

| Operation | Old text | What the handler does |
| --- | --- | --- |
| `board.route` | pad written `R4.1`, `U7.3` | `parse_anchor` accepts only `REF:PIN`. The agent layer rewrites the dot form (`ax/edit.rs`, `pad_anchor`); a direct engine call refuses it. |
| `board.edit_tracks_and_vias` | `protection` declared twice | One argument. |
| `footprint.new` | package types without `dip` | `dip` is accepted. |
| `board.set_page_settings` | `width`, `height` | Read only when the same call has `paper: "User"`; out-of-range values are clamped. |
| `board.edit_zone` | `placement_source` | `placement` without a source clears the stored source. |
| `board.net_inspector` | two "keep" switches | The defaults drop nets without pads and `UNCONNECTED-(` nets. |
| `board.set_footprint_models` | "The footprint to edit" (a list) | Only the first footprint id is edited. |
| `board.add_footprint_field` | `field`: "identifier of the new field" | It is the new uuid of the field's text item. |
| `route.place_via` | `type`, `layer` | Both are ignored without a route in progress, and when a via already ends the head. |
| `board.generate_rule_areas` | three optional lists | With none given, or with unknown names, nothing is generated and no error is returned. |

## Seen, not changed (behavior)

- `footprint.set_properties` does not range-check model `opacity` and does not clean the model file name; `board.set_footprint_models` does both.
- `board.fanout` `pads` compares `REF.NUMBER` (dot), while routing anchors parse `REF:PIN`.

## Proof for the parent

1. `cargo check --workspace --all-targets`, then `cargo te` and `cargo test -p kelvin-ax`. Watch `a_search_reply_gives_one_signature_line_per_hit_and_detail_stays_within_its_budget` and the search-needs checks: description text feeds both ranking and reply size.
2. `cargo xtask comments`, `cargo xtask file-size`. `pcb_select_point.rs` keeps its allowed 1,056 lines.
3. Re-run the inventory in `docs/audit/2026-12-16/README.md` and compare the argument signals for these 66 ids.

Suggested tests, each with the one-line mutation that must make it fail. None is written here.

| Test | Mutation |
| --- | --- |
| Argument names are unique in every `COMMANDS`, `QUERIES` and `ROUTE_STEPS` table | Add the second `protection` line back. |
| Each JSON example in these descriptions passes `Args::parse` for its operation; run `footprint.new` with the `pads` and `package` examples on a temporary library | Rename a key in one example, for example `drill` to `drill_mm` in the connector package. |
| `board.route` with `{"from":"P1:1","to":"P2:1"}` through `Engine::apply_batch` routes | Make `parse_anchor` split on `.` instead of `:`. |
| `board.set_page_settings` with `width` and no `paper` leaves the page unchanged | Apply `width` outside the `paper` branch of `set_page_settings`. |
| `board.edit_zone` with `placement: "sheet"` and no `placement_source` stores an empty source | Keep the old source in `edit_zones` when the argument is absent. |
