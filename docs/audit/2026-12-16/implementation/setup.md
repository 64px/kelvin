# Setup operations: argument descriptions, 2026-12-16

Input: `~/kelvin-build/release-exec/access-1216/setup.jsonl`, 24 operations on `v02`. Handlers were read for every argument, including nested JSON, omissions, defaults, units and enum choices. No build, test or GUI run was done on this machine.

## Covered

All 24: `net_classes.set`, `constraints.set`, `predefined_sizes.set`, `teardrops.set`, `tuning_patterns.set`, `mask_paste.set`, `board_formatting.set`, `plot_settings.set`, `component_classes.set`, `board_layers.set`, `board_defaults.set`, `board_stackup.set`, `board_finish.set`, `zone_hatch_offsets.set`, `tuning_profiles.set`, `schematic_formatting.set`, `schematic_annotation.set`, `pin_map.set`, `bom_presets.set`, `viewports_3d.set`, `layer_presets.set`, `viewports_2d.set`, `board_stackup.report`, `tuning_profile.calculate`.

Changes are string literals in `crates/engine/src/core/setup.rs` and `setup/*.rs`, plus `.values()` on `board_finish.set` `finish` and `edge_connector` (the handler already refused every other value).

Statements that were wrong or missing and are now in the descriptions:

- `predefined_sizes.set` and `component_classes.set` empty what is omitted; `net_classes.set` removes all pattern assignments when `patterns` is omitted.
- `board_defaults.set` `dimension_precision` takes 0 to 9, not 0 to 5. `zone_border_display_style` also takes 3.
- `board_layers.set` does remove a layer with items when `delete_items` is true.
- `board_stackup.set` replaces an item's sublayer list.
- `zone_hatch_offsets.set` clears the offset of a listed layer with no `offset`.
- Tuning delays are attoseconds per mm (track, `via_prop_delay`) and attoseconds (via override).
- `bom_settings` is not returned by the setup query.
- `net_classes.set` rounds `wire_width` and `bus_width` to whole mils.

## Words in descriptions that change behavior

Keep these in mind on any later edit:

- `crates/engine/src/ax/units.rs` `measure()` reads argument and command text: `nanometre`, ` nm`, `schematic unit`, `in millimetres`, and lists such as `0 x, 1 y` decide how script values are converted. Schematic lengths therefore say `schematic units (100 nm)` and give ranges in mils.
- `crates/app/src/shell/palette/form.rs` (`is_length`, `unit`, `about_text`) reads `nanometre`, `degrees`, `percent`, and replaces `nanometres` with the user's unit.

A Python copy of `measure()` and of the three form tests, run over the old and new text of the 36 definitions in these files with both side settings: 194 argument descriptions changed, 0 classification differences. This is a copy of the logic, not the Rust code.

## Exceptions

Scanner (`docs/audit/2026-12-16/opus/extract_ops.py`, `op_signals.py`): of the five argument signals, only `SIG-JSON-SHAPELESS` remains, on `constraints.set`, `mask_paste.set`, `board_formatting.set`, `schematic_formatting.set`. The arguments are scalar JSON (number or boolean); the text gives the type, and the regex only accepts list or object wording. Their schema stays `{}` because the handlers read `opt_json`, and changing the kind is handler work. Integer choices (`dimension_units`, `method` and so on) have no schema enum because `.values()` applies to text arguments only.

Handler defects seen and left unchanged (outside this task's ownership of text):

| Where | Behavior |
|---|---|
| `settings/bom_settings.rs:68,88` | `to_json` omits an empty `fields_ordered`, `from_json` requires it. Such a preset cannot be written back, and `setup/bom_presets.rs:22` then reads the whole preset list as empty. |
| `setup/defaults.rs:271` | `zone_hatch_orientation`, `zone_hatch_smoothing_value`, `zone_min_island_area` are not range checked; an outside value is stored and loads as the default. |
| `setup/sch_formatting.rs:205` | Same for `text_offset_ratio` and `label_size_ratio` outside 0 to 2. |
| `core/pcb_zone_create.rs:198` | Border style 3 (invisible in KiCad) gives a new zone no hatch style. |
| `setup/tuning.rs:133` | A non-string profile `type` becomes `single`. |
| `setup/board_rules.rs:166,391` | `corner_radius_percentage` is validated as a length, so its error message says nanometres. |
| `setup/board_rules.rs:158`, `setup/component_classes.rs:79` | Unknown nested fields are ignored; a non-boolean `match_all` becomes true. |

## Effects for the parent to check

- The `finish` and `edge_connector` enums make the palette form show choices instead of a text field.
- Argument descriptions are also the palette form's help text, so those are longer in the UI.
- Description text of the 24 operations grew from 18,869 to 30,146 characters. This enlarges `kelvin mcp --full-tools` `tools/list` and search detail replies. `a_search_reply_gives_one_signature_line_per_hit_and_detail_stays_within_its_budget` (`crates/ax/src/ax/tests.rs:557`) is the budget to watch.
- Some command descriptions gained words, which search ranking reads (`ax/reference.rs`).

## Proof recipes (Windows)

Done here: `rustfmt --emit stdout` parses all 16 edited files; all are under 1,000 lines; code outside string literals is unchanged except the two `.values()` calls.

```sh
export CARGO_TARGET_DIR=C:/kelvin-build/target-<lane> KICAD_CLI=D:/KiCad/bin/kicad-cli.exe
cargo te setup::
cargo te units::
cargo te ax::tests
cargo te every_argument
cargo te search
cargo test -p kelvin-ax a_search_reply
cargo build --bin kelvin-app
cargo test -p kelvin-app palette
cargo xtask comments
```

By hand, on a copy of `pic_programmer`:

1. `board_finish.set {"finish":"nope"}` is refused and lists the allowed values; `{"finish":"ENIG"}` applies.
2. Script: `schematic_formatting.set {"default_text_size": mm(1.524)}` reads back 1524000 nm from the setup query.
3. `constraints.set {"min_clearance": mm(0.2)}` reads back 200000.
4. `predefined_sizes.set {"track_widths":[250000]}` leaves both other lists empty, as the text says.
5. Open the palette form for `tuning_profile.calculate` with the unit set to mm: `width` and `diff_pair_gap` still take millimetres.
