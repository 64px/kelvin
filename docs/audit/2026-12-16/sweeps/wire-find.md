# R2-09: `find` rejects wires

State: code and tests written, not compiled, no Rust test run. The script-side change ran in node against a stub host. Root builds.

## Reproduction

`~/kelvin-build/tmp-tokens16/first-checked`, `KELVIN_OFFLINE=1`, on a scratch schematic with a child sheet used twice:

```
$ kelvin ax find --kind wire --project t.kicad_sch
error: bad_argument
target: kind
cause: "unknown variant `wire`, expected one of `part`, `symbol`, ... `field`, `text`"
```

The engine had no `Kind::Wire`. The plugin host already treated `wire` as a schematic kind for permissions (`SCHEMATIC_ONLY` in `crates/plugins/src/reads.rs`), so no host change is needed.

## API

`kelvin.find({kind: "wire"})`. `"wires"` and `kelvin.find("wire", "/A/SIG")` also work.

| | |
| --- | --- |
| Rows | one per wire per sheet instance, in hierarchy order, then file order |
| Default fields | `id`, `sheet`, `x1`, `y1`, `x2`, `y2` |
| Extra fields | `net`, `length`; `fields: "*"` gives both |
| Filters | `net` (glob), `near` with `radius`, `box`; plus `fields`, `limit`, `from` |
| Units | mm, as in every other `find` row. `x1`,`y1` is the stored start, `x2`,`y2` the stored end |
| Identity | `id` is the file's UUID. A shared sheet gives the same `id` once per instance, so `id` plus `sheet` names a row. An edit to the `id` changes every instance |
| `net` | the net on that sheet instance, such as `/A/SIG`. `null` when the wire has none; KiCad's `<NO NET>` placeholder is not passed through |

`near` and `box` measure the segment, not its bounding box. Buses and graphic lines are not wires.

Cost: the netlist is built only when `net` is a filter or a requested field. A plain wire listing reads the screens and nothing else.

## Changes

- `crates/engine/src/ax/find.rs`: `Kind::Wire`, its plural, fields, filters and dispatch. `Filter::keeps_area` is now `pub(super)`.
- `crates/engine/src/ax/find_sch.rs`: `wires`. `pin_nets_of` became `netlisted`, which pins and wires share.
- `crates/plugins/src/prelude.js`: `wire`/`wires` in the kind and plural lists, `net` as the positional filter, `["id", "sheet"]` as the merge identity, `wire.list`-style guesses.
- `crates/plugins/src/reads.rs`: registers the test module only.

## For root

Published kind lists. Add `"wire"`:

1. `crates/ax/src/ax/surface.rs:76`, the `kind` enum.
2. `crates/ax/src/codemode.rs:16`, the "find kinds:" sentence.
3. `crates/plugins/kelvin.d.ts:359`, the `kind` union, and `wires?: Row[]` on the return type.

Items 1 and 2 change the served MCP text, so rerun any byte or hash baseline that covers it.

## Tests

| Test | Proves | Mutation that must fail it |
| --- | --- | --- |
| `contract_wire_rows_cover_every_sheet_instance_in_mm_without_buses_or_graphic_lines` (`engine/src/ax/tests/wires.rs`) | both instances of a shared sheet, mm geometry, no bus or polyline, no `net` by default | delete `if line.layer != LineLayer::Wire { continue; }` |
| `logic_a_wire_net_is_that_of_its_sheet_instance_and_null_where_there_is_none` (same file) | per-instance nets, `null` for a floating wire, hand-computed length 4.5791 mm, `net: "*"` skips the floating wire | delete `&& !name.ends_with(NO_NET)` |
| `logic_box_and_near_measure_the_wire_itself_not_its_bounding_box` (same file) | a box inside a diagonal wire's bounds misses it; near distance 2.1134 mm | delete `\|\| !filter.keeps_area(..)` |
| `contract_a_script_find_of_wires_by_net_keeps_both_instances_of_a_shared_sheet` (`plugins/src/reads_find_tests.rs`) | the script spellings and the two-part identity | drop `\|\| kind === "wire"` from `identityFields` |

Run: `cargo te wires` for the three engine tests, and the plugins test filter `find_tests`.

Observed this session, in node with a stub host running `prelude.js`:

- With the change: both `/A/` and `/B/` rows come back.
- `HEAD` prelude: `wires is neither a kind nor a reference`.
- Identity mutation: only the `/A/` row comes back.

The expected nets `/TOP`, `/A/SIG`, `/B/SIG` and `/<NO NET>` for the floating wire match `schematic.net_navigator` on the old binary. The three engine mutations have not run.

## Gaps

- `kelvin.item(wireId)` and `find({kind: "wire", id})` still return `properties_nm`, in nanometres, without the sheet. The same holds for other schematic items.
- There is no `sheet` filter. Filter the rows on `sheet`.
- `near` matches on coordinates and ignores the sheet, so `near: "R1"` can return wires on other sheets. Pin and label rows behave the same way.
