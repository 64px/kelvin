# U1c. Wide and sidebar dialogs

The lane migrated the dialog frames in 19 app files to the shared shell. Commits 578eb6f81, 157e4deaf, a70225625 and 29ff19f28 are on `t3/U1c`. The existing shell supported all the dialogs. No new modeless API was needed.

The first build caught two footprint action closures returning a boolean. After correction the Windows run passed 132 focused tests with 10 ignored. The grid scan matched all 117 files. The hand-built frame budget fell from 23 to 4.

The lead accepted batches 7 and 8 after restoring library migration choices, fixing the package progress close control, adding Show Field in Preferences and returning Undo and Redo to the footprint assignment toolbar. The lead also fixed two 960 × 640 layout issues and removed four stale scene exceptions. Counting inert dialogs under a modal went to U1d.

[Full lane record, commands, results and deviations](../../../progress/release-U1c-evidence.md)
