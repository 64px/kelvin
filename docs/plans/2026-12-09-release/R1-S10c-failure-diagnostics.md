# R1-S10c Every connection that stays open says what blocks it, by how much, and what to do

| | |
| --- | --- |
| Track | Autorouter, the new core. Stage B |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group R-1 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5: it builds the text and numbers a person acts on; a wrong number sends them the wrong way. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group R-1 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: Neon (the fix rules), then the orchestrator |
| Size | M, about 800 changed lines (engine 400, tests 400) |
| Depends on | R0a (`skipped`, typed no-layer reason), R0b (the report and `failed[]` with `from_name`, `to_name`, `neck`), R1-S5a (`NoPlaneSite`, `PlaneSplit`), R1-S3b (`TimeBudget` and the not-tried list) |
| Blocks | R1-S11a (the contract names the fields), R1-S11b (the failure rows with a Fix button) |
| Owns | `crates/engine/src/core/pcb_route_explain.rs` (extended: `diagnose`), new `crates/engine/src/core/pcb_route_fix.rs` (the fix rules), `crates/engine/src/core/pcb_route_why.rs` (names only: `item_name`) |
| Shares | `core/pcb_route_report.rs` (R0b's report type: one added struct) with R0b, R0e (first) |

## Outcome

- Every entry of `failed[]` (and every skipped and not-tried entry) has: `kind` (a closed list), `blocker` (the net, footprint, rule or zone that stands in the way, by name), `gap_um` and `need_um` where a width or clearance decides it, `at_mm`, `layer`, and a `fix` sentence with numbers, or an explicit `fix: null` with the reason that no fix is known. No failure is reported as a bare "no path".
- Closes: R35 (diagnostics half), part of R22 (the card and the agent act on the fix).
- Rows that turn green: `diag.complete == 1.0` (every failure of every harness run has `kind` and `blocker`, and `gap_um` where its kind needs it), `diag.fix_true == 1.0` on the fix check of step 4 (applying a suggested fix removes that failure on the synthetic board), no row of stage A or B red.
- Risk experiment: none.

## Findings covered

| Id | Sev | One line | Current anchor |
| --- | --- | --- | --- |
| R35 (diagnostics) | S2 | A failure is a string and an optional neck; the user learns nothing to act on | `pcb_route_connect.rs:108` `field_route` (reason strings); `pcb_route_explain.rs:17` `explain` (escape layers and via site counts, only with `explain: true`); `field::Neck { slack, at, layer, proven, blocker }` (`pcb_route_field.rs:161`) |

## How the code works today

A failed connection has a reason string (`Blocked.reason`, `pcb_route_field.rs:171`) and sometimes a `Neck` (the narrowest place the search could find: `slack` is the room left beyond what the track needs, negative when short, `at`, `layer`, `proven` whether a closed set proved it, `blocker: Option<Blocker>`). `lay` keeps `failed: BTreeMap<usize, String>` and `necks: BTreeMap<usize, Value>` (`pcb_route_auto.rs:535`); the output has `failed[]` with `net`, `at`, `to`, `reason`, `neck`. With `explain` the output adds `pcb_route_explain::explain`: per end, the layers where a segment of the net's width can leave (`escape_layers`) and the count of free via sites near. R0b adds names (`from_name`, `to_name`) and typed reasons for the no-layer case. Nothing builds a fix.

## Work, in order

1. **The kinds.** `FailureKind` (closed enum, serialised as snake case): `blocked_channel` (a neck with negative slack), `via_too_large` (no via site free at the size the rules give), `plane_split` (a ban or cost of R1-S5a stopped it), `no_plane_site` (R1-S5a drop), `zone_keeps_pad_out` (R1-S5a), `length_unsatisfiable` (a length or skew rule cannot be met), `time_budget` (not tried, R0b), `no_pad_layer` (R0a), `rule_forbids` (a `.kicad_dru` rule disallows tracks or vias there), `unknown` (anything else: the reason string stays). The mapping from today's reason strings is a function `kind_of(reason, neck)` in `pcb_route_fix.rs`, tested against every reason string in the code (grep for the `Blocked { reason: ... }` and `Err("...")` literals in `pcb_route_connect.rs`, `pcb_route_field.rs`, `pcb_route_auto.rs`, `pcb_route_limits.rs`; the list goes in the test).
2. **The numbers.** `need_um` and `gap_um` for `blocked_channel`: read how `slack` is computed (the clearance field's value at a cell minus the half-width the track needs; read `pcb_route_field.rs` near the `slack` fields of `Cell` and `via_slack :265`) and define `need_um = (track width + 2 x clearance)` of the connection at the neck's layer, `gap_um = need_um + slack` (slack negative). The executor verifies with a hand-built channel of known width (the test below), not by trusting this sentence. The blocker: `Neck.blocker` names an item; `item_name(board, uuid)` (`pcb_route_why.rs:58`) turns it into "VCC@U1.14", "track of /DATA-RB7", "pad U2.3" or "zone GND (B.Cu)"; a rule is named by its `.kicad_dru` rule name when the clearance came from one (`World::get_clearance` returns the rule; **Open for Neon** whether it is cheap to get the rule name at the neck: if not, report the clearance value and the net classes of the two nets).
3. **The fix rules** (`pcb_route_fix.rs`, `fix_for(kind, neck, connection, board, spec) -> Option<String>`), each a pure function of the numbers, in this priority:
   a. `blocked_channel` with `gap_um >= min track width of the net's class` and the class width is larger than the gap: "Allow {gap rounded down to 0.05 mm} mm track width at {pad name}, or lower the class width of {net} to {that value}" (numbers from the neck). When the neck is at a pad exit (distance from the neck to the pad centre at most 2 x pitch), name the pad: this is JP1.2 of the spec's example and of R0a's ROUTE-16.
   b. `blocked_channel` where the blocker is a track of an unlocked net: "Nudge {blocker} by {need - gap} mm away" (the shortfall plus 0.05 mm), or "Allow shove".
   c. `blocked_channel` where the blocker is a pad or a footprint: "Move {ref} by {need - gap} mm away from {other ref}" (direction: along the line from the blocker's centre to the neck point, rounded to 0.05 mm). A placement that costs less (rotation, shift of two parts) is stage C advice; this package never suggests more than one part.
   d. `plane_split`: "Route {net} on {other layer} with a via near {pad}" when the other layer's `PlaneMap` cover exists at the pad (R1-S5a), else "A pour on {layer} leaves no way through at {x, y}".
   e. `no_plane_site`, `zone_keeps_pad_out`: from R1-S5a's data (the zone name, the clearance, the pad connection setting).
   f. `length_unsatisfiable`: the shortfall and the rule name.
   g. `time_budget`: "Not tried: run again with a longer time or on these nets" with the list.
   h. Else `fix: null`, `fix_reason: "no rule for this case"` and the reason string.
   Every number rounds to 0.05 mm (50 um) so that it matches the grid of the field; in the JSON `gap_um` and `need_um` are integers in micrometres.
4. **Tests first.**
   - `a_channel_that_is_44_micrometres_too_narrow_is_reported_with_its_gap_and_a_fix_that_works`: a hand-built board: two pads of one net 10 mm apart with a wall of two pads of another net with 0.455 mm between their edges. The numbers are chosen by hand so that `need_um` is 499 (track 0.25 mm plus two clearances of 0.125 mm) and the opening is 455 um; expected: `kind blocked_channel`, `gap_um 455`, `need_um 499`, `blocker` the name of one of the wall pads, `fix` contains "0.40" (the gap rounded down to the grid, in mm). Then apply the fix by lowering the class width to the suggested value and run again: the connection routes (`diag.fix_true`). Kind "checks logic no gate reaches" (expected numbers by construction). Mutation: report slack as the gap (sign error); fails.
   - `every_reason_string_in_the_code_maps_to_a_kind`: a test over the literal list; a new string without a mapping fails. Kind "guards a contract" (the closed list). Mutation: add a reason string in the code; fails (by the grep in the test).
   - `a_failure_is_never_reported_without_a_blocker_or_a_stated_reason_for_none`: over three corpus runs with failures (`StickHub` partial walk, `vme` Byte0, `One-Air-Max` partial): every entry has a `blocker` or `blocker_reason`. Kind "guards a contract" (spec S10: 0 silent omissions). Mutation: drop the blocker from one path; fails.
5. **The report** (R0b's type): add `FailureDiagnostic { net, from, to, at_mm: [f64; 2], layer, kind, blocker, gap_um, need_um, fix, fix_reason }` and put it in `failed[]` (the existing keys stay: `net`, `at`, `to`, `reason`, `neck`) and in the not-tried and skipped lists with the subset that applies. The CLI and agent digest (R0e) print `kind`, `blocker`, `fix`. The spec's response caps (10.7): at most 60 failed entries in a reply, then `failed_omitted` and `failed_cursor`: R1-S11a builds it from this list; this package keeps the entries small (no free text over 160 characters).
6. **Ledger rows**: `diag.complete`, `diag.fix_true`.

## Proof

- The tests of step 4 and their mutations.
- Gate: run the T1 rows, `StickHub` partial, `vme` Byte0, `onair` partial: print the table of `kind` counts and the share of failures with a non-null `fix`. Check three entries by hand against the picture (`--snap` with the neck point marked), and write what you found. A fix that does not remove the failure on the hand-built board is a defect of the rule, not of the board.

Neon reviews: the fix rules and their order, the definition of `need_um`.

## Out of scope

- Placement advice with several parts or rotations (stage C, `advice.rs`).
- The app's Fix button and highlighting: R1-S11b.
- The reply byte caps and pagination: R1-S11a.
- Fixes that change rules or net classes in the file: the fix is text; applying it is the user's or the agent's call.

## Owner decisions

None.

## Dropped

The spec's example fix "shift JP1 +0.4 mm X": it needs a search over placements; the single-part nudge of rule c gives the same number when the blocker is a pad. The neck-down alternative is the first rule because it needs no move.
