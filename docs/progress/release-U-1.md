# Group U-1: Screens, the reference, scenes, dialogs

Lead: Sonnet 5.5 on the MacBook Pro, branch `int/U-1`, symlink `~/Honey/kelvin-wt/int-U-1`. Seat `seat-app2`. Orchestrator thread `7251b570-c231-4f37-b982-72f0ccc27bd5`.
Resume from: this file, `docs/plans/2026-12-09-release/LEAD-BRIEF.md`, `EXECUTION.md`, the packages.

## Packages

| Package | Builder | State | Lane | Branch | Batch |
| --- | --- | --- | --- | --- | --- |
| U0f | lead | handed over (batch 1 at `eb5cec75c`, record `done/U0f.md`), waits for the merge into `v02` | | `int/U-1` | 1 |
| U0a | Ember | lane running | task `U0a scene contract and sweep gate` | `t3/U0a` | |
| U0b, U0c, U0d, U0e | Ember | wait on U0a | | | |
| U1a | lead | waits on U0a and S5b (group S-2) in `v02` | | | |
| U1b | Ember | waits on U1a | | | |
| U1e | Ember | waits on U1a and W3A (group W) | | | |
| U1c | Ember | waits on U1a, U1b | | | |
| U1d | Ember | waits on U1a, U1b, U1c, U2h (group U-2) | | | |

## Decisions

- U0f adds only the tokens that something uses today (`radius::ROW` 6, `space::STATUS_H` 26, `radius::BUTTON` 7, `space::ICON_BUTTON` 28, the last two in `chrome::button_face`). A `pub const` with no use fails `cargo xtask dead-pub`, and the others would be hidden by name clashes. Section 8.10 fixes their names and values; the first package that uses each one adds it (U1a most of them, U2b or U2h the segmented radii).
- `~/kelvin-build/audit/ui/` is gone (the orchestrator said so). U0a's lane takes its numbers from its own first sweep and from `docs/audit/2026-12-09/ui-findings/`.

## Open

- Next: review the U0a lane when it reports; then start U0b, U0c, U0d, U0e from it. U1a starts when S5b (and U0a) are in `v02`.
