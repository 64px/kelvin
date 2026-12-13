# Altium import repeat

U-1 reported failures at 46db645f8 and 82812344b. I compared seat-app2's
`u1d-after/import-non-kicad-done.png` and `probe/import-non-kicad-done.png`.
Exactly 4,910 RGB pixels changed within x584–982 and y323–581 inclusive.
I inspected both crops and the difference image. Changes follow the six LOGO
values and sheet pin lettering. The JSON diff contains 16 changed lines,
the eight sheet paths in both descriptions and help text.

The Altium loader creates fresh Kiids. The schematic writer sorts items by
type and UUID (`sch_write.rs`), then the app reopens the project and the
painter traverses screen order (`sch/build.rs`). This gives repeated imports
different ordering even with identical geometry. The PC replay below confirms that this accounts for the pixel difference.

Only the done scene wraps form submission in `with_scene_ids`. It runs the
real issue22943 cover import through Runner::Now. Each request for a fresh
ID on that thread gets a name-based UUID from its allocation index. A drop
guard restores the previous scope even on unwind. Ordinary imports retain
random IDs. The scope assumes synchronous, stable allocation order. A worker
thread or unordered allocation could reintroduce differences.

## Windows replay on 13 December

On seat-app1, removing only the scene scope from `3aed2ba8a` reproduced the
failure. The two renders differed at 4,910 RGB pixels inside (584, 323) to
(983, 582). The eight sheet paths did not match. Restoring the scope gave
zero differing pixels and the same eight paths. All eight import scenes
rendered and passed their repeat probes, with no skips. A temporary engine
test imported the cover four times into separate projects. The two scene
roots matched and the ordinary roots differed. The test passed and its
source was removed before the workspace suite.

Inspected `import-non-kicad` and its `-choose`, `-report`, `-refused`,
`-done`, `-board`, `-board-layers` and `-board-ready` images. The cover
shows all eight sheets, LOGO designators, pin labels and the reload notice.
The fixture still reports missing source graphics and undefined sheet
filenames. The replay checks determinism only.
Evidence lives in `~/kelvin-build/release-exec/o2a-1213/root-65821dd18`.
