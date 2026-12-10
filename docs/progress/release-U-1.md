# Group U-1: Screens, the reference, scenes, dialogs

Lead: Sonnet 5.5 on the MacBook Pro, branch `int/U-1`, symlink `~/Honey/kelvin-wt/int-U-1`. Seat `seat-app2`. Orchestrator thread `7251b570-c231-4f37-b982-72f0ccc27bd5`.
Resume from: this file, `docs/plans/2026-12-09-release/LEAD-BRIEF.md`, `EXECUTION.md`, the packages.

## Packages

| Package | Builder | State | Lane | Branch | Batch |
| --- | --- | --- | --- | --- | --- |
| U0f | lead | merged into `v02` | | `int/U-1` | 1 |
| U0a | Ember | merged into `v02` (batch 2) | task `U0a scene contract and sweep gate` | `t3/U0a` | 2 |
| U0b | Ember | lane running | `U0b seeds git compare manager` (`...993956e8`) | `t3/U0b` | |
| U0c | Ember | lane running | `U0c seeds simulator 3D machine` (`...62dff9fb`) | `t3/U0c` | |
| U0d | Ember | lane running | `U0d seeds sheet symbol footprint` (`...66d30df5`) | `t3/U0d` | |
| U0e | Ember | lane running | `U0e seeds board Gerber rules plugins` (`...1d6dabdd`) | `t3/U0e` | |
| U1a | lead | waits on U0a and S5b (group S-2) in `v02` | | | |
| U1b | Ember | waits on U1a | | | |
| U1e | Ember | waits on U1a and W3A (group W) | | | |
| U1c | Ember | waits on U1a, U1b | | | |
| U1d | Ember | waits on U1a, U1b, U1c, U2h (group U-2) | | | |

## Decisions

- U0f adds only the tokens that something uses today (`radius::ROW` 6, `space::STATUS_H` 26, `radius::BUTTON` 7, `space::ICON_BUTTON` 28, the last two in `chrome::button_face`). A `pub const` with no use fails `cargo xtask dead-pub`, and the others would be hidden by name clashes. Section 8.10 fixes their names and values; the first package that uses each one adds it (U1a most of them, U2b or U2h the segmented radii).
- `~/kelvin-build/audit/ui/` is gone (the orchestrator said so). U0a's lane takes its numbers from its own first sweep and from `docs/audit/2026-12-09/ui-findings/`.

## Open

- 12-10 about 04:00: U0b to U0e have their code committed. Lanes no longer render (four of them queued for one seat). Batch 3: merge the four branches, build once, one full `cargo xtask scenes` sweep on the merged tree (the stale lines of `scene-identical.txt` need it), then send each failure to its lane.
- Muse lanes end their turn when a seat run is in the background: say foreground only in every brief.

- Next: review U0b to U0e as they report and batch them. U1a starts when S5b is in `v02` (U0a is in `int/U-1`).
- Batch checks include `cargo xtask theme-check`: the U0a batch missed it and the orchestrator fixed a budget count on `v02`.
- 02:30 on 2026-12-10 the PC dropped for a few minutes. The Mac overflow seats were closed at 03:10 the same night (MacBook out of disk): build only on `seat-app2`.
- `cargo xtask file-size` failed on `v02` (fixed there by T-C batch 2); it was (keymap.rs, shell/mod.rs, tools/draw.rs, not from this group); reported to the orchestrator with batch 2.
- The runner runs no seeds yet: U0b and U0c wire theirs into `xtask/src/scenes/run.rs`.
