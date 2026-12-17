# Stale pours (Opus journeys finding 2)

State: implemented in the shared v02 tree. Not built, not tested. `rustfmt` parses the five edited files; nothing has type-checked them.

## Behaviour

An agent script (`do {code}`, script steps of `do {plan}`, attached `execute`) now refills, at the end of the run, the pours that its own edits damaged. The refill is part of the same draft, so it shares the edit's undo step, shows in a preview, travels with a parked proposal and is taken back with a cancelled run. The save gate then checks the live board that the save writes. No check refills behind a save.

The reply lists `zone fill: refilled after this edit, in the same undo step: <zone> (<net>)` under `changed`.

| Case | Result |
| --- | --- |
| Zone was filled, the run damaged it | refilled |
| Zone unfilled (`zone.unfill`, new or cut zone, keepout, teardrop) | left alone |
| Run changes nothing in total, or only reads | no fill |
| Damaged only before this run (app or legacy edit) | left alone, check says `may_be_stale` |
| Run already ended with `zone.fill`, or the router refilled | no second fill |
| Refill refused or not converged | no zone changes, warning names the zones |
| Cancel during the refill | the whole run is refused, nothing applies |
| Time limit during the refill | edit stays, warning says to run `zone.fill_dirty` |
| Plugin run, run started by the user | no automatic fill; plugins keep their own `refill` choice |

Checks that see a filled, damaged zone report `coverage.zones: "may_be_stale"` and `coverage.refill: "zone.fill_dirty"`. It reaches `do` replies through `verify.drc.coverage`. The gate's holds are unchanged.

To support this, `dirty_zones` is now cleared by an explicit `zone.fill`, an autoroute that refilled, `zone.fill_dirty`, `zone.unfill` and the app's background fill. KiCad keeps its set after a full fill; the only difference is a skipped refill of a zone that is already current.

## Files

- `crates/engine/src/core/draft.rs`: per-run damaged set, `refill_damaged`, one test.
- `crates/engine/src/core/engine_apply.rs`: `settle_filled`.
- `crates/engine/src/core/mod.rs`: two export lines.
- `crates/engine/src/ax/check.rs`: `coverage.refill`, `may_be_stale`.
- `crates/plugins/src/run.rs`: the refill call, `Script::refill`, three tests. The `unchanged_edit` change is preserved.
- `crates/plugins/src/invoke.rs` (outside the owned paths): `refill: false`, one line.

## Limits

- Damage is KiCad's bounding box test. An item outside a zone's outline box but within its clearance does not mark it. A net class, rule or setup change marks nothing. The gate still checks the fill as it is, so it holds; `zone.fill` clears it.
- The refill reads the saved project file's settings with the open rules text, as `zone.fill` does.
- `kelvin.drc()` in the middle of an editing script still sees the old fill.
- `edit` tool calls, `do {plan}` edit steps, `do {plugin}` and `do {setup}` do not refill. Their checks carry the evidence, except inside `kelvin.drc` with options (`reads.rs` builds that coverage itself).
- The evidence can be a false positive: undo of an edit that was not refilled leaves the mark. A false negative: undo of a refill that also cleared an older mark.
- With checkpoints, the refill lands in the last undo step only.
- A route that returns `continue_id` without refilling, after an earlier edit in the same script damaged a pour, gets a refill that invalidates the id.
- The first check after evidence appears or clears has no `since_previous`, because the receipt compares coverage.
- Cost is one subset fill per editing run that damaged a filled zone. Not measured.

## For the parent to verify

1. `cargo te` for `refill_tests` (kelvin-plugins) and `a_check_says_a_pour_may_be_stale_until_it_is_filled_again` (engine).
2. Break `refill_damaged` with an early `return Ok(Refill::default())`; the first and third `refill_tests` must fail.
3. Existing tests at risk: `kelvin-plugins` tests on the `ZONES` board and `try_copper`, `pcb_zone_tools`, app `board_display_tests` and `zone_fill_tests`, `kelvin` `replay` gate tests (`attack3_a_lower_zone_clearance_does_not_hide_a_new_error` especially).
4. `python3 -I -B docs/audit/2026-12-16/opus-journeys/findings.py <binary> <out> stale_fill` should print `reproduces: false`, with only the courtyard error left.
5. Time one move-and-save on a large poured board.
6. `crates/ax/src/ax/shell.rs` (not owned) could say in one sentence that agent scripts refill the pours they damage.
