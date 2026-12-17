# Setup handler integrity, 2026-12-16

The seven handler defects of [setup.md](setup.md) have fixes on `v02`. **Nothing was compiled or run.** `rustfmt --edition 2024 --emit stdout` parsed `core/setup.rs` and `core/setup/*.rs`, which shows syntax only. All fixes refuse at the command boundary or correct a read; no serializer changed, and `settings/bom_settings.rs` and `core/pcb_zone_create.rs` are untouched.

KiCad paths below are in the 10.0.8 source.

## Fixes

| # | Defect | Fix | Evidence |
|---|---|---|---|
| 1 | A BOM preset without columns is saved in a form nothing can load, and the whole list then reads as empty | `bom_presets.set` requires a non-empty `fields_ordered` list, in lists and in `bom_settings`. A list equal to what the query shows is not written. An unreadable stored list can only be replaced by a list that names every stored preset | `common/settings/bom_settings.cpp:76-104` omits the empty list and requires it on load. `common/settings/json_settings.cpp:141-150` skips the unreadable parameter |
| 2 | Hatch angle, smoothing value and island area are stored outside what the query loads | Smoothing value: refused outside 0 to 1. Island area: a change outside 0 to 1000000 is refused. Angle: no limit. The query now loads angle and area as stored | `pcbnew/board_design_settings.cpp:904` and `:992` are `PARAM_LAMBDA` without limits; `:918` is a `PARAM<double>` limited to 0 to 1 |
| 3 | Text offset and label size ratios outside 0 to 2 are stored and load as the default | Refused | `eeschema/schematic_settings.cpp:130-135` limits both to 0 to 2 |
| 4 | Zone border style 3 gives a new zone no hatch | A change to 3 is refused. A stored 3 stays, and new zones still save `none` | `pcb_io_kicad_sexpr.cpp:2902-2908` writes the invisible style as `none`; `panel_zone_properties.cpp:384-388` offers only 0, 1, 2 |
| 5 | A non-string tuning profile `type` becomes `single` | Refused. Absent or null is still `single`. A non-boolean `enable_time_domain_tuning`, which became `false`, is refused too | `setup/tuning.rs` |
| 6 | The corner radius percentage error says nanometres | The message says whole number of percent. Accepted values are unchanged | `setup/board_rules.rs` |
| 7 | Unknown nested fields are dropped; a non-boolean `match_all` becomes `true` | Refused, with the path and the accepted names. Absent or null `match_all` is still `true` | See below |

Unknown fields are now refused in `teardrops.set`, `tuning_patterns.set`, `component_classes.set`, `tuning_profiles.set`, `bom_presets.set`, `viewports_2d.set`, `viewports_3d.set`, `layer_presets.set`, `field_name_templates.set`, `bus_aliases.set` and `zone_hatch_offsets.set`. Each accepted set includes every key its setup query returns, for example `name` in a hatch offset row. `prefer_zone_connection` on `track` is still accepted and ignored.

Also fixed, found on the same path: a `dimension_arrow_length` or `dimension_extension_offset` outside 32 bits was stored whole and loaded truncated. It is now refused.

In-tree senders were read against the new rules: the app Setup pages, Symbol Fields Table, viewport and layer preset panels, scenes, `plugins/src/setup.js` section names, and existing tests. None sends a refused form. That is a source reading, not a run.

## Behaviour changes and caveats

- A script that sent a misspelled or extra nested key got success before and gets an error now.
- With an unreadable stored BOM list, `bom_presets: []` succeeds and changes nothing, because it equals what the query shows. To delete such presets, first write a list with all their names, then `[]`.
- That repair replaces the unreadable presets with what the caller sends. The query cannot show their other settings. A stored entry without a name can only be repaired in the file.
- KiCad itself would drop the unreadable list on its next save. Kelvin keeps it. No file that Kelvin writes changes format.
- An unchanged BOM list keeps extra stored keys that KiCad ignores. An absent list key is no longer added when the caller sends `[]`.
- An unreadable stored `bom_fmt_settings` still reads as CSV, and writing the page back stores CSV. An out-of-range stored ratio, length or smoothing value still reads as its default, and writing the page back stores the default. Both follow KiCad's load and save.
- `tuning_profiles.set` and `component_classes.set` still replace their whole stored list, so extra keys in the file are lost on a real edit.
- The angle is now accepted beyond -180 to 180, and its description no longer states that range.
- The Setup dialog will now show an error for a smoothing amount above 1, an island area above the limit, or a text ratio above 200 %.
- A few argument descriptions are longer. Watch the search reply budget test.

## Tests

New file `core/setup/integrity_tests.rs` (`tests.rs` is at 981 lines). Three helpers in `projection_tests.rs` became `pub(super)`. Every refusal asserts that the project is unchanged, and accepted values are saved and reopened.

Each mutation is one change to the code under test. Apply it, see the named test fail, restore it. None has been run.

| Test | Mutation that must make it fail |
|---|---|
| `a_bom_preset_without_columns_is_refused_because_it_cannot_be_loaded_again` | `bom_presets.rs`: remove `.filter(\|columns\| !columns.is_empty())` |
| `a_stored_bom_preset_that_cannot_be_read_is_not_erased_by_writing_the_page_back` | `replacement`: remove the `list.filter(..)` comparison. Separately, make the `!entries.iter().all(..)` condition `false` |
| `a_misspelled_or_mistyped_nested_field_is_refused_instead_of_dropped` | `tuning.rs`: delete the `refuse_unknown(track, ..)` line |
| `what_the_strict_handlers_accept_is_the_same_after_save_reload_and_write_back` | `hatch.rs`: remove `"name"` from the accepted keys |
| `a_zone_default_the_project_cannot_load_is_refused_and_one_kicad_loads_reads_back` | `defaults.rs`: give the angle `Some((-180.0, 180.0))`. Separately, delete the `Bounded`/`Real` range check |
| `a_new_invisible_zone_border_is_refused_and_a_stored_one_is_kept` | `defaults.rs`: delete the border style check |
| `a_text_ratio_that_kicad_would_drop_is_refused_and_its_limits_survive_a_reload` | `check_ratio`: return `Ok(value)` for every value |

## Windows run

```sh
export CARGO_TARGET_DIR=C:/kelvin-build/target-<lane> KICAD_CLI=D:/KiCad/bin/kicad-cli.exe
export TMP=C:/kelvin-build/tmp-<lane> TEMP=C:/kelvin-build/tmp-<lane>
cargo check --workspace --all-targets
cargo te setup::
cargo te units::
cargo te ax::tests
cargo te every_argument
cargo te search
cargo test -p kelvin-ax a_search_reply
cargo test -p kelvin-plugins setup
cargo build --bin kelvin-app
cargo test -p kelvin-app setup
cargo test -p kelvin-app fields_table
cargo test -p kelvin-app palette
cargo test -p kelvin-app the_bom_form
cargo xtask comments
cargo xtask file-size
cargo xtask dup-fn
cargo xtask test-bar
cargo xtask swallow
```
