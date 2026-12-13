# O3c First run in Preferences and the empty states

O-L, Astra 6.3 High, branch `int/O-L`. Preferences has a First run page. The pointer hint switch applies on OK. Import, undo and export act immediately.
The setup report writes local text through the save dialog. Only numeric versions, counts and fixed labels reach the report. The old format hash list, config paths and project names stay out.
Session counts reuse O2b's launch event. The day count compares local calendar dates. The boolean `onboarding.hints` now has a separate `hint_counts` object, with migration of a previous counter object.
The newer KiCad scan runs only after a prior import and outside the first screen. The notice is confined to Welcome. Either answer records the version.
An empty board offers Update PCB from Schematic with the current key if a schematic exists. The chooser already described an unsuccessful search. The Gerber button and picker use Open Gerber Files….
All three tests failed with their guards broken and passed restored on d8bfde881. Reviewed welcome-newer-kicad, preferences-first-run and chooser-no-results. Welcome covered both board-empty scenes and gerber-empty. After hiding the manager, reviewed board-empty, board-empty-with-schematic, gerber-empty and preferences-first-run in target/ol-proof/run6. Only the schematic case shows Update PCB from Schematic with F8. Gerber offers Open Gerber Files…. The session fixture recorded three launches on two days. The keyboard pass stays with G8.
The export worker reads the ledger and writes the report atomically. The completion callback reports the saved path or the write error. Cancelling the picker starts no work.
On d9766cca2 the restored report test excluded both project names and paths. Theme-check reported zero problems. The native save dialog remains part of the owner’s keyboard pass.

Root integration. The wording gate rejected raw system text on a failed setup report save. The dialog failure now explains how to retry. A write failure uses the same file error formatter as other saves. Both preserve the original message under Details. The restored build on seat-app1 passed the wording check with zero problems and 93 existing exceptions. The native file picker remains a live desktop check.
