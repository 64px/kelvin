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

- 12-10: U0b to U0e are merged into `int/U-1` with `v02` at 68813efb6. Review fixes by the lead: `welcome-first-run` shows the demo cards again; the parts cache path comes from the contract, not from `set_var` in the app; scene staging moved into child modules (`scene_table/stage.rs`, `tools/stage.rs`, `tools/draw/scenes.rs`, `tools/sheet_draw/scenes.rs`, `palette/scenes.rs`). Build and test targets compile; comments, test-bar, dead-pub, dup-fn, swallow: 0 problems; `cargo test -p xtask scenes::` 2 passed.
- Running now: the one full sweep, `$TMP/batch3` on `seat-app2` (log `batch3.log`). Then: send each failure to its lane, shrink `scene-identical.txt`, fill the verdict lines, send BATCH U-1 3.
- From `v02` itself, to report with batch 3: `theme-check` 2 problems (`shell/hud.rs`, `shell/titlebar.rs`, 2 off the grid, none allowed); `file-size` 1 problem (`shell/palette/menu.rs` 1539, 1523 listed).
- U1a starts when S5b is in `v02` (not there yet on 12-10).
- Batch checks include `cargo xtask theme-check`. Build only on `seat-app2`. Muse lanes end their turn when a seat run is in the background: say foreground only in every brief.
