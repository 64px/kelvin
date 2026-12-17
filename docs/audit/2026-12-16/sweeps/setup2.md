# R2-04 setup traps: aliases, class names, small replies

State: edited in the shared `v02` tree, uncommitted. **The Rust edits are not compiled or run** (no builds were allowed); `rustfmt` parses them. `setup.js` ran against the real engine of `first-checked` (sha256 `f05cb5ad…add07a`), offline, with a private `HOME`.

## Changes

| Trap | Change | File |
| --- | --- | --- |
| `min_track_width_mm` refused, with the nm key suggested | Accepted as `min_track_mm`. Also `min_via_annular_width_mm`, `min_copper_edge_clearance_mm` and `min_through_hole_diameter_mm`, which had the same trap. Two spellings that disagree are refused and both are named. | `crates/engine/src/core/setup.rs` |
| Other `<name>_mm` keys (text height, hole clearance and others) still suggest the nm key | The suggestion now ends with "It has no _mm form; check its unit". This is a 4-line edit in the shared `args.rs`. | `crates/engine/src/core/args.rs` |
| `Power` beside `POWER` gave "Netclass name already in use." | `kelvin.setup` refuses first and names `POWER`. It does not update `POWER` by itself, because that could lower its clearance on a save that needs no review. | `crates/plugins/src/setup.js` |
| Found here: `net_classes.merge` **silently created** `Power` beside `POWER` | Refused, naming the existing class. An exact name still wins. | `crates/engine/src/core/setup/net_classes.rs` |
| `replace: true` that only changes a name's case dropped the class's settings | The settings are kept. | `setup.js` |
| A tiny `do {setup}` came back as `detail_bytes` + `result_id` + paging hint | A full result of up to 512 characters is returned inline. | `setup.js` |
| A large constraints reply said only `pages: constraints` | The summary also gives the saved values of the named minima, under the keys sent and in their units. A clamp such as `max_error` shows. | `setup.js` |

Rule review, `exact_setup` and `declarable` are unchanged. No rule is easier to relax.

## Controls

A script loaded the new `setup.js` inside `do {code, preview: true}`, so it used the binary's engine. A harness mirrored the new plugin tests and four existing setup behaviours on the plugin test board.

| Check | Original `setup.js` | New |
| --- | --- | --- |
| Case-only names refused, nothing changed | fail | pass |
| Case rename in `replace` keeps width and line style | fail (both null) | pass |
| Small reply inline, constraints echoed | fail | pass |
| Patch keeps the rest, replace, round trip, impedance | pass | pass |

Seen on `pic_programmer` before the change:

- `min_track_width_mm` error: 2,345 bytes, "did you mean min_track_width?". The same nm suggestion came for the three other spellings and for `min_text_height_mm`.
- `net_classes.merge` with `Power` returned the classes `POWER, Power, Default`.
- A title-only preview reply: 284 bytes with `result_id`. With the new `brief`: 174 bytes, inline. The two ran through different wrappers, so take the sizes as approximate.

## Mutations

Run on `setup.js`, each caught by the harness:

| Mutant | Failing check |
| --- | --- |
| No case refusal | case |
| In-patch duplicate check compares exactly | case (the message changes) |
| A case rename ignores the old class | case, recase |
| No inline reply | brief |
| mm echo left in nm | brief |
| Echo the patch, not the saved value | brief |

## To run after the build

Tests:

- `kelvin-plugins` `tests_setup`: three new tests (`a_class_name_that_differs…`, `a_replacement_that_recases…`, `a_small_setup_reply…`).
- `kelvin-engine` `core::setup::projection_tests`: two new tests (`the_full_field_name_with_mm…`, `a_merge_never_adds…`).

Engine mutations, **not yet run**:

| Change | Test that must fail |
| --- | --- |
| Delete the four new `RULES_MM` rows (size back to 8) | `the_full_field_name_with_mm…` |
| Drop `said = alias;` in `constraint_length` | same (conflict message) |
| Make `unit` in `args.rs` always `""` | same (suggestion) |
| Delete the case `return Err` in `net_classes_merge` | `a_merge_never_adds…` |

Then `cargo xtask comments`, `file-size`, `dup-fn` and `swallow`. The new engine tests are in `projection_tests.rs` because `setup/tests.rs` would have passed 1,000 lines.

## Notes for the root (d.ts, surfaces, guide)

1. `constraints.set` has four more arguments. The generated operations types and any schema size number move with them.
2. Guide example (`crates/ax/src/ax/shell.rs`, near line 644): `Power` is now refused on a design with `POWER`. Use a name such as `Rail5V`. Its trailing `return "Setup applied in memory";` also stops it being a literal setup script, so `save: true` holds it.
3. `kelvin.setup` reply docs: a small `do {setup}` has no `result_id`.
4. `net_classes.merge` help can say that names which differ only in case are refused.
5. Still open from R2-04, outside my files:
   - `checkpoint` with `expected_rules` (`do_tool/saving.rs`).
   - `accept: ["rules"]`, and `rule_id` / `rule_source` on saved replies.
   - Errors raised under `do {setup}` can still quote the `globalThis.__kelvinSetupBrief(...)` wrapper line (`surface.rs` or the error formatter). Not checked on a built binary.
6. `net_classes.set` called directly still gives KiCad's "Netclass name already in use." `netclass.assign` with the wrong case still says the class does not exist. Neither creates a class.
