# Fills use the open project (R2-01)

State: implemented in the shared v02 tree. Not compiled, not tested. `rustfmt` parses the changed files.

## Cause

The fill entry points for live boards took the open rules text but read `<board>.kicad_pro` from disk. DRC read the open project. Clearance tightened through `do {setup}` held the save, and `zone.fill` rebuilt the old gap. A rule change also marked no pour, so auto refill had nothing to do.

`zone.fill_selected`, `zone.fill_dirty` and the stitching refill also read the saved rules file.

## Reproduction

```sh
python3 -I -B docs/audit/2026-12-16/sweeps/live_project.py <binary> <empty out dir>
```

Offline, settings and board under the out dir, no KiCad program, no stock library. The gap is the distance from a foreign via to the filled polygon in the saved board file.

On `$HOME/kelvin-build/tmp-tokens16/first-checked` (observed):

| Step | persisted | saved gap |
| --- | --- | --- |
| `zone.fill` | true | 0.5 mm |
| `do {setup: {constraints: {min_clearance_mm: 1.5}}, save: true}` | false | 0.5 mm |
| `do {code: zone.fill, save: true}` | false, `changes: none` | 0.5 mm |

It prints `reproduces: true`. A fixed binary should print `false`, with the second step persisted at 1.5 mm or more. That result is predicted, not observed.

## Behaviour now

| Path | Project settings | Rules text |
| --- | --- | --- |
| `zone.fill`, cleanup refill | open, including changes staged earlier in the same batch | open |
| `zone.fill_selected`, `zone.fill_dirty` | open (was disk) | open (was disk) |
| Agent auto refill | open (was disk) | open |
| DRC with refill, app background fill | open (was disk) | open |
| Autoroute, repair, verification, ladder, fanout, route draft refills | open or routing snapshot (was disk) | routing snapshot |
| Via stitching refill | open (was disk) | open (was disk) |
| File entry points (`fill_board_zones`, CLI jobs, panel, xtask) | saved files, unchanged | saved files |

The three `fill_board_zones*_with_progress` functions now take `Option<&ProjectFile>`. A new live caller cannot fall back to disk by omission. With no open project the fill uses KiCad's defaults, as DRC does.

A change now marks every filled zone as stale when it alters one of these:

- minimum clearance, connection width, track width, copper edge or hole clearance, spoke count, max error, external fillets
- a board net's effective class name, clearance or differential pair gap
- component class settings, custom rules text, enabled copper layers, per-layer zone offsets

Agent runs, `do {setup}` included, then refill those zones in the same undo step. Hand edits and `do {plan}` edit steps only mark them, so checks say `may_be_stale` until a fill. Silk, severity and title block changes mark nothing. Auto refill skips unfilled zones, keepouts and teardrops.

## Integration for do/setup

No code change is needed for the refill: `do {setup}` runs through `execute`, which keeps `auto_refill` on. To verify after the build:

1. `do {setup}` still reports `approval: exact_setup` when the same run also changes zones.
2. The reply now carries `zone fill: refilled N in this step` under `changed`. Check the brief setup reply keeps or drops it as intended.
3. A setup tightening that leaves a real pad or track error still holds with `new_error`.

Outside the files changed here:

- `crates/plugins/src/export/fab.rs` exports from a copy of the saved folder with the open board written over it. Unsaved project settings are not in that copy, so its zone check before plotting reads the saved `.kicad_pro`. A saved design is unaffected.
- `crates/plugins/src/stitch.rs` passes `rules: None` to the stitch plan. The plan does not fill, so this change does not affect it.

## Tests

In `crates/engine/src/core/pcb_zone_damage_tests.rs`. Each board has a saved `{}` project and a foreign via inside a pour.

| Test | Break | Expected red |
| --- | --- | --- |
| `an_agent_rule_change_refills_the_pour_before_anything_is_saved` | drop `settings_damage` in `refill_damaged` | all three cases |
| | drop it in `extend_draft_until` | the in-run stale assert |
| | pass `None` as project in `refill_damaged` | constraint, net class |
| | drop the net class list from `fill_settings` | net class |
| | drop the rules text comparison | custom rule |
| `every_explicit_fill_uses_the_unsaved_project_settings` | pass `None` in `fill_zones` | fill |
| | pass `None` in `fill_indices` | fill selected, fill dirty |
| | drop `settings_damage` in `apply_with` | dirty count |
| `drc_refill_and_background_fill_use_the_unsaved_project_settings` | pass `None` in `checks.rs` or `zone_fill_job.rs` | the matching board |
| `a_silk_rule_fills_nothing_and_a_copper_rule_leaves_an_unfilled_zone_unfilled` | make `settings_damage` ignore `changed` | silk assert |

The mutations are unrun.

Run `cargo te` for `pcb_zone_damage`, `pcb_zone_tools`, `draft`, `pcb_route_verify` and `stitch`, then the `kelvin-plugins` `refill_tests`, then the reproduction.

## Limits

- Routing and stitch refills have no new test. The function signatures force an argument, not the right one.
- `.kicad_prl` (the prototype zone fill switch) is still read from disk.
- Undo of a rule change marks nothing. A change reverted within one run can leave a `may_be_stale` mark.
- Board minimums for vias and holes mark nothing, since they move no existing copper.
- With app auto refill on, a Board Setup change now leads to `zone.fill_dirty`, which also fills unfilled zones, as it does after any dirtying edit.
- A settings change refills every filled zone, so the cost is one full fill. Not timed.
- The KiCad oracle for zones uses the file entry points, which are unchanged. No gate has run.
