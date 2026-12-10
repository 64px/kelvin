# Release 0.2.0, group O-L (first run and launch)

Lead: Sonnet 5.5, thread `thread:delegated-task:command%3Amcp%3Aecd49ecc-e32f-4985-8129-a149e4b0dc7a%3Adelegate-task%3A15c85449-3296-4689-9513-2741283cd42e`. Orchestrator: `7251b570-c231-4f37-b982-72f0ccc27bd5`.
Branch: `int/O-L` (worktree symlink `~/Honey/kelvin-wt/int-O-L`). PC seat: `seat-app1`.
Brief: `docs/plans/2026-12-09-release/LEAD-BRIEF.md`.

## Packages

| Id | Builder | State | Lane | Branch | Batch |
| --- | --- | --- | --- | --- | --- |
| O1 | lead | handed over in batch 1; `user.hotkeys` waits for the rule 37 ruling | none | `int/O-L` | 1 |
| L1 | Ember | accepted with two lead fixes, in batch 1; KNOWN-70 stays open for U4m | [O-L L1](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A3ae7b456-2fd6-45cc-ab96-9703a1c2d07f%3Adelegate-task%3Aol-l1-1) | `t3/ol-l1` | 1 |
| O2a | lead (screen, motion), then Ember (states, scenes, wizard removal) | waits for W1A, W3A, U0f in `v02` | | | |
| O2b | Ember | waits for O2a | | | |
| O3a | Ember | waits for O1, O2b | | | |
| O3b | Ember | waits for O2a, O2b | | | |
| L3 | Ember | waits for L1, O2a, O2b; its full run is the orchestrator's | | | |
| O3c | Ember | waits for O2a, O2b, O3a | | | |
| O3d | Ember | waits for O2a, O2b, O3b | | | |
| L2 | owner | checklist kept current as features land | | | |

## O1 decisions

- `Found` holds the four parts as named fields (`settings`, `keys`, `colours`, `libraries`), not a `[PartFound; 4]` array.
- The port keeps one function for KiCad's traversal, `settings_manager::migrated_files`; `migrate_from_previous_version` and `migrate_library_tables` are gone, because their only caller was the wizard.
- `bring_over` copies the files KiCad's migration takes, goes on after a failure, and never overwrites without a copy in `carry-over-undo/`. A file that Kelvin wrote earlier and that is unchanged since is not backed up again (content fingerprint in the ledger), so Undo after "Try again" leaves nothing behind.
- Libraries off: `bring_over` still creates the stock tables for the ones that are missing, or the first run would return at the next launch.
- Libraries on, Settings off: the user's path variables are added to Kelvin's `kicad_common.json`, because a table is useless without them.
- Kelvin's folder inside KiCad's (`KICAD_CONFIG_HOME` shared): nothing is written and each part reports why. A report, not a panic.
- The old wizard's "Update built-in libraries to KiCad 10" checkbox is removed (the new screen has none); `finish_libraries` lost its flag.
- `user.hotkeys` deviation is in `docs/deviations.md`, "Decided: pending the orchestrator's ruling (rule 37)".

## Notes for O2a (put these in its lane brief)

- Use `carry_over::{scan, bring_over, undo, read_ledger}`; keys came over when Keys was chosen and `report.failed` has no `Part::Keys`; then `s.use_keymap(Preset::KiCad)`. Start fresh: `use_keymap(Preset::Kelvin)`.
- "Try again" may pass only the failed parts: the ledger merges.
- The wizard removal also deletes `start_wizard::previous_version_paths`, `source_contents`, `SourceContents`, `LibrariesMode::CreateBlank` and the "No libraries yet" test cases.
