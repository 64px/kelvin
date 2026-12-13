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
different ordering even with identical geometry. The PC mutation below
must still establish whether this explains the full pixel difference.

Only the done scene wraps form submission in `with_scene_ids`. It runs the
real issue22943 cover import through Runner::Now. Each request for a fresh
ID on that thread gets a name-based UUID from its allocation index. A drop
guard restores the previous scope even on unwind. Ordinary imports retain
random IDs. The scope assumes synchronous, stable allocation order. A worker
thread or unordered allocation could reintroduce differences.

## PC proof pending

1. Run the same seat-app2 U1d capture and probe in separate processes on
   fresh project copies. Require zero changed RGB pixels and equal paths for
   all eight sheets. Inspect the cover, LOGO values, pin text and confirmation.
   Run the existing wizard, report and done contracts unchanged.
2. Replace just the wrapper call in scenes::done with `form::enter(s);`.
   Rebuild and repeat. Record UUID and pixel differences. If only IDs change,
   the pixel cause remains open. Restore the wrapper and repeat the proof.
3. Check two ordinary imports into separate scratch projects still yield
   distinct root IDs.

Local checks passed git diff --check and rustfmt parsing of both Rust files.
No build or post-change capture ran locally.
