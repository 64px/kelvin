# O3c First run in Preferences and the empty states

O-L, Astra 6.3 High, branch `int/O-L`. Preferences has a First run page. The pointer hint switch applies on OK. Import, undo and export act immediately.
The setup report writes local text through the save dialog. Only numeric versions, counts and fixed labels reach the report. The old format hash list, config paths and project names stay out.
Session counts reuse O2b's launch event. The day count compares local calendar dates. The boolean `onboarding.hints` now has a separate `hint_counts` object, with migration of a previous counter object.
The newer KiCad scan runs only after a prior import and outside the first screen. The notice is confined to Welcome. Either answer records the version.
An empty board offers Update PCB from Schematic with the current key if a schematic exists. The chooser already described an unsuccessful search. The Gerber button and picker use Open Gerber Files….
All three tests failed with their guards broken and passed restored on d8bfde881. Reviewed welcome-newer-kicad, preferences-first-run and chooser-no-results. Welcome covered both board-empty scenes and gerber-empty. Hide the manager in these fixtures and rerender. The keyboard pass stays with G8.
