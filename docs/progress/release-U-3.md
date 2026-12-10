# Group U-3: Screens, every editor

Lead: Sonnet 5.5 on the MacBook Pro, branch `int/U-3`, symlink `~/Honey/kelvin-wt/int-U-3`. Seat `seat-app2` (shared with U-1, U-2; `seat-app1` after ten minutes busy). Orchestrator thread `7251b570-c231-4f37-b982-72f0ccc27bd5`.
Resume from: this file, `docs/plans/2026-12-09-release/LEAD-BRIEF.md`, `EXECUTION.md`, the packages. All lanes are Ember (`muse-ember-1.1`).

## Packages

| Package | State | Lane (task id suffix) | Branch | Batch |
| --- | --- | --- | --- | --- |
| U4a | finished once, sent back (corner insert writes a duplicate point, list not docked, inspector halves, wire ends, arc heuristic) | `...delegate-task:u3-u4a-1` | `t3/U4a` | |
| U4b | accepted after one send-back, merged into `int/U-3`; waits for the batch pictures (lead fixed: net labels follow a patched scene) | `...delegate-task:u3-u4b-1` | `t3/U4b` | |
| U4j | waits on U1a | | | |
| U4c1 | waits on U1a, U4a, U4b | | | |
| U4d | waits on U1a, U4a | | | |
| U4e | waits on U1a, U2e, U4b | | | |
| U4f | waits on U1a, U4b | | | |
| U4o | waits on U1a, U2e | | | |
| U4c2 | waits on U1a, U4a, U2g | | | |
| U4c3 | waits on U2f, U2b, U4b | | | |
| U4h | waits on U1a, U2c | | | |
| U4i | waits on U1a, U2d | | | |
| U4k1 | waits on U1a, U2b, U2d, U2f | | | |
| U4l | waits on U1a, U2b, U2f, U2d | | | |
| U4k2 | waits on U1d, U2f, U4k1 | | | |
| U4g | waits on U2c, U2g, U3c | | | |
| U4m | waits on U1b, U1c, U2a, U3c | | | |
| U4n | waits on U1a, U3c, U2g | | | |

## Decisions

- The package step "before pictures" is the lead's, once per batch, on the PC (EXECUTION.md section 4: a lane does not build the app). Pictures of U4a and U4b from `v02` at 2f01bdb11: `~/kelvin-build/u3-before/{u4a,u4b}/` on the MacBook, not committed (the repository keeps no scene pictures).
- U4a and U4b run side by side. File split: U4a has `shell/tools/`, `ghost_diff.rs`, the point-editor painter; U4b has `crates/render`, the fit functions, `footprint_viewer/`, `chooser.rs`.
- Both lanes may take `seat-app2` for a compile check (EXECUTION.md section 4 case 2).

## Open

- Asked the orchestrator for a ruling on UI-b7-08 (hidden fields default). Proceeding with KiCad's default `true` unless told otherwise.
- UI-b2-31 (rail label, Fit board) waits for W3D.
- `v02` (before pictures, 2f01bdb11): `net-colors-many: two renders differ (determinism probe)`. Check it again at the first batch; report it to the orchestrator if it still fails.
- All 102 before pictures are rendered.
- Gates that `v02` fails and that are not this group's: `kicad-cli-check`, `theme-check`. This group adds nothing to either.
