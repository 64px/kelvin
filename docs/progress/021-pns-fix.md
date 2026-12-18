# 021-pns-fix

Lane `pns-fix` of Kelvin 0.2.1. Branch `021-pns-fix`, PC seat `seat-router`.

Ports three router fixes from robbederks/kicad-source: #4 (walkaround i32 overflow), #8 (ArcHull undercut), #9 (via pushout hole clearance).

## State

- Tests written in `crates/engine/src/router/tests/pns_fork_fixes.rs`, run against the unfixed code first to confirm each bug.

## Remaining

- Fix, break-and-restore each test, deviation entries, gates.
