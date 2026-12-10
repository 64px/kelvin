# Group U-1: Screens, the reference, scenes, dialogs

Lead: Sonnet 5.5 on the MacBook Pro, branch `int/U-1`, symlink `~/Honey/kelvin-wt/int-U-1`. Seat `seat-app2`. Orchestrator thread `7251b570-c231-4f37-b982-72f0ccc27bd5`.
Resume from: this file, `docs/plans/2026-12-09-release/LEAD-BRIEF.md`, `EXECUTION.md`, the packages.

## Packages

| Package | Builder | State | Lane | Branch | Batch |
| --- | --- | --- | --- | --- | --- |
| U0f | lead | merged into `v02` | | `int/U-1` | 1 |
| U0a | Ember | merged into `v02` (batch 2) | task `U0a scene contract and sweep gate` | `t3/U0a` | 2 |
| U0b | Ember | merged into `v02` | `U0b seeds git compare manager` (`...993956e8`) | `t3/U0b` | 3 |
| U0c | Ember | merged into `v02` | `U0c seeds simulator 3D machine` (`...62dff9fb`) | `t3/U0c` | 3 |
| U0d | Ember | merged into `v02` | `U0d seeds sheet symbol footprint` (`...66d30df5`) | `t3/U0d` | 3 |
| U0e | Ember | merged into `v02` | `U0e seeds board Gerber rules plugins` (`...1d6dabdd`) | `t3/U0e` | 3 |
| U1a | lead | done, handed over |  | `t3/U1a` | 4 |
| U1b | Ember | lane running | `U1b move 22 dialogs onto the shell` (`...622e643f`) | `t3/U1b` | |
| U1e | Ember | waits on U1a and W3A (group W) | | | |
| U1c | Ember | waits on U1a, U1b | | | |
| U1d | Ember | waits on U1a, U1b, U1c, U2h (group U-2) | | | |

## Decisions

- U0f adds only the tokens that something uses today (`radius::ROW` 6, `space::STATUS_H` 26, `radius::BUTTON` 7, `space::ICON_BUTTON` 28, the last two in `chrome::button_face`). A `pub const` with no use fails `cargo xtask dead-pub`, and the others would be hidden by name clashes. Section 8.10 fixes their names and values; the first package that uses each one adds it (U1a most of them, U2b or U2h the segmented radii).
- `~/kelvin-build/audit/ui/` is gone (the orchestrator said so). U0a's lane takes its numbers from its own first sweep and from `docs/audit/2026-12-09/ui-findings/`.

## Open

- 12-10: U0a to U0f and U1a are done. U0b to U0e went to the orchestrator as batch 3; U1a is batch 4. U-2, U-3 and the U1 followers build on `shell::dialog_shell` (see `done/U1a.md` for the API).
- Next: U1b is running from `int/U-1` at be840acc4; then U1c, U1e (also after W3A), U1d (after U1a to U1c and U2h).
- The PC's KiCad install has no `demos` folder: no scene shows the demo cards of the first-run welcome. Batch 3 said it did; that was wrong.
- For the owners: `produce-pcb` shows "from %s" and "Details: %s"; `plot-board-drc` and `workspace-circuit` fail the determinism probe on some runs (timing text); the studio 3D renderer draws speckles on the PC's Intel GPU.
- Build only on `seat-app1` or `seat-app2`. Muse lanes end their turn when a seat run is in the background: say foreground only in every brief.
