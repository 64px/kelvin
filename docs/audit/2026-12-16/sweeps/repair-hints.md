# Next-step hints after a held or worse `do`

16 December 2026. Change in `crates/ax/src/do_tool/feedback.rs`, with a two-line `opens` form in `crates/ax/src/ax/reply.rs`. **Not compiled, no test run.** The parent builds.

## The dead ends, reproduced

Pinned Mac CLI (sha256 `d0e40555…1e41`, a copy), offline, isolated `HOME`, `TMPDIR` and settings. Designs from [round 2 Opus](../round2/opus/design.py). No KiCad check ran.

| Case | Old `next` | Problem |
| --- | --- | --- |
| `opamp2`, unrouted build, 14 `unconnected_items` | `drc.local({parts: ['U1']})`, undo | An area check does not run that rule. On `R1` it returned `errors: 0` while 14 were open |
| `opamp2`, `rs485`, finished build, `starved_thermal` | area check, undo | Undo takes back a build that routed 14 of 14 and 16 of 16 |

## What `next` holds now

At most: the render, one area check, three repair reads, undo.

| New rule | Call | Changes the design |
| --- | --- | --- |
| `unconnected_items`, or a route that left connections | `kelvin.board.opens()` | no |
| `starved_thermal` | `kelvin.summary('J1.6')`, up to two pads | no |
| `net_conflict` | `kelvin.summary` of the pad | no |
| `silk_overlap`, `silk_over_copper`, `silk_edge_clearance` on a reference label | `board.tidy_silkscreen` for those refs, `preview: true` | no |
| `pin_not_connected`, `pin_to_pin`, `power_pin_not_driven`, `pin_not_driven` | `kelvin.find({kind: 'pin', ref: 'U1'})` | no |

- References and pads come from the violation's own `items`. No id is made up.
- Errors and parity come first. Warnings get repair reads only when nothing blocks.
- If any check says `not_checked`, `skipped` or `failed_after_the_change`, no repair read is offered. The hold text in `saved` is unchanged, and no hint names `accept`, an exclusion or a severity.
- Area checks are not offered for the 18 whole-board rules that a region check skips. A violation with no part now gets a box check.
- Undo is not offered after a build, a route that laid copper, or 10 or more added items. It is still offered after a small edit.
- The silk preview is not offered when the build's finish already tidied.
- `starved_thermal` swaps the area check for the pad read. The `why` text says when the pour log shows that its own trials failed.

## Probed on the pinned CLI

`opens()`, `summary('J1.6')`, `find` pins of `U1` and the tidy preview all ran. The preview proposed one move for `R1` and both silk warnings were still there afterwards. The new Rust selection code has not run.

## Tests to run

```sh
blaze test -p kelvin-ax do_tool
blaze test -p kelvin-ax hint
```

| New test in `feedback.rs` | One-line break that should fail it (not tried) |
| --- | --- |
| `a_whole_board_rule_is_not_sent_to_an_area_check_that_skips_it` | remove `unconnected_items` from `AREA_BLIND` and its `repairs` arm |
| `each_blocking_rule_gets_its_own_read_and_a_warning_beside_it_gets_none` | drop the `blocking` filter |
| `silk_is_previewed_for_the_named_labels_and_not_again_after_a_build_tidied` | drop the `finish.silk` guard |
| `a_useful_build_is_not_offered_for_undo` | make `built` return `false` |
| `an_untrusted_verdict_gets_no_repair_advice` | make `unsure` `false` |

## Limits

- `next_hints` does not see the save holds. A `moved` hold does not silence the repair reads. Passing the holds in needs a change in `do_tool.rs`.
- The build's own `report.next` and the `hint` text on a `check` rule are unchanged. `unconnected_items` there still says to route "the two items named".
- `opens` is a form for `do` replies only. It has no shell command.
- A hand-written script that adds fewer than 10 items and no route still gets undo.
- A duplicated reference can make `summary` or `find` refuse the name. Its error then asks for `id:UUID`.
- ERC pin hints were not probed on a violating schematic, only on a correct one.
