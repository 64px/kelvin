# Pours crowded from outside their outline

State: implemented, not built, not tested. `rustfmt` parses the changed files. It replaces the first limit of [refill.md](refill.md).

## Issue, observed

On `$HOME/kelvin-build/tmp-tokens16/first-checked` (it has the first refill), offline, isolated home. One filled zone with 0.5 mm clearance, one foreign 0.8 mm via.

| Move | After the move | After `zone.fill` |
| --- | --- | --- |
| Via edge 0.2 mm outside the outline | 1 clearance error (actual 0.2000 mm), coverage still `as_filled` | error gone |
| Control: via 4.6 mm outside | no clearance error | |

## Behaviour now

At the end of an agent run, `refill_damaged` derives the damaged pours again from the run's own edits, with each zone's box widened by:

- the largest clearance of the board (design minima, net classes, custom rules, zone and pad overrides) or the largest thermal gap,
- the clearances of items as they were before a delete or change,
- the board's max error, the filler's 500 nm, the zone's minimum thickness and, with external fillets, its corner radius.

A marked pour also marks lower or equal priority pours of other nets that share a copper layer and overlap it, because their fills read its fill.

`dirty_zones` from `engine.apply_batch` (app, `edit`) keeps KiCad's box test. A full fill in the run still settles it. Reads and copper-free edits fill nothing.

One change to draft marking: a footprint change that only moves or restyles silkscreen text or graphics no longer marks a pour. A changed field name or value still does.

## Files

- `crates/engine/src/core/pcb_zone_damage.rs`
- `crates/engine/src/core/pcb_zone_damage_tests.rs` (new)
- `crates/engine/src/core/draft.rs`: `damaged_zones` became `unfilled_edits`, the picker ranges since the last full fill

No shared line changed.

## To verify

1. `cargo te` for `pcb_zone_damage`, then the `kelvin-plugins` `refill_tests`.
2. Mutations that must turn a test red:

| Break | Test |
| --- | --- |
| `zone_reach` returns 0 in the second `mark` | via, pad |
| Pass `None` as rules text in `clearance_reach` | custom rule |
| Drop `.chain(held)` | removed pad with its own clearance |
| Skip the `spreading` loop | lost island |
| `only_silk_differs` returns `false` | silkscreen |

3. The island test rests on the filler's island removal for a subset fill, which I read but did not run.

## Limits

- Paths that never refill (app edits, `edit`, `do {plan}` edit steps, user plugin runs) still miss an outside item: no mark, coverage `as_filled`.
- Setup, net class and rule changes mark nothing.
- A change that only breaks a connection far from a pour, and so strands an island, marks nothing.
- An item over 100 mm from every outline is not considered, even with a larger rule clearance.
- The reach is one board-wide worst case, so a pour can be refilled without changing.
- The reach reads the open project; the fill reads the saved `.kicad_pro`, as before.
- An editing run that changes copper near a pour now builds connectivity and a DRC engine once more before the fill. Not timed, and not interruptible.
