# Round 3, item 1: pin names, library misses and footprint candidates

17 December 2026. Implements item 1 of [opus/README.md](opus/README.md). Nothing here was compiled or run through Cargo by me: the Rust and the new tests are unbuilt. The JavaScript was run (see Evidence).

## What changed

| File | Change |
|---|---|
| `crates/plugins/src/build.js`, lines 1 to about 640 only | `pinsForToken`: after exact number and exact name (case folded), a whole slash-delimited part of a name (`XTAL1` in `XTAL1/PB6`) names the pin, but only where it is the single pin that has it. Two or more pins stay an error that lists each as `number (name)`. `nearestPins`, `pinFix`: a missed pin names the three closest pins with numbers and names (segment, prefix, substring, edit distance 1 for tokens of 3 to 5 characters, ±3 for a numeric token), else the first eight pins with names and the pin count. `~{RESET}` is compared with the overbar stripped but is never accepted for `RESET`. `cardOf` and the symbol and `pick` problems carry the engine's closest ids. `lib.resolve`: `pins` accepts a unique slash part, reports `unmatched_closest`; a bare name with no hit retries shorter (`ATmega328P-AU` finds `ATmega328P`) and says so in `searched_as`; `needs_footprint` and a missing footprint report the symbol's `filters`, `pads`, `total` and up to five fitting ids, with `widened` when the name text matched nothing. |
| `crates/engine/src/ax/library.rs` | A miss inside a known library ranks that library's own names (edit distance, then shared prefix, then name; at most five), so `ATmega328P-AU` gives `ATmega328P-A` first. An unknown library or an empty own list searches all libraries, and if that finds nothing retries with the name cut at the last `-` or `_` (twice), ranked the same way. `LibHits` gains `filters` (at most four footprint filter patterns) and `filter_pins`, set only for a footprint search with `for`. |
| `crates/plugins/src/tests_pin_names.rs`, two lines in `tests_build.rs` | Seven tests, below. |
| `crates/engine/src/ax/tests/library.rs` | Three tests appended. |

Success path cost: an exact call runs the same `k.lib.symbol`, `k.lib.footprint` and `k.query` calls as before. Everything new runs on a miss only, and an in-library miss ranks the one library that the failed lookup already loaded.

## Evidence

Baseline, current v02 debug binary, offline, private settings, stock libraries (the `resolve.txt` result reproduces): `ATmega328P-AU` gives `has no item` and no candidates; `Connector:USB_C_Receptacle_PowerOnly_6P` and `Connector_Generic:Conn_02x03_Odd_Even` give `candidates: []`, `total: 0`; `pins:["XTAL1","~{RESET}"]` is unmatched on the ATmega.

After, the new `build.js` text run inside that binary (the file evaluated in a `do` script, so only the JavaScript is new; the binary was rebuilt at 08:00 with my first Rust edit):

| Call | Result |
|---|---|
| `resolve("ATmega328P-AU")` | `choose`, `searched_as: ATmega328P`, `candidates` led by `ATmega328P-A` |
| `resolve(USB-C symbol)` | `candidates` 4 of `total: 4`, `filters: [USB*C*Receptacle*]`, `pads: 7`, `widened: "no footprint name contains ..."` |
| `resolve(ATmega328P-A, footprint ..._Missing)` | `status: error` plus `fit: {candidates: [Package_QFP:TQFP-32_7x7mm_P0.8mm], filters: [TQFP*7x7mm*P0.8mm*], pads: 32, total: 1}` |
| `{pins:["XTAL1","~{RESET}","XTAL3","VCC","PB6","xtal2"]}` | pins 4, 6, 7, 8, 29 kept; `unmatched: [XTAL3]`, `unmatched_closest: {XTAL3: ["7 XTAL1/PB6", "8 XTAL2/PB7"]}` |
| `build` with `U2.XTAL3` | `the closest pins of ...ATmega328P-A are U2.7 (XTAL1/PB6), U2.8 (XTAL2/PB7)` |
| `U2.RESET` | `U2.29 (~{RESET}/PC6)` |
| `U2.33` | `U2.32 (PD2), U2.31 (PD1), U2.30 (PD0)` |
| `U2.QQ` | `such as U2.1 (pins: 1 PD3, ..., 8 XTAL2/PB7, ... 32 in all)` |
| `U2.XTAL1` with `U2.7` in the same net | `U2.7 is listed twice`, so `XTAL1` is pin 7 |
| `U2.GND` | `matches pins 3, 5, 21`, `[*]` offered (unchanged) |

Pure JavaScript runs against stubbed symbols (stacked `[9-10]`, two units, `SCK/PB5/D13`, a name that is both an exact name and a slash part) gave the same answers as the tests expect. In the first draft `U2.Q` listed pins `PD3, PD4, GND` because a one character token was within edit distance 1 of every one character number. Edit distance now needs three characters, which is why the fallback list appears for `QQ`.

The Rust is unbuilt. Expected order of an in-library miss: `ATmega328P-A` (distance 1), then `-M`, `-P` and `-MM` (shared prefix breaks the tie against `ATmega324PA-*`). The 08:00 binary still has the tie in favour of `324PA` (rank 2 to 5); the tie-break is a later edit.

## Tests and the line each one breaks on

| Test | Breaks if |
|---|---|
| `a_whole_slash_part_of_a_pin_name_reaches_exactly_the_pin_a_number_would` (ten pairs, two units, case, overbar, third segment) | `pinsForToken` loses the segment rule, or matches a prefix, or takes a unit's pin wrongly |
| `an_exact_name_or_number_still_wins_over_a_slash_part_and_stacked_pins_keep_every_alias` | the segment rule runs before exact name (`PB6` would become pin 2), or a stacked pin stops accepting its other numbers |
| `a_slash_part_shared_by_two_pins_or_two_units_is_refused_with_every_pin_named` | an ambiguous part is resolved to the first pin; also covers `ignore` |
| `a_missed_pin_name_names_the_closest_pins_with_numbers_and_never_picks_one` | `nearestPins` or the fallback list changes; `QQ` has no near pin and must give the sample |
| `a_spec_written_with_functional_pin_names_builds_the_nets_it_names` | the whole path: `XTAL1`, `XTAL2/PB7`, `~{RESET}`, `GND[*]` build the right KiCad netlist |
| `a_missing_symbol_in_a_spec_names_the_closest_ids_and_a_failed_pick_keeps_its_text` | `cardOf` drops the engine's candidates; a `pick` without choices must not gain a `closest:` clause |
| `resolving_names_lists_the_nearest_ids_the_footprints_that_fit_and_the_closest_pins` | the engine's in-library ranking, `widened`, `fit`, `searched_as`, `unmatched_closest`; a bare unknown name must stay `choose` with no `symbol` |
| engine `a_missing_item_names_the_nearest_items_of_its_own_library_before_any_other` | the ranking, the case-only miss, the typo `R_0603_1609Metric` |
| engine `a_missing_item_in_an_unknown_library_still_finds_the_part_by_a_shorter_name` | the shortened retry; `Qzxwv` must stay empty |
| engine `a_footprint_search_for_a_symbol_reports_the_filters_and_pad_count_it_applied` | `LibHits.filters` and `filter_pins` (4 hits, 7 pads); a plain search has neither |

I did not break each line and watch it fail, because I cannot build. The engine tests return early without stock libraries, like the rest of that file.

## Decisions to review

- A case-insensitive slash part matches (`xi` for `XI/PB6`), as a case-insensitive whole name already did. Overbars are not stripped for acceptance (`RESET` for `~{RESET}` fails and names the pin).
- `needs_footprint` still searches by the symbol's name first and widens to the filters only when that finds nothing. Search by filters alone gives alphabetical rows (Harwin first for a 2x03 header, 70 rows), which is worse than a name hit when there is one.
- `[*]` still means exactly equal names; it does not take slash parts.
- `build` does not yet say that a token was resolved by a slash part. The reply shows the net with its pin numbers, so a wrong guess is visible, but a one line `resolved: [{pin: "U2.XTAL1", number: "7"}]` would need the reply code below line 640, which another owner has.

## Documentation the parent should change

`crates/plugins/kelvin.d.ts`:

1. Line 534, `kelvin.lib.resolve` doc: replace "to keep only exact pin names or numbers" with "to keep pins by name, number or one whole slash-separated part of a name (`XTAL1` keeps `XTAL1/PB6` when no other pin has that part). unmatched lists missed keys and unmatched_closest names up to three nearest pins for each."
2. Line 535: append "A missing footprint, or a symbol with none, also returns filters (the symbol's footprint filters), pads (its pin count) and, when the name matched nothing, widened. A bare symbol name with no hit retries a shorter name and reports it in searched_as."
3. Line 538, return type of `resolve`: add `unmatched_closest?: {[key: string]: string[]}; searched_as?: string; filters?: string[]; pads?: number; widened?: string; fit?: {candidates: string[]; total: number; filters: string[]; pads?: number}`.
4. Line 803, pin rule: append "A name can also be one whole slash-separated part of a pin name, such as `U2.XTAL1` for `XTAL1/PB6`, when exactly one pin has it. Two pins with the part, or a part that is only close, are refused and the pins are named."

`crates/ax/src/ax/shell.rs` line 551 (the build guide): after the `GND[*]` sentence add: "A pin may also be one whole slash part of its name, such as `U2.XTAL1` for `XTAL1/PB6`, when only one pin has it." The guide's byte budget is the parent's call. Nothing else in the guide needs to change: a miss now carries its own answer.
