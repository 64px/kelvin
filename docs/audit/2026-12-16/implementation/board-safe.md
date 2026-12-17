# Board handlers: silently ignored and unchecked input

## State

Edited in the shared `v02` checkout, uncommitted. Source and tests are written. Nothing was built or run: `rustfmt --check` parsed each touched file without a syntax error, which proves no more than that.

This replaces the behaviour rows of `board.md` for the operations below.

| Operation | Before | Now |
| --- | --- | --- |
| `footprint.set_properties` `models` | Any opacity, any file name | Same parser as `board.set_footprint_models`: opacity 0 to 1, line breaks and tabs removed, backslashes become slashes |
| `board.set_footprint_models` | A non-boolean `show` became true; a second selected footprint was dropped | Both refused. Ids that are no footprint are still passed over |
| `board.fanout` `pads` | `U1.3` or a pad id; a name shared by two footprints took both | `U1.3`, `U1:3` or a pad id; a name that two footprints answer to is refused; absent names are still refused |
| `board.set_page_settings` | `width`, `height` ignored without `paper: "User"`; `portrait` ignored with it | Size applies to User paper, chosen now or already set, and is refused on other paper. `portrait` is refused when it contradicts a User size in the same call. `portrait` alone still swaps a present User page |
| `board.edit_zone` `placement_source` | Ignored without `placement`, or with `none` | A non-empty source is refused there. An empty one still passes, which the rule area dialog sends |
| `board.generate_rule_areas` | Unknown sheet, class or group names skipped | Refused, and nothing is generated |

The app dialogs that call these commands were read: page settings sends a size only with `User` and `portrait` only without it, the rule area dialog sends an empty source with `none`, the models panel already limits opacity to 0 to 1, and the multichannel dialog sends keys from `board.rule_area_sources`. No UI file changed.

## Proof for the parent

1. `cargo check --workspace --all-targets`.
2. `cargo te` (the new and neighbouring tests are below), then `cargo test -p kelvin-ax` (argument text feeds search ranking and reply budgets) and `cargo test -p kelvin-app` for the four dialogs.
3. `cargo xtask comments`, `file-size`, `dup-fn`, `test-bar`, `dead-pub`.

Each new test must fail under its mutation. None has been run either way.

| Test | Mutation that must fail it |
| --- | --- |
| `library_models_take_the_opacity_range_and_file_name_cleanup_of_board_models` | In `parse_model`, use `filename.to_string()` instead of `clean_filename(filename)` |
| `set_footprint_models_refuses_two_footprints_instead_of_editing_one_of_them` | Delete the `chosen.next().is_some()` block in `set_footprint_models` |
| `a_pad_is_named_as_in_routing_and_a_name_of_two_footprints_is_refused` | Drop `\|\| *wanted == alias` in `pads_of`; separately, change `named.len() > 1` to `> 2` |
| `a_page_size_or_orientation_that_cannot_take_effect_is_refused` | Remove `.filter(\|_\| !user)` and its `return`; separately, delete the `portrait` contradiction check |
| `a_placement_source_that_would_be_dropped_is_refused` | Delete the `sourced` check in `edit_zones` |
| `a_rule_area_source_that_is_not_listed_is_refused_and_nothing_is_generated` | Delete the `missing` loop in `generate_rule_areas` |

Existing tests that cover the accepted paths: `set_footprint_models_replaces_the_list_*`, `the_pad_scope_limits_the_work_*`, `the_board_page_settings_set_the_paper_*`, and the `board.generate_rule_areas` tests in `pcb_multichannel_tests.rs`.

## Limits

- `schematic.set_page_settings` ignores `width` and `height` without `paper: "User"` in the same way. It is not a board handler.
- `board.edit_zone`: `placement` without a source still clears the stored source, as documented. Keepout and placement arguments on a copper zone are still ignored.
- `route.place_via` still ignores `type` and `layer` in the cases `board.md` lists; this follows the router's via toggle.
- Model objects still accept unknown keys, such as `offset_mm`.
- Routing anchors still take `REF:PIN` only on a direct engine call; the dot form is rewritten by the agent layer.
- JSON arguments still publish the schema `{}`.
